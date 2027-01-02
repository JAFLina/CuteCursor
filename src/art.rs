use anyhow::{Result, ensure};
use image::RgbaImage;
pub const NAMES: [&str; 64] = [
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
    "Yana Fox",
];
pub fn group(i: usize) -> usize {
    match i {
        0..=7 | 34..=37 | 42..=43 => 0,
        8..=12 | 44 => 1,
        13..=17 => 2,
        18..=23 | 40 | crate::dancers::YANA => 3,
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
const COATS: [&str; 34] = [
    "fffaf4", "57516a", "ffb46d", "c6b8eb", "ffb9cf", "8bd7db", "fff0d9", "ff9fab", "fffbf6",
    "ffc1dd", "e6dbff", "ffdeb6", "bcdcf9", "f6ac65", "dc8951", "d1a888", "fff4de", "ffca85",
    "ff8749", "a7aec6", "b98067", "aa7563", "dca777", "c37248", "ffcc88", "ededda", "c99270",
    "fffaf6", "ad7b60", "85dabb", "e7dbff", "ffafca", "9dde8b", "aa8fe6",
];
pub fn face(i: usize, happy: bool) -> String {
    if i >= crate::dancers::FIRST {
        return crate::dancers::pose(&crate::dancers::preset(i), 3, happy);
    }
    if i >= 34 {
        return crate::stickers::draw(i, happy);
    }
    let c = COATS[i];
    // Each group has a distinct silhouette, kept open around the eyes at 32 px.
    let ears = match i {
        5 => "M13 44V14H25V23H34V34",
        8..=12 => "M21 51C-3 3 23 -16 38 38Z",
        13 => "M12 52C-6 2 14 -6 42 39Z",
        15 | 16 | 25 => "M32 33Q4 19 4 63Q7 82 22 62Z",
        17 | 21 => "M7 68L3 46L15 48L8 27L27 35L29 16L50 31",
        22 => "M35 41L20 21L21 6M22 24L9 16M28 42Q-3 22 9 50Z",
        29 => "M29 40L14 12L27 19L29 5L39 37M29 45Q-3 25 10 54Z",
        30 => "M19 48L13 19L40 38Z",
        31 => "M23 45Q-1 6 9 46Q-5 54 11 61Q-4 82 26 70",
        32 => "M14 54C-2 9 54 9 43 48",
        19 | 20 | 24 | 26..=28 => "M16 52C-8 22 32 7 37 39Z",
        18 => "M14 49L6 8Q9 3 42 33Z",
        _ => "M11 54L12 14Q13 8 44 34Z",
    };
    let mut side = format!("<path d='{ears}'/>");
    if matches!(i, 0..=4 | 6 | 7 | 13 | 14 | 18 | 33) {
        side += "<path fill='#f09b9a' stroke='none' d='M18 40L18 22L33 35Z'/>";
    }
    if (8..13).contains(&i) {
        side += "<path stroke='#ffadc0' stroke-width='7' d='M28 36L20 14'/>";
    }
    if matches!(i, 19 | 20 | 24 | 26..=28) {
        side += "<circle cx='21' cy='34' r='8' fill='#80524e' stroke='none'/>";
    }
    let head = match i {
        5 => "M13 40H87V51H95V78H84V88H16V78H5V51H13Z",
        8..=12 => "M13 65C13 20 85 17 87 64C99 100 1 101 13 65Z",
        16 | 17 | 21 => {
            "M17 41Q19 27 35 31Q43 18 62 29Q81 24 83 44Q101 51 90 66Q101 79 74 85Q64 98 50 89Q34 98 25 86Q1 87 11 67Q-3 53 17 41Z"
        }
        18 | 22 => "M6 57Q15 26 50 27Q85 26 94 57L87 58L94 65L50 94L6 65L13 58Z",
        26 => "M11 67Q9 33 37 32L65 32Q84 31 90 69C95 98 5 98 11 67Z",
        31 => "M16 56C19 19 81 19 84 56Q96 88 50 88Q4 88 16 56Z",
        32 => "M9 55Q13 35 50 34Q87 35 91 55Q105 89 50 89Q-5 89 9 55Z",
        0..=7 | 33 => "M11 48Q13 28 50 29Q87 28 89 48C113 103 -13 103 11 48Z",
        _ => "M8 62C10 16 90 16 92 62C99 103 1 103 8 62Z",
    };
    let patch = match i {
        1 => "<path fill='#fff4dc' stroke='none' d='M40 77L50 70L60 77L50 87Z'/>",
        4 => "<path fill='#db638a' stroke='none' d='M29 31Q49 25 67 32L54 43L46 36L35 44Z'/>",
        6 => "<path fill='#d99769' stroke='none' d='M12 47Q19 27 45 32Q37 51 12 47Z'/>",
        9 => "<path d='M61 30L80 20L78 40Z' fill='#c34772' stroke-width='3'/>",
        10 => "<path d='M33 35Q41 22 53 31Q70 27 65 39'/>",
        20 | 26 | 28 => "<ellipse fill='#f7d8ac' stroke='none' cx='50' cy='69' rx='26' ry='15'/>",
        22 => "<path stroke='#fff1cd' stroke-width='6' d='M35 44h1M49 38h1M63 44h1'/>",
        29 => "<path fill='#f9de84' d='M36 29L45 13L52 26L64 16L63 36Z'/>",
        32 => "<ellipse cx='50' cy='77' rx='28' ry='10' stroke='none' fill='#fff2ca'/>",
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
    let eyes = if i == 32 && !happy {
        "<g fill='#fff8dc'><circle cx='26' cy='43' r='13'/><circle cx='74' cy='43' r='13'/></g><circle cx='27' cy='43' r='5'/><circle cx='73' cy='43' r='5'/>"
    } else if i == 5 {
        "<path d='M24 54h8v9h-8ZM68 54h8v9h-8Z'/>"
    } else if happy || matches!(i, 3 | 12 | 26) {
        "<path fill='none' d='M21 60q8 -11 16 0M63 60q8 -11 16 0'/>"
    } else {
        "<circle cx='29' cy='57' r='5'/><circle cx='71' cy='57' r='5'/><path stroke='white' stroke-width='2' d='M28 56h1M70 56h1'/>"
    };
    let nose = if matches!(i, 0..=7 | 33) {
        "<path fill='#e7828c' stroke='none' d='M44 62H56L50 68Z'/><path d='M6 65L17 68M8 78L18 75M94 65L83 68M92 78L82 75' stroke-width='3'/>"
    } else if (13..=28).contains(&i) {
        "<ellipse fill='#ffead8' stroke='none' cx='50' cy='71' rx='17' ry='12'/><path d='M47 64h6l-3 3Z'/>"
    } else {
        ""
    };
    format!(
        "<g fill='#{c}' stroke='#49333e' stroke-width='4.6' stroke-linejoin='round' stroke-linecap='round'>{side}<g transform='translate(100 0) scale(-1 1)'>{side}</g><path d='{head}'/>{patch}<path stroke='#f38f96' stroke-width='6' d='M24 69h5M71 69h5'/>{nose}<g stroke='{ink}' fill='{ink}'>{eyes}<path fill='none' stroke-width='3' d='M40 69Q45 77 50 69Q55 77 60 69'/></g></g>"
    )
}
pub fn svg(body: &str) -> String {
    format!("<svg xmlns='http://www.w3.org/2000/svg' width='100' height='100'>{body}</svg>")
}
fn classic_pose(i: usize, link: bool) -> String {
    let head = face(i, link);
    if !link {
        return format!(
            "<g transform='translate(50 63) rotate(-8) scale(.9) translate(-50 -63)'>{head}</g>"
        );
    }
    let coat = COATS[i];
    format!(
        "<g transform='translate(50 63) rotate(9) scale(.84) translate(-50 -63)'>{head}</g><g transform='rotate(-18 20 68)' fill='#{coat}' stroke='#49333e' stroke-width='4' stroke-linejoin='round'><path d='M9 85Q1 75 7 61L9 54Q13 49 18 53Q25 47 29 55Q36 54 36 62L34 73Q33 90 19 90Q13 90 9 85Z'/><path fill='#f590a3' stroke='none' d='M12 76Q21 60 29 76Q31 83 21 81Q10 84 12 76'/><path d='M13 63v1M21 59v2M29 63v1' stroke='#f590a3' stroke-width='5' stroke-linecap='round'/></g>"
    )
}
#[cfg(test)]
pub fn cursor(i: usize, r: usize, f: usize, n: u32) -> Result<(RgbaImage, [u32; 2])> {
    themed_cursor(i, r, f, n, false)
}
pub fn themed_cursor(
    i: usize,
    r: usize,
    f: usize,
    n: u32,
    animal_only: bool,
) -> Result<(RgbaImage, [u32; 2])> {
    if (i >= 34 || animal_only) && matches!(r, 0..=2 | 14) {
        let dance = i >= crate::dancers::FIRST;
        let mut body = if i < 34 {
            classic_pose(i, r == 14)
        } else if dance {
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
        let hot = if i < 34 {
            [n / 2, n * 63 / 100]
        } else if dance {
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
        "M5 5L9 64L23 48L34 69L44 64L33 43L54 42Z",
        "M5 5L9 64L23 48L34 69L44 64L33 43L54 42Z M64 13C65 2 86 5 81 16L73 23V26M73 36h.1",
        "M5 5L9 64L23 48L34 69L44 64L33 43L54 42Z",
        "M32 11H68M32 89H68M36 12Q36 39 50 50Q64 61 64 88H36Q36 61 50 50Q64 39 64 12Z",
        "M50 16V84M16 50H84",
        "M33 11Q50 11 50 21Q50 11 67 11M50 21V79M33 89Q50 89 50 79Q50 89 67 89",
        "M4 94L10 72L44 38L59 53L25 87Z",
        "M27 50A23 23 0 1 0 73 50A23 23 0 1 0 27 50M34 34L66 66",
        "M50 12V88M36 26L50 12L64 26M36 74L50 88L64 74",
        "M12 50H88M26 36L12 50L26 64M74 36L88 50L74 64",
        "M20 20L80 80M20 40V20H40M60 80H80V60",
        "M20 80L80 20M20 60V80H40M60 20H80V40",
        "M50 14V86M14 50H86M39 25L50 14L61 25M39 75L50 86L61 75M25 39L14 50L25 61M75 39L86 50L75 61",
        "M50 5L28 37H43V75H57V37H72Z",
        "M19 48V12Q25 1 32 12V34Q41 28 45 36Q53 33 57 42Q66 39 66 51L61 73L27 74L6 49Q4 35 19 48Z",
        "M26 59Q-13 6 26 6Q65 6 26 59ZM20 24A6 6 0 1 0 32 24A6 6 0 1 0 20 24",
        "M13 19A13 13 0 1 0 39 19A13 13 0 1 0 13 19M5 58Q26 12 47 58Z",
    ];
    let (x, y) = match r {
        0..=2 => (5, 5),
        6 => (4, 94),
        13 => (50, 5),
        14 => (25, 7),
        15 => (26, 59),
        16 => (26, 19),
        _ => (50, 50),
    };
    let t = match r {
        0..=2 => "translate(39 37) scale(.61)",
        14 => "translate(45 46) scale(.55)",
        15..=16 => "translate(41 37) scale(.59)",
        6 => "translate(33 0) scale(.66)",
        3 => "translate(62 51) scale(.38)",
        10 | 12 => "translate(63 0) scale(.37)",
        11 => "translate(2 1) scale(.37)",
        _ => "translate(64 0) scale(.36)",
    };
    let p = paths[r];
    let fill = if matches!(r,0..=2|6|13..=16) {
        "#fffaff"
    } else {
        "none"
    };
    let mut body = format!(
        "<g transform='{t}'>{}</g><g stroke-linejoin='round' stroke-linecap='round' fill='{fill}'><path stroke='#362638' stroke-width='10' d='{p}'/><path stroke='#fffdf8' stroke-width='3.8' d='{p}'/></g>",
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
