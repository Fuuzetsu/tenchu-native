use super::{Pcm, inspection::ring};
use crate::{
    debug::{Anchor, Label, overlay::Builder},
    window::sound_markers::{self, Marker},
};
use glam::Vec3;
use tenchu_kurenai::{audio::Audio, world::World};

#[derive(Default)]
pub(super) struct Sounds {
    markers: Vec<Marker<u16>>,
    generation: u64,
    playing: bool,
}

impl Sounds {
    pub(super) fn begin_frame(&mut self, output: Option<&Pcm>, generation: u64, enabled: bool) {
        self.markers.clear();
        if self.playing && (!enabled || self.generation != generation) {
            if let Some(output) = output {
                output.preview(None);
            }
            self.playing = false;
        }
        self.generation = generation;
    }

    pub(super) fn draw(
        &mut self,
        ctx: &egui::Context,
        rect: egui::Rect,
        b: &mut Builder,
        audio: &Audio,
        world: &World,
    ) {
        let noise_color = [1., 0.5, 0.2];
        for n in &world.mission.master.noises {
            if n.kind == 0 || n.range_squared < 0. {
                continue;
            }
            let r = n.range_squared.sqrt();
            ring(b, n.position, Vec3::X * r, Vec3::Z * r, noise_color);
            if let Some(xy) = b.project(n.position) {
                b.labels.push(Label(
                    Anchor::SmallProjected(xy),
                    format!("Noise {} · {:.1} m", n.kind, r / 100.),
                    noise_color,
                ));
            }
        }
        let loops: Vec<_> = audio
            .item_loops()
            .filter_map(|s| {
                let [x, y] = b.project(s.position)?;
                let center = rect.min + rect.size() * egui::vec2(x, y);
                let label = format!("Loop {} · SE {} · voice {}", s.channel, s.sound, s.voice);
                Some((center, label, s.sound, audio.voice_in_use(s.voice)))
            })
            .collect();
        let points = audio.emitters().filter_map(|(source, active)| {
            let p = Vec3::from(source.position);
            let color = if active {
                [0.3, 1., 1.]
            } else {
                [0.15, 0.62, 0.85]
            };
            for r in [source.full_radius, source.audible_radius] {
                if r > 0. {
                    ring(b, p, Vec3::X * r, Vec3::Z * r, color);
                }
            }
            let [x, y] = b.project(p)?;
            let center = rect.min + rect.size() * egui::vec2(x, y);
            Some((center, format!("SE {}", source.sound), source.sound, active))
        });
        sound_markers::paint(
            &ctx.layer_painter(egui::LayerId::background())
                .with_clip_rect(rect),
            rect,
            ctx.pixels_per_point(),
            &mut self.markers,
            points.chain(loops),
        );
    }

