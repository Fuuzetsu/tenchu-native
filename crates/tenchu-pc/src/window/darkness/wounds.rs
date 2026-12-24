use super::{Session, view::viewport};
use egui::{Color32, FontId, Rect, Shape, Stroke, StrokeKind, vec2};

impl Session {
    pub(super) fn bleeding_hud(&self, ctx: &egui::Context) {
        let state = self.game.state();
        if !self.settings.rfd_bleeding.enabled
            || !self.settings.show_hud
            || self.debug.collision_only
            || state.mission_flags & 1 != 0
        {
            return;
        }
        let screen = ctx.screen_rect();
        let [x, y, w, h] = viewport(
            [screen.width() as u32, screen.height() as u32],
            super::view::widescreen(&self.game, &self.settings),
        );
        let scale = h / 480.;
        let split = state.players[1].maximum > 0.;
        let width = if split { w * 0.5 } else { w };
        for (i, player) in state.players.iter().enumerate() {
            let Some(wound) = self.game.bleeding(i) else {
                continue;
            };
            if player.health < 1. {
                continue;
            }
            let origin = screen.min + vec2(x + width * i as f32, y);
            let bounds = Rect::from_min_size(origin, vec2(width, h));
            let painter = ctx
                .layer_painter(egui::LayerId::background())
                .with_clip_rect(bounds);
            let background = Color32::from_black_alpha(196);
            let center = origin + vec2(31., 453.) * scale;
            let font = FontId::proportional(13. * scale);
            if self.settings.bleeding_details {
                let status = if !wound.active {
                    "No bleeding".into()
                } else if wound.settings.seconds == 0 {
                    "Bleeding until treated".into()
                } else {
                    format!("Bleeding · {} s", wound.remaining.div_ceil(30))
                };
                let text = painter.layout_no_wrap(
                    format!("{status} · {} bandages", wound.bandages),
                    font.clone(),
                    Color32::WHITE,
                );
                let left = center + vec2(if wound.active { 11. } else { -4. }, 0.) * scale;
                let pos = left - vec2(0., text.size().y * 0.5);
                let rect = Rect::from_min_max(
                    center - vec2(11., 12.) * scale,
                    pos + text.size() + vec2(7., 4.) * scale,
                );
                painter.rect_filled(rect, 4. * scale, background);
                painter.galley(pos, text, Color32::WHITE);
            }
            if wound.active {
                let points = [
                    (0., -9.),
                    (5., 0.),
                    (5., 4.),
                    (3., 7.),
                    (-3., 7.),
                    (-5., 4.),
                    (-5., 0.),
                ]
                .map(|(dx, dy)| center + vec2(dx, dy) * scale);
                painter.add(Shape::convex_polygon(
                    points.to_vec(),
                    Color32::from_rgb(214, 30, 32),
                    Stroke::new(scale, Color32::BLACK),
                ));
                painter.circle_filled(center + vec2(-2., 2.) * scale, scale, Color32::WHITE);
            }
            if self.game.bandage_selected(i) {
                let item = if split {
                    vec2(if i == 0 { 288. } else { 272. }, 66.)
                } else {
                    vec2(592., 411.)
                };
                let at = origin + item * scale;
                let panel = Rect::from_center_size(at, vec2(56., 56.) * scale);
                let paper = Color32::from_rgb(249, 224, 173);
                painter.rect(
                    panel,
                    6. * scale,
                    Color32::from_rgb(38, 29, 23),
                    Stroke::new(1.5 * scale, paper),
                    StrokeKind::Inside,
                );
                let cross = at - vec2(0., 7.) * scale;
                for size in [vec2(23., 8.), vec2(8., 23.)] {
                    painter.rect_filled(Rect::from_center_size(cross, size * scale), scale, paper);
                }
                painter.text(
                    at + vec2(0., 14.) * scale,
                    egui::Align2::CENTER_CENTER,
                    format!("×{}", wound.bandages),
                    font,
                    Color32::WHITE,
                );
            }
        }
    }
}
