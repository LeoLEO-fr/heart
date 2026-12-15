use super::*;
use tracing::debug;
pub fn line(ui: &Ui, a: Pos2, b: Pos2, c: Color32) {
    ui.painter().line_segment([a, b], (1., c));
}
pub fn txt(ui: &Ui, p: Pos2, align: Align2, s: impl ToString, size: f32, c: Color32) {
    ui.painter()
        .text(p, align, s, FontId::proportional(size), c);
}
/// Numeric readouts use the monospace face so data reads like an instrument.
pub fn mono(ui: &Ui, p: Pos2, align: Align2, s: impl ToString, size: f32, c: Color32) -> Rect {
    ui.painter().text(p, align, s, FontId::monospace(size), c)
}
pub fn left(ui: &Ui, p: Pos2, s: impl ToString, size: f32, c: Color32) {
    txt(ui, p, Align2::LEFT_CENTER, s, size, c)
}
pub fn box_at(p: Pos2, w: f32, h: f32) -> Rect {
    Rect::from_min_size(p, vec2(w, h))
}
pub fn tile(ui: &Ui, r: Rect, c: Color32) {
    ui.painter().rect_filled(r, palette().radius as f32, c);
}
/// Floating rounded surface with a hairline edge — the soft panels of
/// DESIGN.md §2 that lift off the deep canvas.
pub fn card(ui: &Ui, r: Rect, p: &Palette) {
    ui.painter().rect_filled(r, p.radius as f32, p.panel);
    ui.painter()
        .rect_stroke(r, p.radius as f32, (1., p.edge), StrokeKind::Inside);
}
/// Recessed track behind an iOS-style segmented control. The hairline edge
/// keeps it legible on the light paper theme where surface lifts off panel.
pub fn seg_track(ui: &Ui, r: Rect) {
    let p = palette();
    ui.painter().rect_filled(r, 10., p.surface);
    ui.painter()
        .rect_stroke(r, 10., (1., p.edge), StrokeKind::Inside);
}
pub fn hit(ui: &Ui, r: Rect, id: impl std::hash::Hash) -> Response {
    ui.interact(r, ui.id().with(id), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
}
/// Accent marks active state only, rendered at 20% so the background shows
/// through; hover lifts text weight, not fill. Text buttons are full pills.
pub fn button(ui: &Ui, r: Rect, s: &str, active: bool) -> bool {
    let p = palette();
    let res = hit(ui, r, (s, r.min.x as i32, r.min.y as i32));
    ui.painter().rect_filled(
        r,
        r.height() * 0.5,
        if active {
            p.accent.gamma_multiply(0.2)
        } else if res.hovered() {
            p.edge
        } else {
            p.surface
        },
    );
    txt(
        ui,
        r.center(),
        Align2::CENTER_CENTER,
        s,
        BODY,
        if active {
            p.accent_text
        } else if res.hovered() {
            p.text
        } else {
            p.muted
        },
    );
    res.clicked()
}
pub fn icon(ui: &Ui, c: Pos2, name: &str, color: Color32) {
    let paint = ui.painter();
    let stroke = Stroke::new(1.7_f32, color);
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
        "settings" => {
            paint.circle_stroke(c, 7., stroke);
            paint.circle_stroke(c, 2.5, stroke);
            for i in 0..8 {
                let d = Vec2::angled(i as f32 * std::f32::consts::FRAC_PI_4);
                paint.line_segment([c + d * 7., c + d * 10.], stroke);
            }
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
    let p = palette();
    let (r, res) = ui.allocate_exact_size(vec2(ui.available_width(), 48.), Sense::click_and_drag());
    let res = res.on_hover_cursor(CursorIcon::ResizeHorizontal);
    let bar = r.shrink2(vec2(6., 0.));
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
    left(ui, r.left_top() + vec2(0., 11.), label, BODY, p.text);
    let decimals = if step >= 1. {
        0
    } else if step >= 0.1 {
        1
    } else {
        2
    };
    mono(
        ui,
        r.right_top() + vec2(0., 11.),
        Align2::RIGHT_CENTER,
        number(format!("{:.*} {}", decimals, *value, unit)),
        BODY,
        p.accent_text,
    );
    let t = ((*value - range[0]) / (range[1] - range[0])).clamp(0., 1.);
    let cy = r.bottom() - 13.;
    // Thin rounded track: quiet edge rail, accent fill at 20%, soft knob halo.
    let track = Rect::from_center_size(pos2(bar.center().x, cy), vec2(bar.width(), 4.));
    ui.painter().rect_filled(track, 2., p.edge);
    let knob_x = bar.left() + bar.width() * t;
    if t > 0. {
        ui.painter().rect_filled(
            Rect::from_min_max(pos2(bar.left(), cy - 2.), pos2(knob_x, cy + 2.)),
            2.,
            p.accent.gamma_multiply(0.2),
        );
    }
    let knob = pos2(knob_x, cy);
    if res.hovered() {
        ui.painter()
            .circle_filled(knob, 11., p.accent.gamma_multiply(0.16));
    }
    ui.painter().circle_filled(knob, 7., p.accent);
    ui.painter().circle_filled(knob, 2.6, p.bg);
}
