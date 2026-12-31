use crate::{art, codec::Clip};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::sync::mpsc::{Sender, channel};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*};
const N: usize = 24;
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Pet {
    #[serde(default)]
    pub animal: Option<usize>,
    #[serde(default)]
    pub toys: bool,
    #[serde(default)]
    pub target: usize,
    #[serde(default = "crate::target::defaults")]
    pub targets: [crate::target::Target; 8],
    pub kind: usize,
    pub fur: [u8; 3],
    pub toy: [u8; 3],
    pub size: u32,
    pub speed: u32,
    pub offset: i32,
}
impl Default for Pet {
    fn default() -> Self {
        Self {
            animal: None,
            toys: false,
            target: 0,
            targets: crate::target::defaults(),
            kind: 0,
            fur: [255, 205, 147],
            toy: [236, 99, 150],
            size: 64,
            speed: 100,
            offset: 26,
        }
    }
}
impl Pet {
    pub fn chasing(&self) -> bool {
        self.animal.is_some() && !self.toys
    }
    pub fn preset(i: usize) -> Self {
        Self {
            animal: Some(i),
            fur: crate::chase::fur(i),
            offset: 8,
            ..Default::default()
        }
    }
    pub fn valid(&self) -> bool {
        self.kind < 3
            && self.target < 8
            && self.targets.iter().all(|t| (8..=40).contains(&t.size))
            && self.animal.is_none_or(|i| i <= 34)
            && (32..=112).contains(&self.size)
            && (25..=250).contains(&self.speed)
            && (0..=48).contains(&self.offset)
    }
    pub fn clip(&self, n: u32, arrow: bool) -> Result<Clip> {
        ensure!((24..=192).contains(&n) && self.kind < 3 && (25..=250).contains(&self.speed));
        if self.chasing() {
            return crate::chase::clip(self, n, arrow);
        }
        self.toy_clip(n, arrow, None)
    }
    pub fn toy_clip(&self, n: u32, arrow: bool, single: Option<usize>) -> Result<Clip> {
        let [r, g, b] = self.fur;
        let fur = format!("#{r:02x}{g:02x}{b:02x}");
        let [r, g, b] = self.toy;
        let toy = format!("#{r:02x}{g:02x}{b:02x}");
        let mut frames = Vec::new();
        for i in single.unwrap_or(0)..single.map_or(if arrow { N } else { N + 3 }, |f| f + 1) {
            let a = std::f32::consts::TAU * i as f32 / N as f32;
            let bob = 3. * (a * 2.).cos();
            let paw = 5. * a.sin();
            let strike = if i >= N { [5., 26., 14.][i - N] } else { 0. };
            let animal = self.animal.unwrap_or([0, 8, 15][self.kind]);
            let base = if animal == 34 { 8 } else { animal };
            let [red, green, blue] = crate::chase::fur(base);
            let head = art::face(base, false).replacen(
                &format!("#{red:02x}{green:02x}{blue:02x}"),
                &fur,
                1,
            );
            let tail = if (8..=12).contains(&base) {
                "M19 62Q3 49 6 65Q7 74 20 74Z".to_owned()
            } else {
                format!(
                    "M20 74Q-2 68 9 {}Q15 {} 16 53Q13 61 24 61Z",
                    42. + paw,
                    36. + paw
                )
            };
            let (x, y) = (
                76. + 2. * a.sin(),
                match self.kind {
                    1 => 76. - 18. * a.sin().abs(),
                    2 => 68. + 8. * a.cos(),
                    _ => 73.,
                },
            );
            let detail = match self.kind {
                0 => {
                    "<path d='M-14 -7Q0 -7 10 12M-11 -12Q4 -11 14 6M-16 0Q-2 1 4 15M-13 9L-6 14M-6 -15Q10 -15 15 -2'/>"
                }
                1 => "<path d='M-16 0H16M0 -16Q-15 0 0 16M0 -16Q15 0 0 16'/>",
                _ => {
                    "<path fill='white' d='M0 -12L3 -4L12 -4L5 2L8 10L0 5L-8 10L-5 2L-12 -4L-3 -4Z'/>"
                }
            };
            let thread = if self.kind == 0 {
                format!(
                    "<path d='M74 87Q68 {} 56 93T37 96' fill='none' stroke='{toy}' stroke-width='3'/>",
                    97. + bob
                )
            } else {
                String::new()
            };
            let body = format!(
                "<g stroke='#493249' stroke-width='3.7' fill='{fur}' stroke-linecap='round' stroke-linejoin='round'><path d='{tail}'/><ellipse cx='34' cy='67' rx='22' ry='19'/><ellipse cx='26' cy='{}' rx='11' ry='7'/><ellipse cx='46' cy='{}' rx='10' ry='7'/><g transform='translate(9 {}) scale(.65)'>{head}</g>{thread}<g transform='translate({x} {y}) rotate({})'><circle r='18' fill='{toy}'/><g fill='none' stroke='white' stroke-width='2.5'>{detail}</g></g><path d='M43 64Q49 {} 58 {}Q70 {} 59 {}L50 78'/></g>",
                84. + paw,
                84. - paw,
                3. + bob,
                i * 15,
                65. + paw,
                58. + paw,
                60. + paw,
                71. + paw
            );
            let body = if i >= N {
                format!(
                    "{body}<g transform='translate({strike} 0)'><path d='M{} 61L51 64' stroke='{fur}' stroke-width='12'/><circle cx='51' cy='64' r='9' stroke='#493249' stroke-width='2' fill='{fur}'/><circle cx='53' cy='64' r='4' fill='#ed8f9b'/></g>",
                    44. - strike
                )
            } else {
                body
            };
            let content = if arrow {
                format!(
                    "<g transform='translate(15 14) scale(.86)'>{body}</g><path stroke='#37283c' stroke-width='4' stroke-linejoin='round' fill='white' d='M3 3L12 42L20 26L37 24Z'/>"
                )
            } else {
                body
            };
            frames.push(art::render(art::svg(&content).as_bytes(), n)?);
        }
        if !arrow && single.is_none() {
            let mut pet = self.clone();
            pet.animal = Some(self.animal.unwrap_or([0, 8, 15][self.kind]));
            for id in [50, 51] {
                frames.push(crate::chase::frame(&pet, id, n, false)?);
            }
        }
        Ok(Clip {
            frames,
            hot: [3 * n / 100; 2],
            ticks: (0..if single.is_some() {
                1
            } else if arrow {
                N as u32
            } else {
                N as u32 + 5
            })
                .map(|k| ((k + 1) * 300 / self.speed) - (k * 300 / self.speed))
                .collect(),
        })
    }
}
#[derive(Default)]
pub struct Travel {
    last: Option<(i32, i32)>,
    phase: f32,
}
impl Travel {
    pub fn frame(&mut self, x: i32, y: i32, speed: u32) -> usize {
        if let Some((px, py)) = self.last.replace((x, y)) {
            let dx = (x - px) as f32;
            let dy = (y - py) as f32;
            let sign = if dx.abs() > dy.abs() {
                dx.signum()
            } else {
                dy.signum()
            };
            self.phase = (self.phase + sign * dx.hypot(dy).min(60.) * speed as f32 / 680.)
                .rem_euclid(N as f32);
        }
        self.phase as usize % N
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
pub fn start(p: Pet) -> Result<Running> {
    let (stop, rx) = channel();
    let (send, ready) = channel();
    let thread = std::thread::spawn(move || {
        let result = (|| -> Result<()> {
            let clip = p.clip(p.size, false)?;
            let frames: Vec<Vec<u8>> = clip
                .frames
                .iter()
                .map(|im| {
                    im.pixels()
                        .flat_map(|pix| {
                            let [r, g, b, a] = pix.0;
                            let mul = |v: u8| (v as u16 * a as u16 / 255) as u8;
                            [mul(b), mul(g), mul(r), a]
                        })
                        .collect()
                })
                .collect();
            unsafe {
                use std::{
                    mem::{size_of, zeroed},
                    ptr::{null, null_mut},
                };
                let n = p.size as i32;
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
                info.bmiHeader.biWidth = n;
                info.bmiHeader.biHeight = -n;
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
                let size = SIZE { cx: n, cy: n };
                let origin = POINT { x: 0, y: 0 };
                let mut travel = Travel::default();
                let mut idle = std::time::Instant::now();
                let mut chase = crate::chase::Chase::default();
                let mut last = std::time::Instant::now();
                let mut drawn = None;
                let mut press = Press::default();
                let mut visible = IsWindowVisible(hwnd) != 0;
                let mut prev = None;
                let mut msg: MSG = zeroed();
                let mut cursor: CURSORINFO = zeroed();
                cursor.cbSize = size_of::<CURSORINFO>() as u32;
                let paint = |pt: POINT, index: usize| {
                    std::ptr::copy_nonoverlapping(
                        frames[index].as_ptr(),
                        bits.cast::<u8>(),
                        frames[index].len(),
                    );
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
                let mut ok = paint(POINT { x: -4096, y: -4096 }, 0);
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
                        cursor.cbSize = size_of::<CURSORINFO>() as u32;
                        let info_ok = GetCursorInfo(&mut cursor) != 0;
                        let active = GetCursorPos(&mut cursor.ptScreenPos) != 0
                            && (!info_ok || cursor.flags & CURSOR_SHOWING != 0);

                        let POINT { x, y } = cursor.ptScreenPos;
                        let moved = prev != Some((x, y));
                        let down = active
                            && (windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(
                                1,
                            ) < 0
                                || windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(
                                    2,
                                ) < 0);
                        let stage = press.tick(down);
                        if active {
                            let mut index = travel.frame(x, y, p.speed);
                            let d = p.offset.clamp(0, 64);
                            let mut pt = POINT { x: x + d, y: y + d };
                            if p.chasing() {
                                let dt = last.elapsed().as_secs_f32().min(0.06);
                                last = std::time::Instant::now();
                                let target = (x as f32, y as f32);
                                let (cx, cy, id) = if let Some(s) = stage {
                                    chase.strike(target, &p, s)
                                } else {
                                    chase.step(target, dt, &p)
                                };
                                index = id;
                                pt = POINT {
                                    x: cx.round() as i32 - n / 2,
                                    y: cy.round() as i32 - n / 2,
                                };
                            }
                            if !p.chasing() {
                                if moved || stage.is_some() {
                                    idle = std::time::Instant::now();
                                }
                                index = toy_frame(index, stage, idle.elapsed().as_secs_f32());
                            }
                            let mut mi: MONITORINFO = zeroed();
                            mi.cbSize = size_of::<MONITORINFO>() as u32;
                            if GetMonitorInfoW(
                                MonitorFromPoint(cursor.ptScreenPos, MONITOR_DEFAULTTONEAREST),
                                &mut mi,
                            ) != 0
                            {
                                if p.chasing() {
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
                                } else if pt.x + n > mi.rcMonitor.right {
                                    pt.x = x - n - d
                                }
                                if !p.chasing() && pt.y + n > mi.rcMonitor.bottom {
                                    pt.y = y - n - d
                                }
                            }
                            let key = (pt.x, pt.y, index);
                            visible = IsWindowVisible(hwnd) != 0;
                            if drawn != Some(key) || !visible {
                                let painted = paint(pt, index);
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
                            travel.last = None;
                            chase = Default::default();
                            prev = None;
                        }
                        if !matches!(
                            rx.recv_timeout(std::time::Duration::from_millis(
                                if active
                                    && (stage.is_some()
                                        || moved
                                        || p.chasing() && drawn.is_some_and(|(_, _, i)| i < 48))
                                {
                                    12
                                } else {
                                    16
                                }
                            )),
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
    fn travel() {
        let mut t = Travel::default();
        assert_eq!(t.frame(0, 0, 100), 0);
        let a = t.frame(40, 0, 100);
        assert!(a > 0);
        assert_eq!(t.frame(40, 0, 100), a);
        assert_eq!(t.frame(0, 0, 100), 0);
    }
    #[test]
    fn animations() -> Result<()> {
        for kind in 0..3 {
            let p = Pet {
                kind,
                ..Default::default()
            };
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

#[test]
#[ignore = "Write standalone animated cursors"]
fn export_playful() -> Result<()> {
    std::fs::create_dir_all("assets/Playful")?;
    for (kind, name) in ["Yarn", "Bunny", "Star"].iter().enumerate() {
        let p = Pet {
            kind,
            fur: [[255, 205, 147], [255, 245, 251], [213, 155, 111]][kind],
            toy: [[236, 99, 150], [103, 177, 236], [165, 124, 224]][kind],
            ..Pet::default()
        };
        let path = std::path::PathBuf::from(format!("assets/Playful/{name}.ani"));
        std::fs::write(&path, p.clip(64, true)?.encode())?;
        crate::system::validate(&path)?;
    }
    Ok(())
}

#[derive(Default)]
pub struct Press {
    down: bool,
    start: Option<std::time::Instant>,
}
impl Press {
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
pub fn toy_frame(index: usize, stage: Option<usize>, idle: f32) -> usize {
    if let Some(s) = stage {
        N + s
    } else if idle > 2.8 {
        N + 3 + (idle * 2.) as usize % 2
    } else {
        index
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
        assert!(toy_frame(0, None, 3.0) >= 27);
        assert_eq!(toy_frame(0, Some(1), 5.), 25);
        for i in 0..=34 {
            for kind in 0..3 {
                let p = Pet {
                    toys: true,
                    kind,
                    ..Pet::preset(i)
                };
                let clip = p.clip(48, false)?;
                assert_eq!(clip.frames.len(), 29);
                assert_ne!(clip.frames[24], clip.frames[25]);
                assert_ne!(clip.frames[25], clip.frames[27]);
            }
        }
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
    for (toys, target) in [(false, 0), (false, 1), (false, 2), (false, 3), (true, 0)] {
        let mut pet = Pet {
            target,
            toys,
            ..Pet::preset(34)
        };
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
                "target={target} toys={toys} visible={} pet {},{} cursor {},{}",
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
