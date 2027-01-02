#![windows_subsystem = "windows"]
mod app;
mod art;
mod chase;
mod click;
mod codec;
mod dancers;
mod editor;
mod library;
mod media;
mod motion;
mod sounds;
mod stickers;
mod studio;
mod style;
mod system;
mod target;
mod tray;
mod updater;
use eframe::egui::*;
fn choose() -> Option<std::path::PathBuf> {
    rfd::FileDialog::new()
        .add_filter("Cursor", &["png", "svg", "cur", "ani", "gif", "webm"])
        .pick_file()
}
fn roles(u: &mut Ui, l: &[String], role: &mut usize) {
    ComboBox::from_label(&l[57])
        .selected_text(&l[71 + *role])
        .show_ui(u, |u| {
            for (i, s) in l[71..88].iter().enumerate() {
                u.selectable_value(role, i, s);
            }
        });
}
use std::{cell::RefCell, rc::Rc};
struct Window(Rc<RefCell<app::App>>);
impl eframe::App for Window {
    fn update(&mut self, c: &Context, f: &mut eframe::Frame) {
        self.0.borrow_mut().update(c, f)
    }
}
fn show(state: Rc<RefCell<app::App>>, light: bool) -> eframe::Result<()> {
    let mut gpu = eframe::egui_wgpu::WgpuConfiguration {
        desired_maximum_frame_latency: Some(1),
        ..Default::default()
    };
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(setup) = &mut gpu.wgpu_setup {
        if light {
            setup.instance_descriptor.backends = eframe::wgpu::Backends::GL;
        }
        let default = setup.device_descriptor.clone();
        setup.device_descriptor = std::sync::Arc::new(move |adapter| {
            let mut d = default(adapter);
            d.memory_hints = eframe::wgpu::MemoryHints::MemoryUsage;
            d
        });
    }
    let icon = art::render(art::svg(&art::face(0, true)).as_bytes(), 128).unwrap();
    let opts = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        wgpu_options: gpu,
        run_and_return: true,
        viewport: ViewportBuilder::default()
            .with_inner_size([1130., 765.])
            .with_maximized(
                cfg!(feature = "screens") && std::env::var_os("CUTECURSOR_SCREEN_MAX").is_some(),
            )
            .with_min_inner_size([850., 590.])
            .with_icon(IconData {
                rgba: icon.into_raw(),
                width: 128,
                height: 128,
            }),
        ..Default::default()
    };
    eframe::run_native(
        "CuteCursor",
        opts,
        Box::new(move |cc| {
            state.borrow_mut().attach(&cc.egui_ctx)?;
            Ok(Box::new(Window(state)))
        }),
    )
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let Some(instance) = tray::Instance::acquire()? else {
        return Ok(());
    };
    let state = Rc::new(RefCell::new(app::App::new(&Context::default())?));
    let mut hide = std::env::args_os().any(|a| a == "--tray");
    let mut light = std::env::var_os("WGPU_BACKEND").is_none();
    loop {
        if hide && !state.borrow_mut().wait_in_tray() {
            break;
        }
        if let Err(err) = show(state.clone(), light) {
            if !light {
                return Err(err.into());
            }
            light = false;
            show(state.clone(), false)?;
        }
        let restart = state.borrow().restart_path();
        if let Some(path) = restart {
            drop(state);
            drop(instance);
            std::process::Command::new(path).spawn()?;
            break;
        }
        hide = state.borrow().hidden();
        if !hide {
            break;
        }
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        let _ = std::fs::create_dir_all(system::root());
        let _ = std::fs::write(system::root().join("startup.log"), e.to_string());
        rfd::MessageDialog::new()
            .set_title("CuteCursor")
            .set_description(e.to_string())
            .show();
    }
}
#[test]
#[ignore = "Regenerate vector assets"]
fn assets() -> anyhow::Result<()> {
    for (i, name) in art::NAMES.iter().enumerate() {
        let v = art::svg(&art::face(i, false));
        std::fs::write(format!("assets/{name}.svg"), v)?;
    }
    let im = art::render(art::svg(&art::face(0, true)).as_bytes(), 128)?;
    im.save("assets/CuteCursor.ico")?;
    im.save("assets/CuteCursor.png")?;
    Ok(())
}
#[test]
fn imports() -> anyhow::Result<()> {
    for name in [
        "assets/CuteCursor.png",
        "assets/White Cat.svg",
        r"C:\Windows\Cursors\aero_arrow.cur",
        r"C:\Windows\Cursors\aero_busy.ani",
    ] {
        let c = codec::import(std::path::Path::new(name))
            .map_err(|e| anyhow::anyhow!("{name}: {e:#}"))?;
        let c = c.resize(96, [0; 4], 255)?;
        let v = codec::parse(&c.encode())?;
        assert_eq!(v.hot, c.hot);
        assert_eq!(v.frames.len(), c.frames.len());
    }
    Ok(())
}
#[test]
#[ignore = "Export the complete cursor library"]
fn export_assets() -> anyhow::Result<()> {
    let path = std::path::PathBuf::from("assets/cursors");
    for (i, name) in art::NAMES.iter().enumerate() {
        let dir = path.join(name);
        std::fs::create_dir_all(&dir)?;
        for (r, key) in system::KEYS.iter().enumerate() {
            let theme = library::Theme::builtin(i);
            let native = dir.join("verify.cur");
            let data = theme.cursor_file(r, 48)?;
            let native = native.with_extension(if data.starts_with(b"RIFF") {
                "ani"
            } else {
                "cur"
            });
            std::fs::write(&native, data)?;
            system::validate(&native)?;
            std::fs::remove_file(native)?;
            let bytes = theme.clip(r, 48)?.encode();
            let ext = if bytes.starts_with(b"RIFF") {
                "ani"
            } else {
                "cur"
            };
            let file = dir.join(format!("{key}.{ext}"));
            std::fs::write(&file, bytes)?;
            system::validate(&file)?;
        }
    }
    Ok(())
}
#[test]
#[ignore = "Draw catalog"]
fn catalog() -> anyhow::Result<()> {
    let mut sheet = image::RgbaImage::from_pixel(800, 512, image::Rgba([250, 243, 248, 255]));
    for i in 0..64 {
        let t = library::Theme::builtin(i);
        let a = t.clip(0, 32)?;
        let b = if (46..63).contains(&i) {
            t.reaction(48, true)?
        } else {
            t.clip(14, 48)?
        };
        let x = (i % 8 * 100) as i64;
        let y = (i / 8 * 64) as i64;
        image::imageops::overlay(&mut sheet, &a.frames[0], x + 4, y + 16);
        image::imageops::overlay(&mut sheet, &b.frames[b.frames.len() / 2], x + 40, y + 8);
    }
    sheet.save("docs/catalog.png")?;
    Ok(())
}
#[test]
#[ignore = "Check native animal poses and draw comparison"]
fn classic_sheet() -> anyhow::Result<()> {
    let mut sheet = image::RgbaImage::from_pixel(700, 420, image::Rgba([250, 243, 248, 255]));
    let dir = std::env::temp_dir().join(format!("cute-poses-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    for i in 0..35 {
        let mut theme = library::Theme::builtin(if i == 34 { dancers::YANA } else { i });
        theme.finish.animal_only = i < 34;
        for (slot, r) in [0, 14].into_iter().enumerate() {
            let file = dir.join(format!("{i}-{r}.cur"));
            std::fs::write(&file, theme.cursor_file(r, 56)?)?;
            system::validate(&file)?;
            std::fs::remove_file(file)?;
            let pic = theme.clip(r, 56)?;
            image::imageops::overlay(
                &mut sheet,
                &pic.frames[0],
                (i % 5 * 140 + slot * 58 + 8) as i64,
                (i / 5 * 60 + 2) as i64,
            );
        }
    }
    std::fs::remove_dir(dir)?;
    sheet.save("docs/classic.png")?;
    Ok(())
}
