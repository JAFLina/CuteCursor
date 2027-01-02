use crate::{
    art,
    codec::{self, Clip},
    system,
};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, path::PathBuf};
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Finish {
    pub size: u32,
    pub color: [u8; 3],
    pub amount: u8,
    pub saturation: u8,
    pub light: i8,
    pub mirror: bool,
    pub animal_only: bool,
}
impl Default for Finish {
    fn default() -> Self {
        Self {
            size: 0,
            color: [244, 114, 155],
            amount: 0,
            saturation: 100,
            light: 0,
            mirror: false,
            animal_only: false,
        }
    }
}
impl Finish {
    pub fn paint(self, im: &mut image::RgbaImage) {
        if self.mirror {
            image::imageops::flip_horizontal_in_place(im);
        }
        if self.amount == 0 && self.saturation == 100 && self.light == 0 {
            return;
        }
        for px in im.pixels_mut() {
            if px[3] == 0 {
                continue;
            }
            let lum = (px[0] as i32 * 54 + px[1] as i32 * 183 + px[2] as i32 * 19) / 256;
            for (ch, tint) in px.0[..3].iter_mut().zip(self.color) {
                let base = lum + (*ch as i32 - lum) * self.saturation as i32 / 100;
                let tone = if lum < 150 {
                    lum * tint as i32 / 150
                } else {
                    tint as i32 + (255 - tint as i32) * (lum - 150) / 105
                };
                *ch = (base + (tone - base) * self.amount as i32 / 100 + self.light as i32)
                    .clamp(0, 255) as u8;
            }
        }
    }
}
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Theme {
    #[serde(default)]
    pub finish: Finish,
    #[serde(default)]
    pub border: u32,
    #[serde(default)]
    pub ink: [u8; 3],
    pub name: String,
    pub base: usize,
    pub roles: BTreeMap<usize, String>,
    pub cover: Option<String>,
    pub tags: String,
}
pub fn hex(b: &[u8]) -> String {
    use std::fmt::Write;
    let mut s = String::with_capacity(2 * b.len());
    for x in b {
        write!(s, "{x:02x}").unwrap()
    }
    s
}
fn unpack(s: &str) -> Result<Clip> {
    ensure!(s.is_ascii() && s.len().is_multiple_of(2) && s.len() <= 34000000);
    let b = (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16))
        .collect::<Result<Vec<_>, _>>()?;
    codec::parse(&b)
}
impl Theme {
    pub fn builtin(i: usize) -> Self {
        Self {
            name: art::NAMES[i].into(),
            ink: [255; 3],
            base: i,
            ..Default::default()
        }
    }
    pub fn check(&self) -> Result<()> {
        ensure!(
            self.base < art::NAMES.len()
                && self.border <= 5
                && (self.finish.size == 0 || (24..=128).contains(&self.finish.size))
                && self.finish.amount <= 100
                && !self.name.trim().is_empty()
                && self.name.len() <= 120
                && self.tags.len() < 500
        );
        for (i, s) in &self.roles {
            ensure!(*i < 17);
            unpack(s)?;
        }
        if let Some(s) = &self.cover {
            unpack(s)?;
        }
        Ok(())
    }
    pub fn portrait(&self) -> Result<image::RgbaImage> {
        let mut pic = if let Some(s) = &self.cover {
            unpack(s)?.frames.remove(0)
        } else {
            art::render(art::svg(&art::face(self.base, false)).as_bytes(), 192)?
        };
        self.finish.paint(&mut pic);
        Ok(pic)
    }
    pub(crate) fn finish_clip(&self, mut c: Clip) -> Clip {
        if self.finish.mirror {
            c.hot[0] = c.frames[0].width() - 1 - c.hot[0];
        }
        for im in &mut c.frames {
            self.finish.paint(im);
            crate::chase::outline(im, self.border, self.ink);
        }
        c
    }
    pub fn clip(&self, r: usize, n: u32) -> Result<Clip> {
        Ok(self.finish_clip(self.raw(r, n)?))
    }
    fn raw(&self, r: usize, n: u32) -> Result<Clip> {
        if let Some(s) = self.roles.get(&r) {
            return unpack(s)?.resize(n, [0; 4], 255);
        }
        let count = if (crate::dancers::FIRST..crate::dancers::YANA).contains(&self.base)
            && matches!(r, 0 | 14)
        {
            12
        } else if r == 2 || r == 3 {
            8
        } else {
            1
        };
        let mut frames = vec![];
        let mut hot = [0; 2];
        for f in 0..count {
            let (im, h) = art::themed_cursor(self.base, r, f, n, self.finish.animal_only)?;
            frames.push(im);
            hot = h
        }
        Ok(Clip {
            frames,
            hot,
            ticks: vec![
                if count == 12 && self.base != crate::dancers::FIRST {
                    5
                } else {
                    6
                };
                count
            ],
        })
    }
    pub fn cursor_file(&self, r: usize, n: u32) -> Result<Vec<u8>> {
        native_sizes(n, |size| self.clip(r, size))
    }
    pub fn reactive(&self, r: usize) -> bool {
        (46..crate::dancers::YANA).contains(&self.base)
            && matches!(r, 0 | 14)
            && !self.roles.contains_key(&r)
    }
    pub fn reaction(&self, n: u32, pressed: bool) -> Result<Clip> {
        let mut frames = vec![];
        let mut hot = [0; 2];
        let animated = self.base >= crate::dancers::FIRST;
        let count = if pressed && animated && self.base != crate::dancers::FIRST {
            12
        } else {
            1
        };
        for frame in 0..count {
            let im = if animated {
                let kind = self.base - crate::dancers::FIRST;
                let offset = [0, 2, 2, 6, 3, 10][kind];
                let id = if pressed {
                    76 + kind * 12 + (offset + frame) % 12
                } else {
                    48
                };
                hot = [n * 32 / 100, n * 40 / 100];
                art::render_cursor(
                    &crate::dancers::interactive(&crate::dancers::preset(self.base), id),
                    n,
                )?
            } else {
                let (im, h) =
                    art::themed_cursor(self.base, if pressed { 14 } else { 0 }, 0, n, false)?;
                hot = h;
                im
            };
            frames.push(im);
        }
        Ok(self.finish_clip(Clip {
            frames,
            hot,
            ticks: vec![5; count],
        }))
    }
    pub fn apply(&self, r: Option<usize>, n: u32) -> Result<Vec<crate::click::Binding>> {
        let mut reactions = Vec::new();
        let mut files = vec![];
        for i in 0..17 {
            if r.is_none_or(|x| x == i) {
                if self.reactive(i) {
                    let idle = install_bytes(native_sizes(n, |size| self.reaction(size, false))?)?;
                    let pressed = install(&self.reaction(n, true)?)?;
                    system::validate(&pressed)?;
                    reactions.push(crate::click::Binding {
                        right: None,
                        role: i,
                        idle: idle.clone(),
                        pressed,
                    });
                    files.push((i, idle));
                } else {
                    files.push((i, install_bytes(self.cursor_file(i, n)?)?))
                }
            }
        }
        system::apply(&self.name, &files)?;
        Ok(reactions)
    }
}
// Keep the chosen size first for LoadImageW and render each Windows DPI size from source.
pub fn native_sizes(n: u32, render: impl Fn(u32) -> Result<Clip>) -> Result<Vec<u8>> {
    let primary = render(n)?;
    // Windows rejects ANI frames with multiple cursor directory entries.
    if primary.frames.len() > 1 {
        return Ok(primary.encode());
    }
    let mut sizes = Vec::new();
    for size in [32, 40, 48, 56, 64, 80, 96, 128] {
        if size != n {
            let clip = render(size)?;
            ensure!(clip.frames.len() == primary.frames.len());
            sizes.push(clip);
        }
    }
    Ok(primary.encode_sizes(&sizes))
}
pub fn install(clip: &Clip) -> Result<PathBuf> {
    install_bytes(clip.encode())
}
pub fn install_bytes(bytes: Vec<u8>) -> Result<PathBuf> {
    let clip = codec::parse(&bytes)?;
    let ext = if clip.frames.len() > 1 { "ani" } else { "cur" };
    let path = system::root().join(format!("{}.{ext}", hex(&Sha256::digest(&bytes))));
    if !path.exists() || fs::read(&path)? != bytes {
        system::save(&path, &bytes)?
    }
    ensure!(fs::read(&path)? == bytes);
    Ok(path)
}
pub fn verify() -> Result<usize> {
    let mut count = 0;
    for entry in fs::read_dir(system::root())? {
        let p = entry?.path();
        if matches!(p.extension().and_then(|s| s.to_str()), Some("ani" | "cur")) {
            let bytes = codec::read(&p)?;
            ensure!(
                p.file_stem().unwrap().to_string_lossy() == hex(&Sha256::digest(&bytes)),
                "{}",
                p.display()
            );
            codec::parse(&bytes)?;
            system::validate(&p)?;
            count += 1
        }
    }
    Ok(count)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_roles() -> Result<()> {
        let p = std::env::temp_dir().join(format!("cute-test-{}", std::process::id()));
        fs::create_dir_all(&p)?;
        for i in 0..art::NAMES.len() {
            let mut seen = std::collections::HashSet::new();
            for r in 0..17 {
                let clip = Theme::builtin(i).clip(r, 48)?;
                let b = clip.encode();
                let out = codec::parse(&b)?;
                assert_eq!(clip.hot, out.hot);
                assert_eq!(clip.frames, out.frames);
                assert!(seen.insert(b.clone()), "theme {i} role {r}");
                let file = p.join(if clip.frames.len() > 1 {
                    "test.ani"
                } else {
                    "test.cur"
                });
                fs::write(&file, b)?;
                system::validate(&file)?;
                fs::remove_file(file)?;
            }
        }
        fs::remove_dir(p)?;
        Ok(())
    }
    #[test]
    fn gallery_sizes() -> Result<()> {
        let t = Theme::builtin(0);
        let b = t.cursor_file(0, 51)?;
        assert_eq!(b[4], 9);
        for (i, n) in [51, 32, 40, 48, 56, 64, 80, 96, 128]
            .into_iter()
            .enumerate()
        {
            let k = 6 + i * 16;
            let single = t.clip(0, n)?.encode();
            assert_eq!(b[k..k + 12], single[6..18]);
            let p = u32::from_le_bytes(b[k + 12..k + 16].try_into()?) as usize;
            assert_eq!(b[p..p + single.len() - 22], single[22..]);
        }
        assert_eq!(codec::parse(&b)?.frames[0].width(), 128);
        Ok(())
    }
    #[test]
    fn invalid() {
        for i in 0..100 {
            assert!(codec::parse(&vec![0; i]).is_err())
        }
        let mut b = Theme::builtin(2).clip(2, 32).unwrap().encode();
        b.pop();
        assert!(codec::parse(&b).is_err());
        assert!(
            Theme {
                base: 99,
                ..Default::default()
            }
            .check()
            .is_err()
        )
    }
    #[test]
    fn edit() -> Result<()> {
        let mut c = Theme::builtin(5).clip(0, 32)?;
        c.hot = [16, 16];
        let out = c.resize(64, [4; 4], 128)?;
        assert_eq!(out.hot, [32, 32]);
        assert!(out.frames[0].pixels().all(|p| p[3] <= 128));
        assert!(c.resize(32, [16; 4], 255).is_err());
        Ok(())
    }
}
#[test]
fn gallery_reactions() -> Result<()> {
    for i in 46..crate::dancers::YANA {
        let theme = Theme::builtin(i);
        for n in [24, 48, 128] {
            let idle = theme.reaction(n, false)?;
            let down = theme.reaction(n, true)?;
            assert_eq!(idle.hot, down.hot);
            assert_eq!(idle.frames.len(), 1);
            assert_ne!(idle.frames[0], down.frames[0], "theme {i}");
            assert_eq!(
                down.frames.len(),
                if i > crate::dancers::FIRST { 12 } else { 1 }
            );
        }
    }
    Ok(())
}
#[test]
fn classic_link_poses() -> Result<()> {
    for i in 0..34 {
        let mut t = Theme::builtin(i);
        let original = t.clip(0, 32)?;
        let text = t.clip(5, 32)?;
        t.finish.animal_only = true;
        assert_ne!(original.frames, t.clip(0, 32)?.frames);
        assert_eq!(text.frames, t.clip(5, 32)?.frames);
        for n in [32, 48, 128] {
            let a = t.clip(0, n)?;
            let b = t.clip(14, n)?;
            assert_ne!(a.frames, b.frames);
            assert_eq!(a.hot, b.hot);
            for c in [a, b] {
                assert!(c.frames[0].get_pixel(c.hot[0], c.hot[1])[3] > 0);
            }
        }
    }
    Ok(())
}
