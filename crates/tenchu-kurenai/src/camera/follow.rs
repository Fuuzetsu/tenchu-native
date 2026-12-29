use super::{Camera, Frame, Pair, Vec3, normalized, pitch_around, wrap};
use crate::{
    collision::{Contact, Query, Search},
    ground::{Diagonal, Trace},
    math::sin_cos,
};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, FRAC_PI_4, FRAC_PI_6};

const PROBE: Query = Query {
    mask: 0xfffffff,
    exclude: 0x2050,
    player: false,
};

pub(super) fn line(stage: &super::Stage, from: Vec3, to: Vec3) -> Option<(Vec3, bool)> {
    trace(stage, from, to, true)
}

pub(super) fn trace(
    stage: &super::Stage,
    from: Vec3,
    to: Vec3,
    stop_at_edge: bool,
) -> Option<(Vec3, bool)> {
    let direction = to - from;
    let object = PROBE
        .search(&stage.groups, from, direction, Search::Line)
        .line;
    let end = object.map_or(to, |hit| hit.position);
    let (point, soft) = match super::Ground::new(stage).trace(from, end, Diagonal::Fixed) {
        Trace::Exit { position, .. } if stop_at_edge => (position, false),
        Trace::Hit { position, .. } => (position, false),
        Trace::Miss | Trace::Exit { .. } => {
            (end, object?.surface(&stage.groups).flags & 0x1000000 != 0)
        }
    };
    Some((from + normalized(direction) * point.distance(from), soft))
}

impl Frame<'_> {
    fn face(&self, origin: Vec3, direction: Vec3) -> Option<Contact> {
        PROBE
            .search(&self.stage.groups, origin, direction, Search::Line)
            .line
    }

    pub(super) fn line(&self, from: Vec3, to: Vec3) -> Option<(Vec3, bool)> {
        line(self.stage, from, to)
    }

    fn ball(&self, mut eye: Vec3, radius: f32) -> Option<Vec3> {
        if PROBE
            .ball(&self.stage.groups, &mut eye, 0., radius)
            .is_some()
        {
            Some(eye)
        } else {
            self.ground.ball_move(eye, radius, None)
        }
    }

    fn slope(&self, yaw: f32, maximum: f32) -> f32 {
        let (s, c) = sin_cos(yaw);
        let forward = Vec3::new(s, 0., c);
        let start = self.position - Vec3::Y * 90.;
        let mut end = start - forward * 110.;
        let range = if let Some((p, _)) = self.line(start, end) {
            end = p + forward * 3.;
            (start - p).with_y(0.).length()
        } else {
            110.
        };
        if range <= 80. {
            return 0.;
        }
        end.y = self.position.y - range;
        let mut y = self.ground.height(end).y;
        if let Some(hit) = self.face(end, Vec3::Y * (range * 2.))
            && hit.surface(&self.stage.groups).flags & 0x1000 == 0
            && y > hit.position.y
        {
            y = hit.position.y;
        }
        (y - self.position.y).clamp(-range, range) * (maximum / range)
    }

    fn close(&self, mut local: Pair, slope: f32, amount: f32, factor: f32, yaw: f32) -> Pair {
        let end = local.target + normalized(local.eye - local.target) * amount;
        let mut close = self.offset(19).translate(self.anchor);
        close.eye = pitch_around(close.eye, close.target, slope);
        close.eye = close.target + normalized(close.eye - close.target) * amount;
        let delta = local.target - close.target;
        local.target = close.target + normalized(delta) * (delta.length() * factor);
        let delta = end - close.eye;
        local.eye = close.eye + normalized(delta) * (delta.length() * factor);
        let mut world = local.world(self.position, yaw);
        let range = (self.position + self.anchor).distance(world.eye) + 25.;
        world.target = world.eye + normalized(world.target - world.eye) * range;
        world
    }
}

