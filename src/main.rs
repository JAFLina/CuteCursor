#![windows_subsystem = "windows"]
mod app;
mod art;
mod chase;
mod codec;
mod editor;
mod library;
mod motion;
mod studio;
mod style;
mod system;
mod target;
mod tray;
mod updater;
use eframe::egui::*;
fn choose() -> Option<std::path::PathBuf> {
    rfd::FileDialog::new()
        .add_filter("Cursor", &["png", "svg", "cur", "ani"])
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
fn main() {
    let icon = art::render(art::svg(&art::face(0, true)).as_bytes(), 128).unwrap();
    let opts = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        wgpu_options: eframe::egui_wgpu::WgpuConfiguration {
            present_mode: eframe::wgpu::PresentMode::AutoNoVsync,
            ..Default::default()
        },
        viewport: ViewportBuilder::default()
            .with_inner_size([1130., 765.])
            .with_min_inner_size([850., 590.])
            .with_icon(IconData {
                rgba: icon.into_raw(),
                width: 128,
                height: 128,
            }),
        ..Default::default()
    };
    if let Err(e) = eframe::run_native(
        "CuteCursor",
        opts,
        Box::new(|cc| Ok(Box::new(app::App::new(&cc.egui_ctx)?))),
    ) {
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
            let clip = library::Theme::builtin(i).clip(r, 48)?;
            let ext = if clip.frames.len() > 1 { "ani" } else { "cur" };
            let file = dir.join(format!("{key}.{ext}"));
            std::fs::write(&file, clip.encode())?;
            system::validate(&file)?;
        }
    }
    Ok(())
}
