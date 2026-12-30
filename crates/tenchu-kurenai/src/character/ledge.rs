//! Roof and terrain probes shared by jumping, falling and rope movement.
use super::Character;
use crate::{
    Stage,
    collision::{Contact, Query, Search},
    ground::Ground,
    math::{normalized, sin_cos, wrap},
    motion::Model,
};
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, PI};
use tenchu_assets::kurenai::collision::Face;

#[derive(Default, Debug, serde::Serialize, serde::Deserialize)]
pub struct Ledge {
    pub anchor: Vec3,
    pub facing: f32,
    pub goal: f32,
    pub axis: bool,
    pub optional: bool,
    pub flags: u16,
}

pub(super) fn heading(angle: f32) -> Vec3 {
    let (sin, cos) = sin_cos(angle);
    Vec3::new(sin, 0.0, cos)
}

pub(super) const WALL: Query = Query {
    mask: 0x840000,
    exclude: 0,
    player: true,
};
pub(super) const FLOOR: Query = Query {
    mask: 0x20000,
    exclude: 0,
    player: true,
};

pub(super) fn optional(face: &Face, normal: Vec3) -> bool {
    let [a, b, c] = face.vertices.map(Vec3::from);
    let range = a.max(b).max(c) - a.min(b).min(c);
    face.flags & 2 != 0 || range.y < 20.0 || !(normal[0].abs() < 0.1 || normal[2].abs() < 0.1)
}

fn facing_wall(x: f32, z: f32) -> f32 {
    if z < 0.0 {
        wrap(crate::math::atan(x / z))
    } else if z > 0.0 {
        wrap(crate::math::atan(x / z) + PI)
    } else if x < 0.0 {
        FRAC_PI_2
    } else {
        -FRAC_PI_2
    }
}

fn extent([a, b, c]: [Vec3; 3], axis: usize) -> [Vec3; 2] {
    let mut lo = a;
    let mut hi = a;
    for v in [b, c] {
        if v[axis] < lo[axis] {
            lo = v;
        } else if v[axis] > hi[axis] {
            hi = v;
        }
    }
    [lo, hi]
}

fn square(face: &Face, normal: Vec3, point: Vec3, position: Vec3, yaw: f32) -> Option<Ledge> {
    let vertices = face.vertices.map(Vec3::from);
    let direction = (point - (position + heading(yaw) * 100.0)).with_y(0.0);
    let slope = if direction.x == 0.0 {
        0.0
    } else {
        direction.z / direction.x
    };
    let intercept = point.z - slope * point.x;
    let start = normalized(direction) * -40.0 + position;
    let low = point.min(start);
    let high = point.max(start);
    let [x0, x1] = extent(vertices, 0);
    let [z0, z1] = extent(vertices, 2);
    // A failed intersection on the first matching edge ends the search.
    let (axis, edge, facing, [min, max]) = if low.z <= z0.z && z0.z <= high.z {
        (2, z0, PI, [x0, x1])
    } else if low.z <= z1.z && z1.z <= high.z {
        (2, z1, 0.0, [x0, x1])
    } else if low.x <= x0.x && x0.x <= high.x {
        (0, x0, -FRAC_PI_2, [z0, z1])
    } else if low.x <= x1.x && x1.x <= high.x {
        (0, x1, FRAC_PI_2, [z0, z1])
    } else {
        return None;
    };
    let other = 2 - axis;
    let value = if axis == 0 {
        intercept + slope * edge.x
    } else if slope != 0.0 {
        (edge.z - intercept) / slope
    } else {
        point.x
    };
    if !(min[other] <= value && value <= max[other]) {
        return None;
    }
    let mut anchor = edge;
    anchor[other] = value;
    let interpolate = normal[axis].abs() < 0.1;
    if interpolate {
        anchor.y = if max[other] != min[other] {
            min.y + (value - min[other]) * (max.y - min.y) / (max[other] - min[other])
        } else {
            min.y
        };
    } else if normal[1] > -0.97 && edge.y == extent(vertices, 1)[0].y {
        return None;
    }
    // HoldCheck_Square's narrow bit is overwritten on return to Roof_HoldCheck.
    Some(Ledge {
        anchor,
        facing,
        goal: facing,
        axis: !interpolate,
        optional: false,
        flags: 0x40,
    })
}

