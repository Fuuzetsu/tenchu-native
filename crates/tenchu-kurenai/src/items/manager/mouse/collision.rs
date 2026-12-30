use super::{Item, Vec3};
use crate::{
    Stage,
    collision::{Query, Search},
    ground::Ground,
    math::normalized,
};

pub(super) const WALL: u8 = 1;
pub(super) const AIR: u8 = 2;
pub(super) const WATER: u8 = 4;

impl Item {
    pub(super) fn mouse_sweep(&mut self, stage: &Stage, movement: Vec3) -> u8 {
        let radius = self.body.radius;
        let mut probe = self.body.position - Vec3::Y * 15.;
        let p = &mut self.body.position;
        *p += movement;
        let direction = normalized(movement);
        let distance = (movement.x * movement.x + movement.z * movement.z).sqrt() + radius;
        let offset = direction * distance;
        let mut low = offset.min(Vec3::ZERO);
        let mut high = offset.max(Vec3::ZERO);
        let hits = Query {
            mask: 0x840000,
            exclude: 0,
            player: false,
        }
        .search(
            &stage.groups,
            probe,
            movement,
            Search::Many {
                radius,
                capacity: 16,
            },
        );
        if let Some(hit) = hits.line {
            let push = hit.normal(&stage.groups) * (distance - hit.distance);
            p.x += push.x;
            p.z += push.z;
            return WALL;
        }
        let mut result = 0;
        for hit in hits.contacts {
            if hit.distance >= radius {
                continue;
            }
            let normal = hit.normal(&stage.groups);
            if normal.y.abs() < 0.9 {
                let push = normal * (radius - hit.distance);
                low = low.min(push);
                high = high.max(push);
                result = WALL;
                if direction.dot(normal) <= 0. {
                    return WALL;
                }
            }
        }
        if result != 0 {
            p.x += low.x + high.x;
            p.z += low.z + high.z;
        }
        let ground = Ground::new(stage);
        if movement.x != 0. || movement.z != 0. {
            self.body.normal = Vec3::ZERO;
            let corrections = ground.round_corrections(*p, radius, &mut self.body.normal);
            if corrections.any() {
                let step = corrections.result();
                p.x += step.x;
                p.z += step.y;
                self.body.normal = normalized(self.body.normal);
                if direction.dot(self.body.normal) <= 0. {
                    result = WALL;
                }
            }
        }
        probe = *p - Vec3::Y * 20.;
        let down = Vec3::Y * 30.;
        let floor = Query {
            mask: 0x20080,
            exclude: 0,
            player: true,
        }
        .search(&stage.groups, probe, down, Search::Nearest { radius });
        let mut grounded = false;
        if let Some(hit) = floor.line {
            p.y = hit.position.y;
            grounded = true;
            if stage.attributes[((hit.surface(&stage.groups).flags >> 8) & 7) as usize] == 15 {
                return WATER;
            }
        }
        probe.y += down.y;
        let altitude = ground.player_altitude(probe);
        if grounded {
            probe.y = p.y;
        }
        if altitude.height.y <= probe.y {
            p.y = altitude.height.y;
            grounded = true;
            if stage.attributes[altitude.height.attribute.unwrap_or_default() as u8 as usize] == 15
            {
                return WATER;
            }
            if let Some(normal) = altitude.steep_normal {
                p.x += normal.x * radius;
                p.z += normal.z * radius;
                grounded = false;
            }
        }
        if grounded { result } else { result | AIR }
    }
}
