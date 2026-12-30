mod air;
mod ceiling;
mod pair;
mod squat;
mod substitution;
mod swim;
use super::Character;
use crate::{
    collision::{Query, Search},
    ground::Ground,
    math::{normalized, sin_cos},
};
use glam::{Vec2, Vec3};
use tenchu_assets::kurenai::collision::Group;

pub(super) fn xz_squared(v: Vec3) -> f32 {
    v.x * v.x + v.z * v.z
}

#[derive(Default)]
pub(crate) struct Corrections {
    min: Vec2,
    max: Vec2,
}

impl Corrections {
    fn add(&mut self, v: Vec3) {
        let correction = Vec2::new(v.x, v.z);
        self.min = self.min.min(correction);
        self.max = self.max.max(correction);
    }

    pub(crate) fn any(&self) -> bool {
        self.min != Vec2::ZERO || self.max != Vec2::ZERO
    }

    pub(crate) fn result(&self) -> Vec2 {
        let mut v = self.min + self.max;
        for i in 0..2 {
            if self.min[i] < 0.0 && self.max[i] > 0.0 {
                v[i] *= 0.5;
            }
        }
        v
    }
}

impl Character {
    fn pending_push(&mut self) {
        if self.action_flags2 & 0x2000 == 0 {
            return;
        }
        for (i, axis) in [0, 2].into_iter().enumerate() {
            let push = &mut self.wall_push[i];
            let movement = &mut self.movement[axis];
            if (*push > 0.0 && *movement < 0.0) || (*push < 0.0 && *movement > 0.0) {
                *movement = push.clamp(-5.0, 5.0);
                *push -= *movement;
            } else if (*push > 0.0 && *push > *movement) || (*push < 0.0 && *push < *movement) {
                *movement = *push;
            }
        }
        if self.wall_push == Vec2::ZERO {
            self.action_flags2 &= !0x2000;
        }
    }

    fn apply_corrections(&mut self, original: Vec3, limit: f32) {
        if original.y != self.movement.y {
            let difference = original.y - self.movement.y;
            self.stage_position.y -= difference;
            self.position.y -= difference;
        }
        for (i, axis) in [0, 2].into_iter().enumerate() {
            let initial = original[axis];
            let corrected = &mut self.movement[axis];
            if initial == *corrected {
                self.wall_push[i] = 0.0;
                continue;
            }
            self.action_flags2 |= 0x400;
            if (initial >= 0.0 && *corrected < 0.0)
                || (initial <= 0.0 && *corrected > 0.0)
                || initial.abs() < corrected.abs()
            {
                let step = corrected.clamp(-limit, limit);
                self.wall_push[i] = *corrected - step;
                if step != *corrected {
                    *corrected = step;
                    self.action_flags2 |= 0x2000;
                }
            }
            self.stage_position[axis] -= initial - *corrected;
        }
    }

    pub(super) fn normal_move(
        &mut self,
        stage: &crate::Stage,
        ground: &Ground,
        model: Option<&mut crate::motion::Model>,
    ) {
        let groups = &stage.groups;
        self.action_flags2 &= !0x30400;
        self.wall_normal = Vec3::ZERO;
        self.stage_position += self.movement;
        self.movement.x = self.stage_position.x - self.previous_stage_position.x;
        self.movement.z = self.stage_position.z - self.previous_stage_position.z;
        if self.movement == Vec3::ZERO && self.action_flags2 & 0x2000 == 0 {
            self.action_flags &= !1;
            self.contact_position.y = self.stage_position.y;
            return;
        }
        self.action_flags |= 1;
        let movement = self.movement;
        self.pending_push();
        let sky_hit = if self.action_flags & 8 != 0 {
            if let Some(model) = model {
                self.slide(stage, model);
            }
            false
        } else if self.action_flags & 0x20000000 != 0 {
            self.swim_walls(stage, ground);
            false
        } else if self.action_flags & 0x80000000 != 0 {
            self.ceiling_walls(
                groups,
                ground,
                model.map_or(self.position, |m| m.translation),
            );
            false
        } else if self.action == 9 && self.control_type == 0 {
            self.squat_walls(groups, ground);
            false
        } else {
            let sky_hit = if self.action == 0x1a && self.ledge.flags & 4 != 0 {
                self.hanging_move(stage, model.map_or(self.position, |m| m.translation));
                false
            } else if self.action_flags & 0x44 == 4 && self.category != 0x13ec {
                // Player_WallHit_SkyMove seeds the ceiling probe only on a
                // sweep. Motionless jump startup can reuse the last landing.
                if let Some(model) = model {
                    self.ceiling_height = model.world_bounds[0].y;
                }
                self.sky_move(groups, self.previous_stage_position)
            } else {
                self.ground_move(groups, self.previous_stage_position);
                if self.control_type != 0 {
                    self.water_edge(stage, ground);
                }
                false
            };
            self.extra_walls(ground, self.previous_stage_position);
            sky_hit
        };
        self.apply_corrections(movement, if sky_hit { 12.0 } else { 5.0 });
    }

