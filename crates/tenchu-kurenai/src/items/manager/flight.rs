use super::{DEEP_WATER, Draw, GROUND, Item, State, Update};
use crate::{
    math::{normalized, sin_cos, wrap},
    motion::{Model, transform},
};
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_6, PI};

pub(super) fn direction(yaw: f32) -> Vec3 {
    let (s, c) = sin_cos(yaw);
    normalized(Vec3::new(-s * 2., 0., -c * 2.))
}

impl Item {
    fn detach(&mut self, model: &Model, next: State) {
        self.body.position = transform(
            model.mount_matrix(self.attached_bone),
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

    fn bottle(&self) -> bool {
        matches!(self.code, 0x2711 | 0x2712 | 0x2744 | 0x2724)
    }

    pub(super) fn hidden_round(&self) -> bool {
        matches!(self.code, 0x2717 | 0x271b | 0x2747 | 0x276c..=0x2771)
    }

    pub(super) fn held(&mut self, ctx: &mut Update) {
        let c = &ctx.owner.actor;
        // Steps 3 and 4 return before NinguModelDispRequest, even on interruption.
        let request = !matches!(self.step, 3 | 4);
        if self.step == 0 {
            self.body.flags |= 0x1000;
            if matches!(self.code, 0x2730 | 0x2731 | 0x2738) {
                self.body.flags |= 0x8000;
                self.step = 4;
                return;
            }
            if matches!(self.code, 0x2716 | 0x271a) {
                self.body.position = Vec3::Z * if self.code == 0x271a { 10. } else { 25. };
                self.step = 8;
                self.visible = true;
                return;
            }
            if self.hidden_round() || self.code == 0x276b {
                if self.hidden_round() {
                    self.body.flags |= 0x8000;
                }
                self.step = 3;
                self.visible = self.body.flags & 0x8000 == 0;
                return;
            }
            if self.code == 0x2714 {
                self.body.flags |= 0x8000;
                self.step = 12;
                return;
            }
            if matches!(self.code, 0x276a | 0x2772) {
                self.step = 2;
                self.visible = true;
                return;
            }
            if matches!(self.code, 0x2742 | 0x2780) {
                if self.code == 0x2780 {
                    self.angles.x = PI;
                }
                self.angles.y = wrap(self.child_index as f32 * (-PI / 16.) - PI / 4.);
                self.step = 2;
                self.visible = true;
                return;
            }
            if matches!(self.code, 0x273a | 0x2748) {
                self.angles = Vec3::new(-PI / 10., FRAC_PI_2, 0.);
                self.body.position = Vec3::Y * 5.;
                self.visible = true;
                self.step = if self.code == 0x2748 { 13 } else { 2 };
                return;
            }
            if self.code == 0x274e {
                self.angles = Vec3::new(-PI / 10., FRAC_PI_2, 0.);
                self.visible = true;
                self.step = 10;
                return;
            }
            if matches!(self.code, 0x2746 | 0x2749) {
                if self.code == 0x2749 {
                    self.angles.x = PI;
                    self.angles.y = PI;
                }
                self.step = 8;
                self.visible = true;
                return;
            }
            if self.code == 0x2719 {
                self.body.position = Vec3::ZERO;
                self.angles = Vec3::ZERO;
            }
            if self.code == 0x2769 && self.mode == 6 {
                self.step = 2;
                self.visible = true;
                return;
            }
            if self.code == 0x2765 {
                self.angles.y = -FRAC_PI_2;
                self.body.position = Vec3::X * 75.;
            }
            if self.code == 0x274d {
                self.body.flags |= 0x8000;
                self.step = 14;
                return;
            }
            if self.bottle() || matches!(self.code, 0x274f | 0x2750) {
                self.body.flags |= 0x8000;
                self.angles.x = FRAC_PI_2;
                self.body.position = Vec3::Y * 5.;
            }
            self.step = 1;
        } else if matches!(self.step, 10 | 11) {
            if self.step == 10 {
                ctx.particles.simple(101, ctx.owner.model.bone_position(19));
                self.step = 11;
            }
            if self.user_action != c.action || c.action_flags2 & 0x1000000 != 0 || c.step > 9 {
                self.body.flags |= 8;
            }
        } else if self.step != 12
            && (self.user_action != c.action || c.action_flags2 & 0x1000000 != 0)
        {
            if self.step == 13 {
                ctx.owner
                    .actor
                    .receive_item(self.code, 1, self.temporary, ctx.selection);
                self.body.flags |= 8;
            } else if self.step == 14 {
                self.release(&ctx.owner.model);
            } else if matches!(self.step, 2 | 3) || self.step == 8 && self.body.flags & 0x10000 != 0
            {
                self.body.flags |= 8;
            } else {
                self.interrupt(ctx);
            }
        }
        self.visible = request && self.body.flags & 0x8000 == 0;
    }

    pub(super) fn interrupt(&mut self, ctx: &mut Update) {
        self.body.flags &= !0x8000;
        self.detach(&ctx.owner.model, State::Drop);
        self.drop_facing = wrap(ctx.owner.model.rotation.y + (ctx.fraction() + 1.) * 1.8849558);
        self.bounce_count = 0;
    }

    pub(super) fn move_horizontal(&mut self, ctx: &Update, dropping: bool) {
        self.moving_shadow = !matches!(self.code, 0x2714 | 0x274b) && self.state != State::DropStay;
        self.body.velocity.x = self.direction.x * self.speed;
        self.body.velocity.z = self.direction.z * self.speed;
        self.flight_hit(ctx, dropping);
        self.visible = true;
    }

    fn flight_hit(&mut self, ctx: &Update, dropping: bool) {
        let hit = self
            .body
            .advance(ctx.stage, &mut self.speed, self.gravity, self.drag);
        if hit == 0 {
            return;
        }
        self.state = if hit & DEEP_WATER != 0 && (dropping || hit & GROUND != 0) {
            if self.code == 0x2718 {
                State::DropStay
            } else {
                State::Water
            }
        } else if hit & GROUND != 0 {
            if dropping
                && (matches!(
                    self.code,
                    0x2713
                        | 0x2716
                        | 0x2717
                        | 0x2718
                        | 0x271a
                        | 0x2720
                        | 0x2721
                        | 0x2730
                        | 0x2731
                        | 0x2736
                        | 0x2737
                        | 0x2738
                        | 0x2746
                        | 0x2749
                        | 0x274b
                ) || matches!(self.code, 0x2715 | 0x2723) && self.body.flags & 0x400 != 0)
            {
                State::DropStay
            } else {
                State::Stay
            }
        } else if dropping && self.code != 0x2723 {
            State::DropBound
        } else {
            State::Bound
        };
        self.step = 0;
    }

    fn throw_launch(&mut self, ctx: &mut Update) {
        let bomb = self.code == 0x2715;
        let lure = matches!(self.code, 0x2719 | 0x271c | 0x2737);
        if bomb {
            self.light_fuse(ctx);
            self.step = 1;
        } else {
            if self.code == 0x2723 {
                self.draw = Draw::Smoke;
            } else if self.code == 0x2721 {
                self.draw = Draw::Firecracker;
                ctx.events.push(super::HitEvent::ItemEffect {
                    item: self.id,
                    kind: 0x82,
                });
            }
            self.frames = 0;
            self.bounce_speed = -1.;
        }
        let c = &ctx.owner.actor;
        let yaw = ctx.owner.model.rotation.y;
        let (speed, vertical, facing) = match self.mode {
            1 | 2 => {
                let sign = if self.mode == 1 { 1. } else { -1. };
                let (s, c) = sin_cos(wrap(yaw + FRAC_PI_2));
                self.body.position += Vec3::new(s, 0., c) * (30. * sign);
                self.body.flags |= 0x100;
                (
                    if bomb || lure { 7. } else { 10. },
                    -2.,
                    wrap(yaw - sign * 2.792527),
                )
            }
            8 | 10 => (0., 1., yaw),
            11 if !lure => {
                self.body.position = if bomb { c.position } else { c.stage_position };
                self.body.flags |= 0x4100;
                (
                    ctx.fraction() * 2. + 10.,
                    if bomb { -2. } else { 1. },
                    wrap(yaw + PI),
                )
            }
            // KansyakuMove overwrites the computed aiming power in case 0.
            _ if bomb || lure => (
                if lure { 14. } else { 18. },
                if self.mode == 0 { 1. } else { -2. },
                wrap(yaw + 0.05235988),
            ),
            _ if self.code == 0x2721 => (6., -2., yaw),
            _ => (12., 24., yaw),
        };
        self.speed = speed;
        self.body.velocity.y = vertical;
        self.drag = 0.06;
        self.gravity = 0.5;
        self.direction = match self.aim_point {
            Some(point) => normalized(point - self.body.position),
            None => direction(facing),
        };
        if lure {
            self.angles.y = facing;
            self.angles.x = 0.;
            self.body.normal = normalized(self.direction);
            if self.code == 0x2719 || self.mode == 10 {
                self.start_rice(ctx, false);
            } else {
                if self.code == 0x271c {
                    self.draw = Draw::Rolling;
                }
                self.bounce_speed = -4.;
            }
        } else {
            self.body.normal = -self.direction;
        }
        self.bounce_count = 0;
    }

    pub(super) fn drop_start(&mut self, ctx: &mut Update) {
        self.direction = direction(self.drop_facing);
        self.gravity = 0.5;
        self.drag = 0.06;
        self.bounce_count = 0;
        self.bounce_speed = -2.;
        match self.code {
            0x2715 if ctx.integer(10) < 3 || !matches!(self.mode, 5 | 7) => self.light_fuse(ctx),
            0x2715 => {
                self.body.flags |= 0x400;
                self.bounce_count = 3;
            }
            0x2719 => self.start_rice(ctx, true),
            0x2723 if ctx.integer(10) < 3 => {
                self.draw = Draw::Smoke;
                self.frames = 0;
            }
            0x2723 => {
                self.body.flags |= 0x400;
                self.bounce_speed = -2. - ctx.fraction();
                self.bounce_count = ctx.integer(2) as i16 + 1;
            }
            _ => (),
        }
        let (speed, vertical) = match self.mode {
            5 => (3., -8.),
            7 => (6., -10.),
            _ => (4., -9.),
        };
        self.speed = speed;
        self.body.velocity.y = vertical - ctx.fraction();
    }

    pub(super) fn allow_owner(&mut self, ctx: &mut Update) {
        self.body.flags &= !0x200;
        if let Some(o) = ctx.combat.object_mut(Some(self.id)) {
            o.attack_filter &= !2;
        }
    }

    pub(super) fn flight(&mut self, ctx: &mut Update) {
        self.moving_shadow = match self.state {
            State::Release => !matches!(self.code, 0x2714 | 0x2720 | 0x2721 | 0x2723 | 0x274b),
            State::Knocked => self.code == 0x2715,
            State::Drop => false,
            State::Bound => !matches!(self.code, 0x2714 | 0x274b),
            _ => true,
        };
        let dropping = matches!(self.state, State::Drop | State::DropBound);
        if self.step == 0 {
            match self.state {
                State::Falling => {
                    self.speed = 0.;
                    self.body.velocity.y = 1.;
                    self.bounce_speed = -4.;
                    self.gravity = 0.5;
                    self.drag = 0.;
                }
                State::Release if self.code == 0x2714 => self.caltrop_start(ctx),
                State::Release if self.ordinary_move() => {
                    self.basic_launch(ctx);
                }
                State::Release if self.bottle() => {
                    self.direction = direction(wrap(ctx.owner.model.rotation.y - 2.7925267));
                    self.speed = 7.;
                    self.body.velocity.y = 8.;
                    self.gravity = 0.5;
                    self.drag = 0.;
                    self.bounce_count = 0;
                }
                State::Release if self.code == 0x274b => self.bone_launch(ctx),
                State::Release => self.throw_launch(ctx),
                State::Drop => self.drop_start(ctx),
                State::Knocked => {
                    self.direction.x *= -1.;
                    self.direction.z *= -1.;
                    self.speed *= 0.6;
                }
                _ => {
                    if self.code == 0x271c || self.code == 0x2737 && !dropping {
                        if self.code == 0x271c {
                            self.body.flags &= !0x200;
                        }
                        self.speed *= 0.7;
                    } else if matches!(self.code, 0x2714 | 0x2723) {
                        self.body.flags &= !0x200;
                    } else {
                        self.allow_owner(ctx);
                        if !dropping {
                            self.speed *= 0.4;
                        }
                    }
                    let facing = self.body.reflect(&mut self.direction);
                    if self.code == 0x271c || self.code == 0x2737 && !dropping {
                        self.angles.y = facing;
                    } else if self.code == 0x2719 && !dropping {
                        self.angles.y = facing;
                        self.hit_target = None;
                    }
                }
            }
            self.step += 1;
        } else if self.code == 0x2714 && self.state == State::Release && self.step == 1 {
            if self.child_index == 0 {
                self.frames += 1;
            }
            if self.child_index != 0 || self.frames > 11 {
                self.step = 2;
            }
        }
        if (self.code == 0x2719
            || self.code == 0x2737 && self.mode == 10 && self.state == State::Release)
            && !dropping
        {
            self.rice_contact(ctx);
        }
        let c = &ctx.owner.actor;
        let origin = if self.code == 0x2714 {
            ctx.owner.model.translation
        } else if self.code == 0x274b && !dropping {
            c.position
        } else {
            c.stage_position
        };
        let mut delta = self.direction * self.speed;
        if self.body.flags & 0x100 == 0 {
            delta = (self.body.position + delta) - origin;
            if dropping || self.state == State::Falling || !self.bottle() {
                self.body.position.x = origin.x;
                self.body.position.z = origin.z;
            }
            self.body.flags |= 0x100;
        }
        self.body.velocity.x = delta.x;
        self.body.velocity.z = delta.z;
        self.flight_hit(ctx, dropping);
        self.visible = true;
    }

    pub(super) fn drop_stay(&mut self, ctx: &mut Update) {
        if self.step == 0 {
            let count = self.bounce_count;
            self.bounce_count -= 1;
            if count > 0 {
                self.speed = ctx.fraction() * 1.5 + 4.;
                self.body.velocity.y = self.bounce_speed;
                self.bounce_speed *= ctx.fraction() * 0.2 + 0.5;
                self.step = 1;
            } else {
                if self.scroll() {
                    if self.body.flags & 0x80000 == 0 {
                        ctx.events.push(super::HitEvent::ItemEffect {
                            item: self.id,
                            kind: 0x85,
                        });
                        self.body.flags |= 0x80000;
                    }
                    self.frames = 3600;
                    self.state = State::Expiring;
                    self.step = 0;
                } else {
                    self.step = 2;
                }
                self.enter(ctx.combat);
                self.drop_set(ctx);
                self.visible = true;
                return;
            }
        }
        if self.step == 1 {
            self.move_horizontal(ctx, true);
        } else {
            self.stationary(ctx);
        }
    }

    pub(super) fn sink(&mut self, ctx: &mut Update) {
        // SyurikenWataerDrop and sinkProjectile share the one-unit
        // threshold and lifetime. The mask remains active until NinguKill.
        let projectile = matches!(
            self.code,
            0x2713
                | 0x2716
                | 0x2717
                | 0x271a
                | 0x271b
                | 0x272f
                | 0x2742
                | 0x2747
                | 0x274d
                | 0x2765
                | 0x2768
                | 0x2769
                | 0x2772
        );
        if self.step == 0 {
            self.draw = Draw::None;
            self.body.flags |= 0x200000;
            if self.code == 0x2719 {
                self.remove_rice(ctx.combat, ctx.rice);
            } else {
                self.remove(ctx.combat);
            }
            self.speed *= 0.002;
            if self.code == 0x2736 {
                self.body.flags |= 0x10000;
                self.body.velocity = Vec3::Y;
                self.direction = Vec3::ZERO;
            } else {
                self.body.velocity.y *= 0.002;
            }
            if projectile {
                if self.code != 0x2713 {
                    self.direction = normalized(self.direction);
                }
                self.drag *= 0.2;
                self.gravity = 0.02;
                self.frames = 300;
            } else {
                self.gravity = 0.2;
                self.frames = 180;
            }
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
        let threshold = if projectile { 1. } else { 2. };
        if self.body.velocity.y < threshold {
            self.body.velocity.y += self.gravity;
        }
        self.speed = (self.speed - self.drag).max(0.);
        self.body.position += self.body.velocity;
        self.visible = true;
    }

    fn basic_launch(&mut self, ctx: &Update) {
        let yaw = ctx.owner.model.rotation.y;
        if self.mode != 10 {
            self.direction = self.aim_point.map_or_else(
                || direction(wrap(yaw + 0.08726646)),
                |p| normalized(p - self.body.position),
            );
            self.angles.y = yaw;
            self.speed = 12.;
            self.body.velocity.y = -2.;
        } else {
            self.speed = 0.;
            self.body.velocity.y = 1.;
        }
        self.bounce_speed = -4.;
        self.gravity = 0.5;
        self.drag = 0.;
    }

    pub(super) fn egg_impact(&self) -> bool {
        matches!(self.code, 0x2750 | 0x2751)
            && matches!(
                self.state,
                State::Bound
                    | State::Stay
                    | State::DropBound
                    | State::DropStay
                    | State::Reflected
                    | State::Knocked
            )
    }

    pub(super) fn egg(&mut self, loading: bool) {
        match self.step {
            0 => {
                self.body.flags |= 0x8000;
                self.step = 1;
                return;
            }
            1 | 2 => {
                self.step = 2;
                if loading {
                    return;
                }
                self.angles = Vec3::ZERO;
                self.alpha = 128.;
                self.frames = 140;
                self.body.flags &= !0x8000;
                self.step = 3;
            }
            4 => {
                self.alpha -= 1.4;
                if self.alpha < 10. {
                    self.body.flags |= 8;
                    return;
                }
                self.frames += 1;
                if self.frames % 4 == 0 {
                    return;
                }
            }
            _ => (),
        }
        if self.step == 3 {
            self.frames -= 1;
            if self.frames < 0 {
                self.step = 4;
            }
        }
        self.visible = true;
    }

    pub(super) fn bottle_stay(&mut self, ctx: &mut Update) {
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
                self.pickup_body(ctx.combat, true);
                self.angles.x = 0.;
                self.angles.z = 0.;
                self.step = 4;
            } else {
                self.step = 3;
            }
        } else if self.step == 4 {
            self.stationary(ctx);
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
        self.moving_shadow = true;
        self.frames = self.frames.wrapping_add(1);
    }
}
