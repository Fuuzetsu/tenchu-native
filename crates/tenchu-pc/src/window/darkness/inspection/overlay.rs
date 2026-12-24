mod events;
pub(super) mod sounds;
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

    fn sight(&self, actor: &tenchu_rfd::Actor, session: &Session, color: Color32) {
        use std::f32::consts::PI;
        use tenchu_rfd::{SightField, SightResult};
        let debug = &session.debug;
        let state = session.game.state();
        let stance = match debug.sight_stance {
            1 => Some(0),
            2 => Some(2),
            _ => None,
        };
        let last = session.game.sighting(actor.slot);
        let (eye, yaw) = if let Some(check) = last {
            (Vec3::from(check.eye), check.heading())
        } else {
            (
                Vec3::from(actor.position) + Vec3::Y * actor.height * 0.9,
                actor.heading,
            )
        };
        let extent = |distance| match last {
            Some(check) => check.field(stance, distance),
            None => actor.field(state, stance.unwrap_or(state.players[0].state), distance),
        };
        let far = extent(SightField::NEAR);
        let near = extent(0.);
        let range = far.range;
        let point = |angle: f32, r: f32| {
            let (x, z) = (yaw + angle).sin_cos();
            eye - Vec3::new(x, 0., z) * r
        };
        let arc = |radius: f32, start: f32, end: f32| {
            let steps = ((end - start).abs() * 10.).ceil() as usize;
            let mut prev = point(start, radius);
            for i in 1..=steps {
                let next = point(start + (end - start) * (i as f32 / steps as f32), radius);
                self.line(prev, next, color);
                prev = next;
            }
        };
        if range > 0. {
            let mid = range.min(SightField::NEAR);
            let inner = near.horizontal.min(PI);
            let outer = if range <= SightField::NEAR {
                inner
            } else {
                far.horizontal.min(PI)
            };
            arc(range, -outer, outer);
            for sign in [-1., 1.] {
                if inner < PI {
                    self.line(eye, point(inner * sign, mid), color);
                }
                if range > mid {
                    arc(mid, outer * sign, inner * sign);
                    if outer < PI {
                        self.line(point(outer * sign, mid), point(outer * sign, range), color);
                    }
                }
            }
        }
        if debug.selected_actor == actor.slot as usize + 2
            && stance.is_none()
            && let Some(check) = last
        {
            let color = match check.result {
                SightResult::Visible => Color32::LIGHT_GREEN,
                SightResult::Terrain | SightResult::Object => Color32::LIGHT_RED,
                _ => Color32::GRAY,
            };
            let end = Vec3::from(check.impact.unwrap_or(check.target));
            self.line(eye, end, color);
            if let Some(p) = self.point(end) {
                self.painter.circle_filled(p, 3., color);
            }
        }
    }
}

fn animation(id: i32, clock: Option<tenchu_rfd::AnimationClock>) -> String {
    let Some(clock) = clock else {
        return format!("Animation {id}");
    };
    let bank = if clock.shared { "  Shared" } else { "" };
    let status = match (clock.blending, clock.ended) {
        (true, true) => "  Blending  Ended",
        (true, false) => "  Blending",
        (false, true) => "  Ended",
        _ => "",
    };
    format!(
        "Animation {id}{bank}{status}\nFrame {}  Event index {}",
        clock.frame, clock.event_index
    )
}

fn report(sight: tenchu_rfd::Sighting) -> String {
    use tenchu_rfd::SightResult::*;
    let reason = match sight.result {
        Visible => "visible",
        Defeated => "defeated",
        Concealed => "concealed",
        Range => "out of range",
        Horizontal => "outside horizontal angle",
        Vertical => "outside vertical angle",
        Terrain => "blocked by terrain",
        Object => "blocked by object",
    };
    let field = sight.field(None, sight.distance);
    format!(
        "\nLast check  {reason}\nDistance {:.0}  Range {:.0}",
        sight.distance, field.range
    )
}

impl Session {
    pub(in crate::window::darkness) fn inspection_overlay(&mut self, ctx: &egui::Context) {
        self.inspection.markers.clear();
        let d = &self.debug;
        let settings = self.settings.rendering();
        let light = &settings.graphics.lighting;
        if !(light.markers
            || d.inspect_actor
            || d.labels
            || d.hitboxes
            || d.sight
            || d.patrols
            || d.sound_triggers
            || d.events
            || d.show_trail)
        {
            return;
        }
        let Some(view) = self.game.frame().primary_view() else {
            return;
        };
        let screen = ctx.screen_rect();
        let [x, y, w, h] = viewport(
            [screen.width() as u32, screen.height() as u32],
            widescreen(&self.game, &self.settings),
        );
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
            matrix: aspect(
                self.camera_matrix().unwrap_or_else(|| view.matrix()),
                widescreen(&self.game, &self.settings),
            ),
        };
        if light.markers {
            let lights = super::super::lighting::markers(&self.game, d, light);
            for (i, source) in lights.iter().enumerate() {
                let Some(pos) =
                    overlay.point(source.light.position / crate::renderer::darkness::UNITS)
                else {
                    continue;
                };
                let shadow = light.enabled && light.shadows && i < usize::from(light.shadow_count);
                let color = if shadow {
                    Color32::GOLD
                } else {
                    Color32::LIGHT_YELLOW
                };
                let p = pos + vec2(0., -7.);
                let name = if shadow {
                    format!("{} · shadow", source.name)
                } else {
                    source.name.clone()
                };
                let font = FontId::monospace(12.);
                overlay
                    .painter
                    .circle(pos, 4., color, Stroke::new(1.0f32, Color32::BLACK));
                overlay.painter.text(
                    p + vec2(1., 1.),
                    Align2::CENTER_BOTTOM,
                    &name,
                    font.clone(),
                    Color32::BLACK,
                );
                overlay
                    .painter
                    .text(p, Align2::CENTER_BOTTOM, name, font, color);
            }
        }
        if d.events {
            overlay.events(&self.game);
        }
        if d.sound_triggers {
            overlay.sounds(
                &self.game,
                &mut self.inspection.markers,
                ctx.pixels_per_point(),
            );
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
                    overlay.sight(e, self, color);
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
                    let mut text = format!(
                        "AI {}  Alert {}  Behavior {}\nAction {}.{}  Timer {}\n{}\nFlags {:08X}  State {:08X}\nCombat {:08X}{}",
                        e.id,
                        e.alert,
                        e.behavior,
                        e.action,
                        e.phase,
                        e.frame,
                        animation(e.animation, self.game.actor_animation(e.slot)),
                        e.flags,
                        e.state,
                        e.combat,
                        self.game.sighting(e.slot).map(report).unwrap_or_default()
                    );
                    if let Some((count, bonus)) = self.game.detections(e.slot) {
                        text.push_str(&format!("\nDetections {count}  Damage +{bonus}%"));
                    }
                    text
                } else {
                    let p = self.game.state().players[a.id];
                    format!(
                        "Player {}  Action {}.{}  Timer {}\n{}\nState {:08X}  Combat {:08X}",
                        a.id + 1,
                        p.action,
                        p.phase,
                        p.frame,
                        animation(p.animation, self.game.player_animation(a.id)),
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