    pub(super) fn preview(
        &mut self,
        cursor: [f32; 2],
        audio: &Audio,
        output: Option<&Pcm>,
    ) -> Option<String> {
        let id = sound_markers::pick(&self.markers, cursor)?;
        let Some(output) = output else {
            return Some("Audio output is unavailable.".into());
        };
        match audio.ambient_clip(id) {
            Ok(clip) => {
                output.preview(Some(clip));
                self.playing = true;
                Some(format!("Previewing sound {id}"))
            }
            Err(message) => Some(message),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Campaign, Disc, Storage};
    use super::*;
    use crate::{
        audio::output::{Command, Output, PcmMode},
        rewind::Recorder,
    };
    use glam::Mat4;
    use tenchu_assets::Result;

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_item_loop_preview_uses_common_bank() -> Result<()> {
        use tenchu_assets::kurenai::{audio::Bank, player::Hero};
        use tenchu_kurenai::{
            items::Rack,
            mission::{HitEvent, Mission},
        };
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let disc = Disc::open(crate::source::open_disc(path.as_ref())?)?;
        let mut world = World::load(
            &disc,
            Hero::Rin,
            0,
            Mission::new(0, 1),
            0,
            &Rack::from_save([-1; 100]),
        )?;
        let mut audio = Audio::load(&disc)?;
        audio.begin_world(&disc, &world)?;
        world.mission.game.requests.clear();
        let position = world.player.actor.position;
        world.mission.hit_events.push(HitEvent::LoopSound {
            item: 0x10000,
            channel: 3,
            position,
        });
        audio.world(&disc, &mut world, &mut || 0)?;
        let motor = audio.item_loops().next().unwrap();
        let (out, rx) = Output::recording();
        let mut pcm = Pcm::connect(out);
        pcm.configure(PcmMode::Paused, 100);
        let mut sounds = Sounds::default();
        let ctx = egui::Context::default();
        let _ = ctx.run(Default::default(), |ctx| {
            sounds.begin_frame(Some(&pcm), 0, true);
            let matrix = Mat4::from_translation(0.5 * Vec3::Z) * Mat4::from_translation(-position);
            let mut builder = Builder::new(matrix, 4. / 3., true);
            let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400., 300.));
            sounds.draw(ctx, rect, &mut builder, &audio, &world);
        });
        assert_eq!(
            sounds.preview([200., 150.], &audio, Some(&pcm)),
            Some("Previewing sound 69".into())
        );
        let clip = rx
            .try_iter()
            .find_map(|c| match c {
                Command::Clip(clip, _, _, true) => Some(clip),
                _ => None,
            })
            .unwrap();
        let common = disc.sound_bank(Bank::Common)?;
        assert!(
            clip.frames
                .iter()
                .copied()
                .eq(common.samples[68].frames.iter().map(|&s| [s; 2]))
        );
        assert_eq!(audio.item_loops().next(), Some(motor));
        Ok(())
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_split_sound_previews_leave_mission_intact() -> Result<()> {
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let disc = Disc::open(crate::source::open_disc(path.as_ref())?)?;
        let mut game = Campaign::open(disc, Storage::volatile(), Some((3, 0)), true)?;
        let mixer = game.mixer();
        let a = mixer.emitters().next().unwrap().0;
        let c = mixer
            .emitters()
            .find(|(e, _)| e.sound != a.sound)
            .unwrap()
            .0;
        let points = [a, c].map(|e| (Vec3::from(e.position), e.sound));
        assert_ne!(points[0].1, points[1].1);
        assert!(mixer.ambient_clip(3136).is_err());
        let noise = &mut game.world_mut().unwrap().mission.master.noises[0];
        noise.position = points[0].0;
        noise.kind = 1;
        noise.range_squared = 160000.;
        let snapshot = || {
            game.checkpoint(
                &Default::default(),
                &Default::default(),
                &mut Recorder::default(),
            )?
            .bytes()
        };
        let before = snapshot()?;
        let (out, rx) = Output::recording();
        let mut pcm = Pcm::connect(out);
        pcm.configure(PcmMode::Paused, 100);
        let mut sounds = Sounds::default();
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(2.);
        let _ = ctx.run(Default::default(), |ctx| {
            sounds.begin_frame(Some(&pcm), game.generation, true);
            for (index, (p, _)) in points.into_iter().enumerate() {
                let matrix = Mat4::from_translation(0.5 * Vec3::Z)
                    * Mat4::from_scale(Vec3::splat(0.001))
                    * Mat4::from_translation(-p);
                let mut b = Builder::new(matrix, 4. / 3., true);
                let rect = egui::Rect::from_min_size(
                    egui::pos2(index as f32 * 400., 0.),
                    egui::vec2(400., 300.),
                );
                sounds.draw(ctx, rect, &mut b, game.mixer(), game.world().unwrap());
                let layer = b.finish();
                assert!(!layer.geometry.vertices.is_empty());
                if index == 0 {
                    assert!(layer.labels.iter().any(|l| l.1 == "Noise 1 · 4.0 m"));
                }
            }
        });
        for (i, (_, id)) in points.into_iter().enumerate() {
            let at = [400. + 800. * i as f32, 300.];
            assert_eq!(
                sounds.preview(at, game.mixer(), Some(&pcm)),
                Some(format!("Previewing sound {id}"))
            );
            let clip = rx
                .try_iter()
                .find_map(|c| match c {
                    Command::Clip(clip, _, _, true) => Some(clip),
                    _ => None,
                })
                .unwrap();
            assert!(clip.frames.iter().any(|&s| s != [0; 2]));
            assert_eq!(clip.frames, game.mixer().ambient_clip(id)?.frames);
        }
        sounds.begin_frame(Some(&pcm), game.generation, false);
        assert!(rx.try_iter().any(|c| matches!(c, Command::Preview(None))));
        assert!(sounds.markers.is_empty());
        assert!(snapshot()? == before);
        Ok(())
    }
}
