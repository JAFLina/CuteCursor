use crate::{
    codec::{Clip, cur},
    library,
    style::*,
    system,
};
use anyhow::Result;
use eframe::egui::*;
#[derive(Clone, Copy, PartialEq)]
struct Edit {
    turns: u8,
    mirror: bool,
    speed: u32,
    reversed: bool,
    size: u32,
    crop: [u32; 4],
    alpha: u8,
    hot: [u32; 2],
}
#[derive(Default)]
pub struct Editor {
    pub source: Option<Clip>,
    pub out: Option<Clip>,
    pub paused: bool,
    undo: Vec<Edit>,
    redo: Vec<Edit>,
    saved: Option<Edit>,
    dragging: bool,
    frame: usize,
    turns: u8,
    mirror: bool,
    speed: u32,
    reversed: bool,
    size: u32,
    crop: [u32; 4],
    alpha: u8,
    zoom: f32,
    tex: Option<(usize, TextureHandle)>,
}
impl Editor {
    fn state(&self) -> Edit {
        Edit {
            turns: self.turns,
            mirror: self.mirror,
            speed: self.speed,
            reversed: self.reversed,
            size: self.size,
            crop: self.crop,
            alpha: self.alpha,
            hot: self.out.as_ref().map_or([0; 2], |c| c.hot),
        }
    }
    fn restore(&mut self, edit: Edit) -> Result<()> {
        self.turns = edit.turns;
        self.mirror = edit.mirror;
        self.speed = edit.speed;
        self.reversed = edit.reversed;
        self.size = edit.size;
        self.crop = edit.crop;
        self.alpha = edit.alpha;
        self.refresh()?;
        self.out.as_mut().unwrap().hot = edit.hot;
        Ok(())
    }
    fn travel(&mut self, redo: bool) -> Result<()> {
        let current = self.state();
        let step = if redo {
            self.redo.pop()
        } else {
            self.undo.pop()
        };
        if let Some(edit) = step {
            if redo {
                self.undo.push(current);
            } else {
                self.redo.push(current);
            }
            self.restore(edit)?;
        }
        Ok(())
    }
    pub fn mark_saved(&mut self) {
        self.saved = Some(self.state());
    }
    pub fn confirm(&self, l: &[String]) -> bool {
        self.source.is_none()
            || self.saved == Some(self.state())
            || rfd::MessageDialog::new()
                .set_title(&l[222])
                .set_description(&l[223])
                .set_buttons(rfd::MessageButtons::YesNo)
                .show()
                == rfd::MessageDialogResult::Yes
    }
    pub fn toolbar(&mut self, u: &mut Ui, l: &[String]) -> Result<()> {
        if self.source.is_none() {
            return Ok(());
        }
        let keys = !u.ctx().wants_keyboard_input();
        for (i, redo) in [false, true].into_iter().enumerate() {
            let available = if redo {
                !self.redo.is_empty()
            } else {
                !self.undo.is_empty()
            };
            let key = if redo { Key::Y } else { Key::Z };
            if u.add_enabled(available, Button::new(&l[220 + i]))
                .on_hover_text(if redo { "Ctrl+Y" } else { "Ctrl+Z" })
                .clicked()
                || (keys && u.input_mut(|input| input.consume_key(Modifiers::CTRL, key)))
            {
                self.travel(redo)?;
            }
        }
        if u.button(&l[222]).clicked() && self.confirm(l) {
            *self = Default::default();
        }
        Ok(())
    }
    pub fn release_texture(&mut self) {
        self.tex = None;
    }
    pub fn load(&mut self, c: Clip) -> Result<()> {
        *self = Default::default();
        self.reset(c)?;
        self.mark_saved();
        Ok(())
    }
    fn reset(&mut self, c: Clip) -> Result<()> {
        self.turns = 0;
        self.mirror = false;
        self.frame = 0;
        self.paused = false;
        self.speed = 100;
        self.reversed = false;
        self.size = c.frames[0].width().max(c.frames[0].height()).clamp(8, 256);
        self.crop = [0; 4];
        self.alpha = 255;
        self.zoom = 1.;
        self.source = Some(c);
        self.out = None;
        self.refresh()
    }
    fn retime(ticks: &mut [u32], speed: u32) {
        for tick in ticks {
            *tick = ((*tick * 100 + speed / 2) / speed).clamp(1, 3600);
        }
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
        let clip = self.out.as_mut().unwrap();
        for im in &mut clip.frames {
            if self.mirror {
                image::imageops::flip_horizontal_in_place(im);
            }
            for _ in 0..self.turns {
                *im = image::imageops::rotate90(im);
            }
        }
        if self.reversed {
            clip.frames.reverse();
            clip.ticks.reverse();
        }
        Self::retime(&mut clip.ticks, self.speed);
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
        let previous = self.state();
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
            if count > 1 {
                u.horizontal_wrapped(|u| {
                    if u.checkbox(&mut self.paused, &l[186]).changed() && self.paused {
                        self.frame = self
                            .out
                            .as_ref()
                            .map_or(0, |c| c.frame(u.input(|i| i.time)));
                    }
                    change |= u.checkbox(&mut self.reversed, &l[184]).changed();
                });
                if u.add(
                    Slider::new(&mut self.speed, 25..=400)
                        .suffix("%")
                        .text(&l[185]),
                )
                .changed()
                    && !change
                    && let Some(c) = &mut self.out
                {
                    c.ticks.clone_from(&self.source.as_ref().unwrap().ticks);
                    if self.reversed {
                        c.ticks.reverse();
                    }
                    Self::retime(&mut c.ticks, self.speed);
                }
                if self.paused {
                    u.add(Slider::new(&mut self.frame, 0..=count - 1).text(&l[187]));
                }
            }
            if u.small_button(&l[188]).clicked() {
                let source = self.source.take().unwrap();
                self.reset(source)?;
                return Ok(());
            }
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
                u.horizontal_wrapped(|u| {
                    if u.button(&l[182]).clicked() {
                        for im in &mut c.frames {
                            image::imageops::flip_horizontal_in_place(im);
                        }
                        c.hot[0] = self.size - 1 - c.hot[0];
                        self.tex = None;
                        self.mirror = !self.mirror;
                        self.turns = (4 - self.turns) % 4;
                    }
                    if u.button(format!("{} 90°", l[183])).clicked() {
                        for im in &mut c.frames {
                            *im = image::imageops::rotate90(im);
                        }
                        c.hot = [self.size - 1 - c.hot[1], c.hot[0]];
                        self.tex = None;
                        self.turns = (self.turns + 1) % 4;
                    }
                    if u.button(format!("{} PNG", l[26])).clicked() {
                        action = 6;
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
                    let f = if self.paused {
                        self.frame
                    } else {
                        c.frame(u.input(|i| i.time))
                    };
                    self.frame = f;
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
        let down = u.input(|i| i.pointer.primary_down());
        if self.state() != previous {
            if !self.dragging {
                if self.undo.len() >= 64 {
                    self.undo.remove(0);
                }
                self.undo.push(previous);
                self.redo.clear();
            }
            self.dragging = down;
        }
        if !down {
            self.dragging = false;
        }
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
                            cur(&c.frames[self.frame], c.hot)
                        } else {
                            c.encode()
                        };
                        crate::codec::parse(&bytes)?;
                        std::fs::write(p, bytes)?
                    } else {
                        return Ok(0);
                    }
                }
                6 => {
                    if let Some(mut path) = rfd::FileDialog::new()
                        .set_file_name("CuteCursor.png")
                        .save_file()
                    {
                        path.set_extension("png");
                        c.frames[self.frame].save(path)?;
                    } else {
                        return Ok(0);
                    }
                }
                3 | 5 => {
                    let path =
                        library::install_bytes(library::native_sizes(c.frames[0].width(), |n| {
                            c.resize(n, [0; 4], 255)
                        })?)?;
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
        if action == 2 || (action == 1 && count == 1) {
            self.mark_saved();
        }
        Ok(action)
    }
}
#[test]
fn edits_survive_refresh() -> Result<()> {
    let mut e = Editor::default();
    let mut c = library::Theme::builtin(42).clip(2, 48)?;
    c.ticks[7] = 12;
    e.load(c)?;
    e.reversed = true;
    e.speed = 200;
    e.mirror = true;
    e.turns = 1;
    e.refresh()?;
    let out = e.out.as_ref().unwrap();
    assert_eq!(out.ticks[0], 6);
    assert_eq!(out.ticks[1], 3);
    let expected = image::imageops::rotate90(&image::imageops::flip_horizontal(
        &e.source.as_ref().unwrap().frames[7],
    ));
    assert_eq!(out.frames[0], expected);
    Ok(())
}
#[test]
fn edit_history() -> Result<()> {
    let mut e = Editor::default();
    e.load(library::Theme::builtin(58).clip(0, 48)?)?;
    let before = e.out.as_ref().unwrap().encode();
    e.undo.push(e.state());
    e.mirror = true;
    e.size = 60;
    e.speed = 120;
    e.refresh()?;
    e.out.as_mut().unwrap().hot = [17, 19];
    let after = e.out.as_ref().unwrap().encode();
    e.travel(false)?;
    assert_eq!(e.out.as_ref().unwrap().encode(), before);
    e.travel(true)?;
    assert_eq!(e.out.as_ref().unwrap().encode(), after);
    Ok(())
}
