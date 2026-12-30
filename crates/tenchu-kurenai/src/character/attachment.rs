//! Wall attachment probes. The two shoulders are checked independently.
use super::{Character, ledge::heading, walls::xz_squared};
use crate::{
    Stage,
    collision::{Query, Search},
    ground::{Diagonal, Ground, Trace},
    math::{normalized, wrap},
    motion::Model,
};
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, FRAC_PI_4, PI};
use tenchu_assets::kurenai::collision::Group;

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Attachment {
    pub facing: f32,
    pub contact_facing: f32,
    pub move_facing: f32,
    pub corner: i8,
    pub corner_frames: i16,
    pub turned: i8,
}

const WALL: Query = Query {
    mask: 0x840000,
    exclude: 0,
    player: false,
};
const FORBIDDEN: u32 = 0x100000;
const MAX_BEND: f32 = 0.83775806;

fn angle(v: Vec3) -> f32 {
    wrap(crate::math::atan2(v.x, v.z))
}

#[derive(Clone, Copy)]
struct Shoulder {
    position: Vec3,
    normal: Vec3,
    flags: Option<u32>,
}

struct Wall<'a> {
    ground: Ground<'a>,
    groups: &'a [Group],
}

impl Ground<'_> {
    pub(super) fn terrain_normal(
        &self,
        origin: Vec3,
        direction: Vec3,
        distance: f32,
    ) -> Option<Vec3> {
        let size = self.grid_size();
        let stride = size * 0.5;
        let step = direction * stride;
        let mut p = origin;
        let mut previous = (-1, -1);
        for _ in 0..=(distance / stride) as i32 {
            let cell = ((p.x / size) as i32, (p.z / size) as i32);
            if previous != cell {
                previous = cell;
                let quad = self.quad(p)?;
                if let Some((normal, _)) = quad.wall_projection(origin, size, distance) {
                    return Some(normal);
                }
            }
            p += step;
        }
        None
    }
}

impl<'a> Wall<'a> {
    fn new(stage: &'a Stage) -> Self {
        Self {
            ground: Ground::new(stage),
            groups: &stage.groups,
        }
    }

    fn shoulder(&self, p: Vec3, direction: Vec3, range: f32) -> Option<Shoulder> {
        let delta = direction * range;
        if let Some(hit) = WALL.search(self.groups, p, delta, Search::Line).line {
            let flags = hit.surface(self.groups).flags;
            if flags & 4 == 0 {
                return Some(Shoulder {
                    position: hit.position,
                    normal: hit.normal(self.groups),
                    flags: Some(flags),
                });
            }
        }
        let Trace::Hit { position, normal } = self.ground.trace(p, p + delta, Diagonal::Adaptive)
        else {
            return None;
        };
        let (lo, hi) = self.ground.quad(position)?.extents();
        (lo - hi < -160.0).then_some(Shoulder {
            position,
            normal,
            flags: None,
        })
    }

    fn contact_normal(
        &self,
        player: &Character,
        origin: Vec3,
        yaw: f32,
        range: f32,
        moving: bool,
        input: bool,
    ) -> Option<Vec3> {
        let movement = heading(yaw) * range;
        let hits = WALL.search(
            self.groups,
            origin,
            movement,
            Search::Many {
                radius: player.radius,
                capacity: 16,
            },
        );
        let rejects = |normal: Vec3| moving && wrap(yaw - angle(-normal)).abs() < 1.3962634;
        if let Some(hit) = hits.line {
            let normal = hit.normal(self.groups);
            if hit.surface(self.groups).flags & FORBIDDEN != 0
                || normal.y.abs() > 0.3
                || rejects(normal)
            {
                return None;
            }
            return Some(normalized(normal.with_y(0.0)));
        }
        for hit in hits.contacts {
            if hit.distance >= player.body_radius {
                continue;
            }
            if hit.surface(self.groups).flags & FORBIDDEN != 0 {
                return None;
            }
            if input {
                let delta = hit.position - origin;
                if (delta.x == 0.0 && delta.z == 0.0)
                    || wrap((angle(delta) - yaw) - PI).abs() > FRAC_PI_4
                {
                    return None;
                }
            }
            let normal = hit.normal(self.groups);
            if normal.y.abs() <= 0.3 && !rejects(normal) {
                return Some(normalized(normal.with_y(0.0)));
            }
        }
        for direction in [Vec3::X, Vec3::NEG_Z, Vec3::NEG_X, Vec3::Z] {
            if moving && (movement.x * direction.x > 0.0 || movement.z * direction.z > 0.0) {
                continue;
            }
            if let Some(n) =
                self.ground
                    .terrain_normal(origin, direction, range + self.ground.grid_size())
            {
                return Some(n);
            }
        }
        None
    }
}

