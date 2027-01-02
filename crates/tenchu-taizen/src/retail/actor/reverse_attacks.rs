use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor07Finisher(&self, actor: i32) {
        self.tryComboCommand(actor);
    }
    pub(crate) fn actor07Chain3(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor07Steps + 16, 2, data::actor07Finisher);
        }
    }
    pub(crate) fn actor07Chain2(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor07Steps + 8, 1, data::actor07Chain3);
        }
    }
    pub(crate) fn actor07Combo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                    self.put_i32(actor + field::Actor_updateAction, data::actor07Attack63);
                    self.actor07Attack63(actor);
                    return;
                }
                self.beginCombo(actor, data::actor07Steps, 0, data::actor07Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor07Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor07Combo);
                self.actor07Combo(actor);
            }
        }
    }
    pub(crate) fn actor08Chain2(&self, actor: i32) {
        if !(self.tryComboCommand(actor) != 0) {
            if !(self.tryComboMove(actor) != 0) {
                self.queueCombo(actor, data::actor08Steps + 8, 1, 0);
            }
        }
    }
    pub(crate) fn actor08Combo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                    self.put_i32(
                        actor + field::Actor_updateAction,
                        data::actor08ReverseAttack,
                    );
                    self.actor08ReverseAttack(actor);
                    return;
                }
                self.beginCombo(actor, data::actor08Steps, 0, data::actor08Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor08Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor08Combo);
                self.actor08Combo(actor);
            }
        }
    }
    pub(crate) fn actor10End(&self, actor: i32) {}
    pub(crate) fn actor10Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor10Steps + 8, 1, data::actor10End);
        }
    }
    pub(crate) fn actor10Combo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                    self.put_i32(
                        actor + field::Actor_updateAction,
                        data::actor10ReverseAttack,
                    );
                    self.actor10ReverseAttack(actor);
                    return;
                }
                self.beginCombo(actor, data::actor10Steps, 0, data::actor10Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor10Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor10Combo);
                self.actor10Combo(actor);
            }
        }
    }
    pub(crate) fn actor106End(&self, actor: i32) {}
    pub(crate) fn actor106Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor106Steps + 8, 1, data::actor106End);
        }
    }
    pub(crate) fn actor106Attack51(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                    self.put_i32(actor + field::Actor_updateAction, data::actor106Attack53);
                    self.actor106Attack53(actor);
                    return;
                }
                self.beginCombo(actor, data::actor106Steps, 0, data::actor106Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor30Attack51(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                    self.prepareSingleAttack(actor, 85, 0);
                } else {
                    self.prepareSingleAttack(actor, 84, 0);
                }
            }
            _ => {}
        }
        self.updateSingleAttack(actor, 10);
    }
    pub(crate) fn actor07Attack63(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 9);
                {
                    let place = actor + field::Actor_actionFlags;
                    self.put_u64(place, self.u64(place) | 16);
                };
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                self.playMotion(actor, 88, 0);
                self.put_i8(actor + field::Actor_followUpStep, 0);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & ((!0x30040) as u32));
                    };
                    self.blendToIdle(actor, 4, 4);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn actor103Attack54(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.setActorMode(actor, 9);
                {
                    let place = actor + field::Actor_actionFlags;
                    self.put_u64(place, self.u64(place) | 16);
                };
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                self.playMotion(actor, 88, 0);
                self.put_i8(actor + field::Actor_followUpStep, 0);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & ((!0x30040) as u32));
                    };
                    self.blendToIdle(actor, 4, 4);
                }
            }
            _ => {}
        }
    }
}
