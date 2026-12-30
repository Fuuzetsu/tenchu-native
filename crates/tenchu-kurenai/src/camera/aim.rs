use super::{Camera, Frame, Pair, Vec3, normalized, pitch_around, wrap};
use crate::random::Random;

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Shake {
    amount: f32,
    delay: i8,
    direction: i8,
    interval: i8,
    frames: i8,
    speed: i8,
}

impl Shake {
    fn spider(&mut self, pair: &mut Pair, rng: &mut Random, timer: &mut impl FnMut() -> u16) {
        self.amount += 0.06;
        if self.speed != 0 {
            self.speed -= 1;
        } else {
            self.speed = 72;
            self.interval = (self.interval - 1).max(3);
        }
        if self.frames != 0 {
            self.frames -= 1;
        } else {
            self.frames = self.interval;
            let mut direction = rng.integer(4, timer()) as i8;
            if direction == self.direction {
                direction = (direction + 1) & 3;
            }
            self.direction = direction;
        }
        let axis = if self.direction < 2 { 0 } else { 2 };
        let shift = if self.direction & 1 == 0 {
            -self.amount
        } else {
            self.amount
        };
        pair.eye[axis] += shift;
        pair.target[axis] += shift;
    }
}

impl Camera {
    fn aim_input(&mut self, ctx: &Frame) {
        if !ctx.enabled {
            return;
        }
        let mut factor = 1.;
        if ctx.zoom {
            let rate = ctx.data.zoom[ctx.axes[1]];
            self.zoom_frames = (self.zoom_frames + 1).min(rate.frames);
            self.focal_length =
                (self.focal_length + f32::from(self.zoom_frames) * rate.amount).clamp(450., 3000.);
            factor -= (self.focal_length - 450.) * 0.0003137255;
        }
        let [left, right, up, down] = ctx.data.limits[ctx.mode.offset - 20];
        let rate = ctx.data.direct_x[ctx.axes[2]];
        self.yaw_frames = (self.yaw_frames + 1).min(rate.frames);
        self.offset.y += f32::from(self.yaw_frames) * (factor * rate.amount);
        self.offset.y = self.offset.y.clamp(left, right);
        let rate = ctx.data.direct_y[ctx.axes[3]];
        self.pitch_frames = (self.pitch_frames + 1).min(rate.frames);
        self.offset.x += f32::from(self.pitch_frames) * (factor * rate.amount);
        self.offset.x = self.offset.x.clamp(up, down);
    }

    pub(super) fn aim(&mut self, ctx: &Frame, rng: &mut Random, timer: &mut impl FnMut() -> u16) {
        if self.state == 1000 {
            self.yaw = ctx.facing;
            self.offset.y = 0.;
            match self.mode {
                0x24 => {
                    if ctx.request & 0x4000 == 0 {
                        self.offset.x = -0.279_252_7;
                    }
                }
                0x17 => (),
                0x18 | 0x25 | 0x26 => {
                    let angles = self.stored.angles();
                    self.offset.x = if wrap(self.yaw - angles.y).abs() < 1.2217306 {
                        angles.x
                    } else {
                        0.
                    };
                }
                _ => self.offset.x = 0.,
            }
            self.zoom_frames = 0;
            self.turn_frames = 0;
            self.pitch_frames = 0;
            self.yaw_frames = 0;
            self.focal_length = 450.;
            self.state = 1001;
        }
        self.aim_input(ctx);
        let mut pair = ctx.offset(ctx.mode.offset);
        if self.mode == 0x21 && ctx.request & 0x2000 != 0 {
            self.shake.spider(&mut pair, rng, timer);
        }
        self.local = pair.translate(ctx.anchor);
        let direction = pair.direction(self.offset.x, self.yaw, self.offset.y);
        let height = if self.offset.x < 0. && !matches!(self.mode, 0x21..=0x23) {
            self.offset.x * 70.
        } else {
            0.
        };
        let center = ctx.position + ctx.anchor;
        if matches!(self.mode, 0x1a..=0x23) {
            let eye = super::rotate_y(self.local.eye + Vec3::Y * height, self.yaw) + ctx.position;
            let mut world = Pair {
                eye,
                target: eye - direction,
            };
            if self.mode != 0x21 {
                let toward = center - eye;
                if let Some((hit, _)) = ctx.line(center, eye) {
                    world.eye = hit;
                    world.target -= eye - hit;
                }
                world = world.translate(normalized(toward) * 15.);
            }
            self.stored.damp(world, ctx.mode.world, self.reset != 0);
        } else {
            let target =
                super::rotate_y(self.local.target + Vec3::Y * height, self.yaw) + ctx.position;
            self.stored.damp(
                Pair {
                    eye: target + direction,
                    target,
                },
                ctx.mode.world,
                self.reset != 0,
            );
            let range = center.distance(self.stored.eye);
            if range > 20. {
                let from = self.stored.eye
                    + normalized(self.stored.target - self.stored.eye) * (range - 20.);
                if let Some((p, _)) = ctx.line(from, self.stored.eye) {
                    self.stored.eye = p;
                }
            }
        }
        self.visible = self.stored;
        if matches!(self.mode, 0x1b..=0x20) {
            self.collision_delay = 20;
        }
    }

    pub(super) fn cling(&mut self, ctx: &Frame, rng: &mut Random, timer: &mut impl FnMut() -> u16) {
        let shake = &mut self.shake;
        match self.state {
            2000 => {
                if self.previous != 0x22 {
                    shake.delay = 60;
                    shake.amount = 0.;
                    shake.direction = 0;
                }
                self.focal_length = 450.;
                self.state = 2001;
            }
            3000 => {
                shake.amount = 0.;
                shake.frames = 8;
                shake.interval = 8;
                shake.speed = 72;
                self.focal_length = 450.;
                self.state = 3001;
            }
            3200 => {
                shake.delay = 60;
                self.state = 3201;
            }
            _ => (),
        }
        self.yaw = ctx.facing;
        let mut local = ctx.offset(ctx.mode.offset).translate(ctx.anchor);
        match self.state {
            2001 if shake.delay == 0 => {
                if ctx.position.x != self.anchor.x
                    || ctx.position.z != self.anchor.z
                    || self.yaw != self.previous_yaw
                {
                    if shake.direction != 0 {
                        shake.amount += 0.3;
                        if shake.amount > 6. {
                            shake.direction ^= 1;
                        }
                    } else {
                        shake.amount -= 0.3;
                        if shake.amount < -6. {
                            shake.direction ^= 1;
                        }
                    }
                    local = local.translate(Vec3::new(shake.amount, shake.amount.abs(), 0.));
                }
                self.local = local;
                if ctx.enabled {
                    local.target =
                        pitch_around(local.target, local.eye, ctx.data.follow_y[ctx.axes[1]]);
                }
            }
            3100 => {
                if ctx.request & 0x2000 != 0 {
                    shake.spider(&mut local, rng, timer);
                }
                self.local = local;
                if ctx.enabled {
                    local.target =
                        pitch_around(local.target, local.eye, ctx.data.spider_y[ctx.axes[1]]);
                }
            }
            _ => {
                if self.state == 2001 {
                    shake.delay -= 1;
                }
                self.local.damp(local, ctx.mode.local, false);
                local = self.local;
            }
        }
        self.stored.damp(
            local.world(ctx.position, self.yaw),
            ctx.mode.world,
            self.reset != 0,
        );
        self.visible = self.stored;
    }
}
