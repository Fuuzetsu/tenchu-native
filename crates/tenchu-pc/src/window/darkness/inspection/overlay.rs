mod events;
use super::*;
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Stroke, vec2};

struct Overlay {
    painter: Painter,
    rect: Rect,
    matrix: Mat4,
}

impl Overlay {
    fn point(&self, p: Vec3) -> Option<Pos2> {
        let clip = self.matrix * (p * STAGE).extend(1.);
        if clip.w <= 1. || !clip.is_finite() {
            return None;
        }
        let ndc = clip.truncate() / clip.w;
        Some(
            self.rect.center() + vec2(ndc.x * self.rect.width(), -ndc.y * self.rect.height()) * 0.5,
        )
    }

    fn line(&self, a: Vec3, b: Vec3, color: Color32) {
        if let (Some(a), Some(b)) = (self.point(a), self.point(b)) {
            self.painter
                .line_segment([a, b], Stroke::new(1.25_f32, color));
        }
    }

    fn body(&self, actor: Actor, radius: f32, color: Color32) {
        let start = actor.position;
        let top = start + Vec3::Y * actor.height;
        let mut last = Vec3::X * radius;
        for i in 1..=16 {
            let (z, x) = (std::f32::consts::TAU * i as f32 / 16.).sin_cos();
            let p = Vec3::new(x, 0., z) * radius;
            self.line(start + last, start + p, color);
            self.line(top + last, top + p, color);
            if i % 4 == 0 {
                self.line(start + p, top + p, color);
            }
            last = p;
        }
    }

    fn label(&self, a: Actor, color: Color32) {
        if let Some(pos) = self.point(a.position + Vec3::Y * (a.height - 15.)) {
            let text = format!("#{} · {:.0} HP", a.id, a.health);
            let font = FontId::monospace(12.);
            self.painter.text(
                pos + vec2(1., 1.),
                Align2::CENTER_BOTTOM,
                &text,
                font.clone(),
                Color32::BLACK,
            );
            self.painter
                .text(pos, Align2::CENTER_BOTTOM, text, font, color);
        }
    }

    fn sight(&self, a: &tenchu_rfd::Actor, state: &tenchu_rfd::State, stance: u8, color: Color32) {
        let (range, angle) = sight(a, state, stance);
        if range <= 0. {
            return;
        }
        let eye = Vec3::from(a.position) + Vec3::Y * a.height * 0.9;
        let mut previous = eye;
        for i in 0..=24 {
            let theta = a.heading + angle * (i as f32 / 12. - 1.);
            let (x, z) = theta.sin_cos();
            let next = eye - Vec3::new(x, 0., z) * range;
            self.line(previous, next, color);
            previous = next;
        }
        self.line(previous, eye, color);
    }
}

// Horizontal extent before the terrain and body traces in enemy_sight.cpp.
fn sight(a: &tenchu_rfd::Actor, state: &tenchu_rfd::State, stance: u8) -> (f32, f32) {
    let player = state.players[0];
    let flags = match stance {
        1 => 0,
        2 => 2,
        _ => player.state,
    };
    let mut distance = a.sight;
    let mut angle = a.horizontal_fov;
    let mut scale = 1.;
    if state.alert & 8 != 0 {
        scale = 1.1;
        angle *= 1.2;
    } else {
        if flags & 0x820 != 0 {
            distance = 0.;
        } else if flags & 0x200002 != 0 {
            distance *= 2. / 3.;
        } else if flags & 4 != 0 {
            distance *= 0.8;
        } else if flags & 8 != 0 {
            distance *= 0.75;
        }
        if flags & 0x200 != 0 {
            distance *= 0.8;
        }
    }
    if (player.combat | a.combat) & 0x200 != 0 {
        distance *= 0.3;
        scale *= 0.3;
        angle *= 0.3;
    }
    (distance * scale, angle)
}

