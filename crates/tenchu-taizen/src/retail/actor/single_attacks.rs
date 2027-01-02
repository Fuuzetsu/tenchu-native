use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn commonAttack52(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.prepareSingleAttack(actor, 94, 0);
            }
            _ => {}
        }
        self.updateSingleAttack(actor, 10);
    }
    pub(crate) fn actor06Attack111(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.prepareSingleAttack(actor, 89, 0);
            }
            _ => {}
        }
        self.updateSingleAttack(actor, 9);
    }
    pub(crate) fn actor07Attack61(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.prepareSingleAttack(actor, 91, 0);
            }
            _ => {}
        }
        self.updateSingleAttack(actor, 9);
    }
    pub(crate) fn actor62Attack55(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.prepareSingleAttack(actor, 85, 0);
            }
            _ => {}
        }
        self.updateSingleAttack(actor, 9);
    }
    pub(crate) fn actor62Attack56(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.prepareSingleAttack(actor, 94, 0);
            }
            _ => {}
        }
        self.updateSingleAttack(actor, 9);
    }
    pub(crate) fn actor62Attack57(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.prepareSingleAttack(actor, 93, 0);
            }
            _ => {}
        }
        self.updateSingleAttack(actor, 9);
    }
    pub(crate) fn actor63Attack55(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.prepareSingleAttack(actor, 84, 0);
            }
            _ => {}
        }
        self.updateSingleAttack(actor, 9);
    }
    pub(crate) fn actor72Attack53(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.prepareSingleAttack(actor, 93, 0);
            }
            _ => {}
        }
        self.updateSingleAttack(actor, 9);
    }
    pub(crate) fn actor83Attack55(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.prepareSingleAttack(actor, 85, 0);
            }
            _ => {}
        }
        self.updateSingleAttack(actor, 9);
    }
    pub(crate) fn actor83Attack56(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.prepareSingleAttack(actor, 94, 0);
            }
            _ => {}
        }
        self.updateSingleAttack(actor, 9);
    }
    pub(crate) fn actor83Attack57(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.prepareSingleAttack(actor, 93, 0);
            }
            _ => {}
        }
        self.updateSingleAttack(actor, 9);
    }
    pub(crate) fn actor85Attack51(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.prepareSingleAttack(actor, 84, 0);
            }
            _ => {}
        }
        self.updateSingleAttack(actor, 10);
    }
    pub(crate) fn actor102Attack52(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.prepareSingleAttack(actor, 94, 0);
            }
            _ => {}
        }
        self.updateSingleAttack(actor, 8);
    }
    pub(crate) fn actor102Attack53(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.prepareSingleAttack(actor, 88, 0);
            }
            _ => {}
        }
        self.updateSingleAttack(actor, 9);
    }
    pub(crate) fn actor102Attack54(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.prepareSingleAttack(actor, 90, 0);
            }
            _ => {}
        }
        self.updateSingleAttack(actor, 9);
    }
    pub(crate) fn actor102Attack55(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.prepareSingleAttack(actor, 89, 0);
            }
            _ => {}
        }
        self.updateSingleAttack(actor, 9);
    }
    pub(crate) fn actor103Attack53(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.prepareSingleAttack(actor, 87, 0);
            }
            _ => {}
        }
        self.updateSingleAttack(actor, 10);
    }
    pub(crate) fn actor103Attack55(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.prepareSingleAttack(actor, 93, 0);
            }
            _ => {}
        }
        self.updateSingleAttack(actor, 9);
    }
    pub(crate) fn actor104Attack64(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.prepareSingleAttack(actor, 85, 0);
            }
            _ => {}
        }
        self.updateSingleAttack(actor, 9);
    }
    pub(crate) fn commonAttack54(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_u64(actor + field::Actor_actionFlags, 2);
                self.prepareSingleAttack(actor, 105, 0);
                if self.isPlayer(actor) != 0 {
                    self.findComboTarget(actor);
                }
            }
            1 => {
                if (((self.checkFollowUpHit(actor) != 0)
                    && (((self.i8(actor + field::Actor_motionEvents) as i32) & 128) != 0))
                    && !((self.u64(actor + field::Actor_actionFlags) & 4) != 0))
                    && ((self.u32(actor + field::Actor_pressed) & 1) != 0)
                {
                    self.setActorAction(actor, 51);
                    return;
                }
                if self.i32(actor + field::Actor_comboTarget) != 0 {
                    if self.f32(actor + field::Actor_comboTurn) < 0.0f32 {
                        self.turnComboNegative(actor);
                    } else {
                        self.turnComboPositive(actor);
                    }
                }
            }
            _ => {}
        }
        self.updateSingleAttack(actor, 11);
    }
    pub(crate) fn commonAttack55(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                if !((self.u64(actor + field::Actor_actionFlags) & 2) != 0) {
                    self.prepareSingleAttack(actor, 92, 0);
                } else {
                    self.prepareSingleAttack(actor, 92, 9);
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & !2);
                    };
                }
            }
            _ => {}
        }
        self.updateSingleAttack(actor, 10);
    }
    pub(crate) fn actor67Attack54(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.prepareSingleAttack(actor, 105, 4);
            }
            1 => {
                if ((self.checkFollowUpHit(actor) != 0)
                    && (((self.i8(actor + field::Actor_motionEvents) as i32) & 128) != 0))
                    && !((self.u64(actor + field::Actor_actionFlags) & 4) != 0)
                {
                    if self.randomBelow(100) < 25 {
                        self.setActorAction(actor, 51);
                        return;
                    }
                    {
                        let place = actor + field::Actor_motionEvents;
                        self.put_i8(place, ((self.i8(place) as i32) & 127) as i8);
                    };
                }
            }
            _ => {}
        }
        if self.f32((actor + field::Actor_model) + field::ActorModel_motionTime)
            < (0.5f32 * self.f32((actor + field::Actor_model) + field::ActorModel_motionLength))
        {
            self.turnTowardTarget(actor);
        }
        self.updateSingleAttack(actor, 11);
    }
    pub(crate) fn actor68Attack54(&self, actor: i32) {
        if (self.i16(actor + field::Actor_actionStep) as i32) == 0 {
            self.prepareSingleAttack(actor, 105, 4);
        }
        if self.f32((actor + field::Actor_model) + field::ActorModel_motionTime)
            < (0.5f32 * self.f32((actor + field::Actor_model) + field::ActorModel_motionLength))
        {
            self.turnTowardTarget(actor);
        }
        self.updateSingleAttack(actor, 11);
    }
    pub(crate) fn actor104Attack51(&self, actor: i32) {
        if (self.i32(actor + field::Actor_target) != 0)
            && (self.distanceSquaredXZ(
                actor + field::Actor_position,
                (self.i32(actor + field::Actor_target) + 80) + field::Actor_collisionCenter,
            ) > (200.0f32 * 200.0f32))
        {
            self.actor104Attack65(actor);
            self.put_i32(actor + field::Actor_updateAction, data::actor104Attack65);
        } else {
            self.actor104Attack64(actor);
            self.put_i32(actor + field::Actor_updateAction, data::actor104Attack64);
        }
    }
}
