use super::*;
use tracing::debug;
pub fn line(ui: &Ui, a: Pos2, b: Pos2, c: Color32) {
    ui.painter().line_segment([a, b], (1., c));
}
pub fn txt(ui: &Ui, p: Pos2, align: Align2, s: impl ToString, size: f32, c: Color32) {
    ui.painter()
        .text(p, align, s, FontId::proportional(size), c);
}
pub fn left(ui: &Ui, p: Pos2, s: impl ToString, size: f32, c: Color32) {
    txt(ui, p, Align2::LEFT_CENTER, s, size, c)
}
pub fn right(ui: &Ui, p: Pos2, s: impl ToString, size: f32, c: Color32) {
    txt(ui, p, Align2::RIGHT_CENTER, s, size, c)
}
pub fn box_at(p: Pos2, w: f32, h: f32) -> Rect {
    Rect::from_min_size(p, vec2(w, h))
}
pub fn tile(ui: &Ui, r: Rect, c: Color32) {
    let fill = if c == BG || c == TILE {
        c.gamma_multiply(0.78)
    } else {
        c
    };
    ui.painter().rect_filled(r, 9, fill);
}
pub fn hit(ui: &Ui, r: Rect, id: impl std::hash::Hash) -> Response {
    ui.interact(r, ui.id().with(id), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
}
// CSS pixels correspond to egui points. Round normalized alpha to 8 bits.
const RADIUS: u8 = 20;
const GLASS_SHADOW: Shadow = Shadow {
    offset: [0, 8],
    blur: 32,
    spread: 0,
    color: Color32::from_black_alpha(15),
};

pub fn glass_fill(r: Rect) -> Shape {
    Shape::rect_filled(r, RADIUS, Color32::from_rgba_unmultiplied(23, 28, 40, 82))
}
pub fn glass_shadow(r: Rect) -> Shape {
    GLASS_SHADOW.as_shape(r, RADIUS).into()
}
pub fn glass(r: Rect) -> Shape {
    // A fully transparent 1px border has no visible stroke.
    Shape::Vec(vec![glass_shadow(r), glass_fill(r)])
}

// Soft light behind the glass, independent of the camera and simulation.
fn backdrop_color(uv: Vec2) -> Color32 {
    let glow = |x, y| (-((uv - vec2(x, y)) * vec2(4., 3.)).length_sq()).exp();
    BG.lerp_to_gamma(Color32::from_rgb(24, 83, 93), glow(0.78, 0.02))
        .lerp_to_gamma(Color32::from_rgb(61, 60, 104), glow(1., 0.67))
        .lerp_to_gamma(Color32::from_rgb(26, 61, 84), glow(0.14, 1.))
}
pub fn backdrop(ui: &Ui, r: Rect) {
    let mut mesh = Mesh::default();
    const N: u32 = 24;
    for y in 0..=N {
        for x in 0..=N {
            let uv = vec2(x as f32, y as f32) / N as f32;
            mesh.colored_vertex(r.min + uv * r.size(), backdrop_color(uv));
            if x > 0 && y > 0 {
                let k = y * (N + 1) + x;
                mesh.add_triangle(k - N - 2, k - N - 1, k);
                mesh.add_triangle(k - N - 2, k, k - 1);
            }
        }
    }
    ui.painter().add(mesh);
}
pub fn viewport_glass(ui: &Ui, r: Rect) {
    // The scene shader composites the glass background before drawing anatomy.
    // Hide the square GPU callback corners without changing picking or projection.
    let canvas = ui.ctx().screen_rect();
    for corner in [
        r.left_top(),
        r.right_top(),
        r.left_bottom(),
        r.right_bottom(),
    ] {
        let color = backdrop_color((corner - canvas.min) / canvas.size());
        let clip = Rect::from_center_size(corner, Vec2::splat(46.));
        ui.painter().with_clip_rect(clip).rect_stroke(
            r.expand(12.),
            RADIUS + 12,
            (24., color),
            StrokeKind::Middle,
        );
    }
}
pub fn control(ui: &Ui, r: Rect, response: &Response, active: bool) -> Color32 {
    let hover =
        ui.ctx()
            .animate_bool_with_time(response.id.with("hover"), response.hovered(), 0.10);
    let idle = if active {
        ACTIVE
    } else {
        BG.gamma_multiply(0.78)
    };
    ui.painter()
        .rect_filled(r, 8, idle.lerp_to_gamma(EDGE, hover));
    let border = if response.has_focus() {
        TEAL
    } else if active {
        TEAL.gamma_multiply(0.45)
    } else {
        WHITE.gamma_multiply(0.10)
    };
    ui.painter()
        .rect_stroke(r, 8, (1., border), StrokeKind::Inside);
    if active {
        TEAL
    } else {
        SUB.lerp_to_gamma(WHITE, hover)
    }
}
pub fn button(ui: &Ui, r: Rect, s: &str, active: bool) -> bool {
    let res = hit(ui, r, (s, r.min.x as i32, r.min.y as i32));
    let ink = control(ui, r, &res, active);
    txt(ui, r.center(), Align2::CENTER_CENTER, s, 13., ink);
    res.clicked()
}
pub fn icon(ui: &Ui, c: Pos2, name: &str, color: Color32) {
    let paint = ui.painter();
    let stroke = Stroke::new(1.6_f32, color);
    let path = |pts: &[(f32, f32)]| {
        paint.add(Shape::line(
            pts.iter().map(|(x, y)| c + vec2(*x, *y)).collect(),
            stroke,
        ));
    };
    match name {
        "pulse" => path(&[
            (-12., 0.),
            (-6., 0.),
            (-3., -8.),
            (2., 9.),
            (5., -3.),
            (7., 0.),
            (12., 0.),
        ]),
        "pause" => {
            for x in [-3., 3.] {
                paint.rect_filled(
                    Rect::from_center_size(c + vec2(x, 0.), vec2(3., 13.)),
                    1,
                    color,
                );
            }
        }
        "play" => {
            paint.add(Shape::convex_polygon(
                vec![c + vec2(-4., -7.), c + vec2(7., 0.), c + vec2(-4., 7.)],
                color,
                Stroke::NONE,
            ));
        }
        "reset" => {
            paint.add(Shape::line(
                (0..32)
                    .map(|k| c + Vec2::angled(k as f32 * 0.17 - 2.45) * 7.)
                    .collect(),
                stroke,
            ));
            path(&[(-6., -10.), (-6., -4.), (0., -4.)]);
        }
        "full" => {
            for x in [-1., 1.] {
                for y in [-1., 1.] {
                    path(&[(x * 3., y * 8.), (x * 8., y * 8.), (x * 8., y * 3.)]);
                }
            }
        }
        "target" => {
            paint.circle_stroke(c, 6., stroke);
            paint.circle_filled(c, 1.8, color);
            for i in 0..4 {
                let d = Vec2::angled(i as f32 * std::f32::consts::FRAC_PI_2);
                paint.line_segment([c + d * 6., c + d * 10.], stroke);
            }
        }
        "plus" => {
            path(&[(-7., 0.), (7., 0.)]);
            path(&[(0., -7.), (0., 7.)]);
        }
        "minus" => path(&[(-7., 0.), (7., 0.)]),
        "labels" => {
            path(&[
                (-8., -6.),
                (8., -6.),
                (8., 4.),
                (-1., 4.),
                (-6., 8.),
                (-6., 4.),
                (-8., 4.),
                (-8., -6.),
            ]);
            path(&[(-4., -1.), (4., -1.)]);
        }
        "heart" => path(&[
            (0., 7.),
            (-8., -1.),
            (-8., -5.),
            (-5., -7.),
            (-2., -7.),
            (0., -4.),
            (2., -7.),
            (5., -7.),
            (8., -5.),
            (8., -1.),
            (0., 7.),
        ]),
        "cells" => {
            for (x, y, r) in [(-4., -3., 5.), (5., 3., 4.), (5., -6., 1.5), (-5., 6., 2.)] {
                paint.circle_stroke(c + vec2(x, y), r, stroke);
            }
        }
        "body" => {
            paint.circle_stroke(c + vec2(0., -6.), 2.6, stroke);
            path(&[(-8., -2.), (8., -2.)]);
            path(&[(0., -2.), (0., 2.)]);
            path(&[(-4., 9.), (0., 2.), (4., 9.)]);
        }
        "sliders" => {
            for (y, x) in [(-6., 3.), (0., -3.), (6., 1.)] {
                path(&[(-8., y), (8., y)]);
                paint.circle_filled(c + vec2(x, y), 2.6, color);
            }
        }
        _ => (),
    }
}
pub fn slider(ui: &mut Ui, label: &str, value: &mut f32, range: [f32; 2], step: f32, unit: &str) {
    let (r, res) = ui.allocate_exact_size(vec2(ui.available_width(), 45.), Sense::click_and_drag());
    let res = res.on_hover_cursor(CursorIcon::ResizeHorizontal);
    let bar = r.shrink2(vec2(5., 0.));
    if let Some(p) = res.interact_pointer_pos() {
        let next = ((lerp(
            range[0]..=range[1],
            ((p.x - bar.left()) / bar.width()).clamp(0., 1.),
        ) / step)
            .round()
            * step)
            .clamp(range[0], range[1]);
        if next != *value {
            debug!(%label, value = next, unit, "parameter changed");
            *value = next;
        }
    }

    let decimals = if step >= 1. {
        0
    } else if step >= 0.1 {
        1
    } else {
        2
    };
    let value_text = number(format!("{:.*} {}", decimals, *value, unit));
    let width = ui
        .painter()
        .layout_no_wrap(value_text.clone(), FontId::proportional(13.), TEAL)
        .size()
        .x;
    let badge = box_at(r.right_top() - vec2(width + 14., 0.), width + 14., 22.);
    tile(ui, badge, ACTIVE);
    txt(
        ui,
        badge.center(),
        Align2::CENTER_CENTER,
        value_text,
        13.,
        TEAL,
    );
    let label_width = ui
        .painter()
        .layout_no_wrap(label.into(), FontId::proportional(14.), WHITE)
        .size()
        .x;
    left(
        ui,
        r.left_top() + vec2(0., 11.),
        label,
        14. * ((badge.left() - r.left() - 5.) / label_width).min(1.),
        WHITE,
    );
    let t = ((*value - range[0]) / (range[1] - range[0])).clamp(0., 1.);
    let start = bar.left_top() + vec2(0., 35.);
    let end = start + vec2(bar.width(), 0.);
    let knob = start.lerp(end, t);
    ui.painter().line_segment([start, end], (3., EDGE));
    ui.painter().line_segment([start, knob], (3., TEAL));
    if res.hovered() || res.dragged() {
        ui.painter()
            .circle_filled(knob, 10., TEAL.gamma_multiply(0.2));
    }
    ui.painter().circle_filled(knob, 6., TEAL);
    ui.painter().circle_filled(knob, 2.4, BG);
}
