use super::{Combat, Draw, Hit, Item, Manager, Stage, Update, Vec3, flight::direction};
use crate::{
    character::Character,
    math::{normalized, wrap},
    motion::Model,
};
use std::f32::consts::{FRAC_PI_2, PI};

pub(super) type Rice = crate::combat::Registry<30>;

impl Manager {
    pub fn visible_rice(
        &self,
        stage: &Stage,
        actor: &Character,
        model: &Model,
        ignored: bool,
    ) -> Option<Vec3> {
        if ignored {
            return None;
        }
        let mut closest = 1000000.;
        let mut position = None;
        for id in self.rice.ids() {
            let Some(item) = self.item(id) else { continue };
            let p = item.body.position;
            let delta = actor.position - p;
            let distance = delta.length_squared();
            if distance > 640000. || delta.y.abs() >= 150. || distance >= closest {
                continue;
            }
            if actor.sees_object(stage, model, p, 1.3962634) {
                closest = distance;
                position = Some(p);
            }
        }
        position
    }
}

impl Item {
    pub(super) fn remove_rice(&mut self, combat: &mut Combat, rice: &mut Rice) {
        if self.body.flags & 0x80 != 0 {
            rice.delete(self.id);
            combat.targets.retain(|t| t.id != self.id);
            // NinguHitDelete_PoisonRice masks *in* the registration bit.
            self.body.flags &= 0x80;
        }
    }

    pub(super) fn start_rice(&mut self, ctx: &mut Update, drop: bool) {
        self.hit_target = None;
        self.draw = Draw::Rolling;
        if drop {
            self.body.flags &= !0x20;
            self.angles.y = self.drop_facing;
            self.bounce_speed = -2. - ctx.fraction();
        } else {
            self.body.flags |= 0x200;
            self.bounce_speed = -4.;
        }
        if self.body.flags & 0x80 == 0 {
            if ctx.rice.enter(self.id) {
                let mut o = self.opponent();
                if !drop {
                    o.body = Hit::Cylinder {
                        center: self.body.position,
                        offset: Vec3::ZERO,
                        radius: 10.,
                        height: -10.,
                    };
                }
                ctx.combat.targets.push(o);
            }
            self.body.flags |= 0x80;
        }
    }

    pub(super) fn object_hit(&self, combat: &Combat) -> Option<usize> {
        let o = combat.object(Some(self.id))?;
        let target = combat.object(o.last_hit)?;
        if self.body.flags & 0x200 != 0 && self.owner == Some(target.id) {
            return None;
        }
        (o.hit_confirmed != 0 || target.human()).then_some(target.id)
    }

    pub(super) fn rice_contact(&mut self, ctx: &mut Update) {
        let Some(target) = self.object_hit(ctx.combat) else {
            return;
        };
        if self.hit_target == Some(target) {
            return;
        }
        self.hit_target = Some(target);
        self.body.flags &= !0x200;
        self.direction.x = -(self.direction.x * (ctx.fraction() * 0.6 + 0.7));
        self.direction.z = -(self.direction.z * (ctx.fraction() * 0.6 + 0.7));
        self.direction = normalized(self.direction);
        self.speed *= 0.7;
        self.angles.x = wrap(self.angles.x + PI);
        self.bounce_count += 2;
    }

    pub(super) fn lure_stay(&mut self, ctx: &mut Update) {
        if self.step == 0 {
            self.bounce_count += 1;
            if self.bounce_count > if self.code == 0x2737 { 2 } else { 4 } {
                self.step = 2;
                if self.code == 0x271c {
                    self.settle_hive(ctx);
                } else if self.code == 0x2737 {
                    self.frames = 20;
                } else {
                    self.draw = Draw::None;
                    self.drop_set(ctx);
                }
                self.visible = true;
                return;
            }
            self.speed = ctx.fraction() * 1.5 + 2.;
            self.body.velocity.y = self.bounce_speed;
            self.bounce_speed *= ctx.fraction() * 0.2 + 0.5;
            self.step = 1;
            self.body.flags &= !0x200;
        }
        if self.step == 1 {
            if self.code == 0x2719 {
                self.rice_contact(ctx);
            }
            self.move_horizontal(ctx, false);
        } else if self.code == 0x271c {
            self.hive(ctx);
        } else if self.code == 0x2737 {
            self.incense(ctx);
        } else {
            self.stationary(ctx);
        }
    }

    pub(super) fn bone_launch(&mut self, ctx: &Update) {
        let yaw = wrap(ctx.owner.model.rotation.y + 0.05235988);
        self.angles.y = wrap(yaw + FRAC_PI_2);
        self.direction = direction(yaw);
        self.speed = 6.;
        self.body.velocity.y = -9.;
        self.draw = Draw::Bone;
        self.frames = 20;
        self.bounce_count = 0;
        self.drag = 0.06;
        self.gravity = 0.5;
        self.bounce_speed = -4.;
    }

    pub(super) fn bone_stay(&mut self, ctx: &mut Update) {
        if self.step == 0 {
            self.bounce_count += 1;
            if self.bounce_count > 1 {
                self.step = 2;
                self.visible = true;
                return;
            }
            self.speed = 2.;
            self.body.velocity.y = -2.;
            self.bounce_speed = -2. * 0.6;
            self.step = 1;
        }
        if self.step == 1 {
            self.move_horizontal(ctx, false);
        } else {
            if self.step == 2 {
                self.draw = Draw::None;
                self.frames = 0;
                self.enter(ctx.combat);
                self.drop_set(ctx);
                self.step = 3;
            }
            self.stationary(ctx);
        }
    }
}

impl Item {
    pub(crate) fn kick_rice(&mut self, c: &Character) {
        self.state = super::State::KickedRice;
        self.step = 0;
        self.owner = Some(c.id);
        self.body.flags &= !0x20;
    }

    pub(crate) fn take_rice(&mut self, c: &Character) {
        self.state = super::State::Held;
        self.step = 0;
        self.owner = Some(c.id);
        self.user_action = c.action;
        self.body.flags |= 0x1000;
    }

    pub(super) fn kicked_rice(&mut self, ctx: &mut Update) {
        if self.step == 0 {
            self.speed = 4.;
            self.angles.y = wrap(ctx.owner.model.rotation.y + FRAC_PI_2);
            self.direction = direction(self.angles.y);
            self.body.velocity.y = -6.;
            self.step = 1;
            self.body.flags &= !4;
            self.bounce_count = 0;
            if let Some(o) = ctx.combat.object_mut(Some(self.id)) {
                o.strike.hits[0] = Hit::None;
                o.body = Hit::None;
            }
        }
        self.angles.x = wrap(self.angles.x + 0.34906584);
        self.move_horizontal(ctx, true);
    }
}
