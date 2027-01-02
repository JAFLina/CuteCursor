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
// Explorer may send a notification synchronously, bypassing GetMessage.
// Queue it so the menu runs outside the shell callback.
unsafe extern "system" fn tray_proc(w: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        if msg == WM_APP + 2 {
            PostMessageW(w, WM_APP + 5, wp, lp);
            return 0;
        }
        DefWindowProcW(w, msg, wp, lp)
    }
}
// Held across renderer restarts, including the wait in the tray.
pub struct Instance(HANDLE);
impl Instance {
    pub fn acquire() -> std::io::Result<Option<Self>> {
        use windows_sys::Win32::System::Threading::CreateMutexW;
        unsafe {
            let key = wide(if cfg!(feature = "screens") {
                r"Local\CuteCursor.Screens"
            } else {
                r"Local\CuteCursor.Singleton"
            });
            let mutex = CreateMutexW(null_mut(), 0, key.as_ptr());
            if mutex.is_null() {
                return Err(std::io::Error::last_os_error());
            }
            if GetLastError() != ERROR_ALREADY_EXISTS {
                return Ok(Some(Self(mutex)));
            }
            CloseHandle(mutex);
            if std::env::args_os().any(|a| a == "--tray") {
                return Ok(None);
            }
            // A second launch can race the first window's creation.
            let class = wide("CuteCursorTrayWindow");
            let title = wide("CuteCursor");
            for _ in 0..100 {
                let tray = FindWindowW(class.as_ptr(), wide("CuteCursorTray").as_ptr());
                let main = FindWindowW(null_mut(), title.as_ptr());
                if !tray.is_null() || !main.is_null() {
                    let mut pid = 0;
                    GetWindowThreadProcessId(if tray.is_null() { main } else { tray }, &mut pid);
                    AllowSetForegroundWindow(pid);
                    let mut owner = 0;
                    if !main.is_null() {
                        GetWindowThreadProcessId(main, &mut owner);
                        if owner == pid {
                            if IsIconic(main) != 0 {
                                ShowWindowAsync(main, SW_RESTORE);
                            }
                            SetForegroundWindow(main);
                        }
                    }
                    if !tray.is_null() {
                        PostMessageW(tray, WM_APP + 5, 1, WM_LBUTTONUP as isize);
                    }
                    return Ok(None);
                }
                std::thread::sleep(std::time::Duration::from_millis(40));
            }
            Ok(None)
        }
    }
}
impl Drop for Instance {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}
pub struct Tray {
    hwnd: isize,
    context: std::sync::Arc<std::sync::Mutex<Option<Context>>>,
    pub rx: Receiver<usize>,
    tx: Sender<String>,
}
impl Tray {
    pub fn start(ctx: Context, labels: [String; 3]) -> Option<Self> {
        let context = std::sync::Arc::new(std::sync::Mutex::new(Some(ctx)));
        let current = context.clone();
        let owner = unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() };
        let (send, rx) = channel();
        let (tx, recv) = channel::<String>();
        let (ready, wait) = channel();
        std::thread::spawn(move || unsafe {
            let class = wide("CuteCursorTrayWindow");
            let instance = windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(null_mut());
            let mut wc: WNDCLASSW = zeroed();
            wc.lpfnWndProc = Some(tray_proc);
            wc.lpszClassName = class.as_ptr();
            wc.hInstance = instance;
            RegisterClassW(&wc);
            let w = CreateWindowExW(
                0,
                class.as_ptr(),
                wide("CuteCursorTray").as_ptr(),
                WS_POPUP,
                0,
                0,
                0,
                0,
                null_mut(),
                null_mut(),
                instance,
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
                if m.message == WM_APP + 5 {
                    let id = match m.lParam as u32 & 0xffff {
                        WM_LBUTTONUP | NIN_SELECT | NIN_BALLOONUSERCLICK => 1,
                        WM_RBUTTONUP | WM_CONTEXTMENU => {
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
                            PostMessageW(w, WM_NULL, 0, 0);
                            id as usize
                        }
                        _ => 0,
                    };
                    if id > 0 {
                        let _ = send.send(id);
                        if let Some(ctx) = current.lock().unwrap().clone() {
                            ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                            ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                            ctx.send_viewport_cmd(ViewportCommand::Focus);
                            ctx.request_repaint();
                        } else {
                            PostThreadMessageW(owner, WM_NULL, 0, 0);
                        }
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
        Some(Self {
            hwnd,
            rx,
            tx,
            context,
        })
    }
    // Winit posts a deferred destroy message to the UI thread after run_app_on_demand.
    // Keep dispatching it and other Windows messages while the renderer is gone.
    pub fn wait_after_window(&self) -> Option<usize> {
        unsafe {
            let mut msg: MSG = zeroed();
            loop {
                while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                    if msg.message == WM_QUIT {
                        continue;
                    }
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                match self.rx.try_recv() {
                    Ok(id) => return Some(id),
                    Err(TryRecvError::Disconnected) => return None,
                    Err(TryRecvError::Empty) => {}
                }
                if MsgWaitForMultipleObjectsEx(
                    0,
                    std::ptr::null(),
                    1500,
                    QS_ALLINPUT,
                    MWMO_INPUTAVAILABLE,
                ) == WAIT_FAILED
                {
                    return self.rx.recv().ok();
                }
            }
        }
    }
    pub fn attach(&self, ctx: Option<Context>) {
        *self.context.lock().unwrap() = ctx;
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
        SendMessageW(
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
    tray.attach(None);
    unsafe {
        SendMessageW(tray.hwnd as HWND, WM_APP + 2, 1, WM_LBUTTONUP as isize);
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
