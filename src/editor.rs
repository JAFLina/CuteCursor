use crate::{
    codec::{Clip, cur},
    library,
    style::*,
    system,
};
use anyhow::Result;
use eframe::egui::*;
#[derive(Default)]
pub struct Editor {
    pub source: Option<Clip>,
    pub out: Option<Clip>,
    size: u32,
    crop: [u32; 4],
    alpha: u8,
    zoom: f32,
    tex: Option<(usize, TextureHandle)>,
}
impl Editor {
    pub fn release_texture(&mut self) {
        self.tex = None;
    }
    pub fn load(&mut self, c: Clip) -> Result<()> {
        self.size = c.frames[0].width().max(c.frames[0].height()).clamp(8, 256);
        self.crop = [0; 4];
        self.alpha = 255;
        self.zoom = 1.;
        self.source = Some(c);
        self.out = None;
        self.refresh()
    }
    fn refresh(&mut self) -> Result<()> {
        let previous = self.out.as_ref().map(|c| (c.hot, c.frames[0].width()));
        self.tex = None;
        self.out = None;
        self.out = Some(
            self.source
                .as_ref()
                .unwrap()
                .resize(self.size, self.crop, self.alpha)?,
        );
        if let Some((hot, old)) = previous {
            self.out.as_mut().unwrap().hot = hot.map(|k| k * self.size / old)
        }
        Ok(())
    }
    pub fn show(&mut self, u: &mut Ui, l: &[String], role: &mut usize) -> Result<usize> {
        let Some(src) = &self.source else {
            u.label(&l[53]);
            return Ok(0);
        };
        let (w, h) = src.frames[0].dimensions();
        let count = src.frames.len();
        let mut change = false;
        let mut action = 0;
        u.columns(2, |cols| -> Result<()> {
            let u = &mut cols[0];
            u.label(format!("{w} × {h}   /   {} {}", count, l[88]));
            change |= u
                .add(Slider::new(&mut self.size, 16..=256).text(&l[24]))
                .changed();
            change |= u
                .add(Slider::new(&mut self.alpha, 0..=255).text(&l[47]))
                .changed();
            u.add(Slider::new(&mut self.zoom, 0.5..=2.).text(&l[49]));
            u.label(&l[48]);
            u.horizontal_wrapped(|u| {
                for (i, cap) in [
                    egui_phosphor::regular::ARROW_LEFT,
                    egui_phosphor::regular::ARROW_UP,
                    egui_phosphor::regular::ARROW_RIGHT,
                    egui_phosphor::regular::ARROW_DOWN,
                ]
                .iter()
                .enumerate()
                {
                    let max = if i % 2 == 0 { w } else { h };
                    let other = self.crop[(i + 2) % 4];
                    change |= u
                        .add(
                            DragValue::new(&mut self.crop[i])
                                .prefix(*cap)
                                .range(0..=max - 1 - other),
                        )
                        .changed();
                }
            });
            if change {
                self.refresh()?;
            }
            if let Some(c) = &mut self.out {
                u.horizontal_wrapped(|u| {
                    for i in 0..2 {
                        u.add(
                            DragValue::new(&mut c.hot[i])
                                .prefix(["X ", "Y "][i])
                                .range(0..=self.size - 1),
                        );
                    }
                });
                u.label(&l[64]);
                if u.button(&l[121]).clicked() {
                    action = 5;
                }
                crate::roles(u, l, role);
                u.horizontal_wrapped(|u| {
                    if u.button(format!("{} CUR", l[26])).clicked() {
                        action = 1
                    }
                    if c.frames.len() > 1 && u.button(format!("{} ANI", l[26])).clicked() {
                        action = 2
                    }
                    if u.button(&l[23]).clicked() {
                        action = 3
                    }
                    if u.button(&l[54]).clicked() {
                        action = 4
                    }
                });
                let u = &mut cols[1];
                let side = (u.available_width() * self.zoom).min(580.);
                ScrollArea::both().max_height(520.).show(u, |u| {
                    let (r, res) =
                        u.allocate_exact_size(Vec2::splat(side), Sense::click_and_drag());
                    for y in 0..16 {
                        for x in 0..16 {
                            let s = side / 16.;
                            u.painter().rect_filled(
                                Rect::from_min_size(
                                    r.min + vec2(x as f32 * s, y as f32 * s),
                                    Vec2::splat(s),
                                ),
                                0.,
                                Color32::from_gray(if (x + y) % 2 == 0 { 242 } else { 221 }),
                            );
                        }
                    }
                    let f = c.frame(u.input(|i| i.time));
                    if self.tex.as_ref().is_none_or(|a| a.0 != f) {
                        self.tex = Some((f, texture(u.ctx(), &c.frames[f])))
                    }
                    u.painter().image(
                        self.tex.as_ref().unwrap().1.id(),
                        r,
                        Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                        Color32::WHITE,
                    );
                    let k = side / self.size as f32;
                    if let Some(p) = res.interact_pointer_pos() {
                        let v = (p - r.min) / k;
                        c.hot = [
                            (v.x as u32).min(self.size - 1),
                            (v.y as u32).min(self.size - 1),
                        ]
                    }
                    let p = r.min + vec2(c.hot[0] as f32 + 0.5, c.hot[1] as f32 + 0.5) * k;
                    u.painter()
                        .circle_stroke(p, 6., Stroke::new(2_f32, Color32::RED));
                    u.painter().circle_filled(p, 2., Color32::RED);
                });
            }
            Ok(())
        })?;
        if let Some(c) = &self.out {
            match action {
                1 | 2 => {
                    let ext = if action == 1 { "cur" } else { "ani" };
                    if let Some(mut p) = rfd::FileDialog::new()
                        .set_file_name(format!("CuteCursor.{ext}"))
                        .save_file()
                    {
                        p.set_extension(ext);
                        let bytes = if action == 1 {
                            cur(&c.frames[c.frame(u.input(|i| i.time))], c.hot)
                        } else {
                            c.encode()
                        };
                        crate::codec::parse(&bytes)?;
                        std::fs::write(p, bytes)?
                    } else {
                        return Ok(0);
                    }
                }
                3 | 5 => {
                    let path = library::install(c)?;
                    let paths = if action == 5 {
                        (0..system::KEYS.len())
                            .map(|r| (r, path.clone()))
                            .collect::<Vec<_>>()
                    } else {
                        vec![(*role, path)]
                    };
                    system::apply("Editor", &paths)?;
                }
                _ => {}
            }
        }
        Ok(action)
    }
}