impl Character {
    fn wall_anchor(&self, stage: &Stage, face: &Face, point: Vec3) -> Option<Ledge> {
        let direction = (point - self.stage_position).with_y(0.0);
        let offset = normalized(direction) * self.radius;
        let position = (self.stage_position - offset).with_y(25.0 + point.y);
        let hit = WALL
            .search(&stage.groups, position, direction + offset, Search::Line)
            .line?;
        let n = hit.normal(&stage.groups);
        let facing = facing_wall(-n.x, -n.z);
        let [a, b, c] = face.vertices.map(Vec3::from);
        let range = a.max(b).max(c) - a.min(b).min(c);
        Some(Ledge {
            anchor: hit.position.with_y(point.y),
            facing,
            goal: facing,
            axis: false,
            optional: true,
            flags: if range.x < 20.0 || range.z < 20.0 {
                0xc0
            } else {
                0x40
            },
        })
    }

    fn roof(&mut self, stage: &Stage, contact: Contact) -> Option<Ledge> {
        let face = contact.surface(&stage.groups);
        self.ground_type = ((face.flags >> 8) & 7) as u8;
        let normal = contact.normal(&stage.groups);
        if optional(face, normal) {
            self.wall_anchor(stage, face, contact.position)
        } else {
            square(
                face,
                normal,
                contact.position,
                self.stage_position,
                self.rotation.y,
            )
        }
    }
}

struct Clearance<'a> {
    stage: &'a Stage,
    ground: Ground<'a>,
    origin: Vec3,
    radius: f32,
    body_radius: f32,
}

impl Clearance<'_> {
    fn blocked(&self, ledge: &Ledge) -> bool {
        let radius = 0.6 * self.body_radius;
        let target = (ledge.anchor + heading(ledge.facing) * radius).with_y(ledge.anchor.y + 200.0);
        let movement = target - self.origin;
        let step = normalized(movement) * self.ground.grid_size();
        let mut probe = self.origin;
        let mut steps =
            1.0 + (radius + movement.x.abs().max(movement.z.abs())) / self.ground.grid_size();
        while steps > 0.0 {
            if self.ground.height(probe).y < target.y {
                return true;
            }
            probe += step;
            steps -= 1.0;
        }
        let groups = &self.stage.groups;
        let query = Query {
            mask: 0x860000,
            player: false,
            ..WALL
        };
        if query
            .search(groups, self.origin, movement, Search::Line)
            .line
            .is_some()
        {
            return true;
        }
        let query = Query {
            player: false,
            ..WALL
        };
        let hit = query.search(
            groups,
            target,
            -230.0 * Vec3::Y,
            Search::Many {
                radius: self.radius,
                capacity: 16,
            },
        );
        hit.line.is_some()
            || hit.contacts.iter().any(|h| {
                h.normal(groups).y > 0.7
                    && (h.position - target).with_y(0.0).length_squared() < radius * radius
            })
    }
}

fn edges(ground: &Ground, point: Vec3, limit: f32) -> (u8, Vec3) {
    let Some([a, b, c]) = ground.triangle(point) else {
        return (0, point);
    };
    let mut boundary = point.with_y(a.y.min(b.y).min(c.y));
    let mut edges = 0;
    for (axis, other, bit) in [(0, b, 1), (2, c, 4)] {
        let delta = a.y - other.y;
        if delta > limit {
            edges |= bit;
            boundary[axis] = a[axis];
        } else if delta < -limit {
            edges |= bit << 1;
            boundary[axis] = other[axis];
        }
    }
    (edges, boundary)
}

impl Character {
    fn terrain_ledge(&mut self, clearance: &Clearance, origin: Vec3, delta: Vec3) -> Option<Ledge> {
        let ground = &clearance.ground;
        let size = ground.grid_size();
        let mut probe = origin.with_y(origin.y + delta.y);
        // Both checks share the advanced probe. Order uses signed distances.
        let axes = if delta.x < delta.z { [2, 0] } else { [0, 2] };
        for axis in axes {
            let mut distance = delta[axis];
            let destination = probe[axis] + distance;
            if distance == 0.0 {
                continue;
            }
            let positive = distance > 0.0;
            let step = if positive { size } else { -size };
            let (bit, mask, facing) = match (axis, positive) {
                (0, true) => (1, 3, -FRAC_PI_2),
                (0, false) => (2, 3, FRAC_PI_2),
                (_, true) => (8, 12, PI),
                (_, false) => (4, 12, 0.0),
            };
            loop {
                let (found, boundary) = edges(ground, probe, 200.0);
                if found & bit != 0 {
                    let crossed = if positive {
                        destination >= boundary[axis]
                    } else {
                        destination <= boundary[axis]
                    };
                    if crossed && origin.y < boundary.y && boundary.y < probe.y {
                        let mut neighbor = probe;
                        neighbor[axis] += step;
                        if edges(ground, neighbor, 20.0).0 & mask != 0 {
                            break;
                        }
                        let mut anchor = probe.with_y(boundary.y);
                        anchor[axis] = boundary[axis];
                        let landing = ground.height(anchor - heading(facing) * (10.0 + size));
                        if (anchor.y - landing.y).abs() > 60.0 {
                            break;
                        }
                        if let Some(attr) = landing.attribute {
                            self.ground_type = attr as u8 & 7;
                        }
                        let ledge = Ledge {
                            anchor,
                            facing,
                            goal: facing,
                            axis: true,
                            optional: false,
                            flags: 0x20,
                        };
                        return (!clearance.blocked(&ledge)).then_some(ledge);
                    }
                } else if found != 0 {
                    break;
                }
                if (positive && distance <= 0.0) || (!positive && distance >= 0.0) {
                    break;
                }
                probe[axis] += distance.clamp(-size, size);
                distance -= step;
            }
        }
        None
    }

