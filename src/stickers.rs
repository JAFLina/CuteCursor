// Compact silhouettes for the gallery. The link pose changes the expression.
pub fn draw(i: usize, happy: bool) -> String {
    let (fur, ink, shape, detail) = match i {
        34..=37 => {
            let (fur, pad) = match i {
                34 => ("#fffaf8", "#ef9ba8"),
                35 => ("#484055", "#ffa4bc"),
                36 => ("#ffc479", "#af5e49"),
                _ => ("#b6b9d1", "#815377"),
            };
            let dots = if happy {
                "M10 44Q0 21 21 26Q25 2 44 14Q57 -3 70 17Q92 10 92 42C102 89 71 94 49 92C13 93 4 73 10 44Z"
            } else {
                "M14 48Q3 28 24 26Q30 6 46 21Q61 2 73 24Q95 23 89 49C99 79 74 94 49 92Q4 92 14 48Z"
            };
            return format!(
                "<g stroke='#50384c' stroke-width='4' fill='{fur}'><path d='{dots}'/><g stroke='none' fill='{pad}'><ellipse cx='24' cy='42' rx='8' ry='10'/><ellipse cx='41' cy='32' rx='8' ry='11'/><ellipse cx='61' cy='31' rx='8' ry='11'/><ellipse cx='78' cy='43' rx='8' ry='10'/><path d='M31 62C44 40 56 40 69 62Q82 82 54 76Q17 85 31 62'/><path fill='white' d='M42 59Q49 49 54 54L45 62Z'/></g></g>"
            );
        }
        38 => (
            "#ffe5e9",
            "#803d5f",
            "M17 53C17 8 83 8 83 53Q94 88 50 89Q7 88 17 53Z",
            "<path stroke='#d96086' stroke-width='6' d='M19 48L8 30M19 54L4 51M19 61L8 72M81 48L92 30M81 54L96 51M81 61L92 72'/><circle fill='#96e2ec' cx='73' cy='13' r='8'/>",
        ),
        39 => (
            "#bce38c",
            "#405339",
            "M9 55Q4 9 34 19Q50 4 66 19Q96 9 91 55Q103 88 50 90Q-3 88 9 55Z",
            "<ellipse fill='#fff4c9' cx='50' cy='73' rx='30' ry='14'/><path fill='#76ae68' d='M39 25q10 -10 21 0q-10 13 -21 0'/>",
        ),
        40 => (
            "#fff9eb",
            "#853229",
            "M11 56L13 7L42 30H58L87 7L89 56L96 70L50 94L4 70Z",
            "<path fill='#e94f3c' d='M21 22L37 38L22 44ZM79 22L63 38L78 44ZM50 28Q39 39 50 47Q61 39 50 28M11 60L35 73L15 69M89 60L65 73L85 69'/>",
        ),
        41 => (
            "#fff8ff",
            "#795388",
            "M13 57L10 22L38 32H62L90 22L87 57Q97 92 50 92Q3 92 13 57",
            "<path fill='#f4a8d1' d='M23 45Q28 9 72 33Q75 52 46 44L49 37Z'/><path fill='#ffd56f' stroke='#af7291' stroke-width='3' d='M42 33L50 4L58 33Z'/>",
        ),
        42 => (
            "#ff8e9c",
            "#952c4b",
            "M12 61L9 16L36 31H64L91 16L88 61Q91 91 50 92Q9 91 12 61",
            "<path fill='#91bf73' d='M50 25Q44 8 58 6L54 24L78 28L58 33L50 46L42 33L22 28Z'/><path stroke='#fff3c1' stroke-width='4' d='M21 40v3M78 40v3M28 75v3M72 75v3'/>",
        ),
        43 => (
            "#fff2df",
            "#53394b",
            "M11 54L16 11L41 29H59L84 11L89 54Q103 91 50 92Q-3 91 11 54",
            "<path fill='#f09a50' d='M16 45L19 17L46 34Q47 64 16 61'/><path fill='#54435c' d='M55 32L81 17L85 63Q60 67 55 32'/>",
        ),
        44 => (
            "#abb3cd",
            "#403653",
            "M20 53C-17 -10 28 -5 39 36H61C72 -5 117 -10 80 53Q100 95 50 92Q0 95 20 53",
            "<path stroke='#ffbfce' stroke-width='8' d='M17 18L29 37M83 18L71 37'/><ellipse fill='#fefbf8' cx='50' cy='74' rx='25' ry='14'/>",
        ),
        _ => (
            "#a5e06e",
            "#496131",
            "M5 57Q4 37 26 38Q21 10 47 26L56 17L65 27L78 23L80 37Q106 68 75 82L30 83Q5 81 5 57",
            "<path fill='#fff8c6' d='M11 61Q60 76 88 60Q75 91 20 77Z'/><path fill='white' d='M24 64L34 65L29 76M68 65L78 63L73 76'/>",
        ),
    };
    let eyes = if happy || i == 40 {
        "<path fill='none' stroke-width='5' d='M22 56q9 -12 18 0M60 56q9 -12 18 0'/>"
    } else {
        "<circle cx='31' cy='54' r='8'/><circle cx='69' cy='54' r='8'/><g stroke='none' fill='white'><circle cx='29' cy='51' r='3'/><circle cx='67' cy='51' r='3'/></g>"
    };
    format!(
        "<g stroke='{ink}' stroke-linecap='round' stroke-linejoin='round' stroke-width='4'><path fill='{fur}' d='{shape}'/><g stroke='none'>{detail}</g><g fill='{ink}'>{eyes}<path fill='none' d='M41 65q5 7 9 0q4 7 9 0'/></g><path stroke='#f996ac' stroke-width='5' d='M20 64h6M74 64h6'/></g>"
    )
}
#[test]
#[ignore = "Visual gallery inspection"]
fn sheet() -> anyhow::Result<()> {
    let mut sheet = image::RgbaImage::from_pixel(800, 600, image::Rgba([255, 245, 249, 255]));
    for i in 34..46 {
        let x = ((i - 34) % 4 * 200) as i64;
        let y = ((i - 34) / 4 * 200) as i64;
        for (r, n, dx, dy) in [
            (0, 144, 6, 6),
            (14, 48, 145, 130),
            (0, 32, 55, 155),
            (5, 32, 95, 155),
        ] {
            let (im, _) = crate::art::cursor(i, r, 0, n)?;
            image::imageops::overlay(&mut sheet, &im, x + dx, y + dy);
        }
    }
    sheet.save("gallery210.png")?;
    Ok(())
}
