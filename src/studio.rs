use crate::{art, motion::Pet};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Studio {
    pub name: String,
    pub accessory: usize,
    pub pattern: usize,
    pub scarf: bool,
    pub accent: [u8; 3],
    pub head: Option<[u8; 3]>,
    pub eyes: Option<[u8; 3]>,
    pub line: [u8; 3],
    pub width: u32,
    pub gait: usize,
    pub left: usize,
    pub right: usize,
    pub sleep: u32,
    pub effect: usize,
    pub tint: [u8; 3],
    pub radius: u32,
    pub count: usize,
    pub opacity: u8,
    pub emotions: bool,
    pub sound: bool,
    pub direct: bool,
    pub games: String,
    pub game: bool,
    pub eco: bool,
}
impl Default for Studio {
    fn default() -> Self {
        Self {
            name: String::new(),
            accessory: 0,
            pattern: 0,
            scarf: false,
            accent: [250, 107, 151],
            head: None,
            eyes: None,
            line: [255; 3],
            width: 2,
            gait: 0,
            left: 1,
            right: 2,
            sleep: 3,
            effect: 0,
            tint: [248, 120, 164],
            radius: 14,
            count: 9,
            opacity: 85,
            emotions: true,
            sound: false,
            direct: false,
            games: String::new(),
            game: true,
            eco: false,
        }
    }
}
pub fn hex([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}
impl Studio {
    pub fn valid(&self) -> bool {
        self.name.chars().count() <= 24
            && self.accessory <= 4
            && self.pattern <= 3
            && self.width <= 5
            && self.gait <= 3
            && self.left <= 9
            && self.right <= 9
            && (1..=15).contains(&self.sleep)
            && self.effect <= 7
            && self.games.len() <= 1024
            && (6..=28).contains(&self.radius)
            && (2..=18).contains(&self.count)
            && self.opacity <= 100
    }
    pub fn hat(&self, back: bool) -> String {
        let color = hex(self.accent);
        let path = match self.accessory {
            1 => {
                "<path d='M10 -16Q-6 -30 0 -10L10 -13Q26 -3 20 -24Z'/><circle cx='10' cy='-15' r='4' fill='#fff2db'/>"
            }
            2 => {
                "<path d='M-10 -15L-14 -28L-5 -23L0 -32L6 -23L14 -28L10 -15Z'/><circle cy='-21' r='3' fill='#ffed94'/>"
            }
            3 => {
                "<g transform='translate(13 -15)'><path d='M-3 -4C-5 -15 5 -15 4 -4C15 -9 14 2 6 2C14 9 2 14 0 6C-2 14 -14 9 -6 2C-14 2 -13 -9 -3 -4Z'/><circle r='4' fill='#ffdb75'/></g>"
            }
            4 if !back => {
                "<g transform='translate(0 2)' fill='none' stroke-width='2.6'><circle cx='-10' r='8'/><circle cx='10' r='8'/><path d='M-2 0H2M-18 -1L-23 -4M18 -1L23 -4'/></g>"
            }
            _ => return String::new(),
        };
        let stroke = if self.accessory == 4 {
            &color
        } else {
            "#fff5ee"
        };
        format!("<g fill='{color}' stroke='{stroke}' stroke-width='1.5'>{path}</g>")
    }
    pub fn markings(&self) -> String {
        let path = match self.pattern {
            1 => "<path d='M-11 -16l5 8 -1 -10M-3 -18L0 -6L3 -18M7 -18l-1 10 5 -8'/>",
            2 => {
                "<circle cx='-12' cy='-10' r='6'/><circle cx='-3' cy='-14' r='3'/><circle cx='14' cy='-7' r='5'/>"
            }
            3 => "<path d='M0 -7C-14 -15 -3 -20 0 -15C3 -20 14 -15 0 -7'/>",
            _ => return String::new(),
        };
        format!("<g stroke='none' fill='{}'>{path}</g>", hex(self.accent))
    }
    pub fn sprite(&self) -> anyhow::Result<image::RgbaImage> {
        let shape = match self.effect {
            1 => "<path d='M50 4L61 37L97 50L61 62L50 96L39 62L3 50L39 37Z'/>",
            2 => "<path d='M50 88C-36 33 23 -6 50 30C77 -6 136 33 50 88'/>",
            3 => {
                "<ellipse cx='50' cy='66' rx='31' ry='23'/><circle cx='18' cy='36' r='11'/><circle cx='47' cy='19' r='12'/><circle cx='79' cy='33' r='11'/>"
            }
            4 => {
                "<path d='M15 88Q0 24 61 10L63 27L86 21Q89 85 15 88'/><path d='M15 88L55 43' fill='none'/>"
            }
            5 => {
                "<circle cx='50' cy='50' r='41' fill-opacity='.38'/><path stroke-width='10' d='M25 42Q28 29 42 25' fill='none'/>"
            }
            6 => {
                "<path d='M48 96C16 96 1 61 24 31Q23 50 34 50C27 26 54 21 47 3Q77 17 70 48Q81 42 79 27C111 67 83 96 48 96Z'/><path fill='#ffb344' stroke='none' d='M49 92C25 91 23 70 38 55Q36 66 44 66Q42 47 58 34Q54 51 68 64Q80 86 49 92Z'/><path fill='#fff8bf' stroke='none' d='M50 92Q31 86 52 63Q73 87 50 92Z'/>"
            }
            7 => {
                "<path d='M15 81Q-5 5 54 7L55 24L76 9Q103 83 15 81Z'/><path fill='none' d='M22 75L49 47'/>"
            }
            _ => "<circle cx='50' cy='50' r='42'/>",
        };
        art::render(
            art::svg(&format!(
                "<g fill='{}' stroke='white' stroke-width='5' stroke-linejoin='round'>{shape}</g>",
                hex(self.tint)
            ))
            .as_bytes(),
            self.radius,
        )
    }
}
#[derive(Default)]
pub struct Trail {
    points: VecDeque<(f32, f32, f32)>,
}
impl Trail {
    pub fn tick(&mut self, p: &Pet, x: f32, y: f32, dt: f32) {
        let s = &p.look;
        if s.effect == 0 || s.opacity == 0 {
            self.points.clear();
            return;
        }
        for v in &mut self.points {
            v.2 += dt;
        }
        let moved = self
            .points
            .back()
            .is_some_and(|v| (v.0 - x).hypot(v.1 - y) > s.radius as f32 * 0.55);
        if self.points.is_empty() || moved {
            self.points.push_back((x, y, 0.));
        }
        while self.points.len() > 1 && (self.points.len() > s.count + 1 || self.points[0].2 > 0.56)
        {
            self.points.pop_front();
        }
    }
    pub fn samples(&self, s: &Studio) -> impl Iterator<Item = (f32, f32, u8)> + '_ {
        let alpha = s.opacity as f32 * 2.55;
        let petals = s.effect == 7;
        let fire = s.effect == 6;
        let drift = if fire {
            -44.
        } else if s.effect == 4 || petals {
            42.
        } else {
            -18.
        };
        self.points
            .iter()
            .rev()
            .skip(1)
            .enumerate()
            .filter_map(move |(i, &(x, y, t))| {
                let a = alpha * (1. - t / 0.56).max(0.) * (1. - i as f32 / 20.);
                (a > 1.).then_some((
                    if fire {
                        x + 2.5 * (t * 17. + i as f32).sin()
                    } else if petals {
                        x + (t * 9. + i as f32).sin() * 6.
                    } else {
                        x
                    },
                    y + t * drift,
                    a as u8,
                ))
            })
    }
}
#[test]
fn fade() {
    let mut p = Pet::preset(0);
    p.look.effect = 1;
    let mut t = Trail::default();
    for i in 0..40 {
        t.tick(&p, i as f32 * 12., 0., 0.01);
    }
    assert_eq!(t.samples(&p.look).count(), 9);
    t.tick(&p, 468., 0., 0.7);
    assert_eq!(t.samples(&p.look).count(), 0);
}
#[test]
fn legacy_profile_and_sprites() -> anyhow::Result<()> {
    let mut old = serde_json::to_value(Pet::preset(8))?;
    old.as_object_mut().unwrap().remove("look");
    let mut pet: Pet = serde_json::from_value(old)?;
    assert!(pet.valid() && pet.look.game);
    for e in 1..=7 {
        pet.look.effect = e;
        assert!(pet.look.sprite()?.pixels().any(|v| v[3] > 0));
    }
    pet.look.count = usize::MAX;
    assert!(!pet.valid());
    Ok(())
}
#[test]
fn costumes_and_reactions() -> anyhow::Result<()> {
    use crate::chase::{Chase, frame};
    for i in 0..35 {
        let mut pet = Pet::preset(i);
        let base = frame(&pet, 48, 96, false)?;
        pet.look.scarf = true;
        pet.look.eyes = Some([17, 155, 100]);
        pet.look.width = 5;
        pet.look.line = [91, 51, 117];
        for k in 0..4 {
            pet.look.accessory = k + 1;
            pet.look.pattern = k;
            pet.look.gait = k;
            assert_ne!(base, frame(&pet, 48, 96, false)?);
            for id in [5, 13, 22, 32, 49, 51, 53] {
                let im = frame(&pet, id, 96, false)?;
                assert!(
                    !im.enumerate_pixels().any(|(x, y, p)| (x == 0
                        || x == 95
                        || y == 0
                        || y == 95)
                        && p[3] != 0),
                    "clip {i} {k} {id}"
                );
            }
        }
    }
    let p = Pet::preset(0);
    let mut c = Chase::default();
    for (action, range) in [(0, 0..50), (1, 52..76), (2, 12..15), (3, 50..52)] {
        assert!(range.contains(&c.animate((45., 36.), 0.03, &p, Some(1), action).2));
    }
    Ok(())
}
#[test]
fn flame_has_core_and_taper() -> anyhow::Result<()> {
    for radius in [6, 14, 28] {
        let im = Studio {
            effect: 6,
            radius,
            ..Default::default()
        }
        .sprite()?;
        let width = |y| im.rows().nth(y).unwrap().filter(|p| p[3] > 80).count();
        assert!(width(0) < width(radius as usize * 2 / 3));
        assert!(
            im.pixels()
                .any(|p| p[0] > 230 && p[1] > 170 && p[2] < 210 && p[3] > 160)
        );
    }
    Ok(())
}
