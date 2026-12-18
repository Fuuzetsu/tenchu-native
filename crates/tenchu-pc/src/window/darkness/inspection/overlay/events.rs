use super::*;

const CURRENT: Color32 = Color32::from_rgb(255, 205, 87);
const OTHER: Color32 = Color32::from_rgb(109, 187, 255);

impl Overlay {
    pub(super) fn events(&self, game: &Game) {
        let Some(event) = game.event_state() else {
            return;
        };
        let player = Vec3::from(game.state().players[0].position);
        let mut labels = std::collections::BTreeMap::new();
        for region in game.event_regions() {
            let color = if region.index == event.index {
                CURRENT
            } else {
                OTHER
            };
            let [left, low, back] = region.bounds.low;
            let [right, high, front] = region.bounds.high;
            // A room can be unbounded vertically. Draw its footprint
            // at player height when there is no upper or lower plane.
            let y = player.y.clamp(low, high);
            let ring = |h| {
                [
                    Vec3::new(left, h, back),
                    Vec3::new(right, h, back),
                    Vec3::new(right, h, front),
                    Vec3::new(left, h, front),
                ]
            };
            let (a, b) = if low.is_finite() && high.is_finite() {
                (low, high)
            } else {
                (y, y)
            };
            let top = ring(a);
            let base = ring(b);
            for i in 0..4 {
                let j = (i + 1) % 4;
                self.line(top[i], top[j], color);
                if a != b {
                    self.line(base[i], base[j], color);
                    self.line(top[i], base[i], color);
                }
            }
            let center = (top[0] + top[2]) * 0.5;
            if let Some(pos) = self.point(center)
                && self.rect.contains(pos)
            {
                let distance = player.distance_squared(center);
                let label = labels.entry(region.index).or_insert((distance, pos, color));
                if distance < label.0 {
                    *label = (distance, pos, color);
                }
            }
        }
        for (index, (_, pos, color)) in labels {
            let label = format!("Scene {}", index + 1);
            let galley = self
                .painter
                .layout_no_wrap(label, FontId::monospace(12.), color);
            let safe = self.rect.shrink2(galley.size() * 0.5 + vec2(5., 5.));
            if !safe.is_positive() {
                continue;
            }
            let dy = if pos.y - 24. < safe.top() { 24. } else { -24. };
            let anchor = safe.clamp(pos + vec2(0., dy));
            self.painter
                .line_segment([pos, anchor], Stroke::new(1.0_f32, color));
            self.painter.circle_filled(pos, 2., color);
            let rect = Rect::from_center_size(anchor, galley.size());
            self.painter
                .rect_filled(rect.expand(3.), 3., Color32::from_black_alpha(195));
            self.painter.galley(rect.min, galley, color);
        }
        self.event_status(event);
    }

    fn event_status(&self, event: tenchu_rfd::EventState) {
        let phase = match event.state {
            1 => "Loading",
            2 if event.requests & 1 != 0 => "Queued",
            2 => "Ready",
            4 => "Starting",
            8 => "Playing",
            16 => "Ending",
            32 => "Complete",
            64 => "Exiting",
            _ => "Waiting",
        };
        let index = (event.index + 1).clamp(1, event.count);
        let mut lines = format!(
            "Scene {index}/{}  ·  {phase}\nRoom {}  ·  Flags {:04X}",
            event.count, event.area, event.flags
        );
        if event.delay >= 0 {
            lines.push_str(&format!("\nDelay {} ticks", event.delay));
        } else if event.state == 8 {
            lines.push_str(&format!("\nFrame {}", event.frame));
        }
        let galley = self
            .painter
            .layout_no_wrap(lines, FontId::monospace(13.), CURRENT);
        let rect =
            Align2::RIGHT_TOP.anchor_size(self.rect.right_top() + vec2(-16., 16.), galley.size());
        self.painter
            .rect_filled(rect.expand(7.), 4., Color32::from_black_alpha(205));
        self.painter.galley(rect.min, galley, CURRENT);
    }
}
