use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor04End(&self, actor: i32) {}
    pub(crate) fn actor04Chain6(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor04Steps + 24, 3, data::actor04End);
        }
    }
    pub(crate) fn actor04Chain5(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor04Steps + 8, 1, data::actor04Chain6);
        }
    }
    pub(crate) fn actor04Chain4(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor04Steps, 0, data::actor04Chain5);
        }
    }
    pub(crate) fn actor04Chain3(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor04Steps + 16, 2, data::actor04Chain4);
        }
    }
    pub(crate) fn actor04Chain2(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor04Steps + 8, 1, data::actor04Chain3);
        }
    }
    pub(crate) fn actor04Combo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor04Steps, 0, data::actor04Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor04Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor04Combo);
                self.actor04Combo(actor);
            }
        }
    }
    pub(crate) fn actor09EndReversal(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor09Steps + 24, 3, 0);
        }
    }
    pub(crate) fn actor09EndStraight(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor09Steps + 24, 3, 0);
        }
    }
    pub(crate) fn actor09EndEarlyTurn(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor09Steps + 24, 3, 0);
        }
    }
    pub(crate) fn actor09ChooseFourth(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                self.queueCombo(actor, data::actor09Steps + 32, 4, data::actor09EndReversal);
            } else {
                self.queueCombo(actor, data::actor09Steps + 8, 1, data::actor09EndStraight);
            }
        }
    }
    pub(crate) fn actor09TurnThird(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor09Steps + 32, 4, data::actor09EndEarlyTurn);
        }
    }
    pub(crate) fn actor09StraightThird(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor09Steps + 16, 2, data::actor09ChooseFourth);
        }
    }
    pub(crate) fn actor09ChooseSecond(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                self.queueCombo(actor, data::actor09Steps + 16, 2, data::actor09TurnThird);
            } else {
                self.queueCombo(actor, data::actor09Steps + 8, 1, data::actor09StraightThird);
            }
        }
    }
    pub(crate) fn actor09Combo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor09Steps, 0, data::actor09ChooseSecond);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor09Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor09Combo);
                self.actor09Combo(actor);
            }
        }
    }
    pub(crate) fn actor11End(&self, actor: i32) {}
    pub(crate) fn actor11Combo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor11Steps, 0, data::actor11End);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor11Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor11Combo);
                self.actor11Combo(actor);
            }
        }
    }
    pub(crate) fn actor13End(&self, actor: i32) {}
    pub(crate) fn actor13Combo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor13Steps, 0, data::actor13End);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor13Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor13Combo);
                self.actor13Combo(actor);
            }
        }
    }
    pub(crate) fn actor14End(&self, actor: i32) {}
    pub(crate) fn actor14Chain3(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor14Steps + 16, 2, data::actor14End);
        }
    }
    pub(crate) fn actor14Chain2(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor14Steps + 8, 1, data::actor14Chain3);
        }
    }
    pub(crate) fn actor14Combo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor14Steps, 0, data::actor14Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor14Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor14Combo);
                self.actor14Combo(actor);
            }
        }
    }
    pub(crate) fn actor15Finisher(&self, actor: i32) {
        self.tryComboCommand(actor);
    }
    pub(crate) fn actor15Chain3(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor15Steps + 16, 2, data::actor15Finisher);
        }
    }
    pub(crate) fn actor15Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor15Steps + 8, 1, data::actor15Chain3);
        }
    }
    pub(crate) fn actor15Combo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor15Steps, 0, data::actor15Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor15Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor15Combo);
                self.actor15Combo(actor);
            }
        }
    }
    pub(crate) fn actor15Attack52(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commandAttack52);
                self.commandAttack52(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor15Combo);
                self.actor15Combo(actor);
            }
        }
    }
    pub(crate) fn actor16Finisher(&self, actor: i32) {
        self.tryComboCommand(actor);
    }
    pub(crate) fn actor16Chain3(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor16Steps + 16, 2, data::actor16Finisher);
        }
    }
    pub(crate) fn actor16Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor16Steps + 8, 1, data::actor16Chain3);
        }
    }
    pub(crate) fn actor16Combo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor16Steps, 0, data::actor16Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor16Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor16Combo);
                self.actor16Combo(actor);
            }
        }
    }
    pub(crate) fn actor16Attack52(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commandAttack52);
                self.commandAttack52(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor16Combo);
                self.actor16Combo(actor);
            }
        }
    }
    pub(crate) fn actor17Finisher(&self, actor: i32) {
        self.tryComboCommand(actor);
    }
    pub(crate) fn actor17Chain3(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor17Steps + 16, 2, data::actor17Finisher);
        }
    }
    pub(crate) fn actor17Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor17Steps + 8, 1, data::actor17Chain3);
        }
    }
    pub(crate) fn actor17Combo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor17Steps, 0, data::actor17Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor17Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor17Combo);
                self.actor17Combo(actor);
            }
        }
    }
    pub(crate) fn actor17Attack53(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonAttack53);
                self.commonAttack53(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor17Combo);
                self.actor17Combo(actor);
            }
        }
    }
    pub(crate) fn actor18Finisher(&self, actor: i32) {
        if self.f32((actor + field::Actor_model) + field::ActorModel_motionTime)
            > (0.30000001192092896f32
                * self.f32((actor + field::Actor_model) + field::ActorModel_motionLength))
        {
            self.put_i8(actor + field::Actor_branch, 5);
        }
    }
    pub(crate) fn actor18ChooseThird(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            if (self.u32(actor + field::Actor_inputFlags) & 64) != 0 {
                self.queueCombo(actor, data::actor18Steps + 24, 3, data::actor18Finisher);
            } else {
                self.queueCombo(actor, data::actor18Steps + 16, 2, data::actor18Finisher);
            }
        }
    }
    pub(crate) fn actor18Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor18Steps + 8, 1, data::actor18ChooseThird);
        }
    }
    pub(crate) fn actor18Combo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor18Steps, 0, data::actor18Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor18Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor18Combo);
                self.actor18Combo(actor);
            }
        }
    }
    pub(crate) fn actor18Attack53(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonAttack53);
                self.commonAttack53(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor18Combo);
                self.actor18Combo(actor);
            }
        }
    }
    pub(crate) fn actor19Chain3(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor19Steps + 16, 2, 0);
        }
    }
    pub(crate) fn actor19Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor19Steps + 8, 1, data::actor19Chain3);
        }
    }
    pub(crate) fn actor19Combo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor19Steps, 0, data::actor19Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor19Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor19Combo);
                self.actor19Combo(actor);
            }
        }
    }
    pub(crate) fn actor19Attack53(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonAttack53);
                self.commonAttack53(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor19Combo);
                self.actor19Combo(actor);
            }
        }
    }
    pub(crate) fn actor20Finisher(&self, actor: i32) {
        if self.f32((actor + field::Actor_model) + field::ActorModel_motionTime)
            > (0.30000001192092896f32
                * self.f32((actor + field::Actor_model) + field::ActorModel_motionLength))
        {
            self.put_i8(actor + field::Actor_branch, 5);
        }
    }
    pub(crate) fn actor20ChooseThird(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            if (self.u32(actor + field::Actor_inputFlags) & 64) != 0 {
                self.queueCombo(actor, data::actor20Steps + 24, 3, data::actor20Finisher);
            } else {
                self.queueCombo(actor, data::actor20Steps + 16, 2, 0);
            }
        }
    }
    pub(crate) fn actor20Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor20Steps + 8, 1, data::actor20ChooseThird);
        }
    }
    pub(crate) fn actor20Combo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor20Steps, 0, data::actor20Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor20Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor20Combo);
                self.actor20Combo(actor);
            }
        }
    }
    pub(crate) fn actor20Attack53(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonAttack53);
                self.commonAttack53(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor20Combo);
                self.actor20Combo(actor);
            }
        }
    }
    pub(crate) fn actor22Chain3(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor22Steps + 16, 2, 0);
        }
    }
    pub(crate) fn actor22Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor22Steps + 8, 1, data::actor22Chain3);
        }
    }
    pub(crate) fn actor22Combo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor22Steps, 0, data::actor22Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor22Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor22Combo);
                self.actor22Combo(actor);
            }
        }
    }
    pub(crate) fn actor22Attack52(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commandAttack52);
                self.commandAttack52(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor22Combo);
                self.actor22Combo(actor);
            }
        }
    }
    pub(crate) fn actor23ChooseThird(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            if (self.u32(actor + field::Actor_inputFlags) & 64) != 0 {
                self.queueCombo(actor, data::actor23Steps + 24, 3, 0);
            } else {
                self.queueCombo(actor, data::actor23Steps + 16, 2, 0);
            }
        }
    }
    pub(crate) fn actor23Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor23Steps + 8, 1, data::actor23ChooseThird);
        }
    }
    pub(crate) fn actor23Combo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor23Steps, 0, data::actor23Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor23Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor23Combo);
                self.actor23Combo(actor);
            }
        }
    }
    pub(crate) fn actor23Attack53(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonAttack53);
                self.commonAttack53(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor23Combo);
                self.actor23Combo(actor);
            }
        }
    }
    pub(crate) fn actor24Chain4(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor24Steps + 24, 3, 0);
        }
    }
    pub(crate) fn actor24Chain3(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor24Steps + 16, 2, data::actor24Chain4);
        }
    }
    pub(crate) fn actor24Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor24Steps + 8, 1, data::actor24Chain3);
        }
    }
    pub(crate) fn actor24Combo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor24Steps, 0, data::actor24Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor24Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor24Combo);
                self.actor24Combo(actor);
            }
        }
    }
    pub(crate) fn actor24Attack53(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonAttack53);
                self.commonAttack53(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor24Combo);
                self.actor24Combo(actor);
            }
        }
    }
    pub(crate) fn actor25Chain4(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor25Steps + 24, 3, 0);
        }
    }
    pub(crate) fn actor25ChooseThird(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            if !(self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0) {
                self.put_i8(actor + field::Actor_branch, 15);
            } else {
                self.queueCombo(actor, data::actor25Steps + 16, 2, data::actor25Chain4);
            }
        }
    }
    pub(crate) fn actor25Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor25Steps + 8, 1, data::actor25ChooseThird);
        }
    }
    pub(crate) fn actor25Combo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor25Steps, 0, data::actor25Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor25Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor25Combo);
                self.actor25Combo(actor);
            }
        }
    }
    pub(crate) fn actor27Chain3(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor27Steps + 16, 2, 0);
        }
    }
    pub(crate) fn actor27Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor27Steps + 8, 1, data::actor27Chain3);
        }
    }
    pub(crate) fn actor27Combo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor27Steps, 0, data::actor27Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor27Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor27Combo);
                self.actor27Combo(actor);
            }
        }
    }
    pub(crate) fn actor27Attack52(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonAttack52);
                self.commonAttack52(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor27Combo);
                self.actor27Combo(actor);
            }
        }
    }
    pub(crate) fn actor28Chain3(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor28Steps + 16, 2, 0);
        }
    }
    pub(crate) fn actor28Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor28Steps + 8, 1, data::actor28Chain3);
        }
    }
    pub(crate) fn actor28Combo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor28Steps, 0, data::actor28Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor28Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor28Combo);
                self.actor28Combo(actor);
            }
        }
    }
    pub(crate) fn actor28Attack52(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonAttack52);
                self.commonAttack52(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor28Combo);
                self.actor28Combo(actor);
            }
        }
    }
    pub(crate) fn actor32Finisher(&self, actor: i32) {
        self.tryComboCommand(actor);
    }
    pub(crate) fn actor32Chain3(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor32Steps + 16, 2, data::actor32Finisher);
        }
    }
    pub(crate) fn actor32Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor32Steps + 8, 1, data::actor32Chain3);
        }
    }
    pub(crate) fn actor32Combo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor32Steps, 0, data::actor32Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor32Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor32Combo);
                self.actor32Combo(actor);
            }
        }
    }
    pub(crate) fn actor32Attack52(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commandAttack52);
                self.commandAttack52(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor32Combo);
                self.actor32Combo(actor);
            }
        }
    }
    pub(crate) fn actor48Chain3(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor48Steps + 16, 2, 0);
        }
    }
    pub(crate) fn actor48Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor48Steps + 8, 1, data::actor48Chain3);
        }
    }
    pub(crate) fn actor48Attack51(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor48Steps, 0, data::actor48Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor50End(&self, actor: i32) {}
    pub(crate) fn actor50Chain6(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor50Steps + 24, 3, data::actor50End);
        }
    }
    pub(crate) fn actor50Chain5(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor50Steps + 8, 1, data::actor50Chain6);
        }
    }
    pub(crate) fn actor50Chain4(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor50Steps, 0, data::actor50Chain5);
        }
    }
    pub(crate) fn actor50Chain3(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor50Steps + 16, 2, data::actor50Chain4);
        }
    }
    pub(crate) fn actor50Chain2(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor50Steps + 8, 1, data::actor50Chain3);
        }
    }
    pub(crate) fn actor50Attack51(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor50Steps, 0, data::actor50Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor53Chain3(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor53Steps + 16, 2, 0);
        }
    }
    pub(crate) fn actor53Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor53Steps + 8, 1, data::actor53Chain3);
        }
    }
    pub(crate) fn actor53Attack51(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor53Steps, 0, data::actor53Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor54End(&self, actor: i32) {}
    pub(crate) fn actor54Chain3(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor54Steps + 16, 2, data::actor54End);
        }
    }
    pub(crate) fn actor54Chain2(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor54Steps + 8, 1, data::actor54Chain3);
        }
    }
    pub(crate) fn actor54Attack51(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor54Steps, 0, data::actor54Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor62Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor62Steps + 8, 1, 0);
        }
    }
    pub(crate) fn actor62Attack51(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor62Steps, 0, data::actor62Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor67Chain3(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor67Steps + 16, 2, 0);
        }
    }
    pub(crate) fn actor67Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor67Steps + 8, 1, data::actor67Chain3);
        }
    }
    pub(crate) fn actor67Attack51(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor67Steps, 0, data::actor67Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor68Chain3(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor68Steps + 16, 2, 0);
        }
    }
    pub(crate) fn actor68Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor68Steps + 8, 1, data::actor68Chain3);
        }
    }
    pub(crate) fn actor68Attack51(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor68Steps, 0, data::actor68Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor69ChooseThird(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            if (self.u32(actor + field::Actor_inputFlags) & 64) != 0 {
                self.queueCombo(actor, data::actor69Steps + 24, 3, 0);
            } else {
                self.queueCombo(actor, data::actor69Steps + 16, 2, 0);
            }
        }
    }
    pub(crate) fn actor69Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor69Steps + 8, 1, data::actor69ChooseThird);
        }
    }
    pub(crate) fn actor69Attack51(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor69Steps, 0, data::actor69Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor70Chain3(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor70Steps + 16, 2, 0);
        }
    }
    pub(crate) fn actor70Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor70Steps + 8, 1, data::actor70Chain3);
        }
    }
    pub(crate) fn actor70Attack51(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor70Steps, 0, data::actor70Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor72Finisher(&self, actor: i32) {
        if (self.f32((actor + field::Actor_model) + field::ActorModel_motionTime)
            > (0.30000001192092896f32
                * self.f32((actor + field::Actor_model) + field::ActorModel_motionLength)))
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.put_i8(actor + field::Actor_branch, 5);
        }
    }
    pub(crate) fn actor72ChooseThird(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            if (self.u32(actor + field::Actor_inputFlags) & 64) != 0 {
                self.queueCombo(actor, data::actor72Steps + 24, 3, data::actor72Finisher);
            } else {
                self.queueCombo(actor, data::actor72Steps + 16, 2, 0);
            }
        }
    }
    pub(crate) fn actor72Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor72Steps + 8, 1, data::actor72ChooseThird);
        }
    }
    pub(crate) fn actor72Attack51(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor72Steps, 0, data::actor72Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor73Chain3(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor73Steps + 16, 2, 0);
        }
    }
    pub(crate) fn actor73Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor73Steps + 8, 1, data::actor73Chain3);
        }
    }
    pub(crate) fn actor73Attack51(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor73Steps, 0, data::actor73Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor74Chain3(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor74Steps + 16, 2, 0);
        }
    }
    pub(crate) fn actor74Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor74Steps + 8, 1, data::actor74Chain3);
        }
    }
    pub(crate) fn actor74Attack51(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor74Steps, 0, data::actor74Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor75ChooseThird(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            if (self.u32(actor + field::Actor_inputFlags) & 64) != 0 {
                self.queueCombo(actor, data::actor75Steps + 24, 3, 0);
            } else {
                self.queueCombo(actor, data::actor75Steps + 16, 2, 0);
            }
        }
    }
    pub(crate) fn actor75Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor75Steps + 8, 1, data::actor75ChooseThird);
        }
    }
    pub(crate) fn actor75Attack51(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor75Steps, 0, data::actor75Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor75AutoSecond(&self, actor: i32) {
        self.queueCombo(actor, data::actor75Steps + 8, 1, 0);
    }
    pub(crate) fn actor75Attack53(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor75Steps, 0, data::actor75AutoSecond);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor76Chain4(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor76Steps + 24, 3, 0);
        }
    }
    pub(crate) fn actor76Chain3(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor76Steps + 16, 2, data::actor76Chain4);
        }
    }
    pub(crate) fn actor76Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor76Steps + 8, 1, data::actor76Chain3);
        }
    }
    pub(crate) fn actor76Attack51(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor76Steps, 0, data::actor76Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor77Chain4(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor77Steps + 24, 3, 0);
        }
    }
    pub(crate) fn actor77ChooseThird(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            if !((self.u32(actor + field::Actor_inputFlags) & 64) != 0) {
                self.put_i8(actor + field::Actor_branch, 10);
            } else {
                self.queueCombo(actor, data::actor77Steps + 16, 2, data::actor77Chain4);
            }
        }
    }
    pub(crate) fn actor77Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor77Steps + 8, 1, data::actor77ChooseThird);
        }
    }
    pub(crate) fn actor77Attack51(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor77Steps, 0, data::actor77Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor77AltChain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor77AltSteps + 8, 1, 0);
        }
    }
    pub(crate) fn actor77Attack52(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor77AltSteps, 0, data::actor77AltChain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor80Chain3(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor80Steps + 16, 2, 0);
        }
    }
    pub(crate) fn actor80Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor80Steps + 8, 1, data::actor80Chain3);
        }
    }
    pub(crate) fn actor80Attack51(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor80Steps, 0, data::actor80Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor82Chain3(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor82Steps + 16, 2, 0);
        }
    }
    pub(crate) fn actor82Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor82Steps + 8, 1, data::actor82Chain3);
        }
    }
    pub(crate) fn actor82Attack51(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor82Steps, 0, data::actor82Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor83Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor83Steps + 8, 1, 0);
        }
    }
    pub(crate) fn actor83Attack51(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor83Steps, 0, data::actor83Chain2);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor107End(&self, actor: i32) {}
    pub(crate) fn actor107Attack51(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor107Steps, 0, data::actor107End);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor109End(&self, actor: i32) {}
    pub(crate) fn actor109Attack51(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor109Steps, 0, data::actor109End);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
}
