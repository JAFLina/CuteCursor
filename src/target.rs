use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Target {
    pub color: [u8; 3],
    pub size: u32,
}
pub fn defaults() -> [Target; 8] {
    [
        (12, [86, 56, 41]),
        (24, [245, 104, 121]),
        (25, [194, 114, 225]),
        (23, [248, 172, 46]),
        (22, [244, 84, 135]),
        (25, [238, 132, 180]),
        (24, [69, 191, 205]),
        (26, [237, 125, 55]),
    ]
    .map(|(size, color)| Target { size, color })
}
pub fn svg(i: usize, color: [u8; 3], x: f32, y: f32, r: f32) -> String {
    let [red, g, b] = color;
    let k = r / 10.;
    let body = match i {
        1 => {
            "<circle r='10'/><path d='M-10 0H10M0 -10Q-13 0 0 10M0 -10Q13 0 0 10' fill='none' stroke='#ffedbe' stroke-width='1.8'/><circle cx='-4' cy='-4' r='1' fill='white'/>"
        }
        2 => {
            "<circle r='10'/><path fill='none' stroke-width='1.4' d='M-9 -3Q0 -4 5 8M-6 -7Q4 -6 8 4M-9 1Q-3 1 1 9M-4 -9L7 -5M-7 6L-5 8'/>"
        }
        3 => "<path d='M0 -10L3 -3L10 -3L5 2L6 10L0 6L-6 10L-5 2L-10 -3L-3 -3Z'/>",
        4 => "<path d='M0 9C-24 -6 -3 -14 0 -6C3 -14 24 -6 0 9Z'/>",
        5 => {
            "<path d='M-4 -4C-5 -13 5 -13 4 -4C13 -9 14 2 6 2C14 9 2 14 0 6C-2 14 -14 9 -6 2C-14 2 -13 -9 -4 -4Z'/><circle r='3' fill='#ffde74' stroke-width='1'/>"
        }
        6 => {
            "<path d='M-10 -2L-6 -8H6L10 -2L0 10Z'/><path d='M-10 -2H10M0 10L-4 -2L0 -8L4 -2L0 10' fill='none' stroke-width='1.2'/>"
        }
        7 => {
            "<circle cy='1' r='9'/><path stroke='#6e607a' d='M0 -7L3 -11'/><path d='M-5 -3Q-7 -2 -6 1' fill='none'/><path d='M-4 9L-6 11M4 9L6 11'/>"
        }
        _ => "<circle r='10'/>",
    };
    format!(
        "<g transform='translate({x} {y}) scale({k})' fill='#{red:02x}{g:02x}{b:02x}' stroke='white' stroke-width='1.7' stroke-linejoin='round' stroke-linecap='round'>{body}</g>"
    )
}
#[cfg(test)]
#[test]
fn separate_values() -> anyhow::Result<()> {
    let mut p = crate::motion::Pet::preset(34);
    let base = p.targets;
    p.targets[0].size = 9;
    p.targets[0].color = [125, 66, 201];
    p.targets[1].size = 36;
    p.targets[1].color = [51, 128, 12];
    let q: crate::motion::Pet = serde_json::from_slice(&serde_json::to_vec(&p)?)?;
    assert_eq!(q.targets[0].size, 9);
    assert_eq!(q.targets[1].color, [51, 128, 12]);
    assert!(q.targets[2..] == base[2..]);
    assert_eq!(q.size, 64);
    for (i, t) in q.targets.iter().enumerate() {
        let im = crate::art::render(
            crate::art::svg(&svg(i, t.color, 50., 50., 40.)).as_bytes(),
            64,
        )?;
        assert!(im.pixels().any(|v| v[3] == 255 && v.0[..3] == t.color));
    }
    Ok(())
}
use crate::{art, codec::Clip, library, motion::Pet, system};
use anyhow::{Result, ensure};
use std::path::PathBuf;
pub struct LiveScheme;
impl LiveScheme {
    pub fn set(p: &Pet) -> Result<Self> {
        let files = scheme(p, false)?;
        system::temporary(&files)?;
        let scheme = Self;
        // SPI loads at the Windows pointer size. Keep the chosen marker diameter in physical pixels.
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::UI::WindowsAndMessaging::*;
        let path: Vec<_> = files[0].1.as_os_str().encode_wide().chain([0]).collect();
        unsafe {
            let cursor = LoadImageW(
                std::ptr::null_mut(),
                path.as_ptr(),
                IMAGE_CURSOR,
                0,
                0,
                LR_LOADFROMFILE,
            );
            ensure!(!cursor.is_null(), "LoadImageW");
            ensure!(SetSystemCursor(cursor, OCR_NORMAL) != 0, "SetSystemCursor");
        }
        Ok(scheme)
    }
}
impl Drop for LiveScheme {
    fn drop(&mut self) {
        let _ = system::reload(0);
    }
}
pub fn role(p: &Pet, r: usize, permanent: bool) -> Result<Clip> {
    ensure!(p.valid() && r < 17);
    if p.look.direct && matches!(r, 0 | 14) {
        return direct_clip(p, 0);
    }
    if permanent && r == 0 {
        return p.clip(p.size, true);
    }
    let id = p.target;
    let target = p.targets[id];
    if r == 0 {
        let side = if target.size > 28 { 48 } else { 32 };
        let im = art::render(
            art::svg(&svg(
                id,
                target.color,
                50.,
                50.,
                target.size as f32 * 44. / side as f32,
            ))
            .as_bytes(),
            side,
        )?;
        return Ok(Clip {
            frames: vec![im],
            hot: [side / 2; 2],
            ticks: vec![6],
        });
    }
    let badge = if permanent {
        crate::chase::portrait(p)
    } else {
        svg(id, target.color, 50., 50., 40.)
    };
    let side = if permanent {
        p.size
    } else {
        (target.size + 24).clamp(36, 64)
    };
    let count = if matches!(r, 2 | 3) { 8 } else { 1 };
    let mut frames = vec![];
    let mut hot = [0; 2];
    for f in 0..count {
        let (pic, h) = art::role(r, f, side, &badge)?;
        hot = h;
        frames.push(pic)
    }
    Ok(Clip {
        frames,
        hot,
        ticks: vec![6; count],
    })
}
fn native_role(p: &Pet, r: usize) -> Result<PathBuf> {
    let bytes = library::native_sizes(p.size, |size| {
        let mut scaled = p.clone();
        scaled.size = size;
        role(&scaled, r, true)
    })?;
    library::install_bytes(bytes)
}
pub fn scheme(p: &Pet, permanent: bool) -> Result<Vec<(usize, PathBuf)>> {
    (0..17)
        .map(|r| {
            Ok((
                r,
                if permanent {
                    native_role(p, r)?
                } else {
                    library::install(&role(p, r, false)?)?
                },
            ))
        })
        .collect()
}
#[test]
fn all_roles() -> Result<()> {
    let p = Pet::preset(34);
    for permanent in [true, false] {
        let mut seen = std::collections::HashSet::new();
        for r in 0..17 {
            let c = role(&p, r, permanent)?;
            let b = c.encode();
            let decoded = crate::codec::parse(&b)?;
            assert_eq!(decoded.hot, c.hot);
            assert!(seen.insert(b));
        }
    }
    Ok(())
}
pub fn direct_id(action: usize, frame: usize) -> usize {
    match action {
        1 => 52 + [1, 2, 0][frame % 3],
        2 => 12 + frame % 6,
        3 => 50 + frame % 2,
        4..=9 => 76 + (action - 4) * 12 + ([0, 2, 2, 6, 3, 10][action - 4] + frame) % 12,
        _ => 48,
    }
}
pub fn direct_clip(p: &Pet, action: usize) -> Result<Clip> {
    let count = match action {
        1 => 3,
        2 => 6,
        3 => 2,
        4..=9 => 12,
        _ => 1,
    };
    let frames = (0..count)
        .map(|k| crate::chase::frame(p, direct_id(action, k), p.size, false))
        .collect::<Result<_>>()?;
    Ok(Clip {
        frames,
        hot: [p.size / 2; 2],
        ticks: vec![(500 / p.speed).max(1); count],
    })
}
pub fn direct_bindings(p: &Pet) -> Result<Vec<crate::click::Binding>> {
    let path = |action| -> Result<_> {
        let file = library::install(&direct_clip(p, action)?)?;
        system::validate(&file)?;
        Ok(file)
    };
    let idle = native_role(p, 0)?;
    let pressed = path(p.look.left)?;
    let right = path(p.look.right)?;
    Ok([0, 14]
        .map(|role| crate::click::Binding {
            role,
            idle: idle.clone(),
            pressed: pressed.clone(),
            right: Some(right.clone()),
        })
        .into())
}
#[test]
fn pet_pointer_buttons() -> Result<()> {
    let mut pet = Pet::preset(34);
    pet.look.direct = true;
    pet.look.left = 8;
    pet.look.right = 6;
    let idle = role(&pet, 0, true)?;
    assert_eq!(
        idle.frames[0],
        crate::chase::frame(&pet, 48, pet.size, false)?
    );
    assert_eq!(role(&pet, 14, true)?.encode(), idle.encode());
    let left = direct_clip(&pet, pet.look.left)?;
    let right = direct_clip(&pet, pet.look.right)?;
    assert_ne!(left.encode(), right.encode());
    for i in 0..10 {
        let clip = direct_clip(&pet, i)?;
        assert_eq!(crate::codec::parse(&clip.encode())?.hot, idle.hot);
    }
    Ok(())
}
