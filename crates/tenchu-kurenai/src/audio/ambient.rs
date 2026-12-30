//! SeEvent task at priority 31000. Delays skip entire distance tests.
use super::{
    effects::Effects,
    spatial::{Listener, Listeners},
};
use crate::random::Random;
use tenchu_assets::kurenai::audio::{Ambience, Emitter};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Ambient {
    #[serde(skip)]
    pub sources: Ambience,
    pub stage: Option<u8>,
    pub active: bool,
    pub paused: bool,
    pub reset: bool,
    channels: [Channel; 4],
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Channel {
    delay: [i16; 12],
    selected: Option<usize>,
    angle: f32,
    volume: f32,
}

fn delay(margin: f32) -> i16 {
    if margin > 0. {
        (margin / 20.) as i32 as i16
    } else {
        0
    }
}

impl Channel {
    fn init(&mut self, row: &[Emitter], listeners: &Listeners) {
        self.selected = None;
        self.angle = 0.;
        self.volume = 0.;
        for (count, source) in self.delay.iter_mut().zip(row) {
            *count = delay(listeners.closest(source.position.into()).1 - source.audible_radius);
        }
    }

    fn measure<'a>(&mut self, row: &[Emitter], listeners: &'a Listeners) -> (f32, &'a Listener) {
        let mut volume = 0.;
        let mut listener = &listeners.lead;
        for (index, (count, source)) in self.delay.iter_mut().zip(row).enumerate() {
            if *count != 0 {
                *count = count.wrapping_sub(1);
                continue;
            }
            let (nearest, distance) = listeners.closest(source.position.into());
            let margin = distance - source.audible_radius;
            if margin > 0. {
                *count = delay(margin);
            } else {
                let margin = (distance - source.full_radius).max(0.);
                let gain = 16383. - margin * source.attenuation;
                if gain > 1. && gain > volume {
                    volume = gain;
                    listener = nearest;
                    self.selected = Some(index);
                }
            }
        }
        (volume, listener)
    }
}

impl super::Audio {
    /// A selected emitter can remain latched while its channel is inaudible.
    pub fn emitters(&self) -> impl Iterator<Item = (&Emitter, bool)> {
        let a = &self.ambient;
        a.channels
            .iter()
            .zip(&a.sources)
            .flat_map(move |(channel, row)| {
                let audible = a.active && !a.paused && channel.volume > 1.;
                row.iter()
                    .enumerate()
                    .map(move |(i, source)| (source, audible && channel.selected == Some(i)))
            })
    }
}

impl Ambient {
    pub(super) fn reload(
        &mut self,
        assets: &super::Assets<impl super::ReadAt>,
        old: &Self,
    ) -> super::Result<()> {
        if let Some(stage) = self.stage.filter(|_| self.stage != old.stage) {
            self.sources = assets.ambient_sounds(stage)?;
        }
        let sources = if self.stage == old.stage {
            &old.sources
        } else {
            &self.sources
        };
        if self
            .channels
            .iter()
            .zip(sources)
            .any(|(c, row)| c.selected.is_some_and(|i| i >= row.len()))
        {
            return Err("Invalid Kurenai ambient channel".into());
        }
        Ok(())
    }

    pub(super) fn reuse(&mut self, old: &mut Self) {
        if self.stage == old.stage {
            self.sources = std::mem::take(&mut old.sources);
        }
    }

    pub(super) fn initialize(&mut self, listeners: &Listeners) {
        for (channel, row) in self.channels.iter_mut().zip(&self.sources) {
            channel.init(row, listeners);
        }
        self.reset = false;
    }

    pub fn tick(
        &mut self,
        listeners: &Listeners,
        effects: &mut Effects,
        random: &mut Random,
        timer: &mut dyn FnMut() -> u16,
    ) {
        if !self.active || self.reset {
            self.initialize(listeners);
        }
        if !self.active {
            for voice in 20..=23 {
                effects.reserve(voice, true);
            }
            self.active = true;
            return;
        }
        if self.paused {
            return;
        }
        for (voice, (channel, row)) in (20..=23).zip(self.channels.iter_mut().zip(&self.sources)) {
            let previous = channel.selected;
            let (mut volume, listener) = channel.measure(row, listeners);
            if volume > 1. {
                let source = &row[channel.selected.unwrap()];
                let same = previous == channel.selected && channel.volume > 1.;
                channel.angle =
                    listener.angle(source.position.into(), same.then_some(channel.angle));
                if same {
                    volume = channel.volume + (volume - channel.volume).min(500.);
                    effects.gain(voice, listener.gain(channel.angle, volume));
                } else {
                    effects.play(
                        source.sound,
                        voice,
                        listener.gain(channel.angle, volume),
                        random,
                        timer,
                    );
                }
            } else if channel.volume > 1. {
                effects.stop_reserved(voice);
            }
            channel.volume = volume;
        }
    }

    pub fn kill(&mut self, effects: &mut Effects) {
        if self.active {
            for voice in 20..=23 {
                effects.stop(voice);
            }
            self.active = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::{Mat4, Vec3};

    #[test]
    fn shared_row_chooses_gain_then_uses_the_nearest_camera() {
        let listener = |x| Listener {
            position: Vec3::X * x,
            view: Mat4::IDENTITY,
            surround: false,
        };
        let listeners = Listeners {
            lead: listener(-150.),
            partner: Some(listener(150.)),
        };
        let source = |x| Emitter {
            position: [x, 0., 0.],
            audible_radius: 200.,
            attenuation: 8.,
            ..Default::default()
        };
        let mut channel = Channel::default();
        let row = [source(-50.), source(75.)];
        channel.init(&row, &listeners);
        let (gain, selected) = channel.measure(&row, &listeners);
        assert_eq!((channel.selected, gain), (Some(1), 15783.));
        assert_eq!(selected.position.x, 150.);
        let tie = [source(0.)];
        let (_, selected) = channel.measure(&tie, &listeners);
        assert_eq!(selected.position.x, -150.);
    }

    #[test]
    fn delays_skip_candidates_even_when_the_listener_moves_inside_the_radius() {
        let mut listeners = Listeners {
            lead: Listener {
                position: Vec3::X * 155.,
                view: Mat4::IDENTITY,
                surround: false,
            },
            partner: None,
        };
        let source = Emitter {
            audible_radius: 100.,
            full_radius: 0.,
            attenuation: 1.,
            ..Default::default()
        };
        let mut channel = Channel::default();
        channel.init(&[source], &listeners);
        listeners.lead.position = Vec3::X * 30.;
        assert_eq!(channel.measure(&[source], &listeners).0, 0.);
        assert_eq!(channel.measure(&[source], &listeners).0, 0.);
        assert_eq!(channel.measure(&[source, source], &listeners).0, 16353.);
        assert_eq!(channel.selected, Some(0));
    }
}
