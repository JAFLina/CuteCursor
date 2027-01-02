use crate::{motion::Pet, studio::hex};
pub const YANA: usize = 63;
pub const YANA_PET: usize = 41;
pub const FIRST: usize = 57;
pub const PET: usize = 35;
pub const END: usize = PET + crate::art::NAMES.len() - FIRST;
pub fn pet_id(i: usize) -> Option<usize> {
    match i {
        0..=33 => Some(i),
        FIRST.. => Some(PET + i - FIRST),
        _ => None,
    }
}
pub fn preset(i: usize) -> Pet {
    Pet::preset(PET + i - FIRST)
}
pub fn coat(i: usize) -> [u8; 3] {
    [
        [255, 237, 204],
        [255, 249, 240],
        [255, 240, 217],
        [255, 250, 242],
        [213, 200, 192],
        [250, 244, 234],
        [235, 109, 55],
    ][i - PET]
}

// Normal loop 0..12, sleeping and strike frames use the standard chase indices.
pub fn pose(p: &Pet, id: usize, link: bool) -> String {
    draw(p, id, link, p.animal.unwrap() - PET)
}
pub fn interactive(p: &Pet, id: usize) -> String {
    draw(p, id, false, if id >= 76 { (id - 76) / 12 } else { 6 })
}
fn draw(p: &Pet, id: usize, link: bool, k: usize) -> String {
    let species = p.animal.unwrap();
    let skin = species.saturating_sub(PET);
    let crunchy = species == PET + 1;
    let yana = species == YANA_PET;
    let head = hex(p.look.head.unwrap_or(p.fur));
    let sleep = matches!(id, 50 | 51);
    let hit = (52..76).contains(&id);
    let f = if id >= 76 {
        (id - 76) % 12
    } else if k == 6 {
        if id < 48 { id % 6 * 2 } else { 0 }
    } else {
        id % 12
    };
    let angle = f as f32 * std::f32::consts::TAU / 12.;
    let wave = angle.sin();
    let beat = (1. - angle.cos()) / 2.;
    let jump = if k == 4 {
        [0., 2., 8., 14., 16., 12., 6., 1., 0., 0., 0., 0.][f]
    } else {
        0.
    };
    let coat = hex(p.fur);
    let ink = "#66444b";
    let eye = hex(p.look.eyes.unwrap_or([54, 38, 46]));
    let accent = hex(p.look.accent);
    let patch = [
        "#b98465", "#896458", "#74565a", "#db996a", "#908183", "#ad988a", "#ac462d",
    ][skin];
    let shade = p
        .look
        .head
        .map(|rgb| hex(rgb.map(|c| (c as u16 * 3 / 4) as u8)));
    let patch = shade.as_deref().unwrap_or(patch);
    let tilt = if sleep {
        9.
    } else {
        wave * [6., 6., 9., 5., 8., 6., 3.][k]
    };
    let tilt = if yana { tilt + 7. } else { tilt };
    let y = if sleep {
        6.
    } else if k == 4 {
        6. - jump
    } else {
        wave * 2.
    };
    let scale = if p.look.accessory == 2 {
        0.77
    } else if k == 4 {
        0.85
    } else {
        0.94
    };
    let mut s = format!(
        "<g transform='translate(50 {}) scale({scale}) translate(-50 -50)' fill='{coat}' stroke='{ink}' stroke-width='4' stroke-linejoin='round' stroke-linecap='round'>",
        50. + y
    );
    if yana {
        s += "<path d='M55 75Q78 77 87 49C110 80 75 102 53 89Z'/><path d='M80 66L87 50Q95 60 90 72L86 67L83 72Z' fill='#fff0d6' stroke='none'/>";
    }
    if k == 4 {
        let reach = if sleep { 0. } else { jump / 16. };
        let dx = 28. * reach;
        let dy = 22. * reach;
        s += &format!(
            "<path d='M34 53L{} {}q-9 -6 -7 5L33 71L31 91Q36 98 43 90L50 83L59 92Q72 96 68 84L67 71L{} {}q4 -12 -6 -7L66 52Z'/>",
            39. - dx,
            65. - dy,
            62. + dx,
            71. - dy
        );
    } else {
        if crunchy {
            s += &format!(
                "<path fill='{patch}' d='M67 75Q78 81 83 63C88 49 101 65 88 82Q80 94 61 88Z'/><path d='M30 46Q13 68 24 86Q30 96 50 89Q75 97 80 82Q85 69 70 46Z'/><ellipse fill='#f8caaa' stroke='none' cx='50' cy='74' rx='19' ry='14'/>"
            );
        } else {
            s += "<path d='M31 48Q14 74 23 88Q30 97 43 89L57 89Q71 97 78 87Q83 73 69 48Z'/>";
        }
        if k == 1 && !crunchy {
            s += &format!(
                "<path d='M39 71v{}q6 8 11 0V70M56 71v{}'/>",
                17. + wave * 5.,
                12. - wave * 4.
            );
        }
        if k == 2 {
            s += "<path d='M65 72Q92 82 88 51Q105 88 68 87Z'/>";
        }
    }
    if yana {
        s += "<path fill='#352835' d='M24 59Q50 66 74 59L78 78L68 83L64 78L61 89H37L34 78L29 83L21 78Z'/><path d='M41 69L50 78L60 69' fill='none' stroke='#ffcf79' stroke-width='3'/><circle cx='50' cy='79' r='4' fill='#ffe59e' stroke-width='2'/>";
    }
    if p.look.scarf {
        s += &format!("<path fill='{accent}' d='M27 58Q50 68 73 58L71 69Q51 76 29 69Z'/>");
    }
    let zoom = match k {
        3 => 1.04 + 0.12 * beat,
        0 => 1.03,
        4 => 0.81,
        5 => 1.03,
        _ => 0.92,
    };
    s += &format!(
        "<g fill='{head}' transform='translate(50 {}) rotate({tilt}) scale({zoom}) translate(-50 -40)'>",
        if k == 3 { 46 } else { 40 }
    );
    if species < PET {
        let ears = crate::chase::ears(species);
        let features = crate::chase::features(species);
        s += &format!(
            "<g transform='translate(50 42) scale(1.22 .91)'>{ears}</g><ellipse cx='50' cy='43' rx='35' ry='27'/><g transform='translate(50 40) scale(1.45 1.15)' stroke='none'>{features}</g>"
        );
    } else if yana {
        s+=&format!("<path d='M13 34L8 9Q9 3 35 18Q47 11 63 17L85 5Q91 5 84 35L93 49L84 48L90 55Q50 86 10 55L16 48L7 49Z'/>
<path fill='#572f39' stroke='none' d='M12 12L29 20L17 29ZM84 10L69 21L83 30Z'/>
<path fill='#ffc0a5' stroke='none' d='M17 18L25 22L19 25ZM81 16L74 21L80 25Z'/>
<path fill='#fff2dc' stroke='none' d='M13 48Q26 42 50 53Q70 42 86 47L81 49L86 55Q50 81 14 54L21 48Z'/>
<path fill='{patch}' stroke='none' d='M61 18C47 4 22 17 17 32Q28 29 32 23Q31 28 27 33Q50 30 55 19Q60 28 74 27Z'/>
<path fill='none' stroke='#ffbd73' stroke-width='3' d='M31 22Q40 15 50 16'/>
<path d='M22 37l4 2M77 36l-4 3' fill='none'/>");
    } else if crunchy {
        s+=&format!("<path d='M14 34L8 10Q7 4 14 7L34 17Q48 11 67 17L85 7Q94 4 92 14L87 35C102 60 79 72 50 71C21 72 -1 60 14 34Z'/>
<path fill='{patch}' stroke='none' d='M11 10L34 20Q49 14 66 20L90 10L84 34Q66 39 52 24Q49 21 45 27Q33 40 15 34Z'/>
<path fill='#ffaba7' stroke='none' d='M16 15L28 21L19 27ZM84 15L72 21L81 27Z'/>
<path stroke-width='3' d='M39 18l3 5M50 16v5M61 18l-3 5M9 46l10 2M91 46l-10 2'/>");
    } else {
        s += "<path d='M14 36L11 10Q11 4 35 20Q49 14 65 19L86 8Q90 9 85 35C98 57 73 70 50 69C23 70 2 58 14 36Z'/>";
        s += &format!(
            "<path fill='{patch}' stroke='none' d='M14 11L37 22Q29 36 16 36ZM86 11L66 21Q64 37 83 36Z'/><path fill='#ffb1b8' stroke='none' d='M19 17L28 22L20 26ZM81 17L72 22L80 26Z'/>"
        );
        if matches!(skin, 1 | 5) {
            s += &format!(
                "<path fill='{patch}' stroke='none' d='M23 27Q50 10 77 27L64 36L50 28L36 36Z'/><path d='M39 21l2 5M50 20v6M61 21l-2 5'/>"
            );
        }
    }
    s += &format!(
        "<g transform='translate(50 34) scale(.8)'>{}</g>",
        p.look.markings()
    );
    let closed = sleep
        || (k == 0 && (id >= 76 || f.is_multiple_of(2)))
        || (k == 1 && f.is_multiple_of(4))
        || (k == 5 && matches!(f, 4 | 5 | 10 | 11))
        || (hit && p.look.emotions);
    for side in [-1, 1] {
        let x = 50 + side * 20;
        if closed {
            s += &format!(
                "<path stroke='{eye}' stroke-width='5' fill='none' d='M{} 40q7 {} 14 0'/>",
                x - 7,
                if sleep { 6 } else { -6 }
            );
        } else {
            let radius = if k == 3 || k == 5 {
                9.
            } else if crunchy || yana {
                7.5
            } else {
                6.
            };
            s += &format!(
                "<circle fill='{eye}' stroke='none' cx='{x}' cy='39' r='{radius}'/><circle fill='white' stroke='none' cx='{}' cy='36' r='2.5'/>",
                x - 2
            );
        }
        s += &format!(
            "<path stroke='{accent}' stroke-width='{}' d='M{} 50h7'/>",
            if k == 5 && f >= 9 { 10 } else { 4 },
            x + side * 4 - 3
        );
    }
    s += "<path fill='#eb8e92' stroke='none' d='M45 43Q50 41 55 43L50 48Z'/>";
    if sleep {
        s += "<path fill='none' d='M44 51q6 4 12 0'/>";
    } else if k == 0 && (id >= 76 || f.is_multiple_of(2)) {
        s += "<ellipse cx='50' cy='55' rx='22' ry='19' fill='#672f38'/><path stroke='none' fill='#ff8599' d='M35 64Q50 53 65 64Q51 80 35 64Z'/>";
    } else if k == 1 {
        let h = [2, 7, 11, 5, 2, 6, 9, 3, 2, 4, 8, 4][f];
        s += &format!(
            "<ellipse cx='{}' cy='53' rx='8' ry='{h}' fill='#913e4a'/><path stroke='#ff98ad' d='M47 {}h6'/>",
            50. + wave * 3.,
            52 + h / 2
        );
    } else if k == 3 {
        s += &format!(
            "<path fill='none' stroke-width='4' d='M{} {}Q50 {} {} {}'/>",
            41. - beat * 8.,
            53. - beat * 6.,
            56. + beat * 9.,
            59. + beat * 8.,
            53. - beat * 6.
        );
    } else {
        s += "<path fill='none' d='M40 50q5 7 10 0q5 7 10 0'/>";
    }
    s += &format!(
        "<g transform='translate(50 36) scale(1.35)'>{}</g></g>",
        p.look.hat(false)
    );
    if yana && link {
        s += "<path fill='#ff83a3' stroke-width='2' d='M80 22C60 10 74 1 80 9C89 0 98 11 80 22Z'/>";
    }
    if crunchy && !sleep && matches!(k, 1 | 6) {
        let bite = if k == 1 { [0., 5., 12., 6.][f % 4] } else { 0. };
        let crumb = if k == 1 && f.is_multiple_of(4) {
            "<path stroke='#de883c' stroke-width='4' d='M27 58l-4 -3M78 53l5 -4M80 61h5'/>"
        } else {
            ""
        };
        s+=&format!("<g transform='translate(0 -{bite})'>
<path fill='#ffbd60' stroke='#9c533b' stroke-width='3' d='M60 75Q44 58 31 75Q44 93 60 80L69 85L68 69Z'/>
<circle cx='41' cy='74' r='2' fill='#754034' stroke='none'/>
<path d='M22 75C20 62 38 63 40 75Q40 84 30 85Q21 84 22 75ZM78 75C80 62 62 63 60 75Q60 84 70 85Q79 84 78 75Z'/>
</g>{crumb}");
    }
    if k == 2 && link {
        s += "<path fill='#ffda65' stroke-width='2' d='M50 4L54 14L64 17L54 21L50 31L46 21L36 17L46 14Z'/>";
    }
    if (k == 2 && !sleep) || hit || link {
        let reach = if hit {
            [0.4, 1., 0.5][(id - 52) % 3]
        } else if k == 2 {
            [0., 0.35, 1., 0.58, 0.12, 0.][f % 6]
        } else {
            0.3 + beat * 0.36
        };
        let side = if hit || ((f < 6) != link) { 1 } else { -1 };
        let x = 50. + side as f32 * (25. - reach * 19.);
        let y = 67. - reach * 21.;
        let r = 10. + reach * 16.;
        s += &format!(
            "<path d='M{} 78L{x} {y}' stroke-width='16' stroke='{coat}'/><g transform='translate({x} {y}) scale({})'><circle r='20'/><g stroke='none' fill='{accent}'><ellipse cy='6' rx='10' ry='7'/><circle cx='-11' cy='-4' r='4'/><circle cy='-10' r='4'/><circle cx='11' cy='-4' r='4'/></g></g>",
            50 + side * 19,
            r / 20.
        );
    }
    s += "</g>";
    s
}
#[test]
fn animations() -> anyhow::Result<()> {
    for i in FIRST..YANA {
        let pet = preset(i);
        assert!(pet.valid());
        let mut runner = crate::chase::Chase::default();
        for _ in 0..110 {
            runner.step((0., 0.), 0.04, &pet);
        }
        assert!(runner.step((0., 0.), 0.04, &pet).2 >= 50);
        for role in [0, 14] {
            let clip = crate::library::Theme::builtin(i).clip(role, 64)?;
            assert_eq!(clip.frames.len(), 12);
            assert!(clip.frames.windows(2).any(|p| p[0] != p[1]));
            for (k, im) in clip.frames.iter().enumerate() {
                assert!(im[(clip.hot[0], clip.hot[1])][3] > 120, "tip {i} {k}");
                assert!(
                    !im.enumerate_pixels().any(|(x, y, p)| (x == 0
                        || x == 63
                        || y == 0
                        || y == 63)
                        && p[3] > 80),
                    "edge {i} {k}"
                );
            }
        }
    }
    Ok(())
}
#[test]
#[ignore = "Visual loop inspection"]
fn sheet() -> anyhow::Result<()> {
    let mut sheet = image::RgbaImage::from_pixel(960, 480, image::Rgba([255, 244, 249, 255]));
    for i in FIRST..YANA {
        for f in 0..12 {
            let (pic, _) = crate::art::cursor(i, 0, f, 76)?;
            image::imageops::overlay(
                &mut sheet,
                &pic,
                (f * 80 + 2) as i64,
                ((i - FIRST) * 80 + 2) as i64,
            );
        }
    }
    sheet.save("loops.png")?;
    let mut gif = image::codecs::gif::GifEncoder::new(std::fs::File::create("dancers.gif")?);
    gif.set_repeat(image::codecs::gif::Repeat::Infinite)?;
    for f in 0..12 {
        let mut grid = image::RgbaImage::from_pixel(540, 340, image::Rgba([255, 244, 249, 255]));
        for i in FIRST..YANA {
            let (pic, _) = crate::art::cursor(i, 0, f, 144)?;
            image::imageops::overlay(
                &mut grid,
                &pic,
                ((i - FIRST) % 3 * 180 + 18) as i64,
                ((i - FIRST) / 3 * 170 + 13) as i64,
            );
        }
        gif.encode_frame(image::Frame::from_parts(
            grid,
            0,
            0,
            image::Delay::from_numer_denom_ms(100, 1),
        ))?;
    }
    Ok(())
}
#[test]
fn reactions_for_every_pet() -> anyhow::Result<()> {
    for i in 0..END {
        let mut p = Pet::preset(i);
        let mut runner = crate::chase::Chase::default();
        let rest = crate::chase::frame(&p, 48, 64, false)?;
        p.look.head = Some([120, 180, 254]);
        assert_ne!(rest, crate::chase::frame(&p, 48, 64, false)?);
        for action in 4..=9 {
            p.look.left = action;
            assert!(p.valid());
            let mut press = crate::motion::Press::default();
            let id = runner
                .animate((0., 0.), 0.04, &p, press.reaction(true, action), action)
                .2;
            assert_eq!((id - 76) / 12, action - 4);
            assert_ne!(
                crate::chase::frame(&p, id, 64, false)?,
                crate::chase::frame(&p, 48, 64, false)?
            );
            assert!(
                runner
                    .animate((0., 0.), 0.04, &p, press.reaction(false, action), action)
                    .2
                    < 76
            );
        }
    }
    Ok(())
}
