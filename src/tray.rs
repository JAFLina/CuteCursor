use eframe::egui::{Context, ViewportCommand};
use std::{mem::zeroed, ptr::null_mut, sync::mpsc::*};
use windows_sys::Win32::{
    Foundation::*,
    UI::{Shell::*, WindowsAndMessaging::*},
};
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn fill(out: &mut [u16], s: &str) {
    out.fill(0);
    let n = out.len() - 1;
    for (a, b) in out.iter_mut().take(n).zip(s.encode_utf16()) {
        *a = b
    }
}
pub struct Tray {
    hwnd: isize,
    pub rx: Receiver<usize>,
    tx: Sender<String>,
}
impl Tray {
    pub fn start(ctx: Context, labels: [String; 3]) -> Option<Self> {
        let (send, rx) = channel();
        let (tx, recv) = channel::<String>();
        let (ready, wait) = channel();
        std::thread::spawn(move || unsafe {
            let w = CreateWindowExW(
                0,
                wide("STATIC").as_ptr(),
                wide("CuteCursorTray").as_ptr(),
                0,
                0,
                0,
                0,
                0,
                null_mut(),
                null_mut(),
                null_mut(),
                null_mut(),
            );
            if w.is_null() {
                return;
            }
            let mut d: NOTIFYICONDATAW = zeroed();
            d.cbSize = std::mem::size_of_val(&d) as u32;
            d.hWnd = w;
            d.uID = 1;
            d.uFlags = NIF_ICON | NIF_TIP | NIF_MESSAGE;
            d.uCallbackMessage = WM_APP + 2;
            let mut icon = crate::codec::cur(
                &crate::art::render(crate::art::svg(&crate::art::face(0, true)).as_bytes(), 32)
                    .unwrap(),
                [0, 0],
            );
            d.hIcon = CreateIconFromResourceEx(
                icon[22..].as_mut_ptr(),
                (icon.len() - 22) as u32,
                1,
                0x30000,
                32,
                32,
                0,
            );
            fill(&mut d.szTip, "CuteCursor");
            if Shell_NotifyIconW(NIM_ADD, &d) == 0 {
                DestroyWindow(w);
                return;
            }
            let _ = ready.send(w as isize);
            let mut m: MSG = zeroed();
            while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
                if m.message == WM_APP + 4 {
                    break;
                }
                if m.message == WM_APP + 3 {
                    if let Ok(s) = recv.try_recv() {
                        d.uFlags = NIF_INFO;
                        fill(&mut d.szInfoTitle, "CuteCursor");
                        fill(&mut d.szInfo, &s);
                        Shell_NotifyIconW(NIM_MODIFY, &d);
                    }
                    continue;
                }
                if m.message == WM_APP + 2 {
                    let id = match m.lParam as u32 {
                        WM_LBUTTONUP | NIN_BALLOONUSERCLICK => 1,
                        WM_RBUTTONUP => {
                            let menu = CreatePopupMenu();
                            for (i, s) in labels.iter().enumerate() {
                                AppendMenuW(menu, MF_STRING, i + 1, wide(s).as_ptr());
                            }
                            let mut p: POINT = zeroed();
                            GetCursorPos(&mut p);
                            SetForegroundWindow(w);
                            let id = TrackPopupMenu(
                                menu,
                                TPM_RETURNCMD | TPM_RIGHTBUTTON,
                                p.x,
                                p.y,
                                0,
                                w,
                                null_mut(),
                            );
                            DestroyMenu(menu);
                            id as usize
                        }
                        _ => 0,
                    };
                    if id > 0 {
                        let _ = send.send(id);
                        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                        ctx.send_viewport_cmd(ViewportCommand::Focus);
                        ctx.request_repaint();
                    }
                } else {
                    TranslateMessage(&m);
                    DispatchMessageW(&m);
                }
            }
            Shell_NotifyIconW(NIM_DELETE, &d);
            DestroyIcon(d.hIcon);
            DestroyWindow(w);
        });
        let hwnd = wait.recv().ok()?;
        Some(Self { hwnd, rx, tx })
    }
    pub fn notifier(&self) -> impl Fn(String) + Send + 'static + use<> {
        let tx = self.tx.clone();
        let hwnd = self.hwnd;
        move |s| {
            if tx.send(s).is_ok() {
                unsafe {
                    PostMessageW(hwnd as HWND, WM_APP + 3, 0, 0);
                }
            }
        }
    }
    pub fn note(&self, s: String) {
        self.notifier()(s)
    }
}
impl Drop for Tray {
    fn drop(&mut self) {
        unsafe {
            PostMessageW(self.hwnd as HWND, WM_APP + 4, 0, 0);
        }
    }
}
#[cfg(test)]
#[test]
#[ignore = "Requires an interactive Windows shell"]
fn shell_icon() {
    let tray = Tray::start(
        Context::default(),
        ["Open".into(), "Random".into(), "Exit".into()],
    )
    .unwrap();
    unsafe {
        PostMessageW(
            tray.hwnd as HWND,
            WM_APP + 2,
            1,
            NIN_BALLOONUSERCLICK as isize,
        );
    }
    assert_eq!(
        tray.rx
            .recv_timeout(std::time::Duration::from_secs(3))
            .unwrap(),
        1
    );
    drop(tray);
    std::thread::sleep(std::time::Duration::from_millis(100));
}
