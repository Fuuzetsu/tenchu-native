use super::Enemy;
use crate::{
    Stage,
    character::Character,
    collision::{Contact, Query, Search},
    ground::Ground,
    math::{normalized, sin_cos, wrap},
    mission::Mission,
};
use glam::Vec3;
use std::f32::consts::FRAC_PI_2;
use tenchu_assets::kurenai::stage_number;

pub(super) fn forward(angle: f32) -> Vec3 {
    let (s, c) = sin_cos(angle);
    Vec3::new(-s, 0., -c)
}

fn ray(stage: &Stage, from: Vec3, direction: Vec3, mask: u32) -> Option<Contact> {
    Query {
        mask,
        exclude: 0,
        player: false,
    }
    .search(&stage.groups, from, direction, Search::Line)
    .line
}

impl Character {
    pub fn faces_wall(&self) -> bool {
        let n = self.wall_normal.with_y(0.);
        n != Vec3::ZERO && normalized(n).dot(forward(self.rotation.y)) <= -0.6
    }

    pub fn wall_angles(&self, target: Vec3) -> Option<(f32, f32)> {
        self.wall_angles_from(self.stage_position, target)
    }

    pub(super) fn wall_angles_from(&self, origin: Vec3, target: Vec3) -> Option<(f32, f32)> {
        let n = self.wall_normal;
        if n.x == 0.0 && n.z == 0.0 {
            return None;
        }
        let heading = wrap(crate::math::atan2(-n.x, -n.z));
        let d = origin - target;
        let angle = wrap(wrap(crate::math::atan2(d.x, d.z)) - heading);
        let turn = if angle < 0.0 {
            heading - FRAC_PI_2
        } else {
            FRAC_PI_2 + heading
        };
        Some((heading, wrap(turn)))
    }

    pub fn drop_ahead(&self, stage: &Stage, heading: f32, distance: f32, height: f32) -> bool {
        let p = self.stage_position + distance * forward(heading);
        if Ground::new(stage).height(p).y <= p.y + height {
            return false;
        }
        ray(stage, p - Vec3::Y * 70., Vec3::Y * (70. + height), 0x20000).is_none()
    }

    /// enemyGndHeightCheck returns a delta on a missed background ray.
    pub fn ground_ahead(&self, stage: &Stage, heading: f32, distance: f32) -> f32 {
        let p = self.stage_position + distance * forward(heading) - Vec3::Y * 330.;
        let ground = Ground::new(stage).height(p).y;
        if ground <= p.y {
            return ground;
        }
        let height = ground - p.y;
        ray(stage, p, Vec3::Y * height.min(800.), 0x20000).map_or(height, |hit| hit.position.y)
    }
}

impl Enemy {
    pub fn danger(&self, stage: &Stage, m: &Mission, heading: f32, distance: f32) -> bool {
        let mut p = self.unit.actor.stage_position + distance * forward(heading);
        match stage_number(stage.episode) {
            Some(3) if m.game.cutscene_status & 4 != 0 => return false,
            Some(2 | 3) => {
                p.y = 0.0;
                if !stage.pitfall(p.into()).is_some_and(|pit| p.y > pit.limit) {
                    return false;
                }
            }
            _ => (),
        }
        let attribute = Ground::new(stage)
            .height(p)
            .attribute
            .map_or(self.state.danger_attribute_fallback, |v| v as u8);
        stage.attributes[usize::from(attribute)] == 15
    }

    pub fn jump_wall(&self, stage: &Stage, m: &Mission, heading: f32) -> bool {
        let c = &self.unit.actor;
        let direction = forward(heading);
        let mut d = 200. * direction;
        let mut origin = c.stage_position - Vec3::Y * 150.;
        let ground = Ground::new(stage);
        let height = ground.height(origin + d).y;
        if height <= origin.y {
            if height < c.stage_position.y - 340. {
                return false;
            }
            return ray(stage, c.stage_position - Vec3::Y * 370., d, 0x840000).is_none();
        }
        if let Some(hit) = ray(stage, origin, d, 0x860000) {
            let face = hit.surface(&stage.groups);
            if face.flags & 0x20000 != 0 {
                return true;
            }
            if self.state.placement_flags & 1 == 0
                || face
                    .vertices
                    .iter()
                    .filter(|v| c.stage_position.y - v[1] > 340.)
                    .count()
                    >= 2
            {
                return false;
            }
            origin += (50. + c.radius) * direction;
            origin.y = (c.stage_position.y - 340.) - 10.;
            return Query {
                mask: 0x20000,
                exclude: 0,
                player: false,
            }
            .search(
                &stage.groups,
                origin,
                Vec3::Y * 500.,
                Search::Nearest { radius: 20. },
            )
            .groups
                != 0;
        }
        if self.danger(stage, m, heading, 200.) {
            return false;
        }
        if self.state.placement_flags & 2 == 0 {
            origin += d;
            if ground.height(origin).y > 100. + c.stage_position.y {
                // The second probe retains its horizontal components.
                d.y = 440.;
                if ray(stage, origin, d, 0x20000).is_none() {
                    return false;
                }
            }
        }
        true
    }
}
