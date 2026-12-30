//! Ningu movement and collision. A sweep always resolves terrain X before Z.
use crate::{
    Stage,
    collision::{Query, Search},
    ground::{Ground, Quad},
    math::{normalized, sin_cos, wrap},
};
use glam::Vec3;

pub const WALL: u8 = 1;
pub const GROUND: u8 = 2;
pub const CEILING: u8 = 4;
pub const DEEP_WATER: u8 = 8;

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Body {
    pub position: Vec3,
    pub velocity: Vec3,
    pub normal: Vec3,
    pub radius: f32,
    pub offset: f32,
    pub flags: u32,
}

#[derive(Default)]
struct Cave {
    boundary: Vec3,
    normal: Vec3,
    inside: [bool; 3],
}

impl Quad {
    fn cave(self, position: Vec3, size: f32) -> Cave {
        let mut result = Cave {
            boundary: position,
            ..Default::default()
        };
        if position.y < self.extents().0 {
            return result;
        }
        let [a, b, c, d] = self.vertices;
        for (axis, sign, left, right, far_left, far_right) in
            [(0, 1.0, a, b, c, d), (2, -1.0, a, c, b, d)]
        {
            for (sign, a, b, c, d) in [
                (sign, left, right, far_left, far_right),
                (-sign, right, left, far_right, far_left),
            ] {
                let first = a.y - b.y;
                let other = c.y - d.y;
                let (drop, base) = if first > other {
                    (other, d.y)
                } else {
                    (first, b.y)
                };
                if drop / size <= -1.72 {
                    let limit = b[axis] + (position.y - base) * (-sign * size) / drop;
                    result.boundary[axis] = limit;
                    result.normal[axis] = sign;
                    result.inside[axis] = if sign > 0.0 {
                        position[axis] <= limit
                    } else {
                        position[axis] >= limit
                    };
                    break;
                }
            }
        }
        result.normal = normalized(result.normal);
        result
    }
}

pub fn ground_position(ground: &Ground, p: Vec3) -> Option<(f32, u8)> {
    let quad = ground.quad(p)?;
    let (min, max) = quad.extents();
    if p.y < min || (min - max) / ground.grid_size() < -1.72 {
        return None;
    }
    let height = ground.height(p).y;
    (height <= p.y).then_some((height, quad.attribute as u8))
}

struct Sweep {
    start: Vec3,
    step: Vec3,
    sum: Vec3,
    normalize: bool,
    result: u8,
}

impl Sweep {
    fn background(&mut self, body: &mut Body, stage: &Stage) {
        let radius = body.radius;
        let reach = radius + (self.step.x * self.step.x + self.step.z * self.step.z).sqrt();
        let query = Query {
            mask: 0x60000,
            exclude: 0,
            player: false,
        };
        let hits = query.search(
            &stage.groups,
            self.start,
            self.step,
            Search::Many {
                radius,
                capacity: 16,
            },
        );
        let mut min = Vec3::ZERO;
        let mut max = Vec3::ZERO;
        let contacts = hits.line.iter().map(|h| (h, true)).chain(
            hits.contacts
                .iter()
                .filter(|h| h.distance < radius)
                .map(|h| (h, false)),
        );
        for (hit, line) in contacts {
            let flags = hit.surface(&stage.groups).flags;
            let normal = hit.normal(&stage.groups);
            if flags & 0x20000 != 0 {
                if flags & 0x80 != 0 {
                    body.flags |= 0x20000;
                }
                let steep = normal.y > -0.7;
                if steep {
                    self.sum += normal;
                    self.normalize = true;
                }
                body.position.y = hit.position.y;
                self.step.y = 0.0;
                self.result |= GROUND;
                if stage.attributes[((flags >> 8) & 7) as usize] == 15 {
                    self.result |= DEEP_WATER;
                }
                if line && steep {
                    break;
                }
            } else if line || flags & 0x40000 != 0 {
                if flags & 0x400000 != 0 {
                    body.flags |= 0x40000;
                }
                if normal.y > 0.7 && (line || self.step.y < 0.0) {
                    self.step.y = if line { 0.0 } else { 1.0 };
                    self.sum.y += 1.0;
                    self.result |= CEILING;
                } else {
                    self.sum += normal;
                    self.normalize = true;
                    self.result |= WALL;
                    let push = normal * (reach - hit.distance);
                    min = min.min(push);
                    max = max.max(push);
                }
            }
        }
        if self.result & (WALL | CEILING) != 0 {
            self.step.x += min.x + max.x;
            self.step.z += min.z + max.z;
        }
    }

