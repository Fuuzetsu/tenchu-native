//! Optional F1 ambience rides the host PCM stream. Never ask the PS2
//! for another voice or advance weather from a redraw or an audio callback.
use super::{super::graphics::Options, Pcm, Session};
use crate::{
    settings::{Climate, WeatherMode},
    visuals::weather::Storm,
};
use glam::Vec3;
use tenchu_assets::kurenai::Stage;
use tenchu_audio::{Ambience, ThunderCue};
use tenchu_kurenai::{
    collision::{Query, Search},
    ground::Ground,
    world::World,
};

fn exposed(stage: &Stage, eye: Vec3, direction: Vec3) -> bool {
    let rain = Ground::new(stage).rain_height(eye);
    if rain.attribute.is_some() && eye.y >= rain.y {
        return false;
    }
    // Trace one drop downwind to the listener, including the current
    // positions of moving objects. The map uses downward positive Y.
    let top = stage
        .groups
        .iter()
        .fold(eye.y, |y, group| y.min(group.minimum[1]));
    let delta = direction * ((eye.y - top + 10.) / direction.y);
    Query {
        mask: 0x60000,
        exclude: 0,
        player: false,
    }
    .search(&stage.groups, eye - delta, delta, Search::Line)
    .line
    .is_none()
}

// One listener per machine. Split screen follows the lead camera.
fn listener(world: &World, options: &Options) -> Vec3 {
    let index = options
        .network_view
        .filter(|_| options.split(world))
        .unwrap_or(0);
    options.projection(world, index).eye
}

impl Session {
    pub(super) fn weather_time(&self) -> Option<(u64, u32)> {
        let world = self.campaign.world()?;
        Some((
            self.campaign.generation,
            world.mission.particles.stage.weather_fields() / 2,
        ))
    }

    fn weather_mix(
        &self,
        before: Option<(u64, u32)>,
    ) -> Option<(Ambience, bool, Option<ThunderCue>)> {
        let settings = &self.settings.graphics.weather;
        if self.settings.retro
            || self.rewind.preview
            || self.benchmarks.active()
            || !self.audio.as_ref().is_some_and(Pcm::game_audio)
            || matches!(
                settings.mode,
                WeatherMode::Original | WeatherMode::Clear | WeatherMode::Snow
            )
        {
            return None;
        }
        let world = self.campaign.weather_scene()?;
        let level = self.campaign.mixer().effects_level();
        if level == 0. {
            return None;
        }
        let (generation, now) = self.weather_time()?;
        let climate = Climate {
            stage: usize::from(world.stage.episode),
            snow: false,
        };
        let weather = settings.resolved(settings.conditions(u64::from(now), climate));
        let mut ambience = weather.ambience(|direction| {
            exposed(&world.stage, listener(world, &self.options()), direction)
        });
        ambience.rain *= level;
        ambience.wind *= level;
        let storm = weather.mode.storm() && weather.thunder != 0;
        let cue = before
            .filter(|&(id, _)| id == generation)
            .and_then(|(_, last)| Storm::field_thunder(last, now, &weather))
            .filter(|&(strike, _)| {
                settings.conditions(u64::from(strike), climate).mode == weather.mode
            })
            .map(|(_, mut cue)| {
                cue.strength *= level;
                cue
            });
        Some((ambience, storm, cue))
    }

    pub(super) fn silence_weather(&mut self) {
        if let Some(pcm) = &mut self.audio {
            pcm.stop_ambience();
            pcm.weather(Ambience::default(), false, None);
        }
    }

    pub(super) fn update_weather_audio(&mut self, before: Option<(u64, u32)>) {
        let Some((ambience, storm, cue)) = self.weather_mix(before) else {
            self.silence_weather();
            return;
        };
        if let Some(pcm) = &mut self.audio {
            if ambience == Ambience::default() {
                pcm.stop_ambience();
            }
            pcm.weather(ambience, storm, cue);
        }
    }
}

#[cfg(test)]
#[path = "weather_audio_tests.rs"]
mod tests;