fn facing(direction: f32, first: Vec3, second: Vec3) -> f32 {
    let line = angle(second - first);
    wrap(if wrap(direction - line) < 0.0 {
        line - FRAC_PI_2
    } else {
        line + FRAC_PI_2
    })
}

impl Character {
    pub(crate) fn attach(
        &mut self,
        stage: &Stage,
        moving: bool,
        level: u8,
        move_direction: f32,
    ) -> bool {
        let wall = Wall::new(stage);
        let input = level > 1;
        let yaw = if input {
            move_direction
        } else {
            wrap(self.rotation.y)
        };
        let range = self.radius * if input { 1.6 } else { 1.3 };
        let origin = self.stage_position - Vec3::Y * 160.0;
        let Some(normal) = wall.contact_normal(self, origin, yaw, range, moving, input) else {
            return false;
        };
        let offset = (heading(wrap(angle(normal) + FRAC_PI_2)) * 0.86) * self.body_radius;
        let mut p = (origin + offset).with_y(self.stage_position.y - 60.0);
        let direction = normalized((-normal).with_y(0.0));
        let Some(first) = wall.shoulder(p, direction, range) else {
            return false;
        };
        if first.flags.is_none()
            && !wall
                .ground
                .player_eyes(p.with_y(origin.y), direction, range * 2.0)
                .0
        {
            return false;
        }
        p -= offset * 2.0;
        let Some(second) = wall.shoulder(p, direction, range) else {
            return false;
        };
        if let Some(flags) = second.flags {
            if flags & FORBIDDEN != 0 {
                return false;
            }
        } else if !wall
            .ground
            .player_eyes(self.position.with_y(origin.y), direction, range * 2.0)
            .0
        {
            return false;
        }
        if wrap(angle(first.normal) - angle(second.normal)).abs() > MAX_BEND {
            return false;
        }
        let middle = (first.position + second.position) * 0.5;
        let facing = facing(
            angle(middle - self.stage_position),
            first.position,
            second.position,
        );
        self.position = (middle - heading(facing) * self.body_radius).with_y(self.position.y);
        self.movement.x += self.position.x - self.stage_position.x;
        self.movement.z += self.position.z - self.stage_position.z;
        self.attachment.facing = facing;
        self.attachment.contact_facing = facing;
        self.change_action(0x1c);
        true
    }
}

struct Probe {
    travel: f32,
    flags: Option<u32>,
}

impl Wall<'_> {
    fn probe(&self, mut p: Vec3, direction: Vec3, range: f32) -> Option<Probe> {
        let size = self.ground.grid_size();
        let step = direction * size;
        let origin = p;
        let mut travel = 0.0;
        for _ in 0..=(range / size) as i32 {
            if self.ground.player_altitude(p).height.y < p.y {
                return Some(Probe {
                    travel: travel - size,
                    flags: None,
                });
            }
            p += step;
            travel += size;
        }
        let hit = WALL
            .search(self.groups, origin, direction * range, Search::Line)
            .line?;
        let flags = hit.surface(self.groups).flags;
        (flags & 4 == 0).then_some(Probe {
            travel: hit.distance,
            flags: Some(flags),
        })
    }
}

