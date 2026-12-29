use super::*;
use tenchu_rfd::{SoundKind, SoundTrigger};

use crate::window::sound_markers::{self, CYAN};
pub(in crate::window::darkness::inspection) type Marker = sound_markers::Marker<SoundTrigger>;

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
        let points = game.sound_triggers().filter_map(|trigger| {
            self.sound_area(trigger);
            let centre = self.point(Vec3::from(trigger.source))?;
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
            Some((centre, label, trigger, trigger.engaged))
        });
        sound_markers::paint(&self.painter, self.rect, scale, markers, points);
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
        let Some(cue) = sound_markers::pick(&self.markers, cursor) else {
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
