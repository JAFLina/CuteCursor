use crate::system;
use serde::{Deserialize, Serialize};
use std::{os::windows::ffi::OsStrExt, path::PathBuf, sync::mpsc, thread, time::Duration};
use windows_sys::Win32::UI::{Input::KeyboardAndMouse::GetAsyncKeyState, WindowsAndMessaging::*};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Binding {
    pub role: usize,
    pub idle: PathBuf,
    pub pressed: PathBuf,
    #[serde(default)]
    pub right: Option<PathBuf>,
}
impl Binding {
    fn current(&self) -> bool {
        matches!(self.role, 0 | 14)
            && [&self.idle, &self.pressed]
                .iter()
                .all(|p| p.parent().is_some_and(|d| d == system::root()) && p.is_file())
            && self
                .right
                .as_ref()
                .is_none_or(|p| p.parent().is_some_and(|d| d == system::root()) && p.is_file())
            && system::matches_cursor(self.role, &self.idle)
    }
    fn set(&self, button: u8) -> bool {
        let path = match button {
            1 => &self.pressed,
            2 => self.right.as_ref().unwrap_or(&self.pressed),
            _ => &self.idle,
        };
        let wide: Vec<_> = path.as_os_str().encode_wide().chain([0]).collect();
        unsafe {
            let h = LoadImageW(
                std::ptr::null_mut(),
                wide.as_ptr(),
                IMAGE_CURSOR,
                0,
                0,
                LR_LOADFROMFILE,
            );
            !h.is_null()
                && SetSystemCursor(h, if self.role == 0 { OCR_NORMAL } else { OCR_HAND }) != 0
        }
    }
}
pub struct Watch(mpsc::Sender<()>, Option<thread::JoinHandle<()>>);
pub fn listen(mut roles: Vec<Binding>, sounds: crate::sounds::Pair, rx: mpsc::Receiver<()>) {
    for role in &roles {
        if role.current() {
            role.set(0);
        }
    }
    let mut held = 0;
    loop {
        let stop = !matches!(
            rx.recv_timeout(Duration::from_millis(12)),
            Err(mpsc::RecvTimeoutError::Timeout)
        );
        let buttons = if stop {
            0
        } else {
            unsafe { u8::from(GetAsyncKeyState(1) < 0) | (u8::from(GetAsyncKeyState(2) < 0) << 1) }
        };
        if buttons != held {
            for (i, wave) in sounds.iter().enumerate() {
                if buttons & !held & (1 << i) != 0
                    && let Some(data) = wave
                {
                    crate::sounds::play(data);
                }
            }
            let button = |bits: u8| if bits & 1 != 0 { 1 } else { bits };
            if button(held) != button(buttons) {
                roles.retain(Binding::current);
                for binding in &roles {
                    if !binding.set(button(buttons)) && buttons == 0 {
                        let _ = system::reload(0);
                        break;
                    }
                }
            }
            held = buttons;
        }
        if stop {
            break;
        }
    }
}
impl Watch {
    pub fn start(bindings: &[Binding], sounds: crate::sounds::Pair) -> Option<Self> {
        let roles: Vec<_> = bindings.iter().filter(|b| b.current()).cloned().collect();
        if roles.is_empty() && sounds.iter().all(Option::is_none) {
            return None;
        }
        let (tx, rx) = mpsc::channel();
        let worker = thread::spawn(move || listen(roles, sounds, rx));
        Some(Self(tx, Some(worker)))
    }
}
impl Drop for Watch {
    fn drop(&mut self) {
        let _ = self.0.send(());
        if let Some(worker) = self.1.take() {
            let _ = worker.join();
        }
    }
}
#[test]
#[ignore = "Briefly swaps the Windows pointer and reloads the configured scheme"]
fn native_reaction() -> anyhow::Result<()> {
    struct Restore;
    impl Drop for Restore {
        fn drop(&mut self) {
            let _ = system::reload(0);
        }
    }
    std::fs::create_dir_all(system::root())?;
    let _restore = Restore;
    for i in [46, 57, 61] {
        let theme = crate::library::Theme::builtin(i);
        for role in [0, 14] {
            let b = Binding {
                right: None,
                role,
                idle: crate::library::install(&theme.reaction(48, false)?)?,
                pressed: crate::library::install(&theme.reaction(48, true)?)?,
            };
            assert!(b.set(1));
            assert!(b.set(0));
        }
    }
    Ok(())
}