impl Session {
    pub(in crate::window::darkness) fn inspection_overlay(&self, ctx: &egui::Context) {
        let d = &self.debug;
        if !(d.inspect_actor
            || d.labels
            || d.hitboxes
            || d.sight
            || d.patrols
            || d.events
            || d.show_trail)
        {
            return;
        }
        let Some(view) = self.game.frame().primary_view() else {
            return;
        };
        let screen = ctx.screen_rect();
        let [x, y, w, h] = viewport([screen.width() as u32, screen.height() as u32]);
        let [vx, vy, vw, vh] = view.viewport.map(|v| v as f32);
        let rect = Rect::from_min_size(
            screen.min + vec2(x + w * vx / 640., y + h * vy / 480.),
            vec2(w * vw / 640., h * vh / 480.),
        );
        let painter = ctx
            .layer_painter(egui::LayerId::background())
            .with_clip_rect(rect);
        let overlay = Overlay {
            painter,
            rect,
            matrix: self.camera_matrix().unwrap_or_else(|| view.matrix()),
        };
        if d.events {
            overlay.events(&self.game);
        }
        let mut last = None;
        for &p in &self.inspection.trail {
            if let Some(from) = last
                && p.distance_squared(from) < 500. * 500.
            {
                overlay.line(from, p, Color32::LIGHT_BLUE);
            }
            last = Some(p);
        }
        for a in Scene::actors(&self.game) {
            let npc =
                a.id.checked_sub(2)
                    .and_then(|slot| self.game.actors().iter().find(|n| n.slot as usize == slot));
            let color = if d.selected_actor == a.id {
                Color32::YELLOW
            } else if a.id < 2 {
                Color32::LIGHT_GREEN
            } else if a.health <= 0 {
                Color32::GRAY
            } else if npc.is_some_and(|e| e.alert >= 8) {
                Color32::LIGHT_RED
            } else {
                Color32::LIGHT_BLUE
            };
            if d.hitboxes {
                let radius =
                    npc.map_or_else(|| self.game.state().players[a.id].radius, |e| e.radius);
                overlay.body(a, radius, color);
            }
            if d.labels {
                overlay.label(a, color);
            }
            if let Some(e) = npc {
                if d.sight && a.health > 0 {
                    overlay.sight(e, self.game.state(), d.sight_stance, color);
                }
                if d.patrols {
                    for dest in [e.home, e.target] {
                        if dest[0] != 0. || dest[2] != 0. {
                            overlay.line(a.position, dest.into(), color);
                        }
                    }
                }
            }
            if d.inspect_actor && d.selected_actor == a.id {
                let text = if let Some(e) = npc {
                    format!(
                        "AI {}  Alert {}  Behavior {}\nAction {}.{} +{}  Animation {}\nFlags {:08X}  State {:08X}\nCombat {:08X}",
                        e.id,
                        e.alert,
                        e.behavior,
                        e.action,
                        e.phase,
                        e.frame,
                        e.animation,
                        e.flags,
                        e.state,
                        e.combat
                    )
                } else {
                    let p = self.game.state().players[a.id];
                    format!(
                        "Player {}  Action {}.{} +{}  Animation {}\nState {:08X}  Combat {:08X}",
                        a.id + 1,
                        p.action,
                        p.phase,
                        p.frame,
                        p.animation,
                        p.state,
                        p.combat
                    )
                };
                egui::Area::new("rfd-actor".into())
                    .anchor(Align2::LEFT_TOP, [12., 12.])
                    .interactable(false)
                    .show(ctx, |ui| {
                        egui::Frame::popup(ui.style()).show(ui, |ui| {
                            ui.monospace(format!(
                                "#{}  Model {}  HP {}\nPosition {:.1}  {:.1}  {:.1}\n{text}",
                                a.id, a.kind, a.health, a.position.x, a.position.y, a.position.z
                            ));
                        });
                    });
            }
        }
    }
}