impl Camera {
    pub(super) fn follow(&mut self, ctx: &Frame) {
        if self.state == 0 {
            self.yaw = ctx.facing;
            if self.mode == 0x13 {
                self.pitch = wrap(0.34906587 + self.stored.angles().x);
            }
            self.zoom_frames = 0;
            self.turn_frames = 0;
            self.focal_length = 450.;
            self.state = 1;
        }
        let offset = if self.indoor && ctx.mode.offset == 0 {
            1
        } else {
            ctx.mode.offset
        };
        let mut desired = ctx.offset(offset).translate(ctx.anchor);
        let mut slope = 0.;
        let max = if matches!(self.mode, 9 | 10) {
            FRAC_PI_6
        } else {
            FRAC_PI_4
        };
        match self.mode {
            0..=3 | 9 | 10 => {
                self.pitch = self.stored.angles().x - desired.angles().x;
                slope = ctx.slope(self.yaw, max);
                desired.eye = pitch_around(desired.eye, desired.target, slope);
            }
            6 | 0x11 => {
                self.pitch = 0.;
                self.collision_delay = 1;
                let height = (220. - ctx.position.y).clamp(-110., 110.);
                desired.eye = pitch_around(desired.eye, desired.target, FRAC_PI_3 * height / 110.);
            }
            4 | 0x13 => desired.eye = pitch_around(desired.eye, desired.target, self.pitch),
            _ => {
                if self.mode == 5 {
                    self.collision_delay = 60;
                }
                self.pitch = 0.;
            }
        }
        let blend = ctx.mode.incoming && ctx.data.modes[self.previous].outgoing;
        self.local.damp(desired, ctx.mode.local, !blend);
        let mut local = self.local;
        if ctx.enabled && matches!(self.mode,0..=3|8..=14|20) {
            let mut delta = ctx.data.follow_y[ctx.axes[1]];
            if delta + self.pitch > max {
                delta = max - self.pitch;
            }
            if delta + self.pitch < -max {
                delta = -max - self.pitch;
            }
            local.eye = local.target + local.direction(delta, 0., 0.);
        }
        self.turn(ctx);
        let world = self.obstruction(ctx, local, slope);
        self.stored.damp(world, ctx.mode.world, self.reset != 0);
        self.clip(ctx);
        if ctx.request & 0x4000 != 0 {
            let angles = self.stored.angles();
            let delta = wrap(self.yaw - angles.y);
            let adjust = (0.18849558 - (self.pitch * 0.6).abs()).max(0.);
            self.offset.x = if delta.abs() < 1.2217306 {
                wrap(angles.x - adjust)
            } else {
                0.
            };
        }
    }

    fn turn(&mut self, ctx: &Frame) {
        if ctx.request & 0x8000 != 0 {
            self.yaw = ctx.facing;
            return;
        }
        let difference = wrap(ctx.facing - self.yaw);
        let mut amount = match self.mode {
            1 | 2 if difference.abs() < FRAC_PI_2 => difference * 0.03,
            1 | 2 if difference.abs() < 3.0543263 => {
                (3.0543263f32.copysign(difference) - difference) * 0.02
            }
            3 | 5 | 8..=14 | 20 | 21 => 0.2 * difference,
            _ => 0.,
        };
        if self.mode <= 2 && ctx.enabled {
            let rate = ctx.data.follow_x[ctx.axes[0]];
            self.turn_frames = (self.turn_frames + 1).min(rate.frames);
            if rate.frames != 0 {
                amount = f32::from(self.turn_frames) * -rate.amount;
            }
        }
        self.yaw = wrap(self.yaw + amount);
    }

    fn obstruction(&mut self, ctx: &Frame, local: Pair, slope: f32) -> Pair {
        let mut world = local.world(ctx.position, self.yaw);
        let center = ctx.position + ctx.anchor;
        let range = world.eye.distance(center);
        world.target = world.eye + normalized(world.target - world.eye) * (25. + range);
        let mut contact = false;
        if let Some((hit, _)) = ctx.line(world.target, world.eye) {
            world.eye = hit;
            contact = true;
        }
        let extent = world.target.distance(world.eye);
        let radius = if extent < 70. {
            0.
        } else if extent > 400. {
            60.
        } else {
            (extent - 70.) * 0.18181819
        };
        self.distance = if self.distance < radius {
            self.distance + (radius - self.distance) * 0.1
        } else {
            radius
        };
        if self.distance > 0.
            && let Some(p) = ctx.ball(world.eye, self.distance)
        {
            world.eye = p;
            contact = true;
        }
        if contact && !matches!(self.mode, 6 | 0x13 | 0x16 | 8 | 11..=14) {
            let amount = world.eye.distance(center).min(range);
            world = ctx.close(local, slope, amount, amount / range, world.angles().y);
        }
        let height = ctx.ground.height(world.eye);
        let attribute = height
            .attribute
            .map_or(self.attribute_fallback, |a| a as u8);
        let mut floor = height.y - 15.;
        if ctx.stage.attributes[usize::from(attribute)] >= 13 {
            floor -= 50.;
        }
        if world.eye.y > floor && center.y - floor < 150. {
            world.eye.y = floor;
        }
        let direction = world.eye - world.target;
        if let Some(hit) = ctx.face(world.target, direction) {
            let normal = hit.normal(&ctx.stage.groups);
            if normal.y > 0.7 {
                let p = world.target + normalized(direction) * hit.position.distance(world.target);
                world.eye = p + normal * 20.;
            }
        }
        world
    }

    fn clip(&mut self, ctx: &Frame) {
        let mut visible = self.stored;
        if self.collision_delay != 0 {
            self.collision_delay -= 1;
            self.collision_frames = 4;
        } else {
            match ctx.line(visible.target, visible.eye) {
                None => self.collision_frames = 4,
                Some((p, true)) => {
                    let range = visible.eye.distance(visible.target);
                    let delta = p - visible.target;
                    let amount = range - (range - delta.length()) * 0.04;
                    visible.eye = visible.target + normalized(delta) * amount;
                    self.stored.eye = visible.eye;
                    self.collision_frames = 4;
                }
                Some((_, false)) if self.mode == 2 && self.collision_frames != 0 => {
                    self.collision_frames -= 1
                }
                Some((p, false)) => {
                    if self.mode != 2 {
                        self.collision_frames = 4;
                    }
                    visible.eye = p;
                }
            }
        }
        self.visible = visible;
    }
}
