//! Alternate artwork uses the same hit targets and pad bits as Classic.
use super::{Action, Control, Style, Target};
use crate::controls;
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, Vec2, vec2};
use tenchu_core::input;

pub(super) fn paint(
    p: &Painter,
    c: &Control,
    style: Style,
    xbox_game: bool,
    opacity: u8,
    finger: Option<Pos2>,
) {
    let center = c.center;
    let active = finger.is_some();
    let alpha = if active {
        opacity.saturating_add(74)
    } else {
        opacity
    };
    let r = c.radius;
    let dark = Color32::from_black_alpha(alpha - alpha / 3);
    let ink = Color32::from_white_alpha(alpha);
    let rim = Stroke::new(
        (r * 0.04).clamp(0.8, 1.25),
        Color32::from_white_alpha(alpha / 3),
    );
    let stroke = Stroke::new((r * 0.106).max(1.25), ink);
    let point = |x, y| center + vec2(x, y) * r;
    let text = |s, size, color| {
        p.text(
            center,
            Align2::CENTER_CENTER,
            s,
            FontId::proportional(size * r),
            color,
        );
    };
    let line = |a, b| {
        p.line_segment([a, b], stroke);
    };
    let ps = style == Style::PlayStation;
    match c.target {
        Target::Stick(_) => {
            let guide = Stroke::new(1.0_f32, Color32::from_white_alpha(alpha / 4));
            p.circle(
                center,
                r * 0.91,
                Color32::from_black_alpha(alpha / 6),
                guide,
            );
            let delta = finger.unwrap_or(center) - center;
            let thumb = center + delta.normalized() * delta.length().min(r) * 0.62;
            p.circle(thumb, r * 0.36, dark, rim);
            p.circle_filled(thumb, r * 0.29, Color32::from_white_alpha(alpha / 7));
            for dir in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
                let tip = center + dir * r * 0.81;
                let d = dir.rot90() * r * 0.08;
                let base = tip - dir * r * 0.09;
                p.add(Shape::convex_polygon(
                    vec![base - d, tip, base + d],
                    Color32::from_white_alpha(alpha / 2),
                    Stroke::NONE,
                ));
            }
        }
        Target::Action(action) => {
            p.circle(center, r * 0.76, dark, rim);
            match action {
                Action::Settings => {
                    p.circle_stroke(center, r * 0.265, Stroke::new(r * 0.15, ink));
                    for i in 0..8 {
                        let d = Vec2::angled(i as f32 * std::f32::consts::FRAC_PI_4);
                        p.line_segment(
                            [center + d * r * 0.30, center + d * r * 0.455],
                            Stroke::new(r * 0.14, ink),
                        );
                    }
                }
                Action::Pause => {
                    for x in [-0.14, 0.14] {
                        p.rect_filled(
                            Rect::from_center_size(point(x, 0.), vec2(0.14, 0.68) * r),
                            r * 0.035,
                            ink,
                        );
                    }
                }
                Action::Back => {
                    line(point(-0.36, 0.), point(0.38, 0.));
                    for y in [-0.29, 0.29] {
                        line(point(-0.36, 0.), point(-0.06, y));
                    }
                }
                Action::QuickMenu => {
                    for y in [-0.26, 0., 0.26] {
                        line(point(-0.32, y), point(0.32, y));
                    }
                }
                Action::Recenter => {
                    p.circle_stroke(center, r * 0.36, stroke);
                    p.circle_filled(center, r * 0.10, ink);
                }
            }
        }
        Target::Button(controls::BANDAGE) => {
            p.circle(center, r * 0.8, dark, rim);
            for d in [Vec2::X, Vec2::Y] {
                line(center - d * r * 0.35, center + d * r * 0.35);
            }
        }
        Target::Button(button) => match button as u16 {
            b @ (input::CROSS | input::CIRCLE | input::TRIANGLE | input::SQUARE) => {
                let (letter, rgb, ps_rgb) = match b {
                    input::CROSS => ("A", [50, 197, 69], [115, 181, 255]),
                    input::CIRCLE => ("B", [252, 63, 53], [255, 112, 106]),
                    input::SQUARE => ("X", [36, 135, 255], [255, 155, 221]),
                    _ => ("Y", [255, 201, 22], [75, 243, 193]),
                };
                let [red, green, blue] = if ps { ps_rgb } else { rgb };
                let color = Color32::from_rgba_unmultiplied(red, green, blue, alpha);
                p.circle(center, r * 0.86, dark, rim);
                if ps {
                    let pen = Stroke::new(r * 0.115, color);
                    let path = |coords: &[[f32; 2]]| {
                        p.add(Shape::closed_line(
                            coords.iter().map(|&[x, y]| point(x, y)).collect(),
                            pen,
                        ));
                    };
                    match b {
                        input::CROSS => {
                            for y in [-0.35, 0.35] {
                                p.line_segment([point(-0.35, y), point(0.35, -y)], pen);
                            }
                        }
                        input::CIRCLE => {
                            p.circle_stroke(center, r * 0.45, pen);
                        }
                        input::SQUARE => {
                            path(&[[-0.38, -0.38], [0.38, -0.38], [0.38, 0.38], [-0.38, 0.38]])
                        }
                        _ => path(&[[0., -0.49], [0.48, 0.36], [-0.48, 0.36]]),
                    }
                } else {
                    p.circle_filled(center, r * 0.79, color);
                    p.add(Shape::ellipse_filled(
                        point(0., -0.55),
                        vec2(0.36, 0.105) * r,
                        Color32::from_white_alpha(alpha / 6),
                    ));
                    text(
                        letter,
                        1.02,
                        Color32::from_black_alpha(alpha.saturating_add(30)),
                    );
                }
            }
            b @ (input::UP | input::DOWN | input::LEFT | input::RIGHT) => {
                let d = match b {
                    input::UP => -Vec2::Y,
                    input::DOWN => Vec2::Y,
                    input::LEFT => -Vec2::X,
                    _ => Vec2::X,
                };
                let at = |x: f32, y: f32| center + (d.rot90() * x + d * y) * r;
                p.add(Shape::convex_polygon(
                    vec![
                        at(-0.6, 0.68),
                        at(0.6, 0.68),
                        at(0.6, -0.56),
                        at(0., -1.08),
                        at(-0.6, -0.56),
                    ],
                    dark,
                    rim,
                ));
                p.add(Shape::convex_polygon(
                    vec![at(-0.27, -0.06), at(0.27, -0.06), at(0., 0.29)],
                    ink,
                    Stroke::NONE,
                ));
            }
            b @ (input::L1 | input::R1) if xbox_game && !ps => {
                p.circle(
                    center,
                    r * 0.68,
                    if b == input::L1 {
                        ink
                    } else {
                        Color32::from_black_alpha(alpha)
                    },
                    rim,
                );
                p.add(Shape::ellipse_filled(
                    point(0., -0.32),
                    vec2(0.32, 0.12) * r,
                    Color32::from_white_alpha(alpha / 3),
                ));
            }
            b @ (input::START | input::SELECT) => {
                let label = if b == input::START {
                    "Start"
                } else if ps {
                    "Select"
                } else {
                    "Back"
                };
                // Bias the artwork toward the lower edge of the touch area
                // to keep the health count visible on short landscape screens.
                let pos = point(0., 0.45);
                let rect = Rect::from_center_size(pos, vec2(1.65, 0.79) * r);
                p.rect_filled(rect, r * 0.39, dark);
                p.rect_stroke(rect, r * 0.39, rim, egui::StrokeKind::Inside);
                p.text(
                    pos,
                    Align2::CENTER_CENTER,
                    label,
                    FontId::proportional(0.48 * r),
                    ink,
                );
            }
            b => {
                let label = match b {
                    input::L1 if ps => "L1",
                    input::R1 if ps => "R1",
                    input::L2 if ps => "L2",
                    input::R2 if ps => "R2",
                    input::L1 => "LB",
                    input::R1 => "RB",
                    input::L2 => "LT",
                    input::R2 => "RT",
                    controls::WALK if ps => "L3",
                    controls::SHEATHE if ps => "R3",
                    controls::WALK => "LS",
                    controls::SHEATHE => "RS",
                    _ => c.label,
                };
                if matches!(b, controls::WALK | controls::SHEATHE) {
                    p.circle(center, r * 0.68, dark, rim);
                } else {
                    let rect = Rect::from_center_size(center, vec2(1.92, 1.12) * r);
                    p.rect_filled(rect, r * 0.5, dark);
                    p.rect_stroke(rect, r * 0.5, rim, egui::StrokeKind::Inside);
                }
                text(label, 0.64, ink);
            }
        },
    }
}
