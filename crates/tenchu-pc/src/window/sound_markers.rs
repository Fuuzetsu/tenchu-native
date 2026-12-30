use egui::{Color32, FontId, Painter, Pos2, Rect, Stroke, vec2};

pub(super) const CYAN: Color32 = Color32::from_rgb(57, 226, 252);
const INK: Color32 = Color32::from_rgb(6, 21, 29);

pub(super) struct Marker<T> {
    centre: Pos2,
    label: Rect,
    scale: f32,
    trigger: T,
    engaged: bool,
}

impl<T> Marker<T> {
    fn distance(&self, cursor: [f32; 2]) -> Option<f32> {
        let point = Pos2::new(cursor[0] / self.scale, cursor[1] / self.scale);
        let d = point.distance(self.centre);
        (d <= 16. || self.label.contains(point)).then_some(d)
    }
}

pub(super) fn pick<T: Copy>(markers: &[Marker<T>], cursor: [f32; 2]) -> Option<T> {
    markers
        .iter()
        .filter_map(|m| Some((m.distance(cursor)?, m.trigger)))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, cue)| cue)
}

pub(super) fn paint<T>(
    painter: &Painter,
    rect: Rect,
    scale: f32,
    markers: &mut Vec<Marker<T>>,
    points: impl IntoIterator<Item = (Pos2, String, T, bool)>,
) {
    let start = markers.len();
    for (centre, label, trigger, engaged) in points {
        if !rect.contains(centre) {
            continue;
        }
        let text = painter.layout_no_wrap(label, FontId::monospace(12.), CYAN);
        let size = text.size() + vec2(12., 6.);
        let above = centre.y > rect.top() + size.y + 16.;
        let mut top = centre.y + if above { -14. - size.y } else { 14. };
        let left =
            (centre.x - size.x * 0.5).clamp(rect.left(), (rect.right() - size.x).max(rect.left()));
        let mut label = Rect::from_min_size(Pos2::new(left, top), size);
        for _ in 0..4 {
            if !markers.iter().any(|m| m.label.expand(1.).intersects(label)) {
                break;
            }
            top += if above { -size.y - 2. } else { size.y + 2. };
            label = Rect::from_min_size(Pos2::new(left, top), size);
        }
        if rect.contains_rect(label) && !markers.iter().any(|m| m.label.intersects(label)) {
            painter.line_segment([centre, label.center()], Stroke::new(1.0_f32, CYAN));
            painter.rect_filled(label, 3., INK.gamma_multiply(0.94));
            painter.galley(label.min + vec2(6., 3.), text, CYAN);
        } else {
            label = Rect::NOTHING;
        }
        markers.push(Marker {
            centre,
            label,
            scale,
            trigger,
            engaged,
        });
    }
    for m in &markers[start..] {
        let (fill, icon) = if m.engaged { (CYAN, INK) } else { (INK, CYAN) };
        painter.circle(m.centre, 9., fill, Stroke::new(1.5_f32, CYAN));
        painter.add(egui::Shape::convex_polygon(
            vec![
                m.centre + vec2(-2.8, -4.5),
                m.centre + vec2(4.5, 0.),
                m.centre + vec2(-2.8, 4.5),
            ],
            icon,
            Stroke::NONE,
        ));
    }
}
