use crate::system;
use serde::{Deserialize, Serialize};
use std::{os::windows::ffi::OsStrExt, path::PathBuf, sync::mpsc, thread, time::Duration};
use windows_sys::Win32::UI::{Input::KeyboardAndMouse::GetAsyncKeyState, WindowsAndMessaging::*};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Binding {
    pub role: usize,
    pub idle: PathBuf,
    pub pressed: PathBuf,
}
impl Binding {
    fn current(&self) -> bool {
        matches!(self.role, 0 | 14)
            && [&self.idle, &self.pressed]
                .iter()
                .all(|p| p.parent().is_some_and(|d| d == system::root()) && p.is_file())
            && system::matches_cursor(self.role, &self.idle)
    }
    fn set(&self, down: bool) -> bool {
        let path = if down { &self.pressed } else { &self.idle };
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
impl Watch {
    pub fn start(bindings: &[Binding]) -> Option<Self> {
        let mut roles: Vec<_> = bindings.iter().filter(|b| b.current()).cloned().collect();
        if roles.is_empty() {
            return None;
        }
        let (tx, rx) = mpsc::channel();
        let worker = thread::spawn(move || {
            let mut held = false;
            loop {
                let stop = rx.recv_timeout(Duration::from_millis(12)).is_ok();
                let down = !stop && unsafe { GetAsyncKeyState(1) < 0 || GetAsyncKeyState(2) < 0 };
                if held != down {
                    roles.retain(Binding::current);
                    if roles.is_empty() {
                        break;
                    }
                    for binding in &roles {
                        if !binding.set(down) && !down {
                            let _ = system::reload(0);
                            break;
                        }
                    }
                    held = down;
                }
                if stop {
                    break;
                }
            }
        });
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
                role,
                idle: crate::library::install(&theme.reaction(48, false)?)?,
                pressed: crate::library::install(&theme.reaction(48, true)?)?,
            };
            assert!(b.set(true));
            assert!(b.set(false));
        }
    }
    Ok(())
}
