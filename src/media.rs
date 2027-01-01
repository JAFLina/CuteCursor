use crate::codec::Clip;
use anyhow::{Context, Result, ensure};
use image::{AnimationDecoder, ImageDecoder, RgbaImage};
use std::{
    io::{Cursor, Read},
    os::windows::process::CommandExt,
    process::{Command, Stdio},
};
pub fn gif(b: &[u8]) -> Result<Clip> {
    let d = image::codecs::gif::GifDecoder::new(Cursor::new(b))?;
    let (w, h) = d.dimensions();
    ensure!(w > 0 && h > 0 && w <= 2048 && h <= 2048, "GIF: 2048 px");
    let mut c = Clip {
        frames: vec![],
        ticks: vec![],
        hot: [0; 2],
    };
    for frame in d.into_frames().take(64) {
        let frame = frame?;
        let (a, b) = frame.delay().numer_denom_ms();
        let delay = if a == 0 {
            6
        } else {
            ((a as f64 * 0.06 / b as f64).round() as u32).clamp(1, 3600)
        };
        let im = frame.into_buffer();
        c.frames.push(if w.max(h) > 256 {
            image::imageops::thumbnail(
                &im,
                (w * 256 / w.max(h)).max(1),
                (h * 256 / w.max(h)).max(1),
            )
        } else {
            im
        });
        c.ticks.push(delay);
    }
    ensure!(!c.frames.is_empty(), "GIF");
    Ok(c)
}
pub fn webm(bytes: Vec<u8>) -> Result<Clip> {
    ensure!(bytes.starts_with(&[26, 69, 223, 163]), "WebM");
    let local = std::env::current_exe()?.with_file_name("ffmpeg.exe");
    let exe = std::iter::once(local)
        .chain(
            std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
                .filter(|p| p.is_absolute())
                .map(|p| p.join("ffmpeg.exe")),
        )
        .find(|p| p.is_file())
        .context("WebM: ffmpeg.exe → CuteCursor.exe / PATH")?;
    let mut command = Command::new(exe);
    command.creation_flags(0x08000000).args([
        "-v",
        "error",
        "-nostdin",
        "-protocol_whitelist",
        "pipe",
        "-f",
        "matroska",
        "-threads",
        "2",
        "-max_pixels",
        "4194304",
    ]);
    if bytes[..bytes.len().min(4096)]
        .windows(5)
        .any(|s| s == b"V_VP9")
    {
        command.args(["-c:v", "libvpx-vp9"]);
    }
    let mut child=command.args(["-i","pipe:0","-an","-sn","-vf","fps=15,scale=192:192:force_original_aspect_ratio=decrease,format=rgba,pad=192:192:(ow-iw)/2:(oh-ih)/2:color=black@0","-frames:v","64","-f","rawvideo","-pix_fmt","rgba","pipe:1"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn()?;
    let mut input = child.stdin.take().unwrap();
    let writer = std::thread::spawn(move || {
        use std::io::Write;
        let _ = input.write_all(&bytes);
    });

    let mut output = child.stdout.take().unwrap();
    let reader = std::thread::spawn(move || {
        let mut frames = Vec::new();
        for _ in 0..64 {
            let mut frame = RgbaImage::new(192, 192);
            if output.read(&mut frame.as_mut()[..1])? == 0 {
                break;
            }
            output.read_exact(&mut frame.as_mut()[1..])?;
            frames.push(frame);
        }
        Ok::<_, std::io::Error>(frames)
    });
    let start = std::time::Instant::now();
    let status = loop {
        if let Some(s) = child.try_wait()? {
            break s;
        }
        if start.elapsed().as_secs() > 15 {
            let _ = child.kill();
            let _ = child.wait();
            anyhow::bail!("WebM timeout");
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    let _ = writer.join();
    let frames = reader.join().map_err(|_| anyhow::anyhow!("WebM"))??;
    ensure!(status.success() && !frames.is_empty(), "WebM / FFmpeg");
    Ok(Clip {
        ticks: vec![4; frames.len()],
        hot: [0; 2],
        frames,
    })
}

#[test]
#[ignore = "Requires sample GIF and WebM files plus FFmpeg"]
fn repeated_import() -> Result<()> {
    for i in 0..12 {
        for name in ["sample.gif", "sample.webm"] {
            let c = crate::codec::import(std::path::Path::new(name))?;
            assert_eq!(c.frames.len(), 64);
            let out = crate::codec::parse(&c.encode())?;
            assert_eq!(out.ticks, c.ticks);
            drop(out);
            drop(c);
        }
        println!("cycle {i}");
        std::thread::sleep(std::time::Duration::from_millis(300));
    }
    Ok(())
}
