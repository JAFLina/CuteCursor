use eframe::egui::*;
pub fn theme(ctx: &Context, dark: bool, accent: Color32) {
    let mut v = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    v.panel_fill = if dark {
        Color32::from_rgb(32, 29, 49)
    } else {
        Color32::from_rgb(252, 247, 254)
    };
    v.window_fill = if dark {
        Color32::from_rgb(56, 49, 77)
    } else {
        Color32::WHITE
    };
    v.override_text_color = Some(if dark {
        Color32::from_rgb(250, 237, 251)
    } else {
        Color32::from_rgb(67, 49, 74)
    });
    v.extreme_bg_color = if dark {
        Color32::from_rgb(39, 35, 53)
    } else {
        Color32::from_rgb(248, 242, 247)
    };
    v.selection.bg_fill = accent.gamma_multiply(0.65);
    let soft = if dark {
        Color32::from_rgb(75, 64, 92)
    } else {
        Color32::from_rgb(235, 226, 249)
    };
    for w in [
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
    ] {
        w.corner_radius = 10.into();
        w.bg_stroke = Stroke::NONE;
        w.weak_bg_fill = soft.gamma_multiply(0.78);
    }
    v.widgets.hovered.weak_bg_fill = accent.gamma_multiply(0.55);
    v.widgets.active.weak_bg_fill = accent.gamma_multiply(0.74);
    v.widgets.noninteractive.bg_stroke = Stroke::new(
        1_f32,
        if dark {
            Color32::from_white_alpha(30)
        } else {
            Color32::from_rgba_unmultiplied(104, 67, 133, 33)
        },
    );
    v.widgets.inactive.bg_fill = if dark {
        Color32::from_rgb(91, 75, 113)
    } else {
        Color32::from_rgb(219, 201, 235)
    };
    v.widgets.inactive.fg_stroke = Stroke::new(
        1.5_f32,
        if dark {
            Color32::from_rgb(241, 225, 249)
        } else {
            Color32::from_rgb(91, 70, 111)
        },
    );
    v.window_fill = v.window_fill.gamma_multiply(0.98);
    v.slider_trailing_fill = true;
    v.widgets.hovered.expansion = 1.5;
    v.widgets.active.expansion = -1.;
    v.window_corner_radius = 22.into();
    v.window_stroke = Stroke::NONE;
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = vec2(10., 9.);
        s.spacing.scroll = style::ScrollStyle::thin();
        s.spacing.button_padding = vec2(11., 7.);
        s.spacing.interact_size.y = 30.;
        s.animation_time = 0.18;
        for (ty, sz) in [
            (TextStyle::Heading, 25.),
            (TextStyle::Button, 15.),
            (TextStyle::Body, 15.),
            (TextStyle::Small, 13.),
        ] {
            s.text_styles.insert(ty, FontId::proportional(sz));
        }
    });
}
pub fn card(u: &Ui) -> Frame {
    Frame::new()
        .fill(
            u.visuals()
                .window_fill
                .gamma_multiply(if u.visuals().dark_mode { 0.65 } else { 0.58 }),
        )
        .stroke(Stroke::new(
            1_f32,
            Color32::from_white_alpha(if u.visuals().dark_mode { 30 } else { 205 }),
        ))
        .corner_radius(21)
        .inner_margin(16)
        .shadow(Shadow {
            offset: [0, 4],
            blur: 14,
            spread: 0,
            color: Color32::from_rgba_unmultiplied(72, 40, 107, 14),
        })
}
pub fn button(u: &mut Ui, label: impl Into<String>, a: Color32) -> bool {
    let text = RichText::new(label.into())
        .strong()
        .color(if Rgba::from(a).intensity() > 0.53 {
            Color32::from_rgb(58, 37, 59)
        } else {
            Color32::WHITE
        });
    u.add(
        Button::new(text)
            .fill(a)
            .corner_radius(14)
            .min_size(vec2(72., 36.)),
    )
    .on_hover_cursor(CursorIcon::PointingHand)
    .clicked()
}
pub fn texture(ctx: &Context, im: &image::RgbaImage) -> TextureHandle {
    ctx.load_texture(
        "art",
        ColorImage::from_rgba_unmultiplied(
            [im.width() as usize, im.height() as usize],
            im.as_raw(),
        ),
        TextureOptions::LINEAR,
    )
}
pub fn toggle(u: &mut Ui, b: &mut bool, label: &str) -> bool {
    u.horizontal(|u| {
        let (r, res) = u.allocate_exact_size(vec2(43., 24.), Sense::click());
        let caption = u.add(Label::new(label).sense(Sense::click()));
        let change = res.clicked() || caption.clicked();
        if change {
            *b = !*b
        }
        let t = u.ctx().animate_bool(res.id, *b);
        u.painter().rect_filled(
            r,
            14.,
            if *b {
                Color32::from_rgb(199, 99, 151)
            } else {
                Color32::from_rgb(158, 147, 177)
            },
        );
        u.painter().circle_filled(
            r.left_center() + vec2(12. + 19. * t, 0.),
            9.,
            Color32::WHITE,
        );
        change
    })
    .inner
}
pub fn stripe(i: usize) -> Color32 {
    let [r, g, b] = [
        [255, 219, 232],
        [230, 220, 255],
        [255, 232, 189],
        [204, 239, 221],
        [209, 234, 255],
        [252, 213, 243],
    ][i % 6];
    Color32::from_rgba_unmultiplied(r, g, b, 184)
}
pub fn backdrop(u: &Ui, rect: Rect, accent: Color32) {
    let dark = u.visuals().dark_mode;
    let mut mesh = Mesh::default();
    for (p, c) in [
        (rect.left_top(), accent),
        (rect.right_top(), Color32::from_rgb(185, 163, 254)),
        (rect.left_bottom(), Color32::from_rgb(255, 209, 187)),
        (rect.right_bottom(), Color32::from_rgb(133, 222, 210)),
    ] {
        mesh.colored_vertex(p, c.gamma_multiply(if dark { 0.12 } else { 0.27 }));
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(2, 1, 3);
    u.painter().add(Shape::mesh(mesh));
}