    fn ground_move(&mut self, groups: &[Group], mut probe: Vec3) {
        let enemy = self.control_type != 0;
        let previous_y = probe.y;
        let horizontal = self.movement.with_y(0.0);
        let (distance, direction, fast) = if horizontal == Vec3::ZERO {
            let (s, c) = sin_cos(self.rotation.y);
            (self.radius, Vec3::new(-s, 0.0, -c), false)
        } else {
            let speed = xz_squared(horizontal).sqrt();
            (speed + self.radius, normalized(horizontal), speed >= 4.0)
        };
        if self.motion == 0x62 {
            probe.y = self.stage_position.y - 60.0;
        } else {
            probe.y -= 60.0 + self.movement.y;
        }
        let query = Query {
            mask: 0x840000,
            exclude: 0,
            player: false,
        };
        let ahead = if enemy && self.action_flags & 0x30e410 == 0 {
            50.
        } else {
            0.
        };
        let hits = query.search(
            groups,
            probe,
            direction * (ahead + distance),
            Search::Many {
                radius: self.radius,
                capacity: 16,
            },
        );
        if hits.count() == 0 {
            return;
        }
        let mut extrema = Corrections::default();
        extrema.add(self.movement);
        let mut destination = self.stage_position + self.movement;
        let mut touched = false;
        if let Some(contact) = hits.line {
            let face = contact.surface(groups);
            if enemy {
                self.flags |= 0x10;
            }
            if face.flags & 0x20 != 0
                || enemy
                    && face
                        .vertices
                        .iter()
                        .filter(|v| previous_y - v[1] > 340.)
                        .count()
                        >= 2
            {
                self.flags |= 0x1000;
            }
            let normal = contact.normal(groups);
            self.wall_normal += normal;
            if !enemy || distance >= contact.distance {
                let step = normal * (distance - contact.distance);
                if enemy {
                    destination.x += step.x;
                    destination.z += step.z;
                }
                extrema.add(step);
                touched = true;
            }
        }
        for contact in hits.contacts {
            let distance = if contact.distance < self.radius {
                contact.distance
            } else if fast {
                let d = contact.position.distance(destination);
                if d >= self.radius {
                    continue;
                }
                d
            } else {
                continue;
            };
            if contact.surface(groups).flags & 0x20 != 0 {
                self.flags |= 0x1000;
            }
            let normal = contact.normal(groups);
            if normal.y.abs() < 0.9 {
                extrema.add(normal * (self.radius - distance));
                self.wall_normal += normal;
                touched = true;
            }
        }
        if touched {
            let step = extrema.result();
            self.movement.x = step.x;
            self.movement.z = step.y;
        }
    }
}

