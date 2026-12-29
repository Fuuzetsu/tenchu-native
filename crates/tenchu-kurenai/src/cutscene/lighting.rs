//! Cutscene lamps occupy the same numbered slots as gameplay lights.
//! The additional 0x65 torch, candle and Andon entries are ordered
//! independently of the enabled bit used by the point light search.
use super::{Light, Phase, Screen, Story, cast::Track};
use crate::particles::StageEffects;
use tenchu_assets::kurenai::scenery::{Environment, Light as Point, Material};

const OFF: Point = Point {
    position: [0.; 3],
    color: [0.; 3],
    radius: 1.,
    enabled: false,
    mode: 0,
    flags: 0,
};

impl Light {
    fn point(&self) -> Point {
        Point {
            position: self.position.into(),
            color: self.color.into(),
            radius: self.radius,
            enabled: self.enabled,
            mode: 0,
            flags: match self.kind {
                1 => 0x400,
                2 => 0x2000,
                3 => 0x200,
                _ => 0,
            },
        }
    }

    fn install(&self, points: &mut Vec<Point>) {
        if self.enabled && (8..110).contains(&self.slot) {
            let i = usize::from(self.slot - 8);
            if points.len() <= i {
                points.resize(i + 1, OFF);
            }
            points[i] = self.point();
        }
    }
}

impl Screen {
    /// modelLightSet keeps the third and ambient indices through the
    /// mode-3 shadow request that replaces the nearest two lights.
    pub fn material(&self, track: &Track, environment: &Environment) -> Material {
        let mut material = environment.material(track.lights[2] == 3);
        material.ambient = match track.lights[4] {
            0 => environment.material(false).ambient,
            1 => self.ambient.unwrap_or_default().into(),
            3 => environment.material(true).ambient,
            _ => [0.; 3],
        };
        material
    }
}

impl Story {
    pub(crate) fn lights(&self, points: &mut Vec<Point>, effects: &mut StageEffects) {
        if !matches!(self.director.phase, Phase::Playing | Phase::Finish) {
            return;
        }
        let screen = &self.director.playback.screen;
        points.clear();
        for light in screen.extra.iter().chain(&screen.lights) {
            light.install(points);
        }
        effects.select_lights(screen.lights.iter().map(|l| (l.slot, l.point())));
        for actor in self
            .cast
            .members
            .iter()
            .rev()
            .map(|a| &a.track)
            .chain([&self.cast.player])
        {
            if let Some(lantern) = &actor.props.lantern {
                lantern.light.install(points);
            }
        }
    }
}