    fn axis(&mut self, ground: &Ground, mut probe: Vec3, radius: f32, axis: usize) -> bool {
        let other = 2 - axis;
        let sign = if self.step[axis] < 0.0 { -1.0 } else { 1.0 };
        probe[axis] = self.start[axis] - sign * radius;
        let end = self.step[axis] + (self.start[axis] + sign * radius);
        let size = ground.grid_size();
        let mut last = false;
        loop {
            let Some(quad) = ground.quad(probe) else {
                return false;
            };
            let cave = quad.cave(probe, size);
            let facing = cave.normal[axis];
            let limit = cave.boundary[axis];
            if facing != 0.0 {
                if facing * sign < 0.0 {
                    if cave.inside[axis] || sign * (end - limit) >= 0.0 {
                        self.step[axis] = (limit - self.start[axis]) - sign * radius;
                        self.sum[axis] += facing;
                        self.normalize = true;
                        self.result |= WALL;
                    }
                    break;
                } else if cave.inside[axis] {
                    let correction = (limit - self.start[axis]) + sign * radius;
                    if sign * correction > sign * self.step[axis] {
                        self.step[axis] = correction;
                    }
                    break;
                }
            } else if cave.inside[other] {
                self.step[axis] = 0.0;
                self.sum[axis] -= sign;
                self.sum[other] += cave.normal[other];
                self.normalize = true;
                // On Z a sideways penetration is treated as a landing.
                self.result |= if axis == 2 { GROUND } else { WALL };
                break;
            }
            if last {
                break;
            }
            probe[axis] += sign * size;
            if sign * (probe[axis] - end) > 0.0 {
                probe[axis] = end;
                last = true;
            }
        }
        true
    }
}

impl Body {
    pub fn sweep(&mut self, stage: &Stage) -> u8 {
        let ground = Ground::new(stage);
        let mut sweep = Sweep {
            start: self.position + Vec3::Y * (self.offset - 10.0),
            step: self.velocity,
            sum: Vec3::ZERO,
            normalize: false,
            result: 0,
        };
        sweep.background(self, stage);
        let mut probe = sweep.start;
        if sweep.result & GROUND != 0 {
            probe.y = self.position.y + self.offset - 10.0;
        }
        for axis in [0, 2] {
            if !sweep.axis(&ground, probe, self.radius, axis) {
                self.flags |= 0x10;
                return 0;
            }
            probe.x = sweep.start.x + sweep.step.x;
        }
        self.position += sweep.step;
        probe = self.position;
        probe.y += self.offset;
        if let Some((height, attribute)) = ground_position(&ground, probe) {
            self.position.y = height - self.offset;
            sweep.result |= GROUND;
            if stage.attributes[attribute as usize] == 15 {
                sweep.result |= DEEP_WATER;
            }
        }
        if sweep.result & GROUND != 0 {
            self.flags &= !0x40000;
        }
        if sweep.normalize {
            self.normal = normalized(sweep.sum);
        }
        sweep.result
    }

    pub fn advance(&mut self, stage: &Stage, speed: &mut f32, gravity: f32, drag: f32) -> u8 {
        let hit = self.sweep(stage);
        if hit == 0 {
            self.velocity.y += gravity;
            *speed = (*speed - drag).max(0.0);
        } else if hit & GROUND == 0 && hit & CEILING != 0 {
            self.velocity.y = 0.0;
        }
        hit
    }

    pub fn reflect(&self, direction: &mut Vec3) -> f32 {
        if direction.x == 0.0 && direction.z == 0.0 {
            return 0.0;
        }
        if self.normal.x == 0.0 && self.normal.z == 0.0 {
            direction.x *= -1.0;
            direction.z *= -1.0;
            *direction = normalized(*direction);
            return wrap(crate::math::atan2(direction.x, direction.z));
        }
        let incoming = wrap(crate::math::atan2(direction.x, direction.z));
        let normal = wrap(crate::math::atan2(self.normal.x, self.normal.z));
        let angle = wrap(wrap(normal - incoming) + normal);
        let (sin, cos) = sin_cos(angle);
        *direction = Vec3::new(-sin, 0.0, -cos);
        angle
    }
}

pub fn move_power(vertical: f32) -> f32 {
    if vertical < 0.0 {
        vertical.max(-0.42) * 26.0
    } else {
        1.6
    }
}
