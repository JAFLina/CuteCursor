use crate::{art, codec::Clip, motion::Pet};
use anyhow::{Result, ensure};
use std::f32::consts::TAU;
pub const BUNNY: usize = 34;
pub fn name(i: usize) -> &'static str {
    if i >= crate::dancers::PET {
        return art::NAMES[crate::dancers::FIRST + i - crate::dancers::PET];
    }
    art::NAMES[..BUNNY].get(i).copied().unwrap_or("Cocoa Bunny")
}
pub fn fur(i: usize) -> [u8; 3] {
    if i >= crate::dancers::PET {
        return crate::dancers::coat(i);
    }
    let mut c = [185, 130, 96];
    if i < BUNNY {
        let s = art::face(i, false);
        let hex = s.split_once('#').unwrap().1;
        for (j, v) in c.iter_mut().enumerate() {
            *v = u8::from_str_radix(&hex[2 * j..2 * j + 2], 16).unwrap()
        }
    }
    c
}
pub fn portrait(p: &Pet) -> String {
    pose(p, 48)
}
pub fn ears(i: usize) -> String {
    let ear = match i {
        8..=12 | 34 => "M-18 -9C-31 -48 -10 -54 -6 -13Z",
        13 | 14 | 18 | 0..=7 | 33 => "M-22 -8L-22 -30Q-21 -35 -4 -16Z",
        15 | 16 | 25 => "M-12 -14Q-39 -21 -26 11Q-17 17 -12 -14",
        21 => "M-23 5L-29 -11L-21 -10L-21 -21L-10 -16L-6 -26L0 -14",
        22 | 29 => "M-18 -8L-26 -31L-18 -26L-14 -36L-10 -12",
        31 => "M-20 -6Q-37 -25 -29 -5Q-40 1 -27 4Q-35 16 -18 9",
        32 => "M-21 -8C-32 -30 -4 -30 -6 -11Z",
        _ => "M-20 -4C-39 -21 -10 -36 -8 -12Z",
    };
    let mut ears = format!("<path d='{ear}'/><path transform='scale(-1 1)' d='{ear}'/>");
    if matches!(i, 0..=7 | 13 | 14 | 18 | 33) {
        ears += "<path fill='#f4a79a' stroke='none' d='M-19 -15L-19 -25L-10 -18ZM19 -15L19 -25L10 -18Z'/>"
    }
    if i == 27 {
        ears = ears.replace("<path ", "<path fill='#473844' stroke='#473844' ")
    }
    if matches!(i, 8..=12 | 34) {
        ears += "<path stroke='#f7b3b1' stroke-width='4' d='M-14 -19L-17 -34M14 -19L17 -34'/>"
    }
    ears
}
pub fn features(i: usize) -> &'static str {
    match i {
        13 | 14 => "<path fill='#fff0d6' d='M-16 6Q-2 2 0 -18Q4 1 17 6Q10 19 -16 6'/>",
        18 => "<path fill='#fff0d6' d='M-17 1L0 9L25 -4Q21 20 0 16Z'/>",
        24 => "<path fill='#ffedda' d='M-14 3L0 -16L14 3L12 12H-12Z'/>",
        26 => "<path stroke='#743f26' stroke-width='3' d='M-13 -6h6M8 -6h6'/>",
        19 | 27 => {
            "<g fill='#473844'><ellipse cx='-10' cy='-1' rx='7' ry='9'/><ellipse cx='10' cy='-1' rx='7' ry='9'/></g>"
        }
        2 | 23 => "<path stroke='#c87432' stroke-width='3' d='M-4 -18v5M2 -18v7M8 -17v5'/>",
        7 => {
            "<path fill='#fa567c' d='M-5 -19Q1 -24 7 -19L1 -10Z'/><path stroke='#6c995f' d='M-2 -23L1 -20L4 -23'/>"
        }
        11 => {
            "<path fill='#ff8d35' d='M-6 -21L3 -21L5 -12Z'/><path stroke='#75b45f' d='M-5 -25L-1 -21L1 -25'/>"
        }
        30 | 33 => "<path fill='#ffe087' d='M-3 -15L3 -32L9 -15Z'/>",
        15 | 25 => "<circle cx='11' cy='-6' r='11' fill='#b57955'/>",
        _ => "",
    }
}
fn pose(p: &Pet, id: usize) -> String {
    let i = p.animal.unwrap();
    if i >= crate::dancers::PET || id >= 76 {
        return crate::dancers::interactive(p, id);
    }
    let [r, g, b] = p.look.head.unwrap_or(p.fur);
    let head = crate::studio::hex([r, g, b]);
    let f = crate::studio::hex(p.fur);
    let attack = id >= 52;
    let stage = id.saturating_sub(52) % 3;
    let id = if attack { (id - 52) / 3 * 6 } else { id };
    let dir = id / 6;
    let rest = id >= 48;
    let sleep = id >= 50;
    let back = !rest && matches!(dir, 5..=7);
    let a = if rest { 0. } else { (id % 6) as f32 * TAU / 6. };
    let sway = if rest { 0. } else { a.sin() * 7. };
    let moving = !rest && !attack;
    let lift = if rest {
        (id % 2) as f32 * 2.
    } else {
        match p.look.gait {
            1 if moving => a.sin().abs() * 13.,
            2 if moving => 5. + a.sin() * 4.,
            3 if moving => a.sin().max(0.) * 4.,
            _ => a.sin().max(0.) * 9.,
        }
    };
    let side = !rest && !matches!(dir, 2 | 6);
    let mirror = if matches!(dir, 0 | 1 | 7) {
        "translate(100 0) scale(-1 1)"
    } else {
        ""
    };
    let x: i32 = if side { 35 } else { 48 };
    let y = if sleep {
        66.
    } else if rest {
        42. - lift
    } else if back {
        if matches!(i, 8..=12 | 34) {
            42. - lift * 0.6
        } else {
            35. - lift
        }
    } else if side {
        46. - lift
    } else {
        54. - lift
    };
    let ears = ears(i);
    let base = if sleep {
        70.
    } else if rest {
        65.
    } else if back || side {
        58. - lift
    } else {
        42. - lift
    };
    let bx = if side || sleep { 59 } else { 51 };
    let tail = match i {
        8..=12 | 34 | 24..=28 => "<circle r='6' fill='#fff4e6'/>",
        18 | 23 | 19 => {
            "<path d='M0 2Q-8 -22 15 -27Q23 -5 0 2Z'/><path d='M6 -22L15 -27L17 -16' fill='#fff0d6'/>"
        }
        _ => "<path fill='none' stroke-width='8' d='M0 0Q17 -4 10 -21'/>",
    };
    let body = format!(
        "<ellipse cx='{bx}' cy='{base}' rx='{}' ry='{}'/>",
        if side || sleep { 26 } else { 22 },
        if sleep { 17 } else { 23 }
    );
    let mut scene = format!(
        "<g transform='{mirror}' fill='{f}' stroke='{f}' stroke-width='2' stroke-linejoin='round' stroke-linecap='round'>"
    );
    if !back {
        scene += &format!(
            "<g transform='translate({} {}) rotate({sway})'>{tail}</g>",
            bx + 17,
            base + 2.
        )
    }
    if moving && p.look.gait == 2 {
        let flap = 28. * a.cos();
        scene += &format!(
            "<g transform='translate({bx} {base})' fill='#fff5fd' stroke='{}'><path transform='rotate({flap})' d='M0 0Q-25 -45 -40 -24Q-43 -17 -34 -14Q-41 -1 -26 -4Q-23 11 0 0'/><path transform='scale(-1 1) rotate({flap})' d='M0 0Q-25 -45 -40 -24Q-43 -17 -34 -14Q-41 -1 -26 -4Q-23 11 0 0'/></g>",
            crate::studio::hex(p.look.accent)
        );
    }
    if !sleep {
        for (u, v) in [
            (bx + 11, base + 15.),
            (bx - 11, base + 15.),
            (x - 10, y + 16.),
            (x + 10, y + 16.),
        ] {
            let dx = if moving && p.look.gait == 3 && (u - x).abs() <= 10 {
                -8. + a.cos() * 7.
            } else if side {
                sway
            } else {
                0.
            };
            let dy = if u > x { a.cos() * 3. } else { -a.cos() * 3. };
            scene += &format!(
                "<ellipse cx='{}' cy='{}' rx='6' ry='10' transform='rotate({} {u} {v})'/>",
                u as f32 + dx,
                v + dy,
                if side { 30. + sway * 3. } else { sway }
            );
        }
    }
    scene += &body;
    if rest && !sleep {
        scene += "<ellipse cx='47' cy='67' rx='12' ry='17' fill='#fff1db' stroke='none'/><path fill='none' stroke-width='8' d='M28 58L39 66M66 58L56 66'/>"
    }
    scene += &format!(
        "<g fill='{head}' stroke='{head}' transform='translate({} {y})'>",
        if sleep { 36 } else { x }
    );
    if p.look.scarf && !sleep {
        scene += &format!(
            "<path fill='{}' stroke='#fff5eb' stroke-width='1.5' d='M-19 10Q0 22 18 10L18 19L10 22L20 30L12 34L4 22Q-10 23 -19 18Z'/>",
            crate::studio::hex(p.look.accent)
        );
    }
    if sleep {
        scene += "<g transform='rotate(63) scale(.8)'>";
        scene += &ears;
        scene += "</g>"
    } else {
        scene += &ears
    }
    scene += "<ellipse rx='23' ry='19'/>";
    scene += &p.look.markings();
    if !back {
        let shift = if side || rest { -5 } else { 0 };
        scene += &format!("<g transform='translate({shift} 2)' stroke='none'>");
        scene += features(i);
        scene += "<ellipse cy='8' rx='15' ry='7' fill='#fff2dd'/><path fill='#563738' d='M-3 5Q0 3 3 5L0 8Z'/>";
        let eye = if matches!(i, 19 | 27) || r as u16 + g as u16 + (b as u16) < 265 {
            "#fff8ed"
        } else {
            "#392732"
        };
        let custom = p.look.eyes.map(crate::studio::hex);
        let eye = custom.as_deref().unwrap_or(eye);
        if p.look.emotions && attack {
            scene += &format!(
                "<path fill='none' stroke='{eye}' stroke-width='3' d='M-15 1q5 -9 10 0M5 1q5 -9 10 0'/><path fill='#ff8199' d='M-5 8H5Q0 19 -5 8Z'/>"
            );
        } else if p.look.emotions && moving {
            scene += &format!(
                "<g fill='{eye}'><circle cx='-10' r='5'/><circle cx='10' r='5'/></g><path stroke='white' stroke-width='3' d='M-12 -2h1M8 -2h1'/>"
            );
        } else if sleep || (custom.is_none() && matches!(i, 3 | 12)) {
            scene += &format!(
                "<path d='M-14 0q4 4 8 0M6 0q4 4 8 0' fill='none' stroke='{eye}' stroke-width='2.5'/>"
            )
        } else {
            scene += &format!(
                "<g fill='{eye}'><ellipse cx='-10' rx='3.3' ry='4.4'/><ellipse cx='10' rx='3.3' ry='4.4'/></g><path stroke='white' d='M-11 -2h.7M9 -2h.7'/><path stroke='{}' stroke-width='3' d='M-15 5h3M12 5h3'/>",
                crate::studio::hex(p.look.accent)
            )
        }
        if p.look.accessory == 4 && !sleep {
            scene += &p.look.hat(false);
        }
        scene += "</g>";
    }
    if p.look.accessory != 4 {
        scene += &p.look.hat(back);
    }
    scene += "</g>";
    if back {
        scene += &format!(
            "<g transform='translate({} {}) rotate({sway})'>{tail}</g>",
            if side { 72 } else { 50 },
            base + 9.
        )
    }
    scene += "</g>";
    if attack {
        let angle = dir as f32 * TAU / 8.;
        let reach = [22., 43., 32.][stage];
        let px = 50. + angle.cos() * reach;
        let py = 50. + angle.sin() * reach;
        scene += &format!(
            "<g stroke-linecap='round'><path d='M52 62Q{px} 64 {px} {py}' stroke='#704332' stroke-opacity='.44' stroke-width='16' fill='none'/><path d='M52 62Q{px} 64 {px} {py}' stroke='{f}' stroke-width='13' fill='none'/><g transform='translate({px} {py}) rotate({})'><ellipse rx='9' ry='9' fill='{f}'/><g fill='#f1979b'><ellipse rx='4' ry='3.7'/><circle cx='5' cy='-4' r='1.6'/><circle cx='6' r='1.6'/><circle cx='5' cy='4' r='1.6'/></g></g></g>",
            dir * 45
        );
        if stage == 1 {
            scene += &format!(
                "<path transform='rotate({} 50 50)' stroke='#ffad39' stroke-width='3' stroke-linecap='round' d='M85 37l4 -6M92 39l5 -3M90 62l6 5'/>",
                dir * 45
            )
        }
    }
    if sleep {
        scene += &format!(
            "<g transform='translate(0 {})' stroke='#6d4651' stroke-width='3' fill='none' stroke-linejoin='round'><path d='M62 35h8l-8 9h8M74 17h12L74 30h12'/></g>",
            lift * 2.
        )
    }
    scene
}
pub fn frame(p: &Pet, id: usize, n: u32, dot: bool) -> Result<image::RgbaImage> {
    ensure!(p.animal.is_some_and(|i| i < crate::dancers::END) && id < 148);
    let pose = if dot && p.animal.unwrap() >= crate::dancers::PET {
        crate::dancers::pose(p, id, false)
    } else {
        pose(p, id)
    };
    let body = if p.look.width > 2 || matches!(p.look.gait, 1 | 2) || p.look.accessory == 2 {
        format!("<g transform='translate(16 19) scale(.68)'>{pose}</g>")
    } else {
        format!("<g transform='translate(9 12) scale(.82)'>{pose}</g>")
    };
    let svg = if dot {
        format!(
            "<g transform='translate(17 0) scale(.82)'>{body}</g>{}",
            crate::target::svg(
                p.target,
                p.targets[p.target].color,
                12.,
                87.,
                (p.targets[p.target].size as f32 * 45. / n as f32).min(9.)
            )
        )
    } else {
        body
    };
    let mut im = art::render(art::svg(&svg).as_bytes(), n)?;
    outline(&mut im, p.look.width, p.look.line);
    Ok(im)
}
pub fn outline(im: &mut image::RgbaImage, width: u32, line: [u8; 3]) {
    let n = im.width();
    if width == 0 {
        return;
    }
    let alpha: Vec<_> = im.pixels().map(|p| p[3]).collect();
    let rad = (n * width / 72).max(1) as i32;
    for (x, y, pix) in im.enumerate_pixels_mut() {
        if pix[3] == 255 {
            continue;
        }
        let mut border = 0;
        'outer: for dy in -rad..=rad {
            for dx in -rad..=rad {
                let xx = x as i32 + dx;
                let yy = y as i32 + dy;
                if dx * dx + dy * dy <= rad * rad
                    && xx >= 0
                    && yy >= 0
                    && xx < n as i32
                    && yy < n as i32
                {
                    border = border.max(alpha[yy as usize * n as usize + xx as usize]);
                    if border == 255 {
                        break 'outer;
                    }
                }
            }
        }
        if border > 0 {
            let t = pix[3] as u16;
            for (ch, line) in pix.0[..3].iter_mut().zip(line) {
                *ch = ((*ch as u16 * t + line as u16 * (255 - t)) / 255) as u8
            }
            pix[3] = border.max(pix[3]);
        }
    }
}
pub fn clip(p: &Pet, n: u32, dot: bool) -> Result<Clip> {
    let count = if dot { 24 } else { 76 };
    let frames = (0..count)
        .map(|k| {
            frame(
                p,
                if dot && p.animal.is_some_and(|i| i >= crate::dancers::PET) {
                    k % 12
                } else if dot {
                    18 + k % 6
                } else {
                    k
                },
                n,
                dot,
            )
        })
        .collect::<Result<_>>()?;
    Ok(Clip {
        frames,
        hot: [12 * n / 100, 87 * n / 100],
        ticks: (0..count as u32)
            .map(|k| (k + 1) * 500 / p.speed - k * 500 / p.speed)
            .collect(),
    })
}
#[derive(Default)]
pub struct Chase {
    pub pos: Option<(f32, f32)>,
    pub phase: f32,
    dir: usize,
    still: f32,
    dance: f32,
    reaction: usize,
    last_target: Option<(f32, f32)>,
}
impl Chase {
    pub fn animate(
        &mut self,
        target: (f32, f32),
        dt: f32,
        p: &Pet,
        stage: Option<usize>,
        action: usize,
    ) -> (f32, f32, usize) {
        if stage.is_some() && (4..=9).contains(&action) {
            let (x, y, _) = self.step(target, dt, p);
            self.still = 0.;
            let kind = action - 4;
            if self.reaction != action {
                self.dance = [0., 2., 2., 6., 3., 10.][kind];
                self.reaction = action;
            }
            let frame = self.dance as usize;
            self.dance = (self.dance + dt * p.speed as f32 * 0.12) % 12.;
            return (x, y, 76 + kind * 12 + frame);
        }
        self.reaction = 0;
        if let Some(s) = stage {
            match action {
                1 => return self.strike(target, p, s),
                2 => {
                    let (x, y, _) = self.step(target, dt, p);
                    self.still = 0.;
                    return (x, y - p.size as f32 * [0.15, 0.44, 0.16][s], 12 + s);
                }
                3 => {
                    let (x, y, _) = self.step(target, dt, p);
                    self.still = 0.;
                    return (x, y, 50 + s % 2);
                }
                _ => {}
            }
        }
        self.step(target, dt, p)
    }
    pub fn strike(&mut self, target: (f32, f32), p: &Pet, stage: usize) -> (f32, f32, usize) {
        let (x, y) = self.pos.unwrap_or((target.0 + 30., target.1 - 30.));
        let angle = (target.1 - y).atan2(target.0 - x);
        self.dir = ((angle * 8. / TAU).round() as i32).rem_euclid(8) as usize;
        let d = p.size as f32 * [0.58, 0.44, 0.52][stage];
        let xy = (target.0 - d * angle.cos(), target.1 - d * angle.sin());
        self.pos = Some(xy);
        self.still = 0.;
        (xy.0, xy.1, 52 + self.dir * 3 + stage)
    }
    pub fn step(&mut self, target: (f32, f32), dt: f32, p: &Pet) -> (f32, f32, usize) {
        if self.last_target.replace(target) != Some(target) {
            self.still = 0.;
        }
        let n = p.size as f32;
        let gap = n * (if p.look.gait == 3 { 0.33 } else { 0.51 })
            + p.offset as f32
            + p.targets[p.target].size as f32 * 0.35;
        let (x, y) = self.pos.unwrap_or((target.0 + gap, target.1 - gap));
        let (dx, dy) = (target.0 - x, target.1 - y);
        let d = dx.hypot(dy);
        let id = if d > gap + 1. {
            self.still = 0.;
            self.dir = ((dy.atan2(dx) * 8. / TAU).round() as i32).rem_euclid(8) as usize;
            let advance = (d - gap) * (1. - (-dt * 20.).exp());
            let k = advance.max(1.).max(d - n * 2.8).min(d - gap) / d;
            self.pos = Some((x + dx * k, y + dy * k));
            self.phase = (self.phase + dt * p.speed as f32 * 0.14) % 6.;
            self.dir * 6 + self.phase as usize
        } else {
            self.still += dt;
            let ratio = (gap / d.max(0.01)).max(1.);
            self.pos = Some(if d < 1. {
                (target.0 + gap * 0.707, target.1 - gap * 0.707)
            } else {
                (target.0 - dx * ratio, target.1 - dy * ratio)
            });
            if self.still < 0.24 {
                self.dir = ((dy.atan2(dx) * 8. / TAU).round() as i32).rem_euclid(8) as usize;
                self.dir * 6
            } else {
                48 + usize::from(self.still >= p.look.sleep as f32) * 2
                    + (self.still * 2.) as usize % 2
            }
        };
        let (x, y) = self.pos.unwrap();

        (x, y, id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn turns_and_sleeps() {
        let pet = Pet {
            animal: Some(BUNNY),
            ..Pet::default()
        };
        let mut c = Chase::default();
        c.step((0., 0.), 0.03, &pet);
        assert_eq!(c.step((200., -50.), 0.03, &pet).2 / 6, 0);
        assert_eq!(c.step((-200., -50.), 0.03, &pet).2 / 6, 4);
        for _ in 0..120 {
            c.step((-200., -50.), 0.03, &pet);
        }
        assert!(c.step((-200., -50.), 0.03, &pet).2 >= 50);
        assert!(c.step((150., 130.), 0.03, &pet).2 < 48);
    }
    #[test]
    fn full_library() -> Result<()> {
        for i in 0..=BUNNY {
            let pet = Pet {
                animal: Some(i),
                fur: fur(i),
                ..Pet::default()
            };
            let c = pet.clip(48, false)?;
            assert_eq!(c.frames.len(), 76);
            assert_ne!(c.frames[0], c.frames[24]);
            assert_ne!(c.frames[48], c.frames[50]);
            assert_ne!(c.frames[52], c.frames[53]);
            frame(&pet, 48, 96, false)?;
        }
        Ok(())
    }
    #[test]
    #[ignore = "Build standalone ANI set"]
    fn export() -> Result<()> {
        let path = std::path::Path::new("assets/Chase");
        std::fs::create_dir_all(path)?;
        for i in 0..crate::dancers::END {
            let pet = Pet {
                animal: Some(i),
                fur: fur(i),
                ..Pet::default()
            };
            let c = pet.clip(64, true)?;
            let file = path.join(format!("{}.ani", name(i)));
            std::fs::write(&file, c.encode())?;
            crate::system::validate(&file)?;
        }
        Ok(())
    }
}
#[test]
fn outline_fits() -> Result<()> {
    for i in [0, 8, 18, 22, 23, 29, 34] {
        let p = Pet::preset(i);
        for id in 0..76 {
            let im = frame(&p, id, 96, false)?;
            assert!(
                !im.enumerate_pixels()
                    .any(|(x, y, p)| (x == 0 || x == 95 || y == 0 || y == 95) && p[3] != 0),
                "clipped {i} {id}"
            );
        }
    }
    Ok(())
}
