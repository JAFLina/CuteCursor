use anyhow::{Context, Result, bail, ensure};
use image::{ImageFormat, ImageReader, RgbaImage};
use std::{io::Cursor, path::Path};
#[derive(Clone)]
pub struct Clip {
    pub frames: Vec<RgbaImage>,
    pub hot: [u32; 2],
    pub ticks: Vec<u32>,
}
fn put(v: &mut Vec<u8>, n: u32) {
    v.extend(n.to_le_bytes())
}
fn word(b: &[u8], i: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(
        b.get(i..i + 4).context("Truncated")?.try_into()?,
    ))
}
fn short(b: &[u8], i: usize) -> Result<u32> {
    Ok(u16::from_le_bytes(b.get(i..i + 2).context("Truncated")?.try_into()?) as u32)
}
pub fn cur(im: &RgbaImage, h: [u32; 2]) -> Vec<u8> {
    let (w, y) = im.dimensions();
    let stride = w.div_ceil(32) * 4;
    let mut v = vec![
        0, 0, 2, 0, 1, 0, w as u8, y as u8, 0, 0, h[0] as u8, 0, h[1] as u8, 0,
    ];
    for a in [
        40 + (w * 4 + stride) * y,
        22,
        40,
        w,
        y * 2,
        0x200001,
        0,
        w * y * 4,
        0,
        0,
        0,
        0,
    ] {
        put(&mut v, a)
    }
    let mut mask = vec![0; (stride * y) as usize];
    for j in 0..y {
        for x in 0..w {
            let [r, g, b, a] = im[(x, y - j - 1)].0;
            v.extend([b, g, r, a]);
            if a == 0 {
                mask[(stride * j + x / 8) as usize] |= 128 >> (x % 8)
            }
        }
    }
    v.extend(mask);
    v
}
// Each CUR directory entry carries its own pixel hotspot and absolute DIB offset.
pub fn multi_cur(images: &[Vec<u8>]) -> Vec<u8> {
    let mut out = vec![0, 0, 2, 0, images.len() as u8, 0];
    let mut offset = 6 + 16 * images.len();
    for im in images {
        out.extend(&im[6..18]);
        put(&mut out, offset as u32);
        offset += im.len() - 22;
    }
    for im in images {
        out.extend(&im[22..]);
    }
    out
}
fn chunk(tag: &[u8], d: &[u8]) -> Vec<u8> {
    let mut v = tag.to_vec();
    put(&mut v, d.len() as u32);
    v.extend(d);
    if d.len() % 2 == 1 {
        v.push(0)
    }
    v
}
impl Clip {
    pub fn encode(&self) -> Vec<u8> {
        self.encode_sizes(&[])
    }
    pub fn encode_sizes(&self, others: &[Clip]) -> Vec<u8> {
        let image = |i: usize| {
            let primary = cur(&self.frames[i], self.hot);
            if others.is_empty() {
                return primary;
            }
            let mut images = vec![primary];
            for variant in others {
                images.push(cur(&variant.frames[i], variant.hot));
            }
            multi_cur(&images)
        };
        if self.frames.len() == 1 {
            return image(0);
        }
        let n = self.frames.len() as u32;
        let mut hdr = vec![];
        for x in [36, n, n, 0, 0, 0, 0, self.ticks[0], 1] {
            put(&mut hdr, x)
        }
        let mut data = b"ACON".to_vec();
        data.extend(chunk(b"anih", &hdr));
        let mut rate = vec![];
        for t in &self.ticks {
            put(&mut rate, *t)
        }
        data.extend(chunk(b"rate", &rate));
        let mut list = b"fram".to_vec();
        for i in 0..self.frames.len() {
            list.extend(chunk(b"icon", &image(i)))
        }
        data.extend(chunk(b"LIST", &list));
        chunk(b"RIFF", &data)
    }
    pub fn frame(&self, time: f64) -> usize {
        let mut t = (time * 60.) as u64 % self.ticks.iter().sum::<u32>() as u64;
        for (i, v) in self.ticks.iter().enumerate() {
            if t < *v as u64 {
                return i;
            }
            t -= *v as u64
        }
        0
    }
    pub fn resize(&self, size: u32, crop: [u32; 4], alpha: u8) -> Result<Self> {
        use image::imageops::{FilterType, crop_imm, replace, resize};
        ensure!((8..=256).contains(&size));
        if crop == [0; 4] && alpha == 255 && self.frames[0].dimensions() == (size, size) {
            return Ok(self.clone());
        }
        let [l, t, r, b] = crop;
        let mut frames = vec![];
        let mut hot = [0; 2];
        for im in &self.frames {
            ensure!(l + r < im.width() && t + b < im.height(), "Crop");
            let (w, h) = (im.width() - l - r, im.height() - t - b);
            let m = w.max(h);
            let (nw, nh) = ((w * size / m).max(1), (h * size / m).max(1));
            let mut pic = resize(
                &crop_imm(im, l, t, w, h).to_image(),
                nw,
                nh,
                FilterType::Lanczos3,
            );
            if alpha != 255 {
                for p in pic.pixels_mut() {
                    p[3] = (p[3] as u32 * alpha as u32 / 255) as u8
                }
            }

            let (x, y) = ((size - nw) / 2, (size - nh) / 2);
            if (nw, nh) == (size, size) {
                frames.push(pic);
            } else {
                let mut out = RgbaImage::new(size, size);
                replace(&mut out, &pic, x.into(), y.into());
                frames.push(out);
            }
            hot = [
                x + self.hot[0].saturating_sub(l).min(w - 1) * nw / w,
                y + self.hot[1].saturating_sub(t).min(h - 1) * nh / h,
            ];
        }
        Ok(Self {
            frames,
            hot,
            ticks: self.ticks.clone(),
        })
    }
}
fn decode(b: &[u8], format: ImageFormat) -> Result<RgbaImage> {
    let mut rd = ImageReader::with_format(Cursor::new(b), format);
    let mut lim = image::Limits::default();
    lim.max_image_width = Some(2048);
    lim.max_image_height = Some(2048);
    lim.max_alloc = Some(33554432);
    rd.limits(lim);
    Ok(rd.decode()?.to_rgba8())
}
fn single(b: &[u8]) -> Result<(RgbaImage, [u32; 2])> {
    let kind = word(b, 0)?;
    ensure!(matches!(kind, 65536 | 131072));
    let n = short(b, 4)? as usize;
    ensure!((1..=64).contains(&n));
    let mut best = None;
    let mut area = 0;
    for i in 0..n {
        let k = 6 + i * 16;
        let off = word(b, k + 12)? as usize;
        let len = word(b, k + 8)? as usize;
        ensure!(off >= 6 + n * 16 && off + len <= b.len() && len >= 8);
        let dim = |a: u8| if a == 0 { 256 } else { a as u32 };
        let (w, h) = (dim(b[k]), dim(b[k + 1]));
        let hot = if kind == 131072 {
            [short(b, k + 4)?, short(b, k + 6)?]
        } else {
            [0, 0]
        };
        ensure!(hot[0] < w && hot[1] < h, "Hotspot");
        if w * h > area {
            area = w * h;
            best = Some((k, off, len, hot, w, h))
        }
    }
    let (k, off, len, hot, w, h) = best.unwrap();
    let mut ico = vec![0, 0, 1, 0, 1, 0];
    ico.extend(&b[k..k + 4]);
    ico.extend([1, 0, 32, 0]);
    put(&mut ico, len as u32);
    put(&mut ico, 22);
    ico.extend(&b[off..off + len]);
    let im = decode(&ico, ImageFormat::Ico)?;
    ensure!(im.dimensions() == (w, h));
    Ok((im, hot))
}
fn chunks(mut b: &[u8]) -> Result<Vec<(&[u8], &[u8])>> {
    let mut v = vec![];
    while !b.is_empty() {
        let n = word(b, 4)? as usize;
        ensure!(v.len() < 256 && 8 + n + n % 2 <= b.len());
        v.push((&b[..4], &b[8..8 + n]));
        b = &b[8 + n + n % 2..]
    }
    Ok(v)
}
pub fn parse(b: &[u8]) -> Result<Clip> {
    if !b.starts_with(b"RIFF") {
        let (im, hot) = single(b)?;
        return Ok(Clip {
            frames: vec![im],
            hot,
            ticks: vec![6],
        });
    }
    ensure!(word(b, 4)? as usize + 8 == b.len() && b.get(8..12) == Some(b"ACON"));
    let c = chunks(&b[12..])?;
    let get = |tag: &[u8]| c.iter().find(|x| x.0 == tag).map(|x| x.1);
    let a = get(b"anih").context("anih")?;
    let n = word(a, 4)? as usize;
    let steps = word(a, 8)? as usize;
    ensure!(
        word(a, 0)? == 36
            && (1..=64).contains(&n)
            && (1..=64).contains(&steps)
            && word(a, 32)? & 1 == 1
    );
    let list = c
        .iter()
        .find(|x| x.0 == b"LIST" && x.1.starts_with(b"fram"))
        .context("fram")?
        .1;
    let items = chunks(&list[4..])?;
    ensure!(items.len() == n);
    let mut frames = vec![];
    let mut ticks = vec![];
    let mut hot = [0, 0];
    for i in 0..steps {
        let j = if word(a, 32)? & 2 != 0 {
            word(get(b"seq ").context("seq")?, 4 * i)? as usize
        } else {
            i
        };
        ensure!(j < n && items[j].0 == b"icon");
        let (im, h) = single(items[j].1)?;
        if i == 0 {
            hot = h
        } else {
            ensure!(
                hot == h && frames.first().map(RgbaImage::dimensions) == Some(im.dimensions()),
                "Inconsistent frames"
            )
        }
        frames.push(im);
        ticks.push(
            if let Some(rate) = get(b"rate") {
                word(rate, i * 4)?
            } else {
                word(a, 28)?
            }
            .clamp(1, 3600),
        )
    }
    Ok(Clip { frames, hot, ticks })
}
pub fn read(p: &Path) -> Result<Vec<u8>> {
    use std::io::Read;
    let mut b = vec![];
    std::fs::File::open(p)?
        .take(20_000_001)
        .read_to_end(&mut b)?;
    ensure!(b.len() <= 20_000_000, "20 MB");
    Ok(b)
}
pub fn import(p: &Path) -> Result<Clip> {
    let b = read(p)?;
    let ext = p
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase();
    let im = match ext.as_str() {
        "gif" => return crate::media::gif(&b),
        "webm" => return crate::media::webm(b),
        "png" => decode(&b, ImageFormat::Png)?,
        "svg" => {
            ensure!(
                b.len() < 500000
                    && b.starts_with(b"<")
                    && !std::str::from_utf8(&b)?
                        .to_ascii_lowercase()
                        .contains("<image")
            );
            crate::art::render(&b, 512)?
        }
        "cur" | "ani" => {
            ensure!(if ext == "cur" {
                b.starts_with(&[0, 0, 2, 0])
            } else {
                b.starts_with(b"RIFF")
            });
            return parse(&b);
        }
        _ => bail!("CUR / ANI / PNG / SVG / GIF / WebM"),
    };
    Ok(Clip {
        frames: vec![im],
        hot: [0, 0],
        ticks: vec![6],
    })
}
