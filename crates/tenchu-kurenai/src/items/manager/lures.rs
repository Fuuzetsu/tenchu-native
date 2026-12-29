use super::{Combat, Draw, Hit, Item, Manager, Stage, Update, Vec3, flight::direction};
use crate::{
    character::Character,
    collision::enemy_eyes,
    math::{normalized, wrap},
    motion::Model,
};
use std::f32::consts::{FRAC_PI_2, PI};

#[derive(Default)]
pub(super) struct Rice {
    slots: [Option<usize>; 30],
    count: i16,
}

impl Rice {
    fn enter(&mut self, id: usize) -> bool {
        let Some(slot) = self.slots.get_mut(self.count as usize) else {
            return false;
        };
        *slot = Some(id);
        self.count += 1;
        true
    }

    fn delete(&mut self, id: usize) {
        // The final slot is only cleared if the scan itself finds a match there.
        for i in 0..self.slots.len() {
            if self.slots[i] == Some(id) {
                self.slots[i] = None;
                self.count -= 1;
                self.slots.copy_within(i + 1.., i);
            }
        }
    }
}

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
        for &id in self
            .rice
            .slots
            .iter()
            .take(self.rice.count.max(0) as usize)
            .flatten()
        {
            let Some(item) = self.item(id) else { continue };
            let p = item.body.position;
            let delta = actor.position - p;
            let distance = delta.length_squared();
            if distance > 640000. || delta.y.abs() >= 150. || distance >= closest {
                continue;
            }
            // enemyLookRangeCheck wraps each operand, leaving the difference unwrapped.
            let angle = wrap(wrap(delta.x.atan2(delta.z)));
            if (angle - wrap(actor.rotation.y)).abs() >= 1.3962634 {
                continue;
            }
            let eye = model.bone_position(9);
            if enemy_eyes(stage, eye, p - Vec3::Y * 30. - eye, !0x10, 0x10) {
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
        let yaw = wrap(ctx.owner.actor.rotation.y + 0.05235988);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rice_capacity_and_stale_final_slot() {
        let mut list = Rice::default();
        for id in 0..30 {
            assert!(list.enter(id));
        }
        assert!(!list.enter(30));
        list.delete(3);
        assert_eq!(list.slots[3], Some(4));
        assert_eq!(list.slots[28..], [Some(29), Some(29)]);
        list.delete(29);
        assert_eq!(list.count, 27);
        assert_eq!(list.slots[29], None);
    }
}
