use super::*;
use tenchu_rfd::{SoundKind, SoundTrigger};

const CYAN: Color32 = Color32::from_rgb(57, 226, 252);
const INK: Color32 = Color32::from_rgb(6, 21, 29);

pub(in crate::window::darkness::inspection) struct Marker {
    centre: Pos2,
    label: Rect,
    scale: f32,
    trigger: SoundTrigger,
}

impl Marker {
    fn distance(&self, cursor: [f32; 2]) -> Option<f32> {
        let point = Pos2::new(cursor[0] / self.scale, cursor[1] / self.scale);
        let d = point.distance(self.centre);
        (d <= 16. || self.label.contains(point)).then_some(d)
    }
}

impl Overlay {
    fn sound_area(&self, cue: SoundTrigger) {
        let start = Vec3::from(cue.start);
        let end = Vec3::from(cue.end);
        let color = CYAN.gamma_multiply(0.48);
        if cue.kind == SoundKind::River {
            self.line(start, end, CYAN);
            return;
        }
        self.line(start, Vec3::from(cue.source), color);
        let circle = |i| {
            let (s, c) = (std::f32::consts::TAU * (i as f32 / 40.)).sin_cos();
            start + Vec3::new(c, 0., s) * cue.radius
        };
        for i in 0..40 {
            self.line(circle(i), circle(i + 1), color);
        }
    }

    pub(super) fn sounds(&self, game: &Game, markers: &mut Vec<Marker>, scale: f32) {
        for trigger in game.sound_triggers() {
            self.sound_area(trigger);
            let Some(centre) = self.point(Vec3::from(trigger.source)) else {
                continue;
            };
            if !self.rect.contains(centre) {
                continue;
            }
            let name = match trigger.kind {
                SoundKind::River => "River",
                SoundKind::Hive => "Hive",
                SoundKind::Waterfall => "Waterfall",
                SoundKind::Camera => "Camera",
                SoundKind::Voice => "Voice",
            };
            let label = if let Some(alt) = trigger.alternate {
                format!("{name} {} / {alt}", trigger.sound)
            } else {
                format!("{name} {}", trigger.sound)
            };
            let text = self
                .painter
                .layout_no_wrap(label, FontId::monospace(12.), CYAN);
            let size = text.size() + vec2(12., 6.);
            let above = centre.y > self.rect.top() + size.y + 16.;
            let mut top = centre.y + if above { -14. - size.y } else { 14. };
            let left = (centre.x - size.x * 0.5).clamp(
                self.rect.left(),
                (self.rect.right() - size.x).max(self.rect.left()),
            );
            let mut label = Rect::from_min_size(Pos2::new(left, top), size);
            for _ in 0..4 {
                if !markers.iter().any(|m| m.label.expand(1.).intersects(label)) {
                    break;
                }
                top += if above { -size.y - 2. } else { size.y + 2. };
                label = Rect::from_min_size(Pos2::new(left, top), size);
            }
            if self.rect.contains_rect(label) && !markers.iter().any(|m| m.label.intersects(label))
            {
                self.painter
                    .line_segment([centre, label.center()], Stroke::new(1.0_f32, CYAN));
                self.painter
                    .rect_filled(label, 3., INK.gamma_multiply(0.94));
                self.painter.galley(label.min + vec2(6., 3.), text, CYAN);
            } else {
                label = Rect::NOTHING;
            }
            markers.push(Marker {
                centre,
                label,
                scale,
                trigger,
            });
        }
        for m in markers {
            let (fill, icon) = if m.trigger.engaged {
                (CYAN, INK)
            } else {
                (INK, CYAN)
            };
            self.painter
                .circle(m.centre, 9., fill, Stroke::new(1.5_f32, CYAN));
            self.painter.add(egui::Shape::convex_polygon(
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
}

impl Session {
    pub(in crate::window::darkness::inspection) fn pick_sound(
        &mut self,
        cursor: [f32; 2],
    ) -> Result<bool> {
        let Some(id) =
            self.inspection
                .preview_at(&self.game, &self.debug, self.audio.as_ref(), cursor)?
        else {
            return Ok(false);
        };
        self.notice(format!("Previewing sound {id}"));
        Ok(true)
    }
}

impl Inspection {
    fn preview_at(
        &mut self,
        game: &Game,
        d: &Debug,
        audio: Option<&crate::audio::output::Pcm>,
        cursor: [f32; 2],
    ) -> Result<Option<u16>> {
        if !d.sound_triggers
            || d.photo_mode
            || d.click_kill
            || d.click_teleport
            || d.teleport_armed
            || d.pick_actor_position
        {
            return Ok(None);
        }
        let Some((_, cue)) = self
            .markers
            .iter()
            .filter_map(|m| Some((m.distance(cursor)?, m.trigger)))
            .min_by(|a, b| a.0.total_cmp(&b.0))
        else {
            return Ok(None);
        };
        let id = if self.preview == Some(cue.sound) {
            cue.alternate.unwrap_or(cue.sound)
        } else {
            cue.sound
        };
        let audio = audio.ok_or("Audio output is unavailable.")?;
        audio.preview(Some(game.sound_clip(id)?));
        self.preview = Some(id);
        Ok(Some(id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::output::{Command, Output, Pcm, PcmMode};

    #[test]
    #[ignore = "requires a user-supplied Xbox disc"]
    fn scaled_marker_respects_click_tools_and_uses_preview_audio() -> Result<()> {
        let path = std::path::PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut game = Game::open(
            crate::source::open_disc(&path)?,
            None,
            Box::new(tenchu_rfd::fixtures::EndMovies),
        )?;
        tenchu_rfd::fixtures::story(&mut game, true, |_| Ok(()))?;
        let initial = *game.state();
        let trigger = game.sound_triggers().next().unwrap();
        let mut inspect = Inspection::default();
        let ctx = egui::Context::default();
        let _ = ctx.run(Default::default(), |ctx| {
            let overlay = Overlay {
                painter: ctx.layer_painter(egui::LayerId::background()),
                rect: Rect::from_min_size(Pos2::ZERO, vec2(640., 480.)),
                matrix: Mat4::from_diagonal(glam::vec4(0.001, 0.001, 0.001, 2.))
                    * Mat4::from_translation(-Vec3::from(trigger.source) * STAGE),
            };
            overlay.sounds(&game, &mut inspect.markers, 2.);
        });
        let (output, rx) = Output::recording();
        let mut audio = Pcm::connect(output);
        audio.configure(PcmMode::Paused, 100);
        let mut d = Debug::default();
        d.sound_triggers = true;
        let cursor = [640., 480.];
        for key in [0, 1, 2, 3, 4] {
            d.click_teleport = key == 0;
            d.teleport_armed = key == 1;
            d.click_kill = key == 2;
            d.pick_actor_position = key == 3;
            d.photo_mode = key == 4;
            assert_eq!(inspect.preview_at(&game, &d, Some(&audio), cursor)?, None);
        }
        d.photo_mode = false;
        assert_eq!(
            inspect.preview_at(&game, &d, Some(&audio), [320., 240.])?,
            None
        );
        assert_eq!(
            inspect.preview_at(&game, &d, Some(&audio), cursor)?,
            Some(trigger.sound)
        );
        let clips = rx
            .try_iter()
            .filter_map(|c| match c {
                Command::Clip(clip, _, _, true) => Some(clip),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(clips.len(), 1);
        assert_eq!(clips[0].frames, game.sound_clip(trigger.sound)?.frames);
        assert_eq!(game.state(), &initial);
        Ok(())
    }
}
