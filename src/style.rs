use eframe::egui::*;
pub fn theme(ctx: &Context, dark: bool, accent: Color32) {
    let mut v = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    v.panel_fill = if dark {
        Color32::from_rgb(35, 32, 48)
    } else {
        Color32::from_rgb(255, 246, 249)
    };
    v.window_fill = if dark {
        Color32::from_rgb(50, 45, 65)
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
        Color32::from_rgb(247, 237, 249)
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
    v.widgets.hovered.weak_bg_fill = accent;
    v.widgets.hovered.expansion = 1.5;
    v.widgets.active.expansion = -1.;
    v.window_corner_radius = 22.into();
    v.window_stroke = Stroke::NONE;
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = vec2(10., 10.);
        s.spacing.button_padding = vec2(12., 8.);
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
        .fill(u.visuals().window_fill.gamma_multiply(0.72))
        .stroke(Stroke::new(1_f32, Color32::from_white_alpha(122)))
        .corner_radius(20)
        .inner_margin(16)
        .shadow(Shadow {
            offset: [0, 4],
            blur: 14,
            spread: 0,
            color: Color32::from_black_alpha(13),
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
        let change = res.clicked() || u.add(Label::new(label).sense(Sense::click())).clicked();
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
                Color32::from_gray(154)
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
    Color32::from_rgb(r, g, b)
}
