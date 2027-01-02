use anyhow::{Context, Result, ensure};
use eframe::egui::*;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::Path,
    sync::{Arc, Mutex},
};
use symphonia::core::{audio::SampleBuffer, io::MediaSourceStream, probe::Hint};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    name: String,
    id: String,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub choice: [usize; 2],
    volume: [u8; 2],
    items: Vec<Item>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            choice: [0; 2],
            volume: [100; 2],
            items: vec![],
        }
    }
}
pub type Pair = [Option<Arc<[u16]>>; 2];
fn decode(path: &Path) -> Result<Vec<u8>> {
    ensure!(fs::metadata(path)?.len() <= 20 * 1024 * 1024, "20 MB");
    let src = MediaSourceStream::new(Box::new(fs::File::open(path)?), Default::default());
    let mut reader = symphonia::default::get_probe()
        .format(&Hint::new(), src, &Default::default(), &Default::default())?
        .format;
    let track = reader.default_track().context("Audio")?;
    let id = track.id;
    let mut codec =
        symphonia::default::get_codecs().make(&track.codec_params, &Default::default())?;
    let mut samples = Vec::new();
    let mut rate = 0;
    loop {
        let packet = match reader.next_packet() {
            Ok(packet) => packet,
            Err(symphonia::core::errors::Error::IoError(e))
                if e.kind() == std::io::ErrorKind::UnexpectedEof =>
            {
                break;
            }
            Err(e) => return Err(e.into()),
        };
        if packet.track_id() != id {
            continue;
        }
        let audio = codec.decode(&packet)?;
        let spec = *audio.spec();
        let channels = spec.channels.count();
        ensure!(
            (1..=8).contains(&channels)
                && (8000..=192000).contains(&spec.rate)
                && (rate == 0 || rate == spec.rate),
            "Audio"
        );
        rate = spec.rate;
        let mut buf = SampleBuffer::<i16>::new(audio.capacity() as u64, spec);
        buf.copy_interleaved_ref(audio);
        for frame in buf.samples().chunks_exact(channels) {
            let value = frame.iter().map(|&v| v as i32).sum::<i32>() / channels as i32;
            samples.extend((value as i16).to_le_bytes());
        }
        ensure!(samples.len() <= rate as usize * 20, "10 s");
    }
    ensure!(!samples.is_empty(), "Audio");
    let len = samples.len() as u32;
    let mut out = b"RIFF".to_vec();
    out.extend((len + 36).to_le_bytes());
    out.extend(b"WAVEfmt ");
    for n in [16, 65537, rate, 2 * rate, 1048578] {
        out.extend(n.to_le_bytes());
    }
    out.extend(b"data");
    out.extend(len.to_le_bytes());
    out.extend(samples);
    Ok(out)
}
fn dir() -> std::path::PathBuf {
    crate::system::profile().join("Sounds")
}
fn scale(mut wave: Vec<u16>, volume: u8) -> Option<Arc<[u16]>> {
    if volume == 0 || wave.len() <= 22 {
        return None;
    }
    for sample in &mut wave[22..] {
        *sample = (*sample as i16 as i32 * volume.min(100) as i32 / 100) as u16;
    }
    Some(wave.into())
}
impl Settings {
    fn import(&mut self, path: &Path) -> Result<usize> {
        use sha2::{Digest, Sha256};
        let wave = decode(path)?;
        let id = crate::library::hex(&Sha256::digest(&wave));
        fs::create_dir_all(dir())?;
        crate::system::save(&dir().join(format!("{id}.wav")), &wave)?;
        if let Some(index) = self.items.iter().position(|v| v.id == id) {
            return Ok(7 + index);
        }
        let name = path
            .file_stem()
            .context("Audio")?
            .to_string_lossy()
            .chars()
            .take(36)
            .collect();
        self.items.push(Item { name, id });
        Ok(6 + self.items.len())
    }
    fn load(&self, button: usize) -> Option<Arc<[u16]>> {
        let choice = self.choice[button];
        let wave = if choice <= 6 {
            crate::motion::builtin_sound(choice)?.to_vec()
        } else {
            let item = self.items.get(choice - 7)?;
            if item.id.len() != 64 || !item.id.bytes().all(|v| v.is_ascii_hexdigit()) {
                return None;
            }
            let path = dir().join(format!("{}.wav", item.id));
            if fs::metadata(&path).ok()?.len() > 3840044 {
                return None;
            }
            let data = fs::read(path).ok()?;
            if !data.starts_with(b"RIFF") || data.get(8..12) != Some(b"WAVE") {
                return None;
            }
            data.as_chunks::<2>()
                .0
                .iter()
                .map(|p| u16::from_le_bytes(*p))
                .collect()
        };
        scale(wave, self.volume[button])
    }
    pub fn pair(&self) -> Pair {
        std::array::from_fn(|b| self.load(b))
    }
    pub fn controls(&mut self, u: &mut Ui, l: &[String]) -> Result<()> {
        for b in 0..2 {
            u.add_space(8.);
            let old = self.choice[b];
            let mut selected = old.min(6 + self.items.len());
            let label = |i: usize| {
                if i <= 6 {
                    l[197 + i].as_str()
                } else {
                    &self.items[i - 7].name
                }
            };
            let mut import = false;
            let mut preview = false;
            u.push_id(("sound", b), |u| {
                u.horizontal_wrapped(|u| {
                    u.strong(&l[149 + b]);
                    ComboBox::from_id_salt("choice")
                        .width(190.)
                        .selected_text(label(selected))
                        .show_ui(u, |u| {
                            for i in 0..=6 + self.items.len() {
                                u.selectable_value(&mut selected, i, label(i));
                            }
                        });
                    import = u
                        .small_button(&l[209])
                        .on_hover_text("MP3 · WAV · OGG · FLAC · 10 s · 20 MB")
                        .clicked();
                });
                if selected != 0 {
                    u.horizontal_wrapped(|u| {
                        u.spacing_mut().slider_width = 210.;
                        preview = u
                            .add(
                                Slider::new(&mut self.volume[b], 0..=100)
                                    .text(&l[210])
                                    .suffix("%"),
                            )
                            .drag_stopped();
                        preview |= u.small_button(&l[168]).clicked();
                    });
                }
            });
            if import
                && let Some(path) = rfd::FileDialog::new()
                    .add_filter("Audio", &["mp3", "wav", "ogg", "flac"])
                    .pick_file()
            {
                selected = self.import(&path).with_context(|| l[211].clone())?;
            }
            self.choice[b] = selected;
            if selected != 0 && self.volume[b] > 0 && (preview || selected != old) {
                let wave = self.load(b).context(l[211].clone())?;
                ensure!(play(&wave), "PlaySoundW");
            }
        }
        Ok(())
    }
}
pub fn play(wave: &Arc<[u16]>) -> bool {
    #[link(name = "winmm")]
    unsafe extern "system" {
        fn PlaySoundW(data: *const u16, module: *mut std::ffi::c_void, flags: u32) -> i32;
    }
    // SND_MEMORY requires the current buffer to outlive asynchronous playback.
    static CURRENT: Mutex<Option<Arc<[u16]>>> = Mutex::new(None);
    let mut current = CURRENT.lock().unwrap();
    if unsafe { PlaySoundW(wave.as_ptr(), std::ptr::null_mut(), 1 | 2 | 4) } == 0 {
        return false;
    }
    *current = Some(wave.clone());
    true
}
#[test]
fn channels() -> Result<()> {
    let mut s = Settings {
        choice: [6, 6],
        volume: [100, 25],
        ..Default::default()
    };
    let [Some(a), Some(b)] = s.pair() else {
        panic!()
    };
    assert_eq!(&a[..22], &b[..22]);
    assert!(
        a[22..]
            .iter()
            .zip(&b[22..])
            .all(|(x, y)| *x as i16 / 4 == *y as i16)
    );
    s.volume[0] = 0;
    assert!(s.load(0).is_none());
    assert!(decode(Path::new("assets/am.wav"))?.len() > 44);
    assert!(decode(Path::new("Cargo.toml")).is_err());
    Ok(())
}
#[test]
#[ignore = "Plays the six click sounds once"]
fn play_clicks() {
    for i in 1..=6 {
        let s = Settings {
            choice: [i, 0],
            ..Default::default()
        };
        assert!(play(&s.load(0).unwrap()));
        std::thread::sleep(std::time::Duration::from_millis(if i == 6 {
            500
        } else {
            180
        }));
    }
}
#[test]
#[ignore = "Uses a local test fixture directory, separate from the user profile"]
fn import_formats() -> Result<()> {
    let base =
        std::path::PathBuf::from(std::env::var_os("CUTE_AUDIO_FIXTURES").context("fixtures")?);
    for ext in ["mp3", "ogg", "flac", "wav"] {
        let wav = decode(&base.join(format!("test.{ext}")))?;
        ensure!(wav.starts_with(b"RIFF") && wav.len() > 10000);
    }
    ensure!(decode(&base.join("long.wav")).is_err());
    Ok(())
}