    pub(crate) fn try_hold(&mut self, stage: &Stage, model: &Model, game_flags: u32) {
        if self.life < 1.0
            || (0x13ec..0x2328).contains(&self.category)
            || self.action_flags & 0x4c0 != 0
            || self.action_flags2 & 0x90 != 0
        {
            return;
        }
        let forward = -heading(self.rotation.y);
        let y = if self.control_type == 0 {
            self.stage_position.y - self.height.abs() - 30.0
        } else {
            self.stage_position.y - 210.0
        };
        let position = (self.stage_position + forward * 10.0).with_y(y);
        let movement = (forward * 100.0).with_y(80.0);
        self.hold_probe(stage, model, position, movement, game_flags);
    }

    pub(crate) fn hold_probe(
        &mut self,
        stage: &Stage,
        model: &Model,
        origin: Vec3,
        delta: Vec3,
        game_flags: u32,
    ) -> bool {
        let blocked = if self.control_type == 0 { 1 } else { 4 };
        if game_flags & blocked != 0 {
            return false;
        }
        let hits = Query {
            mask: 0x860000,
            ..WALL
        }
        .search(
            &stage.groups,
            origin,
            delta,
            Search::Many {
                radius: self.radius,
                capacity: 16,
            },
        );
        let valid = |h: &Contact| h.surface(&stage.groups).flags & 0x850000 == 0;
        let contact = hits.line.filter(valid).or_else(|| {
            hits.contacts
                .into_iter()
                .find(|h| valid(h) && h.position.y <= origin.y + delta.y)
        });
        if contact.is_none() && hits.line.is_some() {
            return false;
        }
        let clearance = Clearance {
            stage,
            ground: Ground::new(stage),
            origin: model.bone_position(10),
            body_radius: self.body_radius,
            radius: self.radius,
        };
        let found = contact
            .and_then(|c| self.roof(stage, c))
            .filter(|ledge| {
                wrap(self.rotation.y - ledge.facing).abs() <= FRAC_PI_2 && !clearance.blocked(ledge)
            })
            .or_else(|| self.terrain_ledge(&clearance, origin, delta));
        let Some(ledge) = found else {
            return false;
        };
        self.ledge = ledge;
        self.change_action(0x1a);
        self.action_flags2 &= !0x40;
        self.action_flags |= 0x40;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::wall;

    #[test]
    fn slope_interpolates_along_the_edge_and_rejects_the_high_side() {
        let mut face = wall(0.0).faces[0];
        face.vertices = [
            [-100.0, -100.0, 0.0],
            [100.0, 0.0, 0.0],
            [100.0, 0.0, -100.0],
        ];
        let normal = normalized(Vec3::new(1.0, -2.0, 0.0));
        let p = Vec3::new(0.0, 0.0, -10.0);
        let ledge = square(&face, normal, p, Vec3::new(0.0, 75.0, 40.0), 0.0).unwrap();
        assert_eq!(ledge.anchor, Vec3::new(0.0, -50.0, 0.0));
        assert!(!ledge.axis);
        let high = Vec3::new(-130.0, 0.0, -10.0);
        assert!(square(&face, normal, p, high, -FRAC_PI_2).is_none());
        let low = Vec3::new(130.0, 0.0, -10.0);
        let ledge = square(&face, normal, p, low, FRAC_PI_2).unwrap();
        assert!(ledge.axis);
        assert_eq!(ledge.anchor.x, 100.0);
        assert_eq!(ledge.anchor.y, 0.0);
    }
}
