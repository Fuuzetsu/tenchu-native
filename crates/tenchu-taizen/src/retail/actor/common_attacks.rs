use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn commonChainSecond(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::commonSteps + 8, 1, 0);
        }
    }
    pub(crate) fn commonCombo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::commonSteps, 0, data::commonChainSecond);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn commandAttack52(&self, actor: i32) {
        let mut id: i32 = 0;
        'cases1: {
            match self.i16(actor + field::Actor_actionStep) as i32 {
                0 => {
                    self.prepareSingleAttack(actor, 94, 0);
                }
                1 => {
                    if (self.u64(actor + field::Actor_actionFlags) & 4) != 0 {
                        break 'cases1;
                    }
                    id = self
                        .u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id)
                        as i32;
                    if (id == 32) || (id == 21) {
                        break 'cases1;
                    }
                    if (self.u16(self.i32(actor + field::Actor_profile) + field::ActorProfile_id)
                        as i32)
                        == 0
                    {
                        if ((self.i32((actor + field::Actor_model) + field::ActorModel_frame)
                            >= 15)
                            && (self.i32((actor + field::Actor_model) + field::ActorModel_frame)
                                <= 20))
                            && ((self.u32(actor + field::Actor_commands) & 3) != 0)
                        {
                            self.setActorAction(actor, 53);
                            return;
                        }
                    } else if ((self.i32((actor + field::Actor_model) + field::ActorModel_frame)
                        >= 13)
                        && (self.i32((actor + field::Actor_model) + field::ActorModel_frame) <= 19))
                        && ((self.u32(actor + field::Actor_commands) & 3) != 0)
                    {
                        self.setActorAction(actor, 53);
                        return;
                    }
                }
                _ => {}
            }
        }
        self.updateSingleAttack(actor, 10);
    }
    pub(crate) fn actor00ReverseEnd(&self, actor: i32) {
        self.tryComboCommand(actor);
    }
    pub(crate) fn actor00StraightEnd(&self, actor: i32) {
        self.tryComboCommand(actor);
    }
    pub(crate) fn actor00FollowTurn(&self, actor: i32) {
        if (!(self.tryComboCommand(actor) != 0)
            && ((self.u32(actor + field::Actor_abilities) & 1) != 0))
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.put_i8(actor + field::Actor_branch, 4);
        }
    }
    pub(crate) fn actor00Chain4(&self, actor: i32) {
        if (!(self.tryComboCommand(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0))
            && (self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0)
        {
            self.queueCombo(actor, data::actor00Steps + 24, 3, data::actor00StraightEnd);
        }
    }
    pub(crate) fn actor00ChooseThird(&self, actor: i32) {
        if !(self.tryComboCommand(actor) != 0) {
            if !(self.tryComboMove(actor) != 0)
                && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
            {
                if !(self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0) {
                    self.queueCombo(actor, data::actor00Steps + 16, 2, data::actor00Chain4);
                } else {
                    self.queueCombo(actor, data::actor00Steps + 32, 4, data::actor00FollowTurn);
                    self.put_i8(actor + field::Actor_followUpStep, 0);
                }
            }
        }
    }
    pub(crate) fn actor00Chain2(&self, actor: i32) {
        if !(self.tryComboCommand(actor) != 0) {
            if !(self.tryComboMove(actor) != 0)
                && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
            {
                self.queueCombo(actor, data::actor00Steps + 8, 1, data::actor00ChooseThird);
            }
        }
    }
    pub(crate) fn actor00Combo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                    self.beginCombo(actor, data::actor00Steps + 40, 5, data::actor00ReverseEnd);
                } else {
                    self.beginCombo(actor, data::actor00Steps, 0, data::actor00Chain2);
                }
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor00Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor00Combo);
                self.actor00Combo(actor);
            }
        }
    }
    pub(crate) fn actor00Attack54(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::commonAttack54);
                self.commonAttack54(actor);
            }
        }
    }
}
