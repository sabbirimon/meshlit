// SPDX-License-Identifier: Apache-2.0
use crate::room::{Species, SPECIES};
use eframe::egui::{self, Color32, Pos2, Rect, Vec2};

const PORTRAITS: [&[u8]; 12] = [
    include_bytes!("../assets/fox.png"),
    include_bytes!("../assets/frog.png"),
    include_bytes!("../assets/raven.png"),
    include_bytes!("../assets/cat.png"),
    include_bytes!("../assets/otter.png"),
    include_bytes!("../assets/robot.png"),
    include_bytes!("../assets/ghost.png"),
    include_bytes!("../assets/daemon.png"),
    include_bytes!("../assets/stylist.png"),
    include_bytes!("../assets/fighter.png"),
    include_bytes!("../assets/beach.png"),
    include_bytes!("../assets/sari.png"),
];
pub fn fit(texture: &egui::TextureHandle, side: f32) -> Vec2 {
    let dim = texture.size_vec2();
    dim * (side / dim.x.max(dim.y).max(1.))
}
pub fn load(ctx: &egui::Context) -> Vec<egui::TextureHandle> {
    PORTRAITS
        .iter()
        .zip(SPECIES)
        .map(|(bytes, sp)| {
            let image = image::load_from_memory(bytes)
                .expect("packaged companion portrait")
                .to_rgba8();
            // Trim invisible margins in the display texture, leaving original files intact.
            let (mut x0, mut y0) = image.dimensions();
            let (mut x1, mut y1) = (0, 0);
            for (x, y, p) in image.enumerate_pixels() {
                if p[3] > 12 {
                    x0 = x0.min(x);
                    y0 = y0.min(y);
                    x1 = x1.max(x);
                    y1 = y1.max(y);
                }
            }
            let image = if x1 >= x0 && y1 >= y0 {
                image::imageops::crop_imm(&image, x0, y0, x1 - x0 + 1, y1 - y0 + 1).to_image()
            } else {
                image
            };
            ctx.load_texture(
                sp.kind,
                egui::ColorImage::from_rgba_unmultiplied(
                    [image.width() as usize, image.height() as usize],
                    &image,
                ),
                egui::TextureOptions::LINEAR,
            )
        })
        .collect()
}
pub fn backgrounds(ctx: &egui::Context) -> Vec<egui::TextureHandle> {
    let assets: [&[u8]; 6] = [
        include_bytes!("../assets/studio.jpg"),
        include_bytes!("../assets/garden.jpg"),
        include_bytes!("../assets/observatory.jpg"),
        include_bytes!("../assets/rooftop.jpg"),
        include_bytes!("../assets/jazz.jpg"),
        include_bytes!("../assets/cabana.jpg"),
    ];
    assets
        .into_iter()
        .zip(crate::scene::Backdrop::ALL)
        .map(|(data, bg)| {
            let image = image::load_from_memory(data)
                .expect("packaged room background")
                .to_rgb8();
            ctx.load_texture(
                bg.name(),
                egui::ColorImage::from_rgb(
                    [image.width() as usize, image.height() as usize],
                    &image,
                ),
                egui::TextureOptions::LINEAR,
            )
        })
        .collect()
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Move {
    Idle,
    Walk,
    Eat,
    Play,
    Rest,
    Think,
    Arrive,
}
impl Move {
    pub fn label(self) -> &'static str {
        match self {
            Self::Idle => "Ready",
            Self::Walk => "Exploring",
            Self::Eat => "Having a snack",
            Self::Play => "Playing",
            Self::Rest => "Resting",
            Self::Think => "Thinking",
            Self::Arrive => "Saying hello",
        }
    }
}

