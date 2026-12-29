use super::{DEEP_WATER, GROUND, Hit, Item, State, Update};
use crate::{
    math::{normalized, sin_cos, wrap},
    motion::{Model, transform},
};
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_6, PI};

fn direction(yaw: f32) -> Vec3 {
    let (s, c) = sin_cos(yaw);
    normalized(Vec3::new(-s * 2., 0., -c * 2.))
}

impl Item {
    fn detach(&mut self, model: &Model, next: State) {
        self.body.position = transform(
            model.bone(self.attached_bone),
            self.body.position.extend(1.),
        )
        .truncate();
        self.angles = Vec3::ZERO;
        self.body.flags &= !0x1000;
        self.state = next;
        self.step = 0;
    }

    pub(crate) fn release(&mut self, model: &Model) {
        self.detach(model, State::Release);
    }

    fn hold_medicine(&mut self, ctx: &mut Update) {
        let c = &ctx.owner.actor;
        if self.step == 0 {
            self.body.flags |= 0x9000;
            self.angles.x = FRAC_PI_2;
            self.body.position = Vec3::Y * 5.;
            self.step = 1;
        } else if self.user_action != c.action || c.action_flags2 & 0x1000000 != 0 {
            self.body.flags &= !0x8000;
            self.detach(&ctx.owner.model, State::Drop);
            self.drop_facing = wrap(c.rotation.y + (ctx.fraction() + 1.) * 1.8849558);
            self.bounce_count = 0;
        }
        self.visible = self.body.flags & 0x8000 == 0;
    }

    fn flight_hit(&mut self, ctx: &Update, dropping: bool) {
        let hit = self
            .body
            .advance(ctx.stage, &mut self.speed, self.gravity, self.drag);
        if hit == 0 {
            return;
        }
        self.state = if hit & DEEP_WATER != 0 && (dropping || hit & GROUND != 0) {
            State::Water
        } else if hit & GROUND != 0 {
            State::Stay
        } else if dropping {
            State::DropBound
        } else {
            State::Bound
        };
        self.step = 0;
    }

    fn bottle_flight(&mut self, ctx: &mut Update) {
        let c = &ctx.owner.actor;
        let dropping = matches!(self.state, State::Drop | State::DropBound);
        if self.step == 0 {
            match self.state {
                State::Release => {
                    self.direction = direction(wrap(c.rotation.y - 2.7925267));
                    self.speed = 7.;
                    self.body.velocity.y = 8.;
                    self.gravity = 0.5;
                    self.drag = 0.;
                    self.bounce_count = 0;
                }
                State::Drop => {
                    self.direction = direction(self.drop_facing);
                    self.speed = 4.;
                    self.body.velocity.y = -9. - ctx.fraction();
                    self.gravity = 0.5;
                    self.drag = 0.06;
                    self.bounce_count = 0;
                    self.bounce_speed = -2.;
                }
                _ => {
                    self.body.flags &= !0x200;
                    self.body.reflect(&mut self.direction);
                    if !dropping {
                        self.speed *= 0.4;
                    }
                }
            }
            self.step = 1;
        }
        let mut delta = self.direction * self.speed;
        if self.body.flags & 0x100 == 0 {
            delta = (self.body.position + delta) - c.stage_position;
            if dropping {
                self.body.position.x = c.stage_position.x;
                self.body.position.z = c.stage_position.z;
            }
            self.body.flags |= 0x100;
        }
        self.body.velocity.x = delta.x;
        self.body.velocity.z = delta.z;
        self.flight_hit(ctx, dropping);
        self.visible = true;
    }

    fn bottle_water(&mut self, ctx: &mut Update) {
        if self.step == 0 {
            self.body.flags |= 0x200000;
            self.remove(ctx.combat);
            self.speed *= 0.002;
            self.body.velocity.y *= 0.002;
            self.gravity = 0.2;
            self.frames = 180;
            self.step = 1;
        }
        self.alpha *= 0.99;
        self.frames -= 1;
        if self.frames < 0 {
            self.body.flags |= 8;
            return;
        }
        self.body.velocity.x = self.direction.x * self.speed;
        self.body.velocity.z = self.direction.z * self.speed;
        if self.body.velocity.y < 2. {
            self.body.velocity.y += self.gravity;
        }
        self.speed = (self.speed - self.drag).max(0.);
        self.body.position += self.body.velocity;
        self.visible = true;
    }

    fn pickup_body(&mut self, ctx: &mut Update, enabled: bool) {
        if let Some(object) = ctx.combat.object_mut(Some(self.id)) {
            object.position = self.body.position;
            object.item_flags = self.body.flags;
            object.body = if enabled {
                Hit::Cylinder {
                    center: self.body.position,
                    offset: Vec3::Y * self.body.offset,
                    radius: self.body.radius,
                    height: -10.,
                }
            } else {
                Hit::None
            };
        }
    }

    fn bottle_stay(&mut self, ctx: &mut Update) {
        if self.step == 0 {
            if self.bounce_count == 0 {
                self.bounce_speed = -4.;
                self.frames = 0;
            }
            self.bounce_count += 1;
            if self.bounce_count >= 3 {
                self.angles.x = 0.;
                self.body.position.y -= 2.;
                self.step = 2;
            } else {
                self.bounce_velocity = self.bounce_speed + ctx.fraction() * -2.;
                self.bounce_speed *= 0.8;
                self.speed = ctx.fraction() + 0.8;
                self.angles.y = wrap(self.angles.y + ctx.fraction() * -PI);
                self.step = 1;
            }
        } else if self.step == 2 {
            if self.body.flags & 0x10000 == 0 {
                self.body.flags |= 4;
                self.enter(ctx.combat);
                self.pickup_body(ctx, true);
                self.angles.x = 0.;
                self.angles.z = 0.;
                self.step = 4;
            } else {
                self.step = 3;
            }
        } else if self.step == 4 {
            *ctx.phase = ctx.phase.wrapping_add(1);
            self.pickup_body(ctx, *ctx.phase & 3 == 0);
            self.visible = true;
            return;
        }
        if self.step == 1 {
            // Both horizontal axes use sine in SinmeitanStay.
            let drift = self.speed * -sin_cos(self.angles.y).0;
            self.body.velocity = Vec3::new(drift, self.bounce_velocity, drift);
            self.angles.x = wrap(self.angles.x + FRAC_PI_6);
            self.bounce_velocity += 0.5;
            self.flight_hit(ctx, false);
        }
        let interval = if self.body.flags & 0x10000 != 0 {
            if self.frames >= 40 {
                self.body.flags |= 8;
                return;
            }
            self.frames / 10 + 1
        } else {
            1
        };
        self.visible = self.frames % interval == 0;
        self.frames = self.frames.wrapping_add(1);
    }

    pub(super) fn medicine(&mut self, ctx: &mut Update) {
        match self.state {
            State::Held => self.hold_medicine(ctx),
            State::Stay => self.bottle_stay(ctx),
            State::Water => self.bottle_water(ctx),
            State::Bound | State::DropBound | State::Drop | State::Release => {
                self.bottle_flight(ctx)
            }
            _ => unreachable!(),
        }
    }
}
