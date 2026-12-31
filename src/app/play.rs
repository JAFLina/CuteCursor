use super::*;
use crate::{
    chase,
    motion::{self, Pet, Running},
};
#[derive(Default)]
pub(super) struct Play {
    pub run: Option<Running>,
    pub active: Option<Pet>,
    cached: Option<Pet>,
    frames: Vec<TextureHandle>,
    runner: chase::Chase,
    thumbs: Vec<TextureHandle>,
    tab: usize,
    press: motion::Press,
    toy_travel: motion::Travel,
    last_moved: f64,
    markers: Vec<TextureHandle>,
    marker_colors: [[u8; 3]; 8],
}
fn inside(rect: Rect, point: Pos2, side: f32) -> Pos2 {
    let padding = (side * 0.5 + 8.).min(rect.width().min(rect.height()) * 0.5);
    rect.shrink(padding).clamp(point)
}
fn palette(u: &mut Ui, label: &str, rgb: &mut [u8; 3]) {
    u.horizontal(|u| {
        let [r, g, b] = *rgb;
        let color = Color32::from_rgb(r, g, b);
        let (sw, _) = u.allocate_exact_size(vec2(26., 26.), Sense::hover());
        u.painter().rect_filled(sw, 8., color);
        u.painter().rect_stroke(
            sw,
            8.,
            Stroke::new(1_f32, Color32::from_black_alpha(35)),
            StrokeKind::Inside,
        );
        u.add_sized([64., 26.], Label::new(RichText::new(label).size(13.)));
        let (r, res) = u.allocate_exact_size(
            vec2(u.available_width().max(80.), 32.),
            Sense::click_and_drag(),
        );
        let tone = |x: f32, y: f32| -> Color32 {
            if x > 0.94 {
                return Color32::from_gray(((1. - y) * 255.) as u8);
            }
            eframe::egui::ecolor::Hsva::new(
                x / 0.94,
                (y * 1.6).min(1.),
                ((1. - y) * 2.6).min(1.),
                1.,
            )
            .into()
        };
        let mut mesh = Mesh::default();
        for y in 0..=4 {
            for x in 0..=48 {
                let fx = x as f32 / 48.;
                let fy = y as f32 / 4.;
                mesh.colored_vertex(r.min + vec2(fx * r.width(), fy * r.height()), tone(fx, fy));
                if x > 0 && y > 0 {
                    let k = (y * 49 + x) as u32;
                    mesh.add_triangle(k - 50, k - 49, k);
                    mesh.add_triangle(k - 50, k, k - 1);
                }
            }
        }
        u.painter().add(Shape::mesh(mesh));
        if let Some(pos) = res.interact_pointer_pos() {
            let uv = (r.clamp(pos) - r.min) / r.size();
            let col = tone(uv.x, uv.y);
            *rgb = [col.r(), col.g(), col.b()];
            u.painter()
                .circle_stroke(r.clamp(pos), 5., Stroke::new(2_f32, Color32::WHITE));
        }
        res.on_hover_cursor(CursorIcon::Crosshair);
    });
}
impl App {
    fn enable_pet(&mut self) -> Result<()> {
        let p = self.cfg.pet.clone();
        self.stop_pet();
        self.play.run = Some(motion::start(p.clone())?);
        self.play.active = Some(p);
        self.cfg.live = true;
        Ok(())
    }
    pub(super) fn stop_pet(&mut self) {
        self.play.run = None;
        self.play.active = None;
        self.cfg.live = false;
    }
    pub(super) fn choose_pet(&mut self, id: usize, ctx: &Context) {
        self.cfg.select_animal(id);
        self.play.tab = 0;
        self.page = 7;
        if let Err(e) = self.enable_pet() {
            self.note(ctx, e.to_string());
        }
    }
    pub(super) fn playground(&mut self, u: &mut Ui, l: &[String]) -> Result<()> {
        let a = self.accent();
        let c = u.ctx().clone();
        let now = c.input(|i| i.time);
        let mut pick = None;
        let mut enable = false;
        let p = &mut self.cfg.pet;
        let mut restore = false;
        u.horizontal_wrapped(|u| {
            if u.selectable_label(p.chasing(), &l[104]).clicked() {
                p.toys = false
            }
            for i in 0..3 {
                if u.selectable_label(p.toys && p.kind == i, &l[91 + i])
                    .clicked()
                {
                    p.toys = true;
                    p.kind = i;
                }
            }
            if u.button(&l[118]).clicked() {
                restore = true;
            }
            if let Some(active) = &self.play.active {
                let name = chase::name(active.animal.unwrap_or(34));
                let action = if active.chasing() {
                    104
                } else {
                    91 + active.kind
                };
                u.label(format!("{} · {} · {}", l[106], name, l[action]));
            }
        });
        if restore {
            self.stop_pet();
            system::defaults()?;
            self.note(&c, l[119].clone());
            return Ok(());
        }
        let p = &mut self.cfg.pet;
        let chase_mode = p.chasing();
        let title = chase::name(p.animal.unwrap_or(34)).to_owned();
        card(u)
            .show(u, |u| -> Result<()> {
                u.set_width(u.available_width());
                u.columns(2, |cols| -> Result<()> {
                    let u = &mut cols[1];
                    u.horizontal_wrapped(|u| {
                        u.heading(&title);
                    });
                    u.spacing_mut().item_spacing.y = 6.;
                    if chase_mode {
                        u.horizontal_wrapped(|u| -> Result<()> {
                            u.spacing_mut().item_spacing.x = 4.;
                            for idx in 0..8 {
                                let col = p.targets[idx].color;
                                if self.play.markers.len() <= idx
                                    || col != self.play.marker_colors[idx]
                                {
                                    let svg =
                                        art::svg(&crate::target::svg(idx, col, 50., 50., 41.));
                                    let tex = texture(&c, &art::render(svg.as_bytes(), 64)?);
                                    if idx == self.play.markers.len() {
                                        self.play.markers.push(tex)
                                    } else {
                                        self.play.markers[idx] = tex
                                    }
                                    self.play.marker_colors[idx] = col;
                                }
                                if u.add(
                                    Button::image((self.play.markers[idx].id(), Vec2::splat(22.)))
                                        .min_size(vec2(34., 32.))
                                        .selected(p.target == idx),
                                )
                                .on_hover_text(&l[110 + idx])
                                .clicked()
                                {
                                    p.target = idx;
                                    enable = true;
                                }
                            }
                            Ok(())
                        })
                        .inner?;
                        let t = &mut p.targets[p.target];
                        palette(u, &l[110 + p.target], &mut t.color);
                        if self.play.marker_colors[p.target] != t.color {
                            let svg =
                                art::svg(&crate::target::svg(p.target, t.color, 50., 50., 41.));
                            self.play.markers[p.target] =
                                texture(&c, &art::render(svg.as_bytes(), 64)?);
                            self.play.marker_colors[p.target] = t.color;
                        }
                        u.add(Slider::new(&mut t.size, 8..=40).suffix(" px").text(&l[120]));
                    } else {
                        palette(u, &l[95], &mut p.toy);
                    }
                    palette(u, &l[94], &mut p.fur);
                    u.add(
                        Slider::new(&mut p.size, 32..=112)
                            .text(&l[24])
                            .suffix(" px"),
                    );
                    u.add(Slider::new(&mut p.speed, 25..=250).text(&l[96]).suffix("%"));
                    u.add(
                        Slider::new(&mut p.offset, 0..=48)
                            .text(&l[97])
                            .suffix(" px"),
                    );
                    u.horizontal_wrapped(|u| -> Result<()> {
                        if u.small_button(&l[69]).clicked() {
                            *p = Pet::preset(p.animal.unwrap_or(34));
                        }
                        if self.play.run.is_none() && button(u, &l[100], a) {
                            enable = true;
                        }
                        if self.play.run.is_some() && u.button(&l[101]).clicked() {
                            self.play.run = None;
                            self.play.active = None;
                            self.cfg.live = false
                        }
                        Ok(())
                    })
                    .inner?;
                    let u = &mut cols[0];
                    let mut key = p.clone();
                    key.speed = 100;
                    key.size = 64;
                    key.offset = 0;
                    if self.play.cached.as_ref() != Some(&key) {
                        if self
                            .play
                            .cached
                            .as_ref()
                            .is_none_or(|v| v.animal != key.animal || v.toys != key.toys)
                        {
                            self.play.runner = Default::default();
                        }
                        self.play.frames.clear();
                        self.play.cached = Some(key);
                    }
                    let (rect, res) = u.allocate_exact_size(
                        vec2(u.available_width(), if chase_mode { 319. } else { 257. }),
                        Sense::click_and_drag(),
                    );
                    let bg = if chase_mode {
                        Color32::from_rgb(201, 232, 231)
                    } else {
                        stripe([2, 4, 1][p.kind])
                    };
                    u.painter().rect_filled(rect, 18., bg);
                    let painter = u.painter_at(rect);
                    for (x, y, s) in [
                        (0.12, 0.22, 24.),
                        (0.82, 0.76, 31.),
                        (0.87, 0.18, 13.),
                        (0.23, 0.85, 15.),
                    ] {
                        painter.text(
                            rect.min + vec2(rect.width() * x, rect.height() * y),
                            Align2::CENTER_CENTER,
                            icon::SPARKLE,
                            FontId::proportional(s),
                            Color32::WHITE,
                        );
                    }
                    if !system::moving() && !c.input(|i| i.viewport().minimized.unwrap_or(false)) {
                        c.request_repaint_after(Duration::from_millis(32));
                    }
                    let pressed = res.hovered()
                        && c.input(|i| {
                            i.pointer.primary_down()
                                || i.pointer.secondary_down()
                                || i.pointer.any_pressed()
                        });
                    let stage = self.play.press.tick(pressed);
                    if chase_mode {
                        let t = (now as f32 % 8.).min(4.) * std::f32::consts::FRAC_PI_2;
                        let target = res.hover_pos().unwrap_or(
                            rect.center() + vec2(t.sin() * rect.width() * 0.29, t.cos() * 42.),
                        );
                        let target = inside(rect, target, p.targets[p.target].size as f32 * 1.55);
                        let mut scaled = p.clone();
                        scaled.size = (p.size as f32 * 1.55)
                            .min(rect.width().min(rect.height()) - 24.)
                            as u32;
                        let (x, y, id) = if let Some(s) = stage {
                            self.play.runner.strike((target.x, target.y), &scaled, s)
                        } else {
                            self.play.runner.step(
                                (target.x, target.y),
                                c.input(|i| i.stable_dt.min(0.06)),
                                &scaled,
                            )
                        };
                        let sz = scaled.size as f32;
                        let center = inside(rect, pos2(x, y), sz);
                        if self.play.frames.len() <= id {
                            self.play.frames.resize(id + 1, self.happy.clone())
                        }
                        if self.play.frames[id].id() == self.happy.id() {
                            self.play.frames[id] = texture(
                                &c,
                                &chase::frame(self.play.cached.as_ref().unwrap(), id, 144, false)?,
                            );
                        }
                        painter.image(
                            self.play.frames[id].id(),
                            Rect::from_center_size(center, Vec2::splat(sz)),
                            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                            Color32::WHITE,
                        );
                        painter.image(
                            self.play.markers[p.target].id(),
                            Rect::from_center_size(
                                target,
                                Vec2::splat(p.targets[p.target].size as f32 * 1.55),
                            ),
                            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                            Color32::WHITE,
                        );
                        if res.hovered() {
                            c.set_cursor_icon(CursorIcon::None)
                        }
                    } else {
                        let cycle = now % 8.;
                        let (idx, idle) = if let Some(pos) = res.hover_pos() {
                            if c.input(|i| i.pointer.delta() != Vec2::ZERO) || stage.is_some() {
                                self.play.last_moved = now
                            }
                            (
                                self.play
                                    .toy_travel
                                    .frame(pos.x as i32, pos.y as i32, p.speed),
                                (now - self.play.last_moved) as f32,
                            )
                        } else {
                            self.play.last_moved = now;
                            (
                                (cycle.min(4.) * p.speed as f64 / 5.) as usize % 24,
                                (cycle - 4.) as f32,
                            )
                        };
                        let f = motion::toy_frame(idx, stage, idle);
                        if self.play.frames.len() <= f {
                            self.play.frames.resize(f + 1, self.happy.clone());
                        }
                        if self.play.frames[f].id() == self.happy.id() {
                            let pic = if f >= 27 {
                                chase::frame(p, 50 + f - 27, 144, false)?
                            } else {
                                p.toy_clip(144, false, Some(f))?.frames.remove(0)
                            };
                            self.play.frames[f] = texture(&c, &pic);
                        }
                        painter.image(
                            self.play.frames[f].id(),
                            Rect::from_center_size(
                                rect.center(),
                                Vec2::splat(
                                    (p.size as f32 * 2.35)
                                        .min(rect.width().min(rect.height()) - 24.),
                                ),
                            ),
                            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                            Color32::WHITE,
                        );
                    }
                    Ok(())
                })?;
                u.small(&l[107]);
                Ok(())
            })
            .inner?;
        {
            u.horizontal_wrapped(|u| {
                u.strong(format!("{}  ·  35", l[108]));
                u.selectable_value(&mut self.play.tab, 0, &l[14]);
                for g in 1..=6 {
                    u.selectable_value(&mut self.play.tab, g, &l[14 + g]);
                }
            });
            let ids: Vec<_> = [
                34, 2, 13, 18, 27, 29, 31, 20, 19, 30, 0, 1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 14,
                15, 16, 17, 21, 22, 23, 24, 25, 26, 28, 32, 33,
            ]
            .into_iter()
            .filter(|&i| {
                self.play.tab == 0 || self.play.tab == art::group(if i == 34 { 8 } else { i }) + 1
            })
            .collect();
            if self.play.thumbs.is_empty() {
                for i in 0..=chase::BUNNY {
                    let pet = Pet {
                        animal: Some(i),
                        fur: chase::fur(i),
                        ..Pet::default()
                    };
                    self.play
                        .thumbs
                        .push(texture(&c, &chase::frame(&pet, 48, 96, false)?));
                }
            }
            let n = (u.available_width() / 121.).floor().max(3.) as usize;
            let width = (u.available_width() - 10. * (n - 1) as f32) / n as f32;
            ScrollArea::vertical()
                .id_salt(("pets", self.play.tab))
                .max_height(206.)
                .show(u, |u| {
                    for row in ids.chunks(n) {
                        u.horizontal(|u| {
                            for &i in row {
                                let (r, b) =
                                    u.allocate_exact_size(vec2(width, 97.), Sense::click());
                                let selected = p.animal == Some(i);
                                let k = c.animate_bool(b.id, b.hovered());
                                let painter = u.painter();
                                painter.rect_filled(
                                    r,
                                    15.,
                                    stripe(art::group(if i == 34 { 8 } else { i })),
                                );
                                if selected {
                                    painter.rect_stroke(
                                        r,
                                        15.,
                                        Stroke::new(3_f32, Color32::from_rgb(201, 70, 126)),
                                        StrokeKind::Inside,
                                    );
                                }
                                painter.image(
                                    self.play.thumbs[i].id(),
                                    Rect::from_center_size(
                                        r.center() - vec2(0., 10.),
                                        Vec2::splat(64. + k * 6.),
                                    ),
                                    Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                                    Color32::WHITE,
                                );
                                painter.text(
                                    r.center_bottom() - vec2(0., 15.),
                                    Align2::CENTER_CENTER,
                                    chase::name(i),
                                    FontId::proportional(13.),
                                    Color32::from_rgb(65, 49, 74),
                                );
                                if b.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                                    pick = Some(i);
                                }
                            }
                        });
                    }
                });
        }
        card(u)
            .show(u, |u| -> Result<()> {
                u.set_width(u.available_width());
                u.horizontal_wrapped(|u| -> Result<()> {
                    u.strong(&l[102]);
                    if u.button(&l[121]).clicked() {
                        let files = crate::target::scheme(p, true)?;
                        self.play.run = None;
                        self.play.active = None;
                        self.cfg.live = false;
                        system::apply(&title, &files)?;
                        self.sys = system::status();
                        self.toast = l[52].clone();
                        self.until = now + 3.;
                    }
                    if u.button(format!("{} ANI", l[26])).clicked()
                        && let Some(path) = rfd::FileDialog::new()
                            .add_filter("ANI", &["ani"])
                            .set_file_name(format!("{title}.ani"))
                            .save_file()
                    {
                        ensure!(
                            path.extension()
                                .is_some_and(|x| x.eq_ignore_ascii_case("ani")),
                            ".ani"
                        );
                        fs::write(path, p.clip(p.size, true)?.encode())?;
                    }
                    if u.button(&l[3]).clicked() {
                        self.editor.load(p.clip(p.size, true)?)?;
                        self.role = 0;
                        self.page = 3
                    }
                    Ok(())
                })
                .inner?;
                u.small(&l[103]);
                Ok(())
            })
            .inner?;
        if let Some(i) = pick {
            self.cfg.select_animal(i);
            enable = true;
        }
        if enable
            || self
                .play
                .active
                .as_ref()
                .is_some_and(|active| active != &self.cfg.pet)
                && !c.input(|i| i.pointer.any_down())
        {
            self.enable_pet()?;
        }
        Ok(())
    }
}
impl Config {
    fn select_animal(&mut self, id: usize) {
        if let Some(old) = self.pet.animal {
            self.saved_pets.insert(old, self.pet.clone());
        }
        self.pet = self
            .saved_pets
            .get(&id)
            .filter(|p| p.valid() && p.animal == Some(id))
            .cloned()
            .unwrap_or_else(|| Pet::preset(id));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keeps_animal_settings() {
        let mut cfg = Config::default();
        cfg.select_animal(2);
        cfg.pet.toys = true;
        cfg.pet.kind = 1;
        cfg.pet.fur = [1, 2, 3];
        cfg.select_animal(34);
        assert!(cfg.pet.chasing());
        let mut restored: Config =
            serde_json::from_slice(&serde_json::to_vec(&cfg).unwrap()).unwrap();
        restored.select_animal(2);
        assert!(restored.pet.toys);
        assert_eq!(restored.pet.kind, 1);
        assert_eq!(restored.pet.fur, [1, 2, 3]);
    }
}
#[test]
fn preview_bounds() {
    for width in [245., 422.] {
        let rect = Rect::from_min_size(pos2(44., 125.), vec2(width, 247.));
        for size in [15., 26., 50., 174.] {
            for pt in [
                rect.left_top(),
                rect.left_bottom(),
                rect.right_top(),
                rect.right_bottom(),
                pos2(-500., -200.),
                pos2(1300., 1200.),
            ] {
                let result = Rect::from_center_size(inside(rect, pt, size), Vec2::splat(size));
                assert!(rect.shrink(7.).contains_rect(result));
            }
        }
    }
}