pub fn paint(
    ui: &mut egui::Ui,
    texture: &egui::TextureHandle,
    background: &egui::TextureHandle,
    species: &Species,
    action: Move,
    motion: bool,
    height: f32,
    elapsed: f32,
) -> egui::Response {
    let [red, green, blue] = species.color;
    let tint = Color32::from_rgb(red, green, blue);
    let (r, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), height),
        egui::Sense::click(),
    );
    let p = ui.painter_at(r);
    let dark = ui.visuals().dark_mode;
    let bg = if dark {
        Color32::from_rgb(31, 42, 55)
    } else {
        Color32::from_rgb(235, 235, 226)
    };
    p.rect_filled(r, 14., bg);
    let aspect = r.width() / r.height();
    let native = background.aspect_ratio();
    let u = (aspect / native).min(1.) / 2.;
    let v = (native / aspect).min(1.) / 2.;
    p.image(
        background.id(),
        r,
        Rect::from_min_max(Pos2::new(0.5 - u, 0.5 - v), Pos2::new(0.5 + u, 0.5 + v)),
        Color32::from_gray(210),
    );
    let size = r.height().min(r.width() * 0.65) * 0.84;
    let floor = r.bottom() - 9.;
    let center = r.center().x;
    let t = if motion { elapsed } else { 0.0 };
    let wave = (t * 4.).sin();
    let amplitude = (r.width() - size).max(0.) * 0.28;
    let (dx, dy, angle) = match action {
        Move::Walk => (
            amplitude * (t * 1.6).sin(),
            -5. * (t * 9.).sin().abs(),
            wave * 0.06,
        ),
        Move::Play if species.kind == "Fighter" => (
            amplitude * 0.6 * (t * 5.).sin().powi(5),
            -4. * (t * 7.).sin().abs(),
            0.13 * (t * 5.).sin(),
        ),
        Move::Play if species.kind == "Photographer" => {
            (amplitude * 0.25 * (t * 2.).sin(), 0., 0.08 * (t * 3.).sin())
        }
        Move::Play if species.kind == "Robot" => (
            amplitude * 0.35 * (t * 2.5).sin(),
            -4. * (t * 5.).sin().abs(),
            (t * 4.).sin().round() * 0.10,
        ),
        Move::Play if species.kind == "Ghost" || species.kind == "Raven" => (
            amplitude * 0.65 * (t * 1.8).sin(),
            -size * 0.09 * (1. + (t * 2.4).sin()),
            wave * 0.08,
        ),
        Move::Play if species.kind == "Stylist" => (
            amplitude * 0.65 * (t * 1.5).sin(),
            -4. * (t * 5.).sin().abs(),
            0.12 * (t * 1.5).cos(),
        ),
        Move::Play => (
            amplitude * 0.62 * (t * 2.7).sin(),
            -size * 0.16 * (t * 4.).sin().abs(),
            wave * 0.12,
        ),
        Move::Eat => (0., 2. * wave.abs(), 0.10 * wave.abs()),
        Move::Rest => (0., 1.2 * (t * 1.5).sin(), -0.12),
        Move::Think => (0., -4. * (t * 2.4).sin().abs(), 0.045 * (t * 2.).sin()),
        Move::Arrive => (0., -8. * (t * 5.).sin().abs(), wave * 0.08),
        Move::Idle => (0., -2. * (t * 1.8).sin(), 0.009 * t.sin()),
    };
    p.circle_filled(
        Pos2::new(center, floor - size * 0.47),
        size * 0.55,
        tint.gamma_multiply(if dark { 0.16 } else { 0.20 }),
    );
    let mut pts = Vec::with_capacity(36);
    for i in 0..36 {
        let a = i as f32 * std::f32::consts::TAU / 36.;
        pts.push(Pos2::new(
            center + dx + a.cos() * size * 0.32,
            floor - 1. + a.sin() * 4.,
        ));
    }
    p.add(egui::Shape::convex_polygon(
        pts,
        Color32::from_black_alpha(48),
        egui::Stroke::NONE,
    ));
    let dim = fit(texture, size);
    let box_ = Rect::from_center_size(Pos2::new(center + dx, floor - dim.y * 0.5 + dy), dim);
    if matches!(action, Move::Think | Move::Arrive) {
        for i in 0..5 {
            let a = t * 0.9 + i as f32 * std::f32::consts::TAU / 5.;
            let c = box_.center() + egui::vec2(a.cos(), a.sin()) * size * 0.5;
            let radius = 1.8 + 0.9 * (a * 2.).sin();
            p.circle_filled(c, radius * 2.8, tint.gamma_multiply(0.18));
            p.circle_filled(c, radius, tint);
        }
    }
    let mut mesh = egui::Mesh::with_texture(texture.id());
    mesh.add_rect_with_uv(
        box_,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
        Color32::WHITE,
    );
    mesh.rotate(egui::emath::Rot2::from_angle(angle), box_.center());
    p.add(mesh);
    let prop = Pos2::new(
        (center + dx + size * 0.42).min(r.right() - 15.),
        floor - size * 0.25,
    );
    match action {
        Move::Play if species.kind == "Photographer" => {
            // A viewfinder tracks the subject. The shutter closes gently once per cycle.
            let c = prop - egui::vec2(0., size * 0.32);
            let side = 8. + 3. * (t * 2.).sin();
            let stroke = egui::Stroke::new(1.7_f32, tint);
            p.rect_stroke(
                Rect::from_center_size(c, Vec2::splat(side * 2.)),
                3.,
                stroke,
                egui::StrokeKind::Inside,
            );
            p.circle_stroke(c, 3., stroke);
        }
        Move::Play if species.kind == "Fighter" => {
            for n in 0..3 {
                let off = n as f32 * 5.;
                let y = prop.y - size * 0.33 + off;
                p.line_segment(
                    [
                        Pos2::new(prop.x, y),
                        Pos2::new(prop.x + 6. + wave.abs() * 10., y - 1.),
                    ],
                    egui::Stroke::new(1.5_f32, tint),
                );
            }
        }
        Move::Play
            if species.kind == "Ghost" || species.kind == "Daemon" || species.kind == "Stylist" =>
        {
            for n in 0..5 {
                let phase = t * 1.8 + n as f32 * 1.26;
                let c = box_.center()
                    + egui::vec2(phase.cos() * size * 0.55, phase.sin() * size * 0.34);
                p.circle_filled(c, 2. + phase.cos().abs() * 2., tint);
            }
        }
        Move::Play => {
            let ball = prop - egui::vec2(0., (t * 4.).cos().abs() * size * 0.32);
            p.circle_filled(ball, 7., tint);
            p.circle_filled(ball - egui::vec2(2., 2.), 2., Color32::WHITE);
        }
        Move::Eat => {
            p.circle_filled(prop, 7., Color32::from_rgb(246, 170, 88));
        }
        Move::Rest | Move::Think => {
            p.text(
                prop - egui::vec2(0., size * 0.45),
                egui::Align2::CENTER_CENTER,
                if action == Move::Rest {
                    "z Z"
                } else {
                    "• • •"
                },
                egui::FontId::proportional(17.),
                if dark {
                    Color32::WHITE
                } else {
                    Color32::DARK_GRAY
                },
            );
        }
        _ => {}
    }
    if motion && ui.is_rect_visible(r) {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(
                if action == Move::Idle || action == Move::Rest {
                    80
                } else {
                    32
                },
            ));
    }
    response.on_hover_text("Take a walk")
}

