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
    frames: VecDeque<(usize, TextureHandle)>,
    runner: chase::Chase,
    thumbs: Vec<Option<TextureHandle>>,
    tab: usize,
    pub(super) section: usize,
    pub(super) details: usize,
    last_change: f64,
    direct_start: Option<f64>,
    action: usize,
    expanded: bool,
    demo: Option<(f64, usize)>,
    trail: crate::studio::Trail,
    sprite: Option<(usize, [u8; 3], u32, TextureHandle)>,
    press: motion::Press,
    markers: Vec<TextureHandle>,
    marker_colors: [[u8; 3]; 8],
}
fn options(u: &mut Ui, v: &mut usize, labels: &[String]) {
    u.horizontal_wrapped(|u| {
        u.spacing_mut().item_spacing.x = 4.;
        u.spacing_mut().button_padding = vec2(8., 6.);
        for (i, label) in labels.iter().enumerate() {
            u.selectable_value(v, i, label);
        }
    });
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
        u.painter()
            .rect_filled(r.expand(3.), 12., Color32::from_white_alpha(105));
        for y in 0..=16 {
            for x in 0..=48 {
                let fx = x as f32 / 48.;
                let fy = y as f32 / 16.;
                mesh.colored_vertex(
                    r.min
                        + vec2(
                            {
                                let dy = (fy - 0.5).abs() * r.height();
                                let inset = 10. - (100. - (dy - 6.).max(0.).powi(2)).max(0.).sqrt();
                                inset + fx * (r.width() - 2. * inset)
                            },
                            fy * r.height(),
                        ),
                    tone(fx, fy),
                );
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
    u.horizontal(|u| {
        u.spacing_mut().item_spacing.x = 4.;
        let d = ((u.available_width() - 44.) / 12.).clamp(10., 21.);
        for hex in [
            0xffc7cf, 0xff91b7, 0xf9bd93, 0xffe6a1, 0xbbe8bd, 0x93dede, 0x9fc6ff, 0xd1b7ff,
            0xf4ddff, 0xffffff, 0x996c5b, 0x48364e,
        ] {
            let v = [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8];
            let (r, res) = u.allocate_exact_size(Vec2::splat(d), Sense::click());
            if res.clicked() {
                *rgb = v;
            }
            u.painter()
                .circle_filled(r.center(), d / 2., Color32::from_rgb(v[0], v[1], v[2]));
            u.painter().circle_stroke(
                r.center(),
                d / 2.,
                Stroke::new(
                    if *rgb == v || res.hovered() {
                        2.
                    } else {
                        0.5_f32
                    },
                    Color32::from_black_alpha(65),
                ),
            );
        }
    });
}
impl Play {
    fn frame_texture(&mut self, c: &Context, p: &Pet, id: usize) -> Result<TextureId> {
        let tex = if let Some((_, tex)) = self.frames.iter().find(|(k, _)| *k == id) {
            tex.id()
        } else {
            let tex = texture(c, &chase::frame(p, id, 144, false)?);
            let handle = tex.id();
            if self.frames.len() >= 12 {
                self.frames.pop_front();
            }
            self.frames.push_back((id, tex));
            handle
        };

        Ok(tex)
    }

    pub(super) fn release_textures(&mut self) {
        self.frames.clear();
        self.thumbs.clear();
        self.markers.clear();
        self.sprite = None;
        self.cached = None;
        self.demo = None;
        self.last_change = 0.;
        self.trail = Default::default();
    }
}
impl App {
    fn enable_pet(&mut self) -> Result<()> {
        let p = self.cfg.pet.clone();
        let persist = self.play.active.as_ref().is_none_or(|a| !p.same_scheme(a));
        self.stop_pet();
        if persist {
            system::apply(
                chase::name(p.animal.unwrap_or(34)),
                &crate::target::scheme(&p, true)?,
            )?;
            self.sys = system::status();
        }
        self.play.run = Some(motion::start(p.clone())?);
        self.play.active = Some(p);
        self.cfg.live = true;
        Ok(())
    }
    pub(super) fn stop_pet(&mut self) {
        self.cfg.bindings.clear();
        self.play.run = None;
        self.play.active = None;
        self.cfg.live = false;
    }
    pub(super) fn choose_pet(&mut self, id: usize, ctx: &Context) {
        self.cursor_tab = false;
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
        let mut restore = false;
        u.horizontal_wrapped(|u| {
            if u.button(&l[118]).clicked() {
                restore = true;
            }
            if self.tray.is_some() && u.button(&l[36]).clicked() {
                self.hide = true;
            }
            if u.button(&l[if self.play.expanded { 191 } else { 190 }])
                .clicked()
            {
                self.play.expanded = !self.play.expanded;
            }
            if let Some(active) = &self.play.active {
                let name = chase::name(active.animal.unwrap_or(34));
                u.label(format!("{} · {} · {}", l[106], name, l[104]));
            }
        });
        if restore {
            self.stop_pet();
            system::defaults()?;
            self.sys = system::status();
            self.note(&c, l[119].clone());
            return Ok(());
        }
        let room = u.available_height();
        let max = (room - 200.).clamp(195., 680.);
        let small = (room * 0.42).clamp(220., 340.).min(max);
        let t = c.animate_bool_with_time(Id::new("expand_preview"), self.play.expanded, 0.28);
        let panel = small + (max - small) * t;
        let p = &mut self.cfg.pet;
        let before = p.clone();
        let title = chase::name(p.animal.unwrap_or(34)).to_owned();
        card(u)
            .show(u, |u| -> Result<()> {
                u.set_width(u.available_width());
                u.columns(2, |cols| -> Result<()> {
                    let u = &mut cols[1];
                    let top = u.cursor().top();
                    options(u, &mut self.play.section, &l[124..128]);
                    u.separator();
                    let section = self.play.section;
                    let height = (panel - (u.cursor().top() - top) - 48.).max(60.);
                    ScrollArea::vertical()
                        .id_salt(("pet-options", section))
                        .auto_shrink([false, false])
                        .max_height(height)
                        .show(u, |u| -> Result<()> {
                            u.spacing_mut().item_spacing.y = 6.;
                            {
                                u.scope(|u| -> Result<()> {
                                    u.spacing_mut().item_spacing.x = 4.;
                                    for idx in 0..8 {
                                        let col = p.targets[idx].color;
                                        if self.play.markers.len() <= idx
                                            || col != self.play.marker_colors[idx]
                                        {
                                            let svg = art::svg(&crate::target::svg(
                                                idx, col, 50., 50., 41.,
                                            ));
                                            let tex =
                                                texture(&c, &art::render(svg.as_bytes(), 64)?);
                                            if idx == self.play.markers.len() {
                                                self.play.markers.push(tex)
                                            } else {
                                                self.play.markers[idx] = tex
                                            }
                                            self.play.marker_colors[idx] = col;
                                        }
                                    }
                                    if section == 3 {
                                        toggle(u, &mut p.look.direct, &l[194]);
                                    }
                                    if section == 3 && !p.look.direct {
                                        u.horizontal_wrapped(|u| {
                                            for idx in 0..8 {
                                                if u.add(
                                                    Button::image((
                                                        self.play.markers[idx].id(),
                                                        Vec2::splat(22.),
                                                    ))
                                                    .min_size(vec2(34., 32.))
                                                    .selected(p.target == idx),
                                                )
                                                .on_hover_text(&l[110 + idx])
                                                .clicked()
                                                {
                                                    p.target = idx;
                                                }
                                            }
                                        });
                                    }
                                    Ok(())
                                })
                                .inner?;
                                if section == 3 && !p.look.direct {
                                    let t = &mut p.targets[p.target];
                                    palette(u, &l[110 + p.target], &mut t.color);
                                    if self.play.marker_colors[p.target] != t.color {
                                        let svg = art::svg(&crate::target::svg(
                                            p.target, t.color, 50., 50., 41.,
                                        ));
                                        self.play.markers[p.target] =
                                            texture(&c, &art::render(svg.as_bytes(), 64)?);
                                        self.play.marker_colors[p.target] = t.color;
                                    }
                                    u.add(
                                        Slider::new(&mut t.size, 8..=40)
                                            .suffix(" px")
                                            .text(&l[120]),
                                    );
                                }
                            }
                            let look = &mut p.look;
                            match section {
                                0 => {
                                    options(u, &mut self.play.details, &l[170..173]);
                                    match self.play.details {
                                        0 => {
                                            palette(u, &l[94], &mut p.fur);
                                            let mut split = look.head.is_some();
                                            if toggle(u, &mut split, &l[192]) {
                                                look.head = split.then_some(p.fur);
                                            }
                                            if let Some(color) = &mut look.head {
                                                palette(u, &l[193], color);
                                            }
                                            palette(u, &l[141], &mut look.accent);
                                            let mut custom = look.eyes.is_some();
                                            if toggle(u, &mut custom, &l[169]) {
                                                look.eyes = custom.then_some([70, 44, 55]);
                                            }
                                            if let Some(color) = &mut look.eyes {
                                                palette(u, &l[142], color);
                                            }
                                        }
                                        1 => {
                                            u.strong(&l[129]);
                                            options(u, &mut look.accessory, &l[130..135]);
                                            u.strong(&l[135]);
                                            options(u, &mut look.pattern, &l[136..140]);
                                            toggle(u, &mut look.scarf, &l[140]);
                                            palette(u, &l[141], &mut look.accent);
                                        }
                                        _ => {
                                            u.horizontal(|u| {
                                                u.label(&l[128]);
                                                u.add(
                                                    TextEdit::singleline(&mut look.name)
                                                        .hint_text(&title)
                                                        .char_limit(24)
                                                        .desired_width(165.),
                                                );
                                            });
                                            palette(u, &l[143], &mut look.line);
                                            u.add(
                                                Slider::new(&mut look.width, 0..=5).text(&l[144]),
                                            );
                                        }
                                    }
                                    u.add(
                                        Slider::new(&mut p.size, 32..=112)
                                            .text(&l[24])
                                            .suffix(" px"),
                                    );
                                }
                                1 => {
                                    toggle(u, &mut look.emotions, &l[178]);

                                    if !look.direct {
                                        options(u, &mut look.gait, &l[145..149]);
                                    }
                                    u.add(
                                        Slider::new(&mut p.speed, 25..=250)
                                            .text(&l[96])
                                            .suffix("%"),
                                    );
                                    if !look.direct {
                                        u.add(
                                            Slider::new(&mut p.offset, 0..=48)
                                                .text(&l[97])
                                                .suffix(" px"),
                                        );
                                        u.add(
                                            Slider::new(&mut look.sleep, 1..=15)
                                                .text(&l[155])
                                                .suffix(format!(" {}", l[173])),
                                        );
                                    }
                                    for (label, value) in
                                        [(&l[149], &mut look.left), (&l[150], &mut look.right)]
                                    {
                                        let old = *value;
                                        let test = u
                                            .horizontal(|u| {
                                                u.strong(label);
                                                u.small_button(&l[168]).clicked()
                                            })
                                            .inner;
                                        options(u, value, &l[151..155]);
                                        u.horizontal_wrapped(|u| {
                                            for i in crate::dancers::PET..crate::dancers::YANA_PET {
                                                u.selectable_value(
                                                    value,
                                                    4 + i - crate::dancers::PET,
                                                    chase::name(i),
                                                );
                                            }
                                        });
                                        if test || (*value != old && *value < 4) {
                                            self.play.direct_start = None;
                                            self.play.demo = Some((now, *value));
                                        }
                                    }
                                }
                                2 if look.direct => {
                                    u.small(&l[195]);
                                }
                                2 => {
                                    u.horizontal_wrapped(|u| {
                                        u.spacing_mut().item_spacing.x = 4.;
                                        for (index, label) in
                                            l[158..165].iter().chain([&l[181]]).enumerate()
                                        {
                                            u.selectable_value(&mut look.effect, index, label);
                                        }
                                    });
                                    palette(u, &l[165], &mut look.tint);
                                    u.add(
                                        Slider::new(&mut look.radius, 6..=28)
                                            .text(&l[24])
                                            .suffix(" px"),
                                    );
                                    u.add(Slider::new(&mut look.count, 2..=18).text(&l[166]));
                                    u.add(
                                        Slider::new(&mut look.opacity, 0..=100)
                                            .text(&l[47])
                                            .suffix("%"),
                                    );
                                }
                                _ => {
                                    u.small(&l[if look.direct { 195 } else { 98 }]);
                                }
                            }
                            if !look.direct {
                                u.separator();
                                u.horizontal_wrapped(|u| {
                                    toggle(u, &mut look.game, &l[156]);
                                    toggle(u, &mut look.eco, &l[157]);
                                });
                                if look.game {
                                    u.small(&l[167]);
                                    u.label(&l[180]);
                                    u.add(
                                        TextEdit::singleline(&mut look.games)
                                            .char_limit(240)
                                            .hint_text("game.exe, ..."),
                                    );
                                }
                            }
                            card(u)
                                .show(u, |u| -> Result<()> {
                                    u.set_width(u.available_width());
                                    u.horizontal_wrapped(|u| -> Result<()> {
                                        u.strong(&l[102]);
                                        if u.button(&l[121]).clicked() {
                                            let files = crate::target::scheme(p, true)?;
                                            self.cfg.bindings.clear();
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
                                            fs::write(
                                                path,
                                                if p.look.direct {
                                                    crate::target::direct_clip(p, p.look.left)?
                                                } else {
                                                    p.clip(p.size, true)?
                                                }
                                                .encode(),
                                            )?;
                                        }
                                        if u.button(&l[3]).clicked() && self.editor.confirm(l) {
                                            self.editor_back = 7;
                                            self.editor.load(if p.look.direct {
                                                crate::target::direct_clip(p, p.look.left)?
                                            } else {
                                                p.clip(p.size, true)?
                                            })?;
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
                            Ok(())
                        })
                        .inner?;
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
                    if before != *p {
                        self.play.last_change = now;
                    }
                    let mut key = p.clone();
                    key.speed = 100;
                    key.size = 64;
                    key.offset = 0;
                    key.look.name.clear();
                    key.look.games.clear();
                    key.look.sound = false;
                    key.look.effect = 0;
                    key.look.tint = [0; 3];
                    key.look.opacity = 0;
                    key.look.count = 2;
                    key.look.radius = 6;
                    if self.play.cached.as_ref() != Some(&key) {
                        if self
                            .play
                            .cached
                            .as_ref()
                            .is_none_or(|v| v.animal != key.animal)
                        {
                            self.play.runner = Default::default();
                        }
                        self.play.frames.clear();
                        self.play.cached = Some(key);
                    }
                    let (rect, res) = u.allocate_exact_size(
                        vec2(u.available_width(), panel),
                        Sense::click_and_drag(),
                    );
                    let bg = if u.visuals().dark_mode {
                        Color32::from_rgb(54, 73, 86)
                    } else {
                        Color32::from_rgba_unmultiplied(183, 231, 227, 180)
                    };
                    u.painter().rect_filled(rect, 18., bg);
                    let painter = u.painter_at(rect);
                    let arena = Rect::from_min_max(rect.min + vec2(0., 42.), rect.max);
                    let display = if p.look.name.trim().is_empty() {
                        &title
                    } else {
                        &p.look.name
                    };
                    painter.text(
                        rect.center_top() + vec2(0., 24.),
                        Align2::CENTER_CENTER,
                        display,
                        FontId::proportional(20.),
                        u.visuals().text_color(),
                    );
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
                    if ((!p.look.direct && section != 0)
                        || res.hovered()
                        || self.play.demo.is_some()
                        || now - self.play.last_change < 0.7)
                        && !system::moving()
                        && !c.input(|i| i.viewport().minimized.unwrap_or(false))
                    {
                        c.request_repaint_after(Duration::from_millis(if p.look.eco {
                            50
                        } else {
                            25
                        }));
                    }
                    let pressed = res.hovered()
                        && c.input(|i| {
                            i.pointer.primary_down()
                                || i.pointer.secondary_down()
                                || i.pointer.any_pressed()
                        });

                    if !pressed && self.play.demo.is_none() {
                        self.play.direct_start = None;
                    }
                    if pressed {
                        self.play.action = if c.input(|i| i.pointer.secondary_down()) {
                            p.look.right
                        } else {
                            p.look.left
                        };
                        self.play.demo = None;
                    }
                    let mut stage = self.play.press.reaction(pressed, self.play.action);
                    if let Some((start, action)) = self.play.demo {
                        let age = now - start;
                        if age < if action >= 4 { 1.0 } else { 0.52 } {
                            stage = Some(if age < 0.09 {
                                0
                            } else if age < 0.4 {
                                1
                            } else {
                                2
                            });
                            self.play.action = action;
                        } else {
                            self.play.demo = None;
                        }
                    }
                    {
                        let t = (if section == 2
                            || now - self.play.last_change < 1.6
                            || c.input(|i| i.pointer.primary_down())
                        {
                            now as f32 % 4.
                        } else {
                            (now as f32 % (5. + p.look.sleep as f32)).min(4.)
                        }) * std::f32::consts::FRAC_PI_2;
                        let target = res.hover_pos().unwrap_or(if section == 0 {
                            arena.center() + vec2(0., p.size as f32 * 0.91)
                        } else {
                            arena.center()
                                + vec2(
                                    t.sin() * arena.width() * 0.32,
                                    t.cos() * arena.height() * 0.26,
                                )
                        });
                        let target = inside(arena, target, p.targets[p.target].size as f32 * 1.55);
                        let mut scaled = p.clone();
                        scaled.size = (p.size as f32 * 1.55)
                            .min(arena.width().min(arena.height()) - 18.)
                            as u32;
                        let dt = c.input(|i| i.stable_dt.min(0.1));
                        let (mut x, mut y, mut id) = self.play.runner.animate(
                            (target.x, target.y),
                            dt,
                            &scaled,
                            stage,
                            self.play.action,
                        );
                        if p.look.direct {
                            x = target.x;
                            y = target.y;
                            id = if pressed || self.play.demo.is_some() {
                                let start = *self.play.direct_start.get_or_insert(now);
                                crate::target::direct_id(
                                    self.play.action,
                                    ((now - start) * 60. / (500 / p.speed) as f64) as usize,
                                )
                            } else {
                                48
                            };
                        }
                        if (section == 0 || p.look.direct) && !res.hovered() && stage.is_none() {
                            id = 48;
                            x = arena.center().x;
                            y = arena.center().y
                                - if p.look.direct {
                                    0.
                                } else {
                                    p.size as f32 * 0.22
                                };
                        }
                        if section == 0 && !res.hovered() {
                            self.play.trail = Default::default();
                        }
                        self.play.trail.tick(p, target.x, target.y, dt);
                        let style = &p.look;
                        if !p.look.direct && style.effect != 0 {
                            if self.play.sprite.as_ref().is_none_or(|(e, t, r, _)| {
                                (*e, *t, *r) != (style.effect, style.tint, style.radius)
                            }) {
                                self.play.sprite = Some((
                                    style.effect,
                                    style.tint,
                                    style.radius,
                                    texture(&c, &style.sprite()?),
                                ));
                            }
                            let tex = self.play.sprite.as_ref().unwrap().3.id();
                            for (x, y, opacity) in self.play.trail.samples(style) {
                                let d = style.radius as f32 * 1.55;
                                painter.image(
                                    tex,
                                    Rect::from_center_size(
                                        inside(arena, pos2(x, y), d),
                                        Vec2::splat(d),
                                    ),
                                    Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                                    Color32::from_white_alpha(opacity),
                                );
                            }
                        }
                        let sz = scaled.size as f32;
                        let center = inside(arena, pos2(x, y), sz);
                        let tex = self.play.frame_texture(&c, p, id)?;
                        painter.image(
                            tex,
                            Rect::from_center_size(center, Vec2::splat(sz)),
                            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                            Color32::WHITE,
                        );
                        if !p.look.direct {
                            painter.image(
                                self.play.markers[p.target].id(),
                                Rect::from_center_size(
                                    target,
                                    Vec2::splat(p.targets[p.target].size as f32 * 1.55),
                                ),
                                Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                                Color32::WHITE,
                            );
                        }
                        if res.hovered() {
                            c.set_cursor_icon(CursorIcon::None)
                        }
                    }
                    Ok(())
                })?;

                Ok(())
            })
            .inner?;
        {
            u.horizontal_wrapped(|u| {
                u.strong(format!("{}  ·  42", l[108]));
                u.selectable_value(&mut self.play.tab, 0, &l[14]);
                u.selectable_value(&mut self.play.tab, 7, &l[189]);
                for g in 1..=6 {
                    u.selectable_value(&mut self.play.tab, g, &l[14 + g]);
                }
            });
            let ids: Vec<_> = [
                41, 36, 35, 37, 38, 39, 40, 34, 2, 13, 18, 27, 29, 31, 20, 19, 30, 0, 1, 3, 4, 5,
                6, 7, 8, 9, 10, 11, 12, 14, 15, 16, 17, 21, 22, 23, 24, 25, 26, 28, 32, 33,
            ]
            .into_iter()
            .filter(|&i| {
                self.play.tab == 0
                    || self.play.tab
                        == if i == crate::dancers::YANA_PET {
                            3
                        } else if i >= crate::dancers::PET {
                            6
                        } else {
                            art::group(if i == 34 { 8 } else { i })
                        } + 1
            })
            .collect();
            self.play.thumbs.resize(crate::dancers::END, None);
            let n = (u.available_width() / 121.).floor().max(3.) as usize;
            let width = (u.available_width() - 10. * (n - 1) as f32) / n as f32;
            ScrollArea::vertical()
                .id_salt(("pets", self.play.tab))
                .auto_shrink([false, false])
                .max_height((u.available_height() - 5.).max(48.))
                .show(u, |u| {
                    for row in ids.chunks(n) {
                        u.horizontal(|u| {
                            for &i in row {
                                let (r, b) =
                                    u.allocate_exact_size(vec2(width, 97.), Sense::click());
                                if !u.is_rect_visible(r) {
                                    continue;
                                }
                                if self.play.thumbs[i].is_none() {
                                    self.play.thumbs[i] =
                                        chase::frame(&Pet::preset(i), 48, 80, false)
                                            .ok()
                                            .map(|img| texture(&c, &img));
                                }
                                let Some(thumb) = self.play.thumbs[i].as_ref() else {
                                    continue;
                                };
                                let selected = p.animal == Some(i);
                                let k = c.animate_bool(b.id, b.hovered());
                                let painter = u.painter();
                                painter.rect_filled(
                                    r,
                                    15.,
                                    stripe(if i == crate::dancers::YANA_PET {
                                        3
                                    } else if i >= crate::dancers::PET {
                                        6
                                    } else {
                                        art::group(if i == 34 { 8 } else { i })
                                    }),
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
                                    thumb.id(),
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
                && !c.wants_keyboard_input()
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
    fn preview_memory() -> Result<()> {
        let ctx = Context::default();
        let mut play = Play::default();
        for i in 0..crate::dancers::END {
            let mut pet = Pet::preset(i);
            pet.look.accessory = i % 5;
            pet.look.effect = i % 7;
            for id in 0..18 {
                play.frame_texture(&ctx, &pet, id)?;
                assert!(play.frames.len() <= 12);
            }
            play.release_textures();
            assert!(play.frames.is_empty());
            let _ = ctx.run(RawInput::default(), |_| {});
        }
        Ok(())
    }
    #[test]
    fn keeps_animal_settings() {
        let mut cfg = Config::default();
        cfg.select_animal(2);
        cfg.pet.look.name = "Моти".into();
        cfg.pet.look.gait = 2;
        cfg.pet.look.effect = 3;
        cfg.pet.look.accessory = 1;
        cfg.pet.target = 1;
        cfg.pet.fur = [1, 2, 3];
        cfg.select_animal(34);
        assert_eq!(cfg.pet.animal, Some(34));
        let mut restored: Config =
            serde_json::from_slice(&serde_json::to_vec(&cfg).unwrap()).unwrap();
        restored.select_animal(2);
        assert_eq!(restored.pet.target, 1);
        assert_eq!(restored.pet.look.name, "Моти");
        assert_eq!(restored.pet.look.gait, 2);
        assert_eq!(restored.pet.look.effect, 3);
        assert_eq!(restored.pet.look.accessory, 1);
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
