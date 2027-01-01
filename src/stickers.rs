// Compact silhouettes for the gallery. The link pose changes the expression.
pub fn draw(i: usize, happy: bool) -> String {
    if i >= 46 {
        return meme(i, happy);
    }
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
// Both poses touch the same point with the leading paw.
pub fn pose(i: usize, link: bool) -> String {
    if i >= 46 {
        return meme(i, link);
    }
    if i < 38 {
        let (fur, pad) = match i {
            34 => ("#fffaf8", "#ef9ba8"),
            35 => ("#484055", "#ffa4bc"),
            36 => ("#ffc479", "#af5e49"),
            _ => ("#b6b9d1", "#815377"),
        };
        let wrist = if link {
            "M42 73Q62 96 85 90Q105 76 81 53L64 32Z"
        } else {
            "M20 38C5 30 -1 16 7 8Q18 -3 33 12L52 35Q63 22 75 40L93 62Q101 80 82 92Q64 103 43 84L17 61Q5 48 20 38Z"
        };
        let toes = if link {
            "<path d='M18 29C-9 8 13 -7 29 14L33 18C36 -2 59 2 56 24C75 7 87 27 68 42C94 41 92 66 66 65Q51 86 31 71L14 56C-7 54 0 29 18 29Z'/><g fill='PAD' stroke='none'><ellipse cx='17' cy='17' rx='7' ry='9'/><ellipse cx='44' cy='18' rx='6' ry='8'/><ellipse cx='64' cy='31' rx='6' ry='8'/><circle cx='74' cy='54' r='7'/><circle cx='14' cy='44' r='7'/><path d='M28 52Q21 39 36 37Q54 30 55 48Q65 67 44 61Q24 68 28 52'/></g>"
        } else {
            "<path d='M20 38Q7 25 21 24Q34 21 39 36Q52 19 64 37Q68 48 54 52Q48 64 36 56Q24 69 14 54Q8 43 20 38Z'/><path fill='none' d='M20 38Q31 40 36 56M39 36L54 52'/><ellipse transform='rotate(-40 18 17)' cx='18' cy='17' rx='6' ry='9' fill='PAD' stroke='none'/>"
        };
        return format!(
            "<g fill='{fur}' stroke='#50384c' stroke-width='4' stroke-linejoin='round' stroke-linecap='round'><path d='{wrist}'/>{}</g>",
            toes.replace("PAD", pad)
        );
    }
    let (fur, ink) = match i {
        38 => ("#ffe5e9", "#803d5f"),
        39 => ("#bce38c", "#405339"),
        40 => ("#fff9eb", "#853229"),
        41 => ("#fff8ff", "#795388"),
        42 => ("#ff8e9c", "#952c4b"),
        43 => ("#fff2df", "#53394b"),
        44 => ("#abb3cd", "#403653"),
        _ => ("#a5e06e", "#496131"),
    };
    let tail = match i {
        39 | 44 => "<circle cx='82' cy='72' r='11'/>",
        38 | 45 | 40 => "<path d='M62 81Q94 77 91 45Q108 80 76 89Z'/>",
        _ => "<path d='M67 77C95 86 76 51 90 53C104 58 99 97 64 88Z'/>",
    };
    let (head, body) = if link {
        (
            "translate(20 0) scale(.71)",
            "<path d='M38 61C14 52 16 31 7 19Q1 3 16 5Q24 6 26 20L42 39Q77 38 79 78Q87 98 65 93L52 89Q27 102 28 81Z'/><ellipse fill='#fff4e7' stroke='none' cx='54' cy='73' rx='14' ry='16'/><path fill='none' d='M62 60Q48 80 68 77M36 82Q44 77 48 91'/><circle fill='#f596a5' stroke='none' cx='16' cy='16' r='5'/>",
        )
    } else {
        (
            "translate(8 4) rotate(-23 34 34) scale(.68)",
            "<path d='M25 42C9 35 -3 3 14 5Q24 4 40 25Q72 31 80 63L88 81Q90 96 75 90L60 79Q41 81 22 62L8 49Q0 32 25 42Z'/><circle fill='#f596a5' stroke='none' cx='14' cy='14' r='4'/><path fill='#fff4e7' stroke='none' d='M25 53Q45 50 62 72Q41 78 25 53'/><path d='M53 62Q42 74 51 89Q61 102 69 87L71 76'/>",
        )
    };
    format!(
        "<g stroke='{ink}' stroke-width='4' fill='{fur}' stroke-linecap='round' stroke-linejoin='round'>{tail}{body}</g><g transform='{head}'>{}</g>",
        draw(i, link)
    )
}
#[test]
fn same_tip() -> anyhow::Result<()> {
    for i in 34..crate::art::NAMES.len() {
        for n in [24, 32, 40, 48, 56, 64, 80, 96, 128] {
            let (a, h) = crate::art::cursor(i, 0, 0, n)?;
            let (b, k) = crate::art::cursor(i, 14, 0, n)?;
            assert_eq!(h, k);
            assert_ne!(a, b);
            for im in [a, b] {
                assert!(im[(h[0], h[1])][3] > 170, "{i} {n}");
            }
        }
    }
    Ok(())
}
#[test]
#[ignore = "Visual gallery inspection"]
fn sheet() -> anyhow::Result<()> {
    let mut sheet = image::RgbaImage::from_pixel(900, 560, image::Rgba([255, 245, 249, 255]));
    for i in 34..46 {
        let x = ((i - 34) % 3 * 300) as i64;
        let y = ((i - 34) / 3 * 140) as i64;
        for (r, n, dx, dy) in [
            (0, 112, 8, 14),
            (14, 112, 130, 14),
            (0, 32, 250, 27),
            (14, 32, 250, 78),
        ] {
            let (im, _) = crate::art::cursor(i, r, 0, n)?;
            image::imageops::overlay(&mut sheet, &im, x + dx, y + dy);
        }
    }
    sheet.save("poses.png")?;
    let mut memes = image::RgbaImage::from_pixel(900, 560, image::Rgba([255, 245, 249, 255]));
    for i in 46..crate::art::NAMES.len() {
        for (role, size, dx, dy) in [
            (0, 112, 8, 14),
            (14, 112, 130, 14),
            (0, 32, 250, 27),
            (14, 32, 250, 78),
        ] {
            let (im, _) = crate::art::cursor(i, role, 0, size)?;
            image::imageops::overlay(
                &mut memes,
                &im,
                ((i - 46) % 3 * 300 + dx) as i64,
                ((i - 46) / 3 * 140 + dy) as i64,
            );
        }
    }
    memes.save("memes.png")?;
    Ok(())
}
fn meme(i: usize, link: bool) -> String {
    if i >= 52 {
        return reactions(i, link);
    }
    let (fur, ink, patch) = match i {
        46 => ("#fffaf3", "#854652", "#bb8083"),
        47 => ("#ffbf64", "#763f39", "#de7138"),
        48 => ("#e4d8ff", "#513966", "#9274cc"),
        49 => ("#ffe5ee", "#8b4161", "#ff91ad"),
        50 => ("#dae6ee", "#39455e", "#849ab2"),
        _ => ("#fff0c8", "#653a31", "#8d5c4d"),
    };
    let ears = match i {
        48 => {
            "<path d='M18 45C-14 -7 21 -10 32 27L58 29C66 -11 104 -6 76 43Z'/><path d='M13 11L24 31M75 10L66 33' stroke='#ffadc3' stroke-width='6'/>"
        }
        51 => {
            "<circle cx='19' cy='19' r='15'/><circle cx='70' cy='19' r='15'/><g fill='PATCH' stroke='none'><circle cx='19' cy='19' r='9'/><circle cx='70' cy='19' r='9'/></g>"
        }
        _ => {
            "<path d='M10 40Q2 19 8 5Q15 1 32 22L57 23Q73 1 80 6Q86 22 78 39Z'/><path fill='#ffb6bc' stroke='none' d='M13 12L27 25L14 30ZM74 12L63 26L76 30Z'/>"
        }
    };
    let marking = match i {
        46 => {
            "<path fill='PATCH' stroke='none' d='M22 22Q9 28 11 46Q13 31 30 19ZM49 17Q87 13 78 55Q59 50 61 34Z'/>"
        }
        47 => "<path stroke='PATCH' stroke-width='5' d='M30 21l3 7M43 18v9M55 21l-3 7'/>",
        49 => "<path stroke='none' fill='PATCH' d='M34 22Q35 13 44 21Q54 13 54 22L44 31Z'/>",
        50 => "<path fill='PATCH' stroke='none' d='M15 30Q31 10 54 19L40 30L36 24L28 30L26 26Z'/>",
        _ => "",
    };
    let face = if link {
        match i {
            46 => {
                "<path stroke-width='5' d='M20 30q4 -4 9 -2M52 28q5 -2 9 2'/><ellipse fill='#ffb2b8' cx='40' cy='48' rx='24' ry='19'/><path fill='#e68491' stroke='none' d='M23 39Q38 25 57 39Q40 34 23 39'/>"
            }
            47 => {
                "<g fill='white'><circle cx='27' cy='39' r='14'/><circle cx='58' cy='39' r='14'/></g><circle cx='22' cy='39' r='4'/><circle cx='53' cy='39' r='4'/><ellipse cx='42' cy='57' rx='5' ry='6'/>"
            }
            48 => {
                "<path fill='none' stroke-width='5' d='M16 33L33 40L16 46M69 33L52 40L69 46'/><path d='M30 49H56Q41 76 30 49'/><path fill='#76cefe' stroke='none' d='M20 45Q6 64 18 64Q25 64 20 45M65 45Q79 64 66 64Q60 64 65 45'/>"
            }
            49 => {
                "<path fill='#f63c69' stroke='none' d='M25 51C-4 30 22 22 25 34C32 20 53 33 25 51M60 51C32 30 56 22 60 34C68 20 88 33 60 51'/><path d='M35 54H50Q43 69 35 54'/>"
            }
            50 => {
                "<path d='M8 32H79L72 49H51L43 38L35 49H15Z'/><path stroke='white' stroke-width='3' d='M18 42l6 -6M25 43l7 -7M57 42l6 -6'/><path fill='none' d='M34 55Q45 61 54 53'/>"
            }
            _ => {
                "<path d='M19 34L34 40M52 40L67 34' stroke-width='6'/><path fill='#ff91a2' d='M23 57Q42 35 64 57Z'/><path fill='white' d='M30 51L35 59L40 48M47 48L52 59L56 51'/>"
            }
        }
    } else {
        "<path stroke-width='6' d='M24 39h3M58 39h3'/><path stroke='#ffacaf' d='M17 47h6M61 47h6'/><path fill='none' d='M33 46q5 8 10 0q5 8 10 0'/>"
    };
    let arms = if link {
        "M24 66Q6 66 12 55Q16 50 27 59M61 64Q85 51 84 66Q81 76 67 77"
    } else {
        "M33 74L34 84Q39 95 45 84L45 75M55 74L53 85"
    };
    let body = format!(
        "<g stroke='{ink}' stroke-linecap='round' stroke-linejoin='round' stroke-width='4' fill='{fur}'><path fill='{patch}' d='M60 84C94 104 105 53 82 61Q72 67 83 75L59 73Z'/><path d='M24 50C12 70 17 95 30 94L43 92Q81 101 65 54Z'/>{ears}<path d='M23 61C-4 50 8 15 43 15C83 15 92 50 64 61'/>{marking}<path d='{arms}'/><g fill='{ink}'>{face}</g></g>"
    );
    body.replace("PATCH", patch)
}
fn reactions(i: usize, link: bool) -> String {
    let ink = if i == 56 { "#302639" } else { "#65434a" };
    let mut s = format!(
        "<g stroke='{ink}' stroke-width='4' stroke-linecap='round' stroke-linejoin='round' fill='#fff8ee'>"
    );
    s += match i {
        52 => {
            "<ellipse cx='32' cy='85' rx='10' ry='10'/><ellipse cx='66' cy='85' rx='10' ry='10'/><path fill='#b9a499' d='M10 35Q6 21 7 6Q10 1 32 15Q55 8 71 20L94 21L84 39C107 75 84 89 51 89C15 89 -4 68 10 35Z'/><path fill='#fff9f3' stroke='none' d='M9 55Q29 62 40 39Q49 21 60 41Q68 58 89 56Q95 86 51 87Q12 86 9 55'/><path stroke='#82675c' d='M35 17L38 25M49 15V24M62 17L60 26M10 45L17 47M86 46L79 48'/>"
        }
        53 => {
            "<path d='M30 46Q3 79 31 82L35 91Q45 101 49 89L51 83L63 88Q73 90 71 78Q89 66 66 40'/><path fill='#ac7d71' stroke='none' d='M28 52Q10 76 31 80L36 66Z'/><path d='M15 27L8 7Q8 2 28 13Q45 8 62 13L82 4L77 29Q88 62 46 63Q5 62 15 27Z'/><path fill='#ac7d71' stroke='none' d='M11 8L31 16Q27 29 16 32L17 26ZM78 9L61 16Q58 35 77 40L75 28Z'/>"
        }
        54 => {
            "<circle cx='19' cy='19' r='15' fill='#c9aea2'/><circle cx='78' cy='19' r='15' fill='#c9aea2'/><path stroke='#ffb7bd' stroke-width='9' d='M16 17h4M76 17h4'/><path fill='#c9aea2' d='M5 56Q9 12 49 12Q90 12 95 56Q101 92 50 93Q0 92 5 56Z'/><path fill='#fff4e3' stroke='none' d='M8 57Q31 62 40 41Q48 29 58 41Q72 62 92 57Q95 90 50 91Q4 89 8 57'/>"
        }
        55 => {
            "<path fill='#b6a49e' d='M14 54Q2 36 8 6Q10 2 30 14Q50 8 70 14L90 5L86 42Q98 67 91 89Q50 99 9 89Q6 70 14 54Z'/><path stroke='none' d='M14 56Q38 56 41 36Q49 27 58 36Q64 56 87 56L73 90Q50 95 25 90Z'/><path stroke='#80655c' d='M36 16L38 21M50 14V21M63 16L61 21M13 44L20 46M85 44L78 46'/>"
        }
        _ => {
            "<path fill='#494353' d='M39 33Q17 33 8 54Q-7 87 33 88L72 91Q96 88 87 55Z'/><path fill='#fff4e6' stroke='none' d='M55 61L72 84L79 61Z'/><path fill='#494353' d='M20 33L7 9Q7 0 34 15Q54 11 67 17L89 6L85 33Q96 68 58 68Q17 70 20 33Z'/><path stroke='#ffe7e6' stroke-width='2' d='M42 52L22 49M42 56L22 59M73 52L94 49M73 56L95 59'/>"
        }
    };
    let (cx, y, dx) = match i {
        52 => (48, 42, 20),
        53 => (45, 30, 17),
        54 => (50, 39, 20),
        55 => (50, 32, 19),
        _ => (57, 36, 16),
    };
    for side in [-1, 1] {
        let x = cx + side * dx;
        if i == 56 && !link {
            s += &format!(
                "<path stroke='#ffdf95' stroke-width='5' d='M{} 35l{} 4'/>",
                x + side * 7,
                -side * 13
            );
        } else if link && i == 52 && side == 1 {
            s += &format!("<path fill='none' d='M{} 44q8 -11 16 0'/>", x - 8);
        } else {
            let r = if link && i != 52 { 12 } else { 9 };
            let rim = if i == 56 {
                "#ffe799"
            } else if i == 55 {
                "#fff3d4"
            } else {
                "#493039"
            };
            s += &format!(
                "<circle cx='{x}' cy='{y}' r='{r}' fill='#332734' stroke='{rim}' stroke-width='3'/><circle cx='{}' cy='{}' r='3' fill='white' stroke='none'/>",
                x - 3,
                y - 3
            );
        }
        if i != 56 {
            s += &format!(
                "<path stroke='#fa9ba5' stroke-width='4' d='M{} {}h6'/>",
                x - 3 + side * 6,
                y + 13
            );
        }
    }
    s += match (i, link) {
        (52, true) => {
            "<path fill='#fc8897' d='M37 54H58Q50 79 37 54'/><circle cx='77' cy='69' r='15'/><path stroke='#f49cab' stroke-width='7' d='M74 73h6M70 64h.1M78 61h.1M85 66h.1'/>"
        }
        (53, true) => {
            "<ellipse cx='45' cy='54' rx='14' ry='17' fill='#792e40'/><path stroke='none' fill='#ff93a3' d='M35 59Q45 53 55 59Q46 79 35 59'/>"
        }
        (54, true) => {
            "<ellipse cx='50' cy='65' rx='10' ry='14' fill='#984553'/><ellipse cx='24' cy='64' rx='9' ry='14'/><ellipse cx='76' cy='64' rx='9' ry='14'/>"
        }
        (54, false) => {
            "<path d='M43 52q7 8 14 0'/><ellipse cx='41' cy='69' rx='9' ry='7'/><ellipse cx='59' cy='69' rx='9' ry='7'/>"
        }
        (55, true) => {
            "<path fill='#602c42' d='M28 52Q50 32 72 52Q50 75 28 52'/><path fill='#ff90ab' d='M37 52Q50 46 63 52L64 74C64 92 36 92 36 74Z'/><path stroke='#dc6080' stroke-width='2' d='M50 54V70'/>"
        }
        (55, false) => {
            "<path fill='#ff97aa' d='M42 49H58Q50 74 42 49'/><path fill='none' d='M32 46Q40 53 50 44Q60 53 68 46'/>"
        }
        (56, true) => "<circle cx='57' cy='54' r='7' fill='#ff9bb5'/>",
        (56, false) => "<path stroke='#ffe9e8' d='M51 53L57 50L63 53'/>",
        _ => "",
    };
    if !link && matches!(i, 52 | 53) {
        s += &format!(
            "<path stroke='#ea9094' d='M{} {}h4'/><path fill='none' d='M{} {}q4 6 8 0q4 6 8 0'/>",
            cx - 2,
            y + 7,
            cx - 8,
            y + 12
        );
    }
    s += "</g>";
    s
}
