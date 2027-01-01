use crate::{
    art,
    codec::{self, Clip},
    system,
};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, path::PathBuf};
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Theme {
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
        if let Some(s) = &self.cover {
            return Ok(unpack(s)?.frames.remove(0));
        }
        art::render(art::svg(&art::face(self.base, false)).as_bytes(), 192)
    }
    pub fn clip(&self, r: usize, n: u32) -> Result<Clip> {
        let mut c = self.raw(r, n)?;
        for im in &mut c.frames {
            crate::chase::outline(im, self.border, self.ink);
        }
        Ok(c)
    }
    fn raw(&self, r: usize, n: u32) -> Result<Clip> {
        if let Some(s) = self.roles.get(&r) {
            return unpack(s)?.resize(n, [0; 4], 255);
        }
        let count = if self.base >= crate::dancers::FIRST && matches!(r, 0 | 14) {
            12
        } else if r == 2 || r == 3 {
            8
        } else {
            1
        };
        let mut frames = vec![];
        let mut hot = [0; 2];
        for f in 0..count {
            let (im, h) = art::cursor(self.base, r, f, n)?;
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
        let clip = self.clip(r, n)?;
        if self.roles.contains_key(&r) || clip.frames.len() != 1 {
            return Ok(clip.encode());
        }
        let mut images = vec![clip.encode()];
        for size in [32, 40, 48, 56, 64, 80, 96, 128] {
            if size != n {
                images.push(self.clip(r, size)?.encode());
            }
        }
        Ok(codec::multi_cur(&images))
    }
    pub fn reactive(&self, r: usize) -> bool {
        self.base >= 46 && matches!(r, 0 | 14) && !self.roles.contains_key(&r)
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
            let mut im = if animated {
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
                let (im, h) = art::cursor(self.base, if pressed { 14 } else { 0 }, 0, n)?;
                hot = h;
                im
            };
            crate::chase::outline(&mut im, self.border, self.ink);
            frames.push(im);
        }
        Ok(Clip {
            frames,
            hot,
            ticks: vec![5; count],
        })
    }
    pub fn apply(&self, r: Option<usize>, n: u32) -> Result<Vec<crate::click::Binding>> {
        let mut reactions = Vec::new();
        let mut files = vec![];
        for i in 0..17 {
            if r.is_none_or(|x| x == i) {
                if self.reactive(i) {
                    let idle = install(&self.reaction(n, false)?)?;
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
pub fn install(clip: &Clip) -> Result<PathBuf> {
    install_bytes(clip.encode())
}
fn install_bytes(bytes: Vec<u8>) -> Result<PathBuf> {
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
    for i in 46..art::NAMES.len() {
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