impl Ground<'_> {
    fn wall_boundary(&self, mut p: Vec3, axis: usize, movement: f32) -> Option<f32> {
        let grid = self.grid_size();
        let end = p[axis] + movement;
        let positive = movement > 0.0;
        let mut remaining = movement;
        loop {
            if let Some(quad) = self.quad(p) {
                let v = quad.vertices;
                let (mut min, mut max) = (0, 0);
                for index in 1..4 {
                    if v[index].y < v[min].y {
                        min = index;
                    } else if v[index].y > v[max].y {
                        max = index;
                    }
                }
                if p.y >= v[min].y && (v[min].y - v[max].y) / grid <= -1.72 {
                    // X grows to the right, Z falls as the row increases.
                    let high_side = |i: usize| if axis == 0 { i & 1 != 0 } else { i < 2 };
                    let (side, boundary) = if high_side(min) != high_side(max) {
                        (high_side(min), v[max][axis])
                    } else if axis == 0 {
                        (positive, if positive { v[0].x } else { v[1].x })
                    } else {
                        (positive, if positive { v[0].z } else { v[2].z })
                    };
                    if side == positive
                        && (if positive {
                            end >= boundary
                        } else {
                            end <= boundary
                        })
                    {
                        return Some(boundary);
                    }
                }
            }
            if (positive && remaining <= 0.0) || (!positive && remaining >= 0.0) {
                return None;
            }
            p[axis] += remaining.clamp(-grid, grid);
            remaining += if positive { -grid } else { grid };
        }
    }
}

impl Character {
    fn extra_walls(&mut self, ground: &Ground, mut p: Vec3) {
        if self.motion == 0x62 {
            p.y = self.stage_position.y - 60.0;
        } else {
            p.y -= 60.0;
        }
        if xz_squared(self.movement) >= 900.0 {
            let axes = if self.movement.x.abs() > self.movement.z.abs() {
                [0, 2]
            } else {
                [2, 0]
            };
            let mut probe = p;
            for axis in axes {
                let step = self.movement[axis];
                if step == 0.0 {
                    continue;
                }
                let radius = if step >= 0.0 {
                    self.radius
                } else {
                    -self.radius
                };
                if let Some(boundary) = ground.wall_boundary(probe, axis, radius + step) {
                    self.wall_normal[axis] = if step > 0.0 { -1.0 } else { 1.0 };
                    self.movement[axis] = (boundary - probe[axis]) - radius;
                }
                probe[axis] += self.movement[axis];
            }
        }
        self.ground_round(ground, p + self.movement);
    }

    fn low_wall_contacts(&self, groups: &[Group], position: Vec3) -> crate::collision::Hits {
        let horizontal = self.movement.with_y(0.0);
        let range = self.radius + xz_squared(horizontal).sqrt();
        let query = Query {
            player: false,
            ..super::ledge::WALL
        };
        query.search(
            groups,
            position,
            normalized(horizontal) * range,
            Search::Many {
                radius: self.radius,
                capacity: 16,
            },
        )
    }

    fn round_corrections(&mut self, ground: &Ground, p: Vec3) -> Corrections {
        ground.round_corrections(p, self.radius, &mut self.wall_normal)
    }

    fn ground_round(&mut self, ground: &Ground, p: Vec3) {
        let step = self.round_corrections(ground, p).result();
        self.movement.x += step.x;
        self.movement.z += step.y;
    }
}

impl crate::ground::Quad {
    pub(super) fn wall_projection(&self, p: Vec3, size: f32, range: f32) -> Option<(Vec3, f32)> {
        let (_, normal) = self.steep_face(p.y, size)?;
        let [a, b, _, d] = self.vertices;
        let projection = normal.dot(a - p);
        if projection <= 10.0 {
            let offset = normal * projection;
            let hit = p + offset;
            if a.x - 20.0 <= hit.x
                && hit.x <= 20.0 + b.x
                && d.z - 20.0 <= hit.z
                && hit.z <= 20.0 + a.z
            {
                let square = xz_squared(offset);
                if square < range * range {
                    return Some((normal, square));
                }
            }
        }
        None
    }
}

impl Ground<'_> {
    pub(crate) fn round_corrections(
        &self,
        p: Vec3,
        radius: f32,
        normal_sum: &mut Vec3,
    ) -> Corrections {
        let mut corrections = Corrections::default();
        let size = self.grid_size();
        let count = ((2.0 * radius) / size) as i32 + 2;
        let mut sample = p;
        sample.z -= radius;
        for _ in 0..count {
            sample.x = p.x - radius;
            for _ in 0..count {
                let Some(quad) = self.quad(sample) else {
                    // A miss drops accumulated corrections but retains the normal.
                    return Corrections::default();
                };
                if let Some((normal, square)) = quad.wall_projection(p, size, radius) {
                    corrections.add(normal * (radius - square.sqrt()));
                    *normal_sum += normal;
                }
                sample.x += size;
            }
            sample.z += size;
        }
        corrections
    }
}
