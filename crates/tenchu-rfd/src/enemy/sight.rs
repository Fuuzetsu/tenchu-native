//! Vision tests at the guard's scheduled observation tick.
use super::target::VISIBLE;
use crate::{Actor, State};
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use std::f32::consts::{PI, TAU};

const LIGHT_VOLUME: u32 = 0x200;
const WALL: u32 = 0x200000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SightResult {
    Visible,
    Defeated,
    Concealed,
    Range,
    Horizontal,
    Vertical,
    Terrain,
    Object,
}

#[derive(Clone, Copy, Debug)]
pub struct Sighting {
    pub eye: [f32; 3],
    pub target: [f32; 3],
    pub distance: f32,
    pub result: SightResult,
    pub impact: Option<[f32; 3]>,
    observation: Observation,
}

#[derive(Clone, Copy, Debug)]
pub struct SightField {
    pub range: f32,
    pub horizontal: f32,
    pub vertical: f32,
}

impl SightField {
    pub const NEAR: f32 = 200.;

    fn scaled(self, state: u32, combat: u32, alert: bool, previous: bool, distance: f32) -> Self {
        let mut range = self.range;
        let (mut scale, mut horizontal, mut vertical) = if alert {
            (1.1, 1.2, 2.)
        } else {
            if state & 0x820 != 0 {
                range = 0.;
            } else if state & (WALL | 2) != 0 {
                range *= 2. / 3.;
            } else if state & 4 != 0 {
                range *= 0.8;
            } else if state & 8 != 0 {
                range *= 0.75;
            }
            if state & 0x200 != 0 {
                range *= 0.8;
            }
            (1., 1., 1.)
        };
        // Light affects both the base range and its multiplier.
        if combat & LIGHT_VOLUME != 0 {
            range *= 0.3;
            scale *= 0.3;
            horizontal *= 0.3;
        }
        range *= scale;
        if alert || previous {
            return Self {
                range,
                horizontal: PI,
                vertical: PI,
            };
        }
        if distance < Self::NEAR {
            horizontal *= 1.5;
            vertical *= 1.5;
        }
        Self {
            range,
            horizontal: horizontal * self.horizontal,
            vertical: vertical * self.vertical,
        }
    }
}

impl Actor {
    /// Extent for a hypothetical player pose, before obstruction tests.
    pub fn field(&self, state: &State, player_flags: u32, distance: f32) -> SightField {
        SightField {
            range: self.sight,
            horizontal: self.horizontal_fov,
            vertical: self.vertical_fov,
        }
        .scaled(
            player_flags,
            self.combat | state.players[0].combat,
            state.alert & 8 != 0,
            self.combat & VISIBLE != 0,
            distance,
        )
    }
}

#[derive(Clone, Copy, Pod, Zeroable, Default, Debug)]
#[repr(C)]
pub(super) struct Observation {
    pub position: [f32; 3],
    pub joint: [f32; 3],
    pub height: f32,
    pub yaw: f32,
    pub target_yaw: f32,
    pub range: f32,
    pub horizontal: f32,
    pub vertical: f32,
    pub character: u32,
    pub category: u32,
    pub state: u32,
    pub combat: u32,
    pub target_combat: u32,
    pub alert: u32,
    pub stage_alert: u32,
    pub defeat: u32,
    pub effect: u32,
    pub mission: u32,
    pub previous: u32,
}

pub(super) fn wrap(mut angle: f32) -> f32 {
    if angle.is_finite() {
        while angle > PI {
            angle -= TAU;
        }
        while angle < -PI {
            angle += TAU;
        }
    }
    angle
}

impl Observation {
    pub fn test(&self) -> Sighting {
        let mut eye = Vec3::from(self.position);
        eye.y += self.height * 0.9;
        if (67..=70).contains(&self.character) {
            eye.y -= 20.;
        }
        let mut target = Vec3::from(self.joint);
        if self.state & WALL != 0 {
            target.x -= self.target_yaw.sin() * 25.;
            target.z -= self.target_yaw.cos() * 25.;
        }
        let delta = target - eye;
        let distance = delta.length();
        let result = self.check(delta, distance);
        Sighting {
            eye: eye.to_array(),
            target: target.to_array(),
            distance,
            result,
            impact: None,
            observation: *self,
        }
    }

    fn field(&self, state: u32, distance: f32) -> SightField {
        SightField {
            range: self.range,
            horizontal: self.horizontal,
            vertical: self.vertical,
        }
        .scaled(
            state,
            self.combat | self.target_combat,
            self.stage_alert & 8 != 0,
            self.previous != 0,
            distance,
        )
    }

    fn check(&self, delta: Vec3, distance: f32) -> SightResult {
        use SightResult::*;
        if self.defeat != 1 {
            return Defeated;
        }
        if self.mission & 2 == 0
            && match self.effect {
                2 => true,
                1 => self.category != 5100,
                3 => self.alert & 10 == 0,
                _ => false,
            }
        {
            return Concealed;
        }
        let alert = self.stage_alert & 8 != 0;
        let field = self.field(self.state, distance);
        if distance.partial_cmp(&field.range) != Some(std::cmp::Ordering::Less) {
            return Range;
        }
        if self.previous == 0 && !alert {
            let yaw = wrap(delta.x.atan2(delta.z) - (self.yaw + PI));
            let pitch = delta
                .y
                .atan2((delta.x * delta.x + delta.z * delta.z).sqrt());
            if yaw.abs().partial_cmp(&field.horizontal) != Some(std::cmp::Ordering::Less) {
                return Horizontal;
            }
            if pitch.abs().partial_cmp(&field.vertical) != Some(std::cmp::Ordering::Less) {
                return Vertical;
            }
        }
        Visible
    }
}

impl Sighting {
    pub fn heading(&self) -> f32 {
        self.observation.yaw
    }

    /// Override only the target stance when previewing a hypothetical pose.
    pub fn field(&self, stance: Option<u32>, distance: f32) -> SightField {
        self.observation
            .field(stance.unwrap_or(self.observation.state), distance)
    }

    pub(super) fn ignore(&self) -> bool {
        matches!(self.result, SightResult::Defeated | SightResult::Concealed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn watching() -> Observation {
        Observation {
            defeat: 1,
            horizontal: 1.,
            vertical: 0.5,
            range: 1000.,
            ..Default::default()
        }
    }

    #[test]
    fn close_targets_get_wider_angles_but_range_remains_strict() {
        let mut o = watching();
        o.joint = [160., 0., -120.];
        o.horizontal = 0.8;
        assert_eq!(o.test().result, SightResult::Horizontal);
        o.joint[0] -= 1.;
        assert_eq!(o.test().result, SightResult::Visible);
        o.joint = [0., 0., 1000.];
        o.previous = 1;
        assert_eq!(o.test().result, SightResult::Range);
        o.joint[2] -= 1.;
        assert_eq!(o.test().result, SightResult::Visible);
    }

    #[test]
    fn alert_still_applies_both_light_scales_and_disguise() {
        let mut o = watching();
        o.target_combat = LIGHT_VOLUME;
        o.stage_alert = 8;
        o.joint = [0., 0., 98.];
        assert_eq!(o.test().result, SightResult::Visible);
        o.joint[2] = 100.;
        assert_eq!(o.test().result, SightResult::Range);
        o.effect = 1;
        assert_eq!(o.test().result, SightResult::Concealed);
        o.category = 5100;
        assert_eq!(o.test().result, SightResult::Range);
    }
}