impl Ground<'_> {
    pub(super) fn steep_ahead(&self, mut p: Vec3, direction: Vec3, range: f32) -> Option<Vec3> {
        let size = self.grid_size();
        let step = direction * size;
        for _ in 0..=(range / size) as i32 {
            if let Some(quad) = self.quad(p) {
                let (lo, hi) = quad.extents();
                if p.y >= lo && lo - hi < -(size * 1.72).max(60.0) {
                    return Some(p - step);
                }
            }
            p += step;
        }
        None
    }
}

impl Character {
    fn stop_slide(&mut self, corner: bool) {
        self.movement.x = 0.0;
        self.movement.z = 0.0;
        if corner {
            self.attachment.corner = 10;
        }
    }

    pub(super) fn slide(&mut self, stage: &Stage, model: &mut Model) {
        let movement = self.movement.with_y(0.0);
        if normalized(movement) == Vec3::ZERO {
            return;
        }
        let wall = Wall::new(stage);
        let direction = -heading(self.attachment.move_facing);
        let distance = xz_squared(movement).sqrt() + 50.0;
        let origin = self.previous_stage_position;
        let low = origin - Vec3::Y * 60.0;
        let ahead = wall.probe(low, direction, distance + 40.0);
        if let Some(hit) = &ahead
            && hit.travel < distance + 5.0
            && (hit.flags.is_some()
                || wall
                    .ground
                    .steep_ahead(low, direction, distance + 5.0)
                    .is_some())
        {
            return self.stop_slide(false);
        }
        let offset = direction * distance * 0.86;
        let mut p = origin + (offset + movement);
        p.y = origin.y - 160.0;
        let facing_in = heading(self.rotation.y);
        let Some(upper) = wall.probe(p, facing_in, self.body_radius + 50.0) else {
            return self.stop_slide(true);
        };
        if upper.flags.unwrap_or(0) & FORBIDDEN != 0 {
            return self.stop_slide(self.attachment.corner_frames != 0);
        }
        p.y = low.y;
        let range = self.radius * 1.2;
        let Some(first) = wall.shoulder(p, facing_in, range) else {
            return self.stop_slide(true);
        };
        if first.flags.unwrap_or(0) & FORBIDDEN != 0 {
            return self.stop_slide(false);
        }
        p -= offset * 2.0;
        let second = wall.shoulder(p, facing_in, range).unwrap_or(Shoulder {
            normal: -facing_in,
            position: p - (-facing_in * self.radius),
            flags: None,
        });
        let yaw = facing(model.angles.y, first.position, second.position);
        if wrap(angle(first.normal) - angle(second.normal)).abs() > MAX_BEND
            || wrap(yaw - model.angles.y).abs() > FRAC_PI_3
        {
            return self.stop_slide(self.attachment.corner_frames != 0);
        }
        self.attachment.facing = yaw;
        self.attachment.contact_facing = yaw;
        self.rotation.y = yaw;
        model.set_direction(self.rotation);
        let middle = (first.position + second.position) * 0.5 - heading(yaw) * self.body_radius;
        self.movement.x = middle.x - origin.x;
        self.movement.z = middle.z - origin.z;
        if direction.dot(self.movement) < 0.0 {
            self.movement.x = direction.x * 2.0;
            self.movement.z = direction.z * 2.0;
        } else if distance * 1.1 < self.body_radius + xz_squared(self.movement).sqrt() {
            self.movement = normalized(self.movement);
            self.movement.x *= distance - self.body_radius;
            self.movement.z *= distance - self.body_radius;
        }
        if ahead.is_none() {
            let far = low + direction * (distance + 40.0);
            self.attachment.turned = wall
                .probe(far, facing_in, self.body_radius * 2.5)
                .map_or(0, |hit| if hit.flags.is_some() { 2 } else { 1 });
            if self.attachment.turned != 0 {
                self.attachment.corner_frames = 0;
            } else if self.attachment.corner_frames < 100 {
                self.attachment.corner_frames += 1;
            }
        }
        self.attachment.corner = 0;
    }
}