pub fn outfit(
    ctx: &egui::Context,
    index: usize,
    look: crate::wardrobe::Look,
) -> egui::TextureHandle {
    let bases: [&[u8]; 4] = [
        include_bytes!("../assets/look-stylist.png"),
        include_bytes!("../assets/look-fighter.png"),
        include_bytes!("../assets/look-athlete.png"),
        include_bytes!("../assets/look-photographer.png"),
    ];
    let layers: [&[u8]; 5] = [
        include_bytes!("../assets/look-top.png"),
        include_bytes!("../assets/look-bottom.png"),
        include_bytes!("../assets/look-jacket.png"),
        include_bytes!("../assets/look-necklace.png"),
        include_bytes!("../assets/look-tattoo.png"),
    ];
    let mut image = image::load_from_memory(bases[index]).unwrap().to_rgba8();
    for (piece, bytes) in crate::wardrobe::PIECES.iter().zip(layers) {
        if look.get(piece) {
            image::imageops::overlay(
                &mut image,
                &image::load_from_memory(bytes).unwrap().to_rgba8(),
                0,
                0,
            );
        }
    }
    ctx.load_texture(
        "wardrobe",
        egui::ColorImage::from_rgba_unmultiplied(
            [image.width() as usize, image.height() as usize],
            &image,
        ),
        egui::TextureOptions::LINEAR,
    )
}
