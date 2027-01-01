use anyhow::{Result, ensure};
use image::RgbaImage;
pub const NAMES: [&str; 63] = [
    "White Cat",
    "Black Cat",
    "Orange Cat",
    "Sleepy Cat",
    "Pink Cat",
    "Pixel Cat",
    "Mochi Cat",
    "Strawberry Cat",
    "White Bunny",
    "Pink Bunny",
    "Fluffy Bunny",
    "Carrot Bunny",
    "Sleepy Bunny",
    "Corgi",
    "Shiba Inu",
    "Puppy",
    "Fluffy Dog",
    "Pomeranian",
    "Fox",
    "Raccoon",
    "Bear",
    "Hedgehog",
    "Deer",
    "Squirrel",
    "Hamster",
    "Guinea Pig",
    "Capybara",
    "Panda",
    "Otter",
    "Little Dragon",
    "Unicorn",
    "Axolotl",
    "Frog",
    "Magical Cat",
    "Milk Paw",
    "Velvet Paw",
    "Honey Paw",
    "Lilac Paw",
    "Bubble Axolotl",
    "Pistachio Frog",
    "Kitsune",
    "Sugar Horn",
    "Berry Kitten",
    "Calico",
    "Moon Rabbit",
    "Lime Croc",
    "Pop Kitty",
    "Orange Panic",
    "LOL Bunny",
    "Crush Cat",
    "Cool Cat",
    "Grumpy Bear",
    "Wink Tabby",
    "Loud Meow",
    "Tiny Gasp",
    "Blep Cat",
    "Midnight Loaf",
    "Komik",
    "Crunchy Cat",
    "Punch Cat",
    "Smiley Cat",
    "Happy Cat",
    "Dam Dam",
];
pub fn group(i: usize) -> usize {
    match i {
        0..=7 | 34..=37 | 42..=43 => 0,
        8..=12 | 44 => 1,
        13..=17 => 2,
        18..=23 | 40 => 3,
        24..=28 => 4,
        46.. => 6,
        _ => 5,
    }
}
pub fn render(svg: &[u8], size: u32) -> Result<RgbaImage> {
    use resvg::{tiny_skia::*, usvg::*};
    let tree = Tree::from_data(
        svg,
        &Options {
            image_href_resolver: ImageHrefResolver {
                resolve_data: Box::new(|_, _, _| None),
                resolve_string: Box::new(|_, _| None),
            },
            ..Options::default()
        },
    )?;
    let s = tree.size();
    let k = size as f32 / s.width().max(s.height());
    ensure!(k.is_finite());
    let mut p = Pixmap::new(size, size).unwrap();
    resvg::render(
        &tree,
        Transform::from_row(
            k,
            0.,
            0.,
            k,
            (size as f32 - k * s.width()) / 2.,
            (size as f32 - k * s.height()) / 2.,
        ),
        &mut p.as_mut(),
    );
    Ok(RgbaImage::from_fn(size, size, |x, y| {
        let c = p.pixel(x, y).unwrap().demultiply();
        image::Rgba([c.red(), c.green(), c.blue(), c.alpha()])
    }))
}
pub fn face(i: usize, happy: bool) -> String {
    if i >= crate::dancers::FIRST {
        return crate::dancers::pose(&crate::dancers::preset(i), 3, happy);
    }
    if i >= 34 {
        return crate::stickers::draw(i, happy);
    }
    let c = [
        "fffaf4", "57516a", "ffb46d", "c6b8eb", "ffb9cf", "8bd7db", "fff0d9", "ff9fab", "fffbf6",
        "ffc1dd", "e6dbff", "ffdeb6", "bcdcf9", "f6ac65", "dc8951", "d1a888", "fff4de", "ffca85",
        "ff8749", "a7aec6", "b98067", "aa7563", "dca777", "c37248", "ffcc88", "ededda", "c99270",
        "fffaf6", "ad7b60", "85dabb", "e7dbff", "ffafca", "9dde8b", "aa8fe6",
    ][i];
    let ears = match i {
        8..=12 => "M22 51C-6 -5 34 -15 41 45",
        15 | 16 | 25 => "M31 34Q4 18 4 66Q16 82 31 34",
        21 => "M9 65L3 47L16 47L10 28L28 35L31 16L50 32",
        22 | 29 => "M33 47L14 12L24 15L25 5L39 37M29 40Q-4 23 14 53Z",
        31 => "M23 45Q-5 8 8 48Q-6 55 10 60Q-4 84 26 70",
        32 => "M15 52C-1 14 49 12 43 48",
        20 | 24 | 26..=28 | 19 => "M19 54C-6 23 33 12 36 42",
        5 => "M14 46V19H25V27H35V41",
        _ => "M12 56Q5 4 22 17L46 37Z",
    };
    let mut side = format!("<path d='{ears}'/>");
    if i < 8 || matches!(i, 13 | 14 | 18 | 33) {
        side += "<path fill='#ffacb7' stroke='none' d='M18 42L17 25L31 36Z'/>"
    }
    if (8..13).contains(&i) {
        side += "<path stroke='#ffadc0' stroke-width='6' d='M27 33L22 16'/>"
    }
    let head = match i {
        5 => "M13 40H87V51H95V78H84V88H16V78H5V51H13Z",
        10 | 16 | 17 => {
            "M20 42Q17 28 37 31Q49 18 64 31Q84 25 83 44Q104 51 92 66Q99 85 76 85Q64 98 50 89Q34 98 25 86Q1 87 9 67Q-4 51 20 42Z"
        }
        18 | 22 => "M5 64Q14 25 50 30Q86 25 95 64L50 94Z",
        _ => "M7 64C7 17 93 17 93 64C93 101 7 101 7 64Z",
    };
    let patch = match i {
        2 | 23 => "<path d='M39 34l3 9m8 -10v12m11 -11l-3 9' stroke='#bf6740'/>",
        7 => {
            "<path fill='#fa567c' d='M35 21Q50 9 65 21Q50 58 35 21Z'/><path stroke='#61aa79' d='M42 14l8 6 9 -7'/>"
        }
        11 => {
            "<path fill='#ff892f' d='M33 21L52 15L56 43Z'/><path stroke='#69aa58' d='M32 13L41 19L42 9'/>"
        }
        13 | 14 | 18 | 21 | 24 => {
            "<path fill='#fff4e3' stroke='none' d='M10 60Q27 57 43 71L50 40L57 71Q75 57 90 60Q82 87 50 87Q17 87 10 60'/>"
        }
        19 | 27 => {
            "<g fill='#514758'><circle cx='29' cy='58' r='14'/><circle cx='71' cy='58' r='14'/></g>"
        }
        15 | 25 => "<circle cx='31' cy='55' r='19' fill='#b97651' stroke='none'/>",
        30 => "<path fill='#ffda78' d='M40 36L50 3L60 36Z'/>",
        33 => {
            "<path fill='#ffe777' d='M50 10L55 20L67 21L58 29L60 41L50 35L39 41L41 29L33 21L45 20Z'/>"
        }
        _ => "",
    };
    let ink = if matches!(i, 1 | 19 | 27) {
        "#fffaf0"
    } else {
        "#452f43"
    };
    let eyes = if happy || matches!(i, 3 | 12) {
        "<path fill='none' d='M23 60q6 -9 12 0M65 60q6 -9 12 0'/>"
    } else {
        "<circle cx='29' cy='58' r='3'/><circle cx='71' cy='58' r='3'/><path stroke='white' stroke-width='2' d='M28 56h1M70 56h1'/>"
    };
    let nose = if (13..=28).contains(&i) {
        "<ellipse fill='#ffead8' stroke='none' cx='50' cy='71' rx='17' ry='12'/><path d='M47 64h6l-3 3Z'/>"
    } else {
        ""
    };
    format!(
        "<g fill='#{c}' stroke='#4c384a' stroke-width='4' stroke-linejoin='round' stroke-linecap='round'>{side}<g transform='translate(100 0) scale(-1 1)'>{side}</g><path d='{head}'/>{patch}<path stroke='#ff8ba3' stroke-width='7' d='M19 69h6M75 69h6'/>{nose}<g stroke='{ink}' fill='{ink}'>{eyes}<path fill='none' stroke-width='3' d='M41 70q4 7 9 0q5 7 9 0'/></g></g>"
    )
}
pub fn svg(body: &str) -> String {
    format!("<svg xmlns='http://www.w3.org/2000/svg' width='100' height='100'>{body}</svg>")
}
pub fn cursor(i: usize, r: usize, f: usize, n: u32) -> Result<(RgbaImage, [u32; 2])> {
    if i >= 34 && matches!(r, 0..=2 | 14) {
        let dance = i >= crate::dancers::FIRST;
        let mut body = if dance {
            crate::dancers::pose(&crate::dancers::preset(i), f, r == 14)
        } else {
            crate::stickers::pose(i, r == 14)
        };
        if r == 1 {
            body.push_str("<path d='M74 14Q77 0 90 6Q100 14 87 22V25M87 34h.1' stroke='white' stroke-width='10' stroke-linecap='round' fill='none'/><path d='M74 14Q77 0 90 6Q100 14 87 22V25M87 34h.1' stroke='#50384c' stroke-width='6' stroke-linecap='round' fill='none'/>");
        }
        if r == 2 {
            body += &format!(
                "<path transform='rotate({} 81 18)' d='M70 18A11 11 0 1 1 81 29' fill='none' stroke='#ed5587' stroke-width='7' stroke-linecap='round'/>",
                f * 45
            );
        }
        let hot = if dance {
            [n * 32 / 100, n * 40 / 100]
        } else {
            [n * 11 / 100; 2]
        };
        return Ok((render_cursor(&body, n)?, hot));
    }
    let mut badge = face(i, f == 3);
    if n <= 64 {
        badge = badge
            .replace("stroke-width='4'", "stroke-width='6'")
            .replace("stroke-width='3'", "stroke-width='5'");
    }
    role(r, f, n, &badge)
}
pub fn role(r: usize, f: usize, n: u32, badge: &str) -> Result<(RgbaImage, [u32; 2])> {
    let paths = [
        "M3 3L16 56L26 37L47 33Z",
        "M3 3L16 56L26 37L47 33Z M51 10Q54 -1 65 6Q73 13 59 20V23M59 32h1",
        "M3 3L16 56L26 37L47 33Z",
        "M31 6H69L31 54H69Z",
        "M50 16V84M16 50H84",
        "M38 15H62M50 15V85M38 85H62",
        "M4 94L10 72L44 38L59 53L25 87Z",
        "M27 50A23 23 0 1 0 73 50A23 23 0 1 0 27 50M34 34L66 66",
        "M50 12V88M36 26L50 12L64 26M36 74L50 88L64 74",
        "M12 50H88M26 36L12 50L26 64M74 36L88 50L74 64",
        "M20 20L80 80M20 40V20H40M60 80H80V60",
        "M20 80L80 20M20 60V80H40M60 20H80V40",
        "M50 14V86M14 50H86M39 25L50 14L61 25M39 75L50 86L61 75M25 39L14 50L25 61M75 39L86 50L75 61",
        "M50 5L28 37H43V75H57V37H72Z",
        "M19 43V10Q25 0 31 10V30Q61 25 56 48L50 65H22L5 41Q5 29 19 43Z",
        "M26 59Q-13 6 26 6Q65 6 26 59ZM20 24A6 6 0 1 0 32 24A6 6 0 1 0 20 24",
        "M13 19A13 13 0 1 0 39 19A13 13 0 1 0 13 19M5 58Q26 12 47 58Z",
    ];
    let (x, y) = match r {
        0..=2 => (3, 3),
        6 => (4, 94),
        13 => (50, 5),
        14 => (25, 7),
        15 => (26, 59),
        16 => (26, 19),
        _ => (50, 50),
    };
    let t = match r {
        0..=2 | 14..=16 => "translate(25 25) scale(.75)",
        6 => "translate(33 0) scale(.66)",
        3 => "translate(46 46) scale(.54)",
        _ => "translate(59 0) scale(.41)",
    };
    let p = paths[r];
    let fill = if matches!(r,0..=2|6|13..=16) {
        "#fffaff"
    } else {
        "none"
    };
    let mut body = format!(
        "<g transform='{t}'>{}</g><g stroke-linejoin='round' stroke-linecap='round' fill='{fill}'><path stroke='#301e35' stroke-width='12' d='{p}'/><path stroke='white' stroke-width='4' d='{p}'/></g>",
        badge
    );
    if r == 2 || r == 3 {
        body += &format!(
            "<path transform='rotate({} 77 19)' d='M63 19A14 14 0 1 1 77 33' fill='none' stroke='#ed5587' stroke-width='8'/>",
            f * 45
        )
    }
    Ok((render_cursor(&body, n)?, [x * n / 100, y * n / 100]))
}
pub(crate) fn render_cursor(body: &str, n: u32) -> Result<RgbaImage> {
    let source = svg(body);
    if n > 128 {
        return render(source.as_bytes(), n);
    }
    // Filter premultiplied channels so invisible pixels cannot darken edges.
    let mut large = render(source.as_bytes(), n * 3)?;
    for pixel in large.pixels_mut() {
        let a = pixel[3] as u32;
        for v in &mut pixel.0[..3] {
            *v = ((*v as u32 * a + 127) / 255) as u8;
        }
    }
    let mut out = image::imageops::resize(&large, n, n, image::imageops::FilterType::Lanczos3);
    for pixel in out.pixels_mut() {
        let a = pixel[3] as u32;
        if a < 8 {
            pixel.0 = [0; 4];
            continue;
        }
        for v in &mut pixel.0[..3] {
            *v = ((*v as u32 * 255 + a / 2) / a).min(255) as u8;
        }
    }
    Ok(out)
}
