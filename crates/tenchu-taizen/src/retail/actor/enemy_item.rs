use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn checkTargetAim(&self, actor: i32, range: f32, delay: i16, mode: i32) -> i32 {
        let mut result: i32 = 0;
        if (self.u32(actor + field::Actor_flags) & 0x80000000) != 0 {
            result = self.reactToAim(actor);
        }
        result
    }
    pub(crate) fn killEligibility(&self, actor: i32) -> i32 {
        self.u8(actor + field::Actor_killEligibility) as i32
    }
    pub(crate) fn checkCloseTarget(&self, actor: i32) -> i32 {
        if ((((self.i32(actor + field::Actor_target) != 0)
            && ((self.i16(data::difficulty) as i32) > 0))
            && ((self.getActorActionFlags(self.i32(actor + field::Actor_target)) & 64) != 0))
            && (self.f32(actor + field::Actor_targetDistance) < 190.0f32))
            && (((self.f32((actor + field::Actor_position) + field::Vec4_y)
                - self.f32(
                    ((self.i32(actor + field::Actor_target) + 80) + field::Actor_collisionCenter)
                        + field::Vec4_y,
                )) as f32)
                .abs()
                < 20.0f32)
        {
            return 1;
        }
        0
    }
    pub(crate) fn selectEnemyItem(&self, actor: i32, group: i32, id: i32) -> i32 {
        let locals = self.locals(48);
        let ranged = locals.at(0);
        let recovery = locals.at(32);
        let mut item: i32 = 0;
        self.memset(ranged, 0, 20);
        self.put_i32(ranged + 0, 0x2713);
        self.put_i32(ranged + 4, 0x2716);
        self.put_i32(ranged + 8, 0x274d);
        self.put_i32(ranged + 12, 0x276b);
        self.put_i32(ranged + 16, -1);
        self.memset(recovery, 0, 16);
        self.put_i32(recovery + 0, 0x2750);
        self.put_i32(recovery + 4, 0x274f);
        self.put_i32(recovery + 8, 0x2711);
        self.put_i32(recovery + 12, -1);
        match group {
            0 => {
                item = ranged;
                'cycle2: while self.i32(item) != -1 {
                    if self.itemQuantity(self.i32(item), actor + field::Actor_inventory) != 0 {
                        self.put_i16(id, self.i32(item) as i16);
                        return 1;
                    }
                    {
                        let prior_value = item;
                        item = prior_value.wrapping_add(4);
                    };
                }
            }
            1 => {
                item = recovery;
                'cycle3: while self.i32(item) != -1 {
                    if self.itemQuantity(self.i32(item), actor + field::Actor_inventory) != 0 {
                        self.put_i16(id, self.i32(item) as i16);
                        return 1;
                    }
                    {
                        let prior_value = item;
                        item = prior_value.wrapping_add(4);
                    };
                }
            }
            _ => {}
        }
        0
    }
    pub(crate) fn targetInPitchRange(&self, actor: i32, limit: f32) -> i32 {
        let locals = self.locals(32);
        let mut target: i32 = 0;
        let joint = locals.at(0);
        let delta = locals.at(16);
        let mut distance: f32 = 0.0f32;
        target = self.i32(actor + field::Actor_target);
        self.defaultVector(joint);
        self.defaultVector(delta);
        if target != 0 {
            self.jointPosition(joint, target + field::Actor_model, 20);
            self.subtractVector(delta, actor + field::Actor_position, joint);
            distance = self.squareRoot(
                (self.f32(delta + field::Vec4_x) * self.f32(delta + field::Vec4_x))
                    + (self.f32(delta + field::Vec4_z) * self.f32(delta + field::Vec4_z)),
            );
            if (self.bearing(-self.f32(delta + field::Vec4_y), distance) as f32).abs() < limit {
                return 1;
            }
        }
        0
    }
    pub(crate) fn reactToAim(&self, actor: i32) -> i32 {
        let locals = self.locals(80);
        let evadeChance = locals.at(0);
        let mut input: i32 = 0;
        let center = locals.at(16);
        let point = locals.at(32);
        let offset = locals.at(48);
        let direction = locals.at(64);
        let mut target: i32 = 0;
        let mut view: i32 = 0;
        let mut out: i32 = 0;
        let mut range: f32 = 0.0f32;
        let mut yaw: f32 = 0.0f32;
        let mut side: f32 = 0.0f32;
        let mut evade: i32 = 0;
        self.memset(evadeChance, 0, 6);
        self.put_i16(evadeChance + 0, 10);
        self.put_i16(evadeChance + 2, 30);
        self.put_i16(evadeChance + 4, 100);
        input = 0;
        self.defaultVector(center);
        self.defaultVector(point);
        self.defaultVector(offset);
        self.defaultVector(direction);
        target = self.i32(actor + field::Actor_target);
        if !(target != 0) {
            return 0;
        }
        view = self.i32(target + field::Actor_view);
        if !(view != 0) {
            return 0;
        }
        if (self.u16(actor + field::Actor_reactionStep) as i32) == 31 {
            return 0;
        }
        if (self.u64(target + field::Actor_actionFlags) & 0x20000) != 0 {
            self.jointPosition(center, actor + field::Actor_model, 1);
            self.subtractVector(offset, center, view + field::ActorView_eye);
            range = self.squareRoot(self.lengthSquaredXYZ(offset));
            self.subtractVector(
                direction,
                view + field::ActorView_lookAt,
                view + field::ActorView_eye,
            );
            self.normalizeInPlace(direction);
            out = point;
            self.scaleXYZ(out, range, direction);
            self.accumulateVector(point, view + field::ActorView_eye);
            if ((self.f32(actor + field::Actor_targetDistance) > 200.0f32)
                && (self.f32(actor + field::Actor_targetDistance) < 1200.0f32))
                && (self.distanceSquaredXYZ(center, point) < ((100 * 100) as f32))
            {
                self.subtractVector(offset, center, point);
                self.normalizeInPlace(offset);
                yaw = 1.5707963705062866f32
                    + self.f32((actor + field::Actor_rotation) + field::Vec4_y);
                self.put_f32(direction + field::Vec4_x, self.angleSin(yaw));
                self.put_f32(direction + field::Vec4_z, self.angleCos(yaw));
                self.put_f32(
                    direction + field::Vec4_y,
                    self.put_f32(direction + field::Vec4_w, 0.0f32),
                );
                side = self.dotXYZ(offset, direction);
                evade = 0;
                if self.practice.quick_dodge
                    || (self
                        .u8(self.i32(actor + field::Actor_profile) + field::ActorProfile_evadeAim)
                        != 0)
                        && (self.randomBelow(100)
                            <= (self.i16(evadeChance + (self.i16(data::difficulty) as i32) * 2)
                                as i32))
                {
                    if side < 0.0f32 {
                        input = 4130;
                    } else {
                        input = 4226
                    }
                    evade = 1;
                }
                if !(evade != 0) {
                    if side < 0.0f32 {
                        self.put_u32(actor + field::Actor_reactionInput, {
                            input = 4128;
                            input
                        }
                            as u32);
                    } else {
                        self.put_u32(actor + field::Actor_reactionInput, {
                            input = 4224;
                            input
                        }
                            as u32);
                    }
                    self.put_u16(actor + field::Actor_reactionStep, 31);
                    self.put_u16(actor + field::Actor_reactionSubstep, 50);
                    self.put_i32(
                        actor + field::Actor_reactionTimer,
                        if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            (((self.randomBelow(20) + 100) / 2) * 50) / 60
                        } else {
                            (self.randomBelow(20) + 100) / 2
                        },
                    );
                }
            }
        }
        input
    }
    pub(crate) fn takeBait(&self, actor: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    self.put_u64(actor + field::Actor_actionFlags, 0x4000000);
                    self.put_i16(actor + field::Actor_stance, 0);
                    self.setActorMode(actor, 8);
                    self.playMotion(actor, 234, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame)
                        >= (self.i32(data::baitPickupTime) / 2)
                    {
                        self.giveItemToActor(
                            self.i32(actor + field::Actor_heldObject),
                            actor,
                            actor + field::Actor_model,
                        );
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                2 => {
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame)
                        >= (self.i32(data::baitEffectTime) / 2)
                    {
                        if self.i32(actor + field::Actor_heldObject) != 0 {
                            self.removeHeldItem(actor);
                        }
                        if self.randomBelow(3) == 1 {
                            self.applyAilment(
                                actor,
                                4,
                                0,
                                1,
                                self.i32(actor + field::Actor_afflictionSource),
                            );
                        } else {
                            self.applyAilment(
                                actor,
                                15,
                                0,
                                1,
                                self.i32(actor + field::Actor_afflictionSource),
                            );
                        }
                        self.put_i8(actor + field::Actor_ignoreItems, 1);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) & ((!8) as u64));
                        };
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !0x4000000);
                        };
                        self.returnToIdle(actor, 24);
                        return;
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        if (self.u32(actor + field::Actor_inputFlags) & 8192) != 0 {
            self.setActorAction(actor, 1);
            {
                let place = actor + field::Actor_actionFlags;
                self.put_u64(place, self.u64(place) & !0x4000000);
            };
        }
    }
}
