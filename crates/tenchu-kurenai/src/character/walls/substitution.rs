use super::{Character, Corrections, Ground, Query, Search, Vec3, normalized, sin_cos};
use crate::Stage;

impl Corrections {
    fn opposed(&self) -> bool {
        (0..2).any(|i| self.min[i] < 0.0 && self.max[i] > 0.0)
    }
}

impl Character {
    pub(crate) fn warp_probe(
        &mut self,
        stage: &Stage,
        origin: &mut Vec3,
        destination: &mut Vec3,
        facing: f32,
    ) -> bool {
        self.radius = self.body_radius;
        let (s, c) = sin_cos(facing);
        let mut movement = Vec3::new(200.0 * s, 0.0, 200.0 * c);
        let mut probe = *origin + movement;
        probe.y -= 120.0;
        let down = Vec3::Y * 240.0;
        destination.y = origin.y;
        let first = Query {
            mask: 0x860080,
            exclude: 0,
            player: false,
        };
        let hits = first.search(
            &stage.groups,
            probe,
            down,
            Search::Many {
                radius: self.radius,
                capacity: 16,
            },
        );
        if let Some(hit) = hits.line {
            if hit.surface(&stage.groups).flags & 0x840080 != 0 {
                return false;
            }
            destination.y = hit.position.y;
        }
        let mut corrections = Corrections::default();
        for hit in hits.contacts {
            if hit.distance < self.radius && hit.surface(&stage.groups).flags & 0x840000 != 0 {
                corrections.add(hit.normal(&stage.groups) * (self.radius - hit.distance));
            }
        }
        if corrections.opposed() {
            return false;
        }
        let ground = Ground::new(stage);
        let value = ground.player_altitude(self.position).height.y;
        if (origin.y - value).abs() >= 120.0 {
            return false;
        }
        if destination.y > value {
            origin.y = value;
        }
        self.movement = Vec3::ZERO;
        let terrain = self.round_corrections(&ground, probe);
        let step = terrain.result();
        self.movement.x += step.x;
        self.movement.z += step.y;
        if terrain.opposed() {
            return false;
        }
        let from = *origin - Vec3::Y * 60.0;
        let extra = corrections.min + corrections.max;
        movement.x += self.movement.x + extra.x;
        movement.z += self.movement.z + extra.y;
        movement.y = (destination.y - 180.0) - from.y;
        destination.x = from.x + movement.x;
        destination.z = from.z + movement.z;
        let query = Query {
            mask: 0x860000,
            ..first
        };
        let blocked = |p, v| {
            query
                .search(
                    &stage.groups,
                    p,
                    v,
                    Search::Nearest {
                        radius: self.radius,
                    },
                )
                .line
                .is_some()
        };
        if blocked(from, movement) {
            return false;
        }
        // The normalized displacement is the origin here. The direction
        // argument still contains the vertical 240-unit probe.
        if ground
            .terrain_normal(normalized(movement), down, movement.length())
            .is_some()
        {
            return false;
        }
        let from = self.stage_position - Vec3::Y * 180.0;
        movement = *destination - from;
        movement.y = (destination.y - 60.0) - from.y;
        !blocked(from, movement)
    }
}
