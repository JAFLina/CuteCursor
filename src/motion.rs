use crate::codec::Clip;
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::sync::mpsc::{Sender, channel};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*};
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Pet {
    #[serde(default)]
    pub look: crate::studio::Studio,
    #[serde(default)]
    pub animal: Option<usize>,
    #[serde(default)]
    pub target: usize,
    #[serde(default = "crate::target::defaults")]
    pub targets: [crate::target::Target; 8],
    pub fur: [u8; 3],
    pub size: u32,
    pub speed: u32,
    pub offset: i32,
}
impl Default for Pet {
    fn default() -> Self {
        Self {
            look: Default::default(),
            animal: None,
            target: 0,
            targets: crate::target::defaults(),
            fur: [255, 205, 147],
            size: 64,
            speed: 100,
            offset: 26,
        }
    }
}
impl Pet {
    pub fn preset(i: usize) -> Self {
        Self {
            animal: Some(i),
            look: crate::studio::Studio {
                left: if i >= crate::dancers::PET {
                    4 + i - crate::dancers::PET
                } else {
                    1
                },
                ..Default::default()
            },
            fur: crate::chase::fur(i),
            offset: 8,
            ..Default::default()
        }
    }
    pub fn valid(&self) -> bool {
        self.look.valid()
            && self.target < 8
            && self.targets.iter().all(|t| (8..=40).contains(&t.size))
            && self.animal.is_none_or(|i| i < crate::dancers::END)
            && (32..=112).contains(&self.size)
            && (25..=250).contains(&self.speed)
            && (0..=48).contains(&self.offset)
    }
    pub fn same_scheme(&self, other: &Pet) -> bool {
        let a = &self.look;
        let b = &other.look;
        self.animal == other.animal
            && self.fur == other.fur
            && self.size == other.size
            && self.speed == other.speed
            && self.target == other.target
            && self.targets[self.target] == other.targets[other.target]
            && a.direct == b.direct
            && a.emotions == b.emotions
            && a.gait == b.gait
            && a.accessory == b.accessory
            && a.pattern == b.pattern
            && a.scarf == b.scarf
            && a.accent == b.accent
            && a.head == b.head
            && a.eyes == b.eyes
            && a.width == b.width
            && a.line == b.line
    }
    pub fn clip(&self, n: u32, arrow: bool) -> Result<Clip> {
        ensure!((24..=192).contains(&n) && (25..=250).contains(&self.speed));
        crate::chase::clip(self, n, arrow)
    }
}
fn fullscreen() -> bool {
    unsafe { covers_monitor(GetForegroundWindow()) }
}
fn covers_monitor(w: HWND) -> bool {
    unsafe {
        if w.is_null() || w == GetDesktopWindow() || w == GetShellWindow() || IsIconic(w) != 0 {
            return false;
        }
        let mut class = [0u16; 64];
        let len = GetClassNameW(w, class.as_mut_ptr(), 64);
        if matches!(
            String::from_utf16_lossy(&class[..len as usize]).as_str(),
            "Progman" | "WorkerW" | "Shell_TrayWnd"
        ) {
            return false;
        }
        let mut r = std::mem::zeroed::<RECT>();
        let mut top = std::mem::zeroed::<POINT>();
        let mut m = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..std::mem::zeroed()
        };
        if GetClientRect(w, &mut r) == 0
            || ClientToScreen(w, &mut top) == 0
            || GetMonitorInfoW(MonitorFromWindow(w, MONITOR_DEFAULTTONEAREST), &mut m) == 0
        {
            return false;
        }
        let b = m.rcMonitor;
        top.x <= b.left
            && top.y <= b.top
            && top.x + r.right >= b.right
            && top.y + r.bottom >= b.bottom
    }
}
pub struct Running {
    #[cfg(test)]
    hwnd: isize,
    stop: Sender<()>,
    thread: Option<std::thread::JoinHandle<()>>,
}
impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.stop.send(());
        if let Some(h) = self.thread.take() {
            let _ = h.join();
        }
    }
}
#[derive(Default)]
struct Frames(std::collections::VecDeque<(usize, Vec<u8>)>);
impl Frames {
    fn get(&mut self, p: &Pet, id: usize) -> Result<&[u8]> {
        if let Some(index) = self.0.iter().position(|(i, _)| *i == id) {
            return Ok(&self.0[index].1);
        }
        let mut data = crate::chase::frame(p, id, p.size, false)?.into_raw();
        for px in data.as_chunks_mut::<4>().0 {
            px.swap(0, 2);
            let alpha = px[3] as u16;
            for v in &mut px[..3] {
                *v = (*v as u16 * alpha / 255) as u8;
            }
        }
        if self.0.len() >= 12 {
            self.0.pop_front();
        }
        self.0.push_back((id, data));
        Ok(&self.0.back().unwrap().1)
    }
}
#[test]
fn bounded_frames() -> Result<()> {
    let mut p = Pet::preset(34);
    p.size = 112;
    let mut frames = Frames::default();
    for id in 0..148 {
        assert_eq!(frames.get(&p, id)?.len(), 112 * 112 * 4);
        assert!(frames.0.len() <= 12);
    }
    assert_eq!(frames.0.len(), 12);
    Ok(())
}
pub fn start(p: Pet) -> Result<Running> {
    if p.look.direct {
        let roles = crate::target::direct_bindings(&p)?;
        let (stop, rx) = channel();
        let thread = std::thread::spawn(move || crate::click::listen(roles, 0, rx));
        return Ok(Running {
            #[cfg(test)]
            hwnd: 0,
            stop,
            thread: Some(thread),
        });
    }
    start_with(p, fullscreen)
}
fn start_with(p: Pet, detect: impl Fn() -> bool + Send + 'static) -> Result<Running> {
    let (stop, rx) = channel();
    let (send, ready) = channel();
    let thread = std::thread::spawn(move || {
        let result = (|| -> Result<()> {
            let mut frames = Frames::default();
            unsafe {
                use std::{
                    mem::{size_of, zeroed},
                    ptr::{null, null_mut},
                };
                let n = p.size as i32;
                let pad = if p.look.effect == 0 || p.look.opacity == 0 {
                    0
                } else {
                    (n + 88).min(180)
                };
                let side = n + pad * 2;
                let mut trail = crate::studio::Trail::default();
                let sprite = p.look.sprite()?;
                let mut paused = false;
                let mut checked = None::<std::time::Instant>;
                let mut action = p.look.left;
                let class: Vec<_> = "CuteCursorPetOverlay\0".encode_utf16().collect();
                let module = windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(null());
                let wc = WNDCLASSW {
                    lpfnWndProc: Some(DefWindowProcW),
                    hInstance: module,
                    lpszClassName: class.as_ptr(),
                    ..zeroed()
                };
                RegisterClassW(&wc);
                let hwnd = CreateWindowExW(
                    WS_EX_LAYERED
                        | WS_EX_TRANSPARENT
                        | WS_EX_TOOLWINDOW
                        | WS_EX_NOACTIVATE
                        | WS_EX_TOPMOST,
                    class.as_ptr(),
                    null(),
                    WS_POPUP | WS_VISIBLE,
                    -4096,
                    -4096,
                    n,
                    n,
                    null_mut(),
                    null_mut(),
                    module,
                    null(),
                );
                ensure!(!hwnd.is_null(), "CreateWindowExW");
                let dc = CreateCompatibleDC(null_mut());
                let mut info: BITMAPINFO = zeroed();
                info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
                info.bmiHeader.biWidth = side;
                info.bmiHeader.biHeight = -side;
                info.bmiHeader.biPlanes = 1;
                info.bmiHeader.biBitCount = 32;
                let mut bits = null_mut();
                let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
                if bmp.is_null() || dc.is_null() {
                    if !bmp.is_null() {
                        DeleteObject(bmp);
                    }
                    DeleteDC(dc);
                    DestroyWindow(hwnd);
                    anyhow::bail!("DIB")
                }
                let old = SelectObject(dc, bmp);
                let blend = BLENDFUNCTION {
                    BlendOp: 0,
                    BlendFlags: 0,
                    SourceConstantAlpha: 255,
                    AlphaFormat: 1,
                };
                let size = SIZE { cx: side, cy: side };
                let origin = POINT { x: 0, y: 0 };
                let mut chase = crate::chase::Chase::default();
                let mut last = std::time::Instant::now();
                let mut drawn = None;
                let mut press = Press::default();
                let mut visible = IsWindowVisible(hwnd) != 0;
                let mut prev = None;
                let mut msg: MSG = zeroed();
                let mut cursor: CURSORINFO = zeroed();
                cursor.cbSize = size_of::<CURSORINFO>() as u32;
                let mut paint = |mut pt: POINT, index: usize, trail: &crate::studio::Trail| {
                    let Ok(frame) = frames.get(&p, index) else {
                        return false;
                    };
                    pt.x -= pad;
                    pt.y -= pad;
                    let pixels = std::slice::from_raw_parts_mut(
                        bits.cast::<u8>(),
                        (side * side * 4) as usize,
                    );
                    if pad == 0 {
                        pixels.copy_from_slice(frame);
                    } else {
                        pixels.fill(0);
                        for (x, y, opacity) in trail.samples(&p.look) {
                            let sx = x.round() as i32 - pt.x - sprite.width() as i32 / 2;
                            let sy = y.round() as i32 - pt.y - sprite.height() as i32 / 2;
                            for (i, j, pixel) in sprite.enumerate_pixels() {
                                let (u, v) = (sx + i as i32, sy + j as i32);
                                if !(0..side).contains(&u) || !(0..side).contains(&v) {
                                    continue;
                                }
                                let [r, g, b, a] = pixel.0;
                                let a = (a as u16 * opacity as u16 / 255) as u8;
                                if a == 0 {
                                    continue;
                                }
                                let k = ((v * side + u) * 4) as usize;
                                let mul = |c: u8| (c as u16 * a as u16 / 255) as u8;
                                pixels[k..k + 4].copy_from_slice(&[mul(b), mul(g), mul(r), a]);
                            }
                        }
                        for row in 0..n {
                            let from = (row * n * 4) as usize;
                            let to = (((row + pad) * side + pad) * 4) as usize;
                            for i in (0..n as usize * 4).step_by(4) {
                                if frame[from + i + 3] != 0 {
                                    pixels[to + i..to + i + 4]
                                        .copy_from_slice(&frame[from + i..from + i + 4]);
                                }
                            }
                        }
                    }
                    UpdateLayeredWindow(
                        hwnd,
                        null_mut(),
                        &pt,
                        &size,
                        dc,
                        &origin,
                        0,
                        &blend,
                        ULW_ALPHA,
                    ) != 0
                };
                let mut ok = paint(POINT { x: -4096, y: -4096 }, 0, &trail);
                let mut dot = None;
                if ok && p.animal.is_some() {
                    match crate::target::LiveScheme::set(&p) {
                        Ok(d) => dot = Some(d),
                        Err(e) => {
                            ok = false;
                            let _ = send.send(Err(e));
                        }
                    }
                }
                if ok {
                    let _ = send.send(Ok(hwnd as isize));
                }
                if ok {
                    loop {
                        while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                            DispatchMessageW(&msg);
                        }
                        if p.look.game && checked.is_none_or(|t| t.elapsed().as_millis() >= 350) {
                            checked = Some(std::time::Instant::now());
                            let full = detect() || listed_game(&p.look.games);
                            if full && !paused {
                                ShowWindow(hwnd, SW_HIDE);
                                visible = false;
                                prev = None;
                                drawn = None;
                                chase = Default::default();
                                trail = Default::default();
                                press = Default::default();
                                if crate::system::game_cursors().is_err() {
                                    let _ = crate::system::reload(0);
                                }
                                paused = true;
                            } else if !full && paused {
                                drop(dot.take());
                                if let Ok(new) = crate::target::LiveScheme::set(&p) {
                                    dot = Some(new);
                                    paused = false;
                                }
                            }
                        }
                        if paused {
                            if !matches!(
                                rx.recv_timeout(std::time::Duration::from_millis(180)),
                                Err(std::sync::mpsc::RecvTimeoutError::Timeout)
                            ) {
                                break;
                            }
                            continue;
                        }
                        cursor.cbSize = size_of::<CURSORINFO>() as u32;
                        let info_ok = GetCursorInfo(&mut cursor) != 0;
                        let active = GetCursorPos(&mut cursor.ptScreenPos) != 0
                            && (!info_ok || cursor.flags & CURSOR_SHOWING != 0);

                        let POINT { x, y } = cursor.ptScreenPos;
                        let moved = prev != Some((x, y));
                        use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
                        let left = active && GetAsyncKeyState(1) < 0;
                        let right = active && GetAsyncKeyState(2) < 0;

                        if left || right {
                            action = if left { p.look.left } else { p.look.right };
                        }
                        let stage = press.reaction(left || right, action);
                        if active {
                            let dt = last.elapsed().as_secs_f32().min(0.06);
                            last = std::time::Instant::now();
                            let target = (x as f32, y as f32);
                            let (cx, cy, index) = chase.animate(target, dt, &p, stage, action);
                            let had_trail = trail.samples(&p.look).next().is_some();
                            trail.tick(&p, target.0, target.1, dt);

                            let mut pt = POINT {
                                x: cx.round() as i32 - n / 2,
                                y: cy.round() as i32 - n / 2,
                            };
                            let mut mi: MONITORINFO = zeroed();
                            mi.cbSize = size_of::<MONITORINFO>() as u32;
                            if GetMonitorInfoW(
                                MonitorFromPoint(cursor.ptScreenPos, MONITOR_DEFAULTTONEAREST),
                                &mut mi,
                            ) != 0
                            {
                                let r = mi.rcMonitor;
                                if pt.x < r.left {
                                    pt.x = x + 3
                                }
                                if pt.x + n > r.right {
                                    pt.x = x - n - 3
                                }
                                if pt.y < r.top {
                                    pt.y = y + 3
                                }
                                if pt.y + n > r.bottom {
                                    pt.y = y - n - 3
                                }
                            }
                            let key = (pt.x, pt.y, index);
                            visible = IsWindowVisible(hwnd) != 0;
                            if drawn != Some(key) || !visible || had_trail || (pad > 0 && moved) {
                                let painted = paint(pt, index, &trail);
                                if painted {
                                    if !visible {
                                        SetWindowPos(
                                            hwnd,
                                            HWND_TOPMOST,
                                            0,
                                            0,
                                            0,
                                            0,
                                            SWP_NOMOVE
                                                | SWP_NOSIZE
                                                | SWP_NOACTIVATE
                                                | SWP_SHOWWINDOW,
                                        );
                                        if IsWindowVisible(hwnd) == 0 {
                                            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                                        }
                                        visible = IsWindowVisible(hwnd) != 0;
                                    }
                                    drawn = Some(key);
                                } else {
                                    drawn = None;
                                }
                            }
                            prev = Some((x, y));
                        } else if !active && visible {
                            ShowWindow(hwnd, SW_HIDE);
                            visible = false;

                            chase = Default::default();
                            trail = Default::default();
                            prev = None;
                        }
                        if !matches!(
                            rx.recv_timeout(std::time::Duration::from_millis(if !active {
                                90
                            } else if p.look.eco {
                                33
                            } else if stage.is_some()
                                || moved
                                || drawn.is_some_and(|(_, _, i)| i < 48)
                            {
                                12
                            } else {
                                28
                            })),
                            Err(std::sync::mpsc::RecvTimeoutError::Timeout)
                        ) {
                            break;
                        }
                    }
                }
                drop(dot);
                SelectObject(dc, old);
                DeleteObject(bmp);
                DeleteDC(dc);
                DestroyWindow(hwnd);
                ensure!(ok, "UpdateLayeredWindow");
            }
            Ok(())
        })();
        if let Err(e) = result {
            let _ = send.send(Err(e));
        }
    });
    let _hwnd = ready.recv()??;
    Ok(Running {
        #[cfg(test)]
        hwnd: _hwnd,
        stop,
        thread: Some(thread),
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn animations() -> Result<()> {
        for kind in 0..3 {
            let p = Pet::preset(kind);
            let clip = p.clip(64, true)?;
            assert_ne!(clip.frames[0], clip.frames[4]);
            let b = clip.encode();
            assert_eq!(crate::codec::parse(&b)?.frames, clip.frames);
            let f = std::env::temp_dir().join(format!("cute-{}-{kind}.ani", std::process::id()));
            std::fs::write(&f, b)?;
            crate::system::validate(&f)?;
            std::fs::remove_file(f)?;
        }
        Ok(())
    }
    #[test]
    #[ignore = "desktop"]
    fn desktop() -> Result<()> {
        let _run = start(Pet::default())?;
        std::thread::sleep(std::time::Duration::from_millis(450));
        Ok(())
    }
}

#[derive(Default)]
pub struct Press {
    down: bool,
    start: Option<std::time::Instant>,
}
impl Press {
    pub fn reaction(&mut self, down: bool, action: usize) -> Option<usize> {
        self.tick(down).filter(|_| down || action < 4)
    }
    pub fn tick(&mut self, down: bool) -> Option<usize> {
        if down && !self.down {
            self.start = Some(std::time::Instant::now())
        }
        self.down = down;
        match self.start?.elapsed().as_millis() {
            0..=34 => Some(0),
            35..=119 => Some(1),
            _ if down => Some(1),
            120..=180 => Some(2),
            _ => {
                self.start = None;
                None
            }
        }
    }
}
#[cfg(test)]
mod reaction {
    use super::*;
    #[test]
    fn click_and_idle() -> Result<()> {
        let mut press = Press::default();
        assert_eq!(press.tick(false), None);
        assert_eq!(press.tick(true), Some(0));
        press.start = Some(std::time::Instant::now() - std::time::Duration::from_millis(220));
        assert_eq!(press.tick(true), Some(1));
        assert_eq!(press.tick(false), None);
        let mut c = crate::chase::Chase::default();
        let p = Pet::preset(34);
        assert!((52..76).contains(&c.strike((32., 48.), &p, 1).2));
        Ok(())
    }
}
#[cfg(test)]
#[test]
#[ignore = "Temporarily use the live pointer and restore the original"]
fn live_dot() -> Result<()> {
    fn hotspot(id: *const u16) -> Result<(u32, u32)> {
        unsafe {
            let mut info: ICONINFO = std::mem::zeroed();
            ensure!(GetIconInfo(LoadCursorW(std::ptr::null_mut(), id), &mut info) != 0);
            if !info.hbmColor.is_null() {
                DeleteObject(info.hbmColor);
            }
            if !info.hbmMask.is_null() {
                DeleteObject(info.hbmMask);
            }
            Ok((info.xHotspot, info.yHotspot))
        }
    }
    std::fs::create_dir_all(crate::system::root())?;
    let original = hotspot(IDC_ARROW)?;
    let old_text = hotspot(IDC_IBEAM)?;
    let old_hand = hotspot(IDC_HAND)?;
    for target in 0..4 {
        let mut pet = Pet {
            target,
            ..Pet::preset(34)
        };
        // Visibility is tested even if a full-screen window is currently active.
        pet.look.game = false;
        if target == 1 {
            pet.targets[1].size = 36;
        }
        let run = start(pet)?;
        let live = hotspot(IDC_ARROW)?;
        let text = hotspot(IDC_IBEAM)?;
        let hand = hotspot(IDC_HAND)?;
        println!("text {text:?} hand {hand:?}");
        std::thread::sleep(std::time::Duration::from_millis(500));
        unsafe {
            let w = run.hwnd as HWND;
            let mut ci: CURSORINFO = std::mem::zeroed();
            ci.cbSize = std::mem::size_of_val(&ci) as u32;
            GetCursorInfo(&mut ci);
            println!(
                "cursor flags {} handle {:?} window {} style {:x}",
                ci.flags,
                ci.hCursor,
                IsWindow(w),
                GetWindowLongW(w, GWL_STYLE)
            );
            let mut r: RECT = std::mem::zeroed();
            let mut pos: POINT = std::mem::zeroed();
            GetCursorPos(&mut pos);
            ensure!(GetWindowRect(w, &mut r) != 0);
            println!(
                "target={target} visible={} pet {},{} cursor {},{}",
                IsWindowVisible(w),
                r.left,
                r.top,
                pos.x,
                pos.y
            );
            ensure!(IsWindowVisible(w) != 0 && r.right - r.left == 64 && r.bottom - r.top == 64);
            ensure!((pos.x - r.left - 32).abs() < 210 && (pos.y - r.top - 32).abs() < 210);
            let dc = GetDC(std::ptr::null_mut());
            let mem = CreateCompatibleDC(dc);
            let bmp = CreateCompatibleBitmap(dc, 64, 64);
            let old = SelectObject(mem, bmp);
            BitBlt(mem, 0, 0, 64, 64, dc, r.left, r.top, SRCCOPY | CAPTUREBLT);
            let mut count = 0;
            for y in 0..64 {
                for x in 0..64 {
                    if GetPixel(mem, x, y) == 0x6082b9 {
                        count += 1
                    }
                }
            }
            SelectObject(mem, old);
            DeleteObject(bmp);
            DeleteDC(mem);
            ReleaseDC(std::ptr::null_mut(), dc);
            println!("visible fur pixels: {count}");
            ensure!(count > 20);
        }
        drop(run);
        let after = hotspot(IDC_ARROW)?;
        assert_eq!(hotspot(IDC_IBEAM)?, old_text);
        assert_eq!(hotspot(IDC_HAND)?, old_hand);
        println!("original {original:?} live {live:?} restored {after:?}");
        assert_eq!(original, after);
        let n = unsafe { GetSystemMetrics(SM_CXCURSOR) } as u32;
        assert!(text.0.abs_diff(n / 2) <= 1 && text.1.abs_diff(n / 2) <= 1);
        assert!(hand.0.abs_diff(n * 25 / 100) <= 1 && hand.1.abs_diff(n * 7 / 100) <= 1);
        assert_eq!(live, if target == 1 { (24, 24) } else { (16, 16) });
    }
    Ok(())
}
#[test]
#[ignore = "Live Windows overlay with simulated full-screen transitions"]
fn pause_resume() -> Result<()> {
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };
    let flag = Arc::new(AtomicBool::new(false));
    let watch = flag.clone();
    std::fs::create_dir_all(crate::system::root())?;
    let mut pet = Pet::preset(2);
    pet.look.effect = 6;
    pet.look.accessory = 1;
    pet.look.gait = 2;
    let run = start_with(pet, move || watch.load(Ordering::Relaxed))?;
    for full in [false, true, false] {
        flag.store(full, Ordering::Relaxed);
        std::thread::sleep(std::time::Duration::from_millis(850));
        ensure!((unsafe { IsWindowVisible(run.hwnd as HWND) } != 0) != full);
    }
    drop(run);
    Ok(())
}
#[test]
fn detect_window() {
    unsafe {
        use std::ptr::null_mut;
        let class: Vec<_> = "STATIC\0".encode_utf16().collect();
        let w = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            class.as_ptr(),
            std::ptr::null(),
            WS_POPUP,
            0,
            0,
            GetSystemMetrics(SM_CXSCREEN),
            GetSystemMetrics(SM_CYSCREEN),
            null_mut(),
            null_mut(),
            null_mut(),
            null_mut(),
        );
        assert!(!w.is_null());
        let full = covers_monitor(w);
        MoveWindow(w, 10, 20, 320, 200, 0);
        let small = covers_monitor(w);
        DestroyWindow(w);
        assert!(full && !small);
    }
}
fn listed_game(list: &str) -> bool {
    if list.trim().is_empty() {
        return false;
    }
    use windows_sys::Win32::System::Threading::*;
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(GetForegroundWindow(), &mut pid);
        if pid == 0 {
            return false;
        }
        let proc = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if proc.is_null() {
            return false;
        }
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(proc, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(proc);
        if ok == 0 {
            return false;
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        let exe = path.rsplit('\\').next().unwrap_or("");
        list.split(',')
            .any(|name| name.trim().eq_ignore_ascii_case(exe))
    }
}
pub fn pop(kind: usize) -> bool {
    #[link(name = "winmm")]
    unsafe extern "system" {
        fn PlaySoundW(data: *const u16, module: *mut std::ffi::c_void, flags: u32) -> i32;
    }
    static SOUND: std::sync::LazyLock<[Vec<u16>; 5]> = std::sync::LazyLock::new(|| {
        std::array::from_fn(|k| {
            let mut b = b"RIFF".to_vec();
            b.extend(1964u32.to_le_bytes());
            b.extend(b"WAVEfmt ");
            for v in [16u32, 65537, 16000, 32000, 1048578] {
                b.extend(v.to_le_bytes());
            }
            b.extend(b"data");
            b.extend(1928u32.to_le_bytes());
            let mut phase = 0f32;
            for i in 0..964 {
                let t = i as f32 / 964.;
                let sample = match k {
                    0 => {
                        phase += 0.12 + 0.38 * (1. - t).powi(3);
                        phase.sin() * (1. - t).powi(4)
                    }
                    1 => ((i as f32 * 12.9898).sin() * 43758.5).fract() * (1. - t).powi(22),
                    2 => {
                        phase += 0.22 + 0.8 * t;
                        phase.sin() * (1. - t).powi(2)
                    }
                    3 => {
                        ((i as f32 * 0.52).sin() + 0.4 * (i as f32 * 0.83).sin()) * (1. - t).powi(2)
                    }
                    _ => {
                        phase += 0.065 + 0.26 * (-t * 30.).exp();
                        phase.sin() * (1. - t).powi(6)
                    }
                };
                b.extend(((sample * 8500.) as i16).to_le_bytes());
            }
            b.as_chunks::<2>()
                .0
                .iter()
                .map(|p| u16::from_le_bytes([p[0], p[1]]))
                .collect()
        })
    });
    static AM: std::sync::LazyLock<Vec<u16>> = std::sync::LazyLock::new(|| {
        include_bytes!("../assets/am.wav")
            .as_chunks::<2>()
            .0
            .iter()
            .map(|p| u16::from_le_bytes(*p))
            .collect()
    });
    let Some(data) = (if kind == 6 {
        Some(&*AM)
    } else {
        kind.checked_sub(1).and_then(|i| SOUND.get(i))
    }) else {
        return false;
    };
    unsafe { PlaySoundW(data.as_ptr(), std::ptr::null_mut(), 1 | 2 | 4) != 0 }
}
#[test]
#[ignore = "Plays the six click sounds once"]
fn play_clicks() {
    assert!(!pop(0));
    for i in 1..=6 {
        assert!(pop(i), "sound {i}");
        std::thread::sleep(std::time::Duration::from_millis(if i == 6 {
            500
        } else {
            180
        }));
    }
}
