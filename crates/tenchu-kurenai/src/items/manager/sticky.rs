use super::{Draw, Hit, Item, Manager, Random, State, Update, Vec3};
use crate::{input::R3, math::wrap};
use std::f32::consts::FRAC_PI_3;

impl Item {
    pub(super) fn remote_switch(&mut self, ctx: &mut Update) {
        let c = &ctx.owner.actor;
        if c.action_flags2 & super::attachment::END_HOST != 0 {
            self.draw = Draw::None;
        } else if self.body.flags != 0x20
            && ctx.owner.input.buttons.pressed & R3 != 0
            && c.action_flags & 0xe220 == 0
            && ctx
                .stage
                .object_visible(c.position.into(), self.body.position.into())
        {
            ctx.owner.input.buttons.pressed &= !R3;
            self.body.flags |= 0x10020;
            if let Some(o) = ctx.combat.object_mut(Some(self.id)) {
                o.body = Hit::None;
            }
            self.state = State::Explosion;
            self.step = 0;
            self.draw = Draw::None;
        }
    }

    pub(super) fn sticky_stay(&mut self, ctx: &mut Update) {
        if self.hit_target.is_some() {
            if ctx
                .combat
                .damage_owner(self.hit_target)
                .is_none_or(|o| o.action_flags2 & super::attachment::END_HOST != 0)
            {
                self.body.flags |= 8;
                return;
            }
        } else {
            if self.step == 0 {
                if self.angles.x > -0.3 {
                    self.angles.x = FRAC_PI_3;
                }
                self.step = 1;
            }
            self.support_broke(ctx, State::StickyFall);
            self.attachment_body(ctx);
        }
        self.visible = true;
    }

    pub(super) fn attachment_body(&self, ctx: &mut Update) {
        if self.hit_phase(ctx)
            && let Some(o) = ctx.combat.object_mut(Some(self.id))
        {
            o.body = Hit::Cylinder {
                center: self.body.position,
                offset: Vec3::ZERO,
                radius: 20.,
                height: -20.,
            };
        }
    }

    pub(super) fn sticky_blast(&mut self, ctx: &mut Update) {
        if self.step == 0 {
            self.body.radius = 10.;
            self.body.flags |= 0x8000;
            let id = ctx.combat.next_id();
            if let Some(o) = ctx.combat.object_mut(Some(self.id)) {
                o.strike.id = id;
            }
            self.frames = 22;
            self.enter(ctx.combat);
            let o = ctx.combat.object_mut(Some(self.id)).unwrap();
            o.body = Hit::None;
            o.collision_flags |= 4;
            o.strike.flags = 0x10026051;
            o.strike.damage = 45.;
            if let Some(target) = self.hit_target
                && let Some(pose) = ctx.combat.poses.get(&target)
            {
                self.body.position = pose.bones[self.attached_bone].w_axis.truncate();
            }
            self.effect_position = self.body.position;
            self.blast(ctx, 0x73, self.body.position);
            self.step = 1;
        } else {
            self.frames -= 1;
            if self.frames < 0 {
                self.body.flags |= 8;
                return;
            }
        }
        if self.hit_target.is_none() {
            let offset = self.body.normal * self.body.radius;
            self.body.position.x = self.effect_position.x + offset.x;
            self.body.position.z = self.effect_position.z + offset.z;
        }
        if self.hit_phase(ctx) {
            ctx.combat.object_mut(Some(self.id)).unwrap().strike.hits[0] = Hit::Sphere {
                center: self.body.position,
                radius: 120.,
            };
        }
    }
}

impl Manager {
    pub(super) fn fan_tick(
        &mut self,
        index: usize,
        random: &mut Random,
        timer: &mut impl FnMut() -> u16,
    ) {
        let (before, after) = self.items.split_at_mut(index);
        let fan = &mut after[0];
        let Some(parent) = before
            .iter()
            .find(|o| Some(o.id) == fan.owner && o.body.flags & 8 == 0)
        else {
            fan.body.flags |= 8;
            return;
        };
        fan.body.flags = (fan.body.flags & !0x8000) | (parent.body.flags & 0x8000);
        fan.body.position = parent.body.position;
        fan.angles.x = parent.angles.x;
        fan.angles.z = parent.angles.z;
        if fan.state == State::Held && parent.body.flags & 0x1000 == 0 {
            fan.state = State::Release;
            return;
        }
        const STEP: f32 = 0.0034906585;
        if fan.frames <= 0 {
            fan.frames = random.integer(40, timer()) as i16 + 40;
            fan.drop_facing = random.fraction(timer()) * 0.34906584;
        }
        let delta = fan.drop_facing - fan.spin;
        if delta > STEP {
            fan.spin += STEP;
        } else if delta < -STEP {
            fan.spin -= STEP;
        } else {
            fan.spin = fan.drop_facing;
            fan.frames -= 1;
        }
        fan.angles.y = wrap(fan.angles.y + fan.spin);
        fan.visible = fan.body.flags & 0x8000 == 0;
    }
}
