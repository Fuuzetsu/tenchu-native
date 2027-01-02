use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor01ReverseEnd(&self, actor: i32) {
        if self.tryComboCommand(actor) != 0 {
            self.put_i8(actor + field::Actor_branch, 3);
        }
    }
    pub(crate) fn actor01FollowTurn(&self, actor: i32) {
        if (self.f32((actor + field::Actor_model) + field::ActorModel_motionTime)
            > (0.30000001192092896f32
                * self.f32((actor + field::Actor_model) + field::ActorModel_motionLength)))
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.put_i8(actor + field::Actor_branch, 5);
        }
    }
    pub(crate) fn actor01Chain5(&self, actor: i32) {
        if ((!(self.tryComboCommand(actor) != 0)
            && ((self.u32(actor + field::Actor_abilities) & 1) != 0))
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0))
            && (self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0)
        {
            self.queueCombo(actor, data::actor01Steps + 32, 4, 0);
        }
    }
    pub(crate) fn actor01Chain4(&self, actor: i32) {
        if !(self.tryComboCommand(actor) != 0) {
            if !(self.tryComboMove(actor) != 0)
                && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
            {
                if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                    self.queueCombo(actor, data::actor01Steps + 48, 6, 0);
                } else {
                    self.queueCombo(actor, data::actor01Steps + 24, 3, data::actor01Chain5);
                }
            }
        }
    }
    pub(crate) fn actor01Chain3(&self, actor: i32) {
        if !(self.tryComboCommand(actor) != 0) {
            if !(self.tryComboMove(actor) != 0)
                && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
            {
                if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                    self.queueCombo(actor, data::actor01Steps + 40, 5, data::actor01FollowTurn);
                } else {
                    self.queueCombo(actor, data::actor01Steps + 16, 2, data::actor01Chain4);
                }
            }
        }
    }
    pub(crate) fn actor01Chain2(&self, actor: i32) {
        if !(self.tryComboCommand(actor) != 0) {
            if !(self.tryComboMove(actor) != 0)
                && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
            {
                self.queueCombo(actor, data::actor01Steps + 8, 1, data::actor01Chain3);
            }
        }
    }
    pub(crate) fn actor01Combo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                    self.beginCombo(actor, data::actor01Steps + 56, 7, data::actor01ReverseEnd);
                } else {
                    self.beginCombo(actor, data::actor01Steps, 0, data::actor01Chain2);
                }
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor01Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor01Combo);
                self.actor01Combo(actor);
            }
        }
    }
    pub(crate) fn actor02Chain2(&self, actor: i32) {
        if !(self.tryComboCommand(actor) != 0) {
            if !(self.tryComboMove(actor) != 0)
                && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
            {
                if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                    self.queueCombo(actor, data::actor02Steps + 24, 3, data::actor02Turn2);
                } else {
                    self.queueCombo(actor, data::actor02Steps + 8, 1, data::actor02Chain3);
                }
            }
        }
    }
    pub(crate) fn actor02Chain3(&self, actor: i32) {
        if !(self.tryComboCommand(actor) != 0) {
            if !(self.tryComboMove(actor) != 0)
                && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
            {
                if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                    self.queueCombo(actor, data::actor02Steps + 32, 4, data::actor02Turn3);
                } else {
                    self.queueCombo(actor, data::actor02Steps + 16, 2, data::actor02Chain4);
                }
            }
        }
    }
    pub(crate) fn actor02Chain4(&self, actor: i32) {
        if (!(self.tryComboCommand(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0))
            && (self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0)
        {
            self.queueCombo(actor, data::actor02Steps + 40, 5, data::actor02Turn4);
        }
    }
    pub(crate) fn actor02Turn1(&self, actor: i32) {
        if self.tryComboCommand(actor) != 0 {
            self.put_i8(actor + field::Actor_branch, 3);
        }
    }
    pub(crate) fn actor02Turn2(&self, actor: i32) {
        if self.tryComboCommand(actor) != 0 {
            self.put_i8(actor + field::Actor_branch, 3);
        }
    }
    pub(crate) fn actor02Turn3(&self, actor: i32) {
        if self.tryComboCommand(actor) != 0 {
            self.put_i8(actor + field::Actor_branch, 3);
        }
    }
    pub(crate) fn actor02Turn4(&self, actor: i32) {
        if self.tryComboCommand(actor) != 0 {
            self.put_i8(actor + field::Actor_branch, 3);
        }
    }
    pub(crate) fn actor02Combo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                    self.beginCombo(actor, data::actor02Steps + 48, 6, data::actor02Turn1);
                } else {
                    self.beginCombo(actor, data::actor02Steps, 0, data::actor02Chain2);
                }
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor02Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor02Combo);
                self.actor02Combo(actor);
            }
        }
    }
    pub(crate) fn actor29Chain2(&self, actor: i32) {
        if !(self.tryComboCommand(actor) != 0) {
            if !(self.tryComboMove(actor) != 0)
                && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
            {
                if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                    self.queueCombo(actor, data::actor29Steps + 24, 3, data::actor29Turn2);
                } else {
                    self.queueCombo(actor, data::actor29Steps + 8, 1, data::actor29Chain3);
                }
            }
        }
    }
    pub(crate) fn actor29Chain3(&self, actor: i32) {
        if !(self.tryComboCommand(actor) != 0) {
            if !(self.tryComboMove(actor) != 0)
                && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
            {
                if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                    self.queueCombo(actor, data::actor29Steps + 32, 4, data::actor29Turn3);
                } else {
                    self.queueCombo(actor, data::actor29Steps + 16, 2, data::actor29Chain4);
                }
            }
        }
    }
    pub(crate) fn actor29Chain4(&self, actor: i32) {
        if (!(self.tryComboCommand(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0))
            && (self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0)
        {
            self.queueCombo(actor, data::actor29Steps + 40, 5, data::actor29Turn4);
        }
    }
    pub(crate) fn actor29Turn1(&self, actor: i32) {
        if self.tryComboCommand(actor) != 0 {
            self.put_i8(actor + field::Actor_branch, 3);
        }
    }
    pub(crate) fn actor29Turn2(&self, actor: i32) {
        if self.tryComboCommand(actor) != 0 {
            self.put_i8(actor + field::Actor_branch, 3);
        }
    }
    pub(crate) fn actor29Turn3(&self, actor: i32) {
        if self.tryComboCommand(actor) != 0 {
            self.put_i8(actor + field::Actor_branch, 3);
        }
    }
    pub(crate) fn actor29Turn4(&self, actor: i32) {
        if self.tryComboCommand(actor) != 0 {
            self.put_i8(actor + field::Actor_branch, 3);
        }
    }
    pub(crate) fn actor29Combo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                    self.beginCombo(actor, data::actor29Steps + 48, 6, data::actor29Turn1);
                } else {
                    self.beginCombo(actor, data::actor29Steps, 0, data::actor29Chain2);
                }
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor29Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor29Combo);
                self.actor29Combo(actor);
            }
        }
    }
    pub(crate) fn actor49Chain2(&self, actor: i32) {
        if !(self.tryComboCommand(actor) != 0) {
            if !(self.tryComboMove(actor) != 0)
                && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
            {
                if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                    self.queueCombo(actor, data::actor49Steps + 24, 3, data::actor49Turn2);
                } else {
                    self.queueCombo(actor, data::actor49Steps + 8, 1, data::actor49Chain3);
                }
            }
        }
    }
    pub(crate) fn actor49Chain3(&self, actor: i32) {
        if !(self.tryComboCommand(actor) != 0) {
            if !(self.tryComboMove(actor) != 0)
                && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
            {
                if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                    self.queueCombo(actor, data::actor49Steps + 32, 4, data::actor49Turn3);
                } else {
                    self.queueCombo(actor, data::actor49Steps + 16, 2, data::actor49Chain4);
                }
            }
        }
    }
    pub(crate) fn actor49Chain4(&self, actor: i32) {
        if (!(self.tryComboCommand(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0))
            && (self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0)
        {
            self.queueCombo(actor, data::actor49Steps + 40, 5, data::actor49Turn4);
        }
    }
    pub(crate) fn actor49Turn1(&self, actor: i32) {
        if self.tryComboCommand(actor) != 0 {
            self.put_i8(actor + field::Actor_branch, 3);
        }
    }
    pub(crate) fn actor49Turn2(&self, actor: i32) {
        if self.tryComboCommand(actor) != 0 {
            self.put_i8(actor + field::Actor_branch, 3);
        }
    }
    pub(crate) fn actor49Turn3(&self, actor: i32) {
        if self.tryComboCommand(actor) != 0 {
            self.put_i8(actor + field::Actor_branch, 3);
        }
    }
    pub(crate) fn actor49Turn4(&self, actor: i32) {
        if self.tryComboCommand(actor) != 0 {
            self.put_i8(actor + field::Actor_branch, 3);
        }
    }
    pub(crate) fn actor49Attack51(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                    self.beginCombo(actor, data::actor49Steps + 48, 6, data::actor49Turn1);
                } else {
                    self.beginCombo(actor, data::actor49Steps, 0, data::actor49Chain2);
                }
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor06ReverseEnd(&self, actor: i32) {
        self.tryComboCommand(actor);
    }
    pub(crate) fn actor06StraightEnd(&self, actor: i32) {
        self.tryComboCommand(actor);
    }
    pub(crate) fn actor06Chain3(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor06Steps + 16, 2, data::actor06StraightEnd);
        }
    }
    pub(crate) fn actor06Chain2(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor06Steps + 8, 1, data::actor06Chain3);
        }
    }
    pub(crate) fn actor06Combo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                    self.beginCombo(actor, data::actor06Steps + 24, 3, data::actor06ReverseEnd);
                } else {
                    self.beginCombo(actor, data::actor06Steps, 0, data::actor06Chain2);
                }
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor06Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor06Combo);
                self.actor06Combo(actor);
            }
        }
    }
    pub(crate) fn actor03Chain2(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor03Steps + 8, 1, data::actor03Chain3);
            self.put_i8(actor + field::Actor_followUpStep, 0);
        }
    }
    pub(crate) fn actor03Chain3(&self, actor: i32) {
        if !(self.tryComboCommand(actor) != 0) {
            if !(self.tryComboMove(actor) != 0)
                && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
            {
                self.put_i8(actor + field::Actor_branch, 11);
            }
        }
    }
    pub(crate) fn actor03ReverseEnd(&self, actor: i32) {
        if self.tryComboCommand(actor) != 0 {
            self.put_i8(actor + field::Actor_branch, 3);
        }
    }
    pub(crate) fn actor03Combo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                    self.beginCombo(actor, data::actor03Steps + 24, 3, data::actor03ReverseEnd);
                } else {
                    self.beginCombo(actor, data::actor03Steps, 0, data::actor03Chain2);
                }
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor03Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor03Combo);
                self.actor03Combo(actor);
            }
        }
    }
    pub(crate) fn actor99Chain2(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor99Steps + 8, 1, data::actor99Chain3);
            self.put_i8(actor + field::Actor_followUpStep, 0);
        }
    }
    pub(crate) fn actor99Chain3(&self, actor: i32) {
        if !(self.tryComboCommand(actor) != 0) {
            if !(self.tryComboMove(actor) != 0)
                && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
            {
                self.put_i8(actor + field::Actor_branch, 11);
            }
        }
    }
    pub(crate) fn actor99ReverseEnd(&self, actor: i32) {
        if self.tryComboCommand(actor) != 0 {
            self.put_i8(actor + field::Actor_branch, 3);
        }
    }
    pub(crate) fn actor99Attack51(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                    self.beginCombo(actor, data::actor99Steps + 24, 3, data::actor99ReverseEnd);
                } else {
                    self.beginCombo(actor, data::actor99Steps, 0, data::actor99Chain2);
                }
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor05Reverse(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                self.queueCombo(
                    actor,
                    data::actor05Steps + 16,
                    2,
                    data::actor05ReverseChain3,
                );
            } else {
                self.queueCombo(actor, data::actor05Steps, 0, data::actor05ReverseFinish);
            }
        }
    }
    pub(crate) fn actor05ReverseChain3(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(
                actor,
                data::actor05Steps + 16,
                2,
                data::actor05ReverseChain4,
            );
        }
    }
    pub(crate) fn actor05ReverseChain4(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor05Steps + 24, 3, 0);
        }
    }
    pub(crate) fn actor05ReverseFinish(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor05Steps + 8, 1, 0);
        }
    }
    pub(crate) fn actor05Straight(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                self.queueCombo(
                    actor,
                    data::actor05Steps + 8,
                    1,
                    data::actor05StraightChain3,
                );
            } else {
                self.queueCombo(actor, data::actor05Steps, 0, data::actor05StraightFinish);
            }
        }
    }
    pub(crate) fn actor05StraightChain3(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(
                actor,
                data::actor05Steps + 16,
                2,
                data::actor05StraightChain4,
            );
        }
    }
    pub(crate) fn actor05StraightChain4(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor05Steps + 24, 3, 0);
        }
    }
    pub(crate) fn actor05StraightFinish(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor05Steps + 8, 1, 0);
        }
    }
    pub(crate) fn actor05Combo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                    self.beginCombo(actor, data::actor05Steps + 8, 1, data::actor05Reverse);
                } else {
                    self.beginCombo(actor, data::actor05Steps, 0, data::actor05Straight);
                }
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor05Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor05Combo);
                self.actor05Combo(actor);
            }
        }
    }
    pub(crate) fn actor101Reverse(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                self.queueCombo(
                    actor,
                    data::actor101Steps + 16,
                    2,
                    data::actor101ReverseChain3,
                );
            } else {
                self.queueCombo(actor, data::actor101Steps, 0, data::actor101ReverseFinish);
            }
        }
    }
    pub(crate) fn actor101ReverseChain3(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(
                actor,
                data::actor101Steps + 16,
                2,
                data::actor101ReverseChain4,
            );
        }
    }
    pub(crate) fn actor101ReverseChain4(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor101Steps + 24, 3, 0);
        }
    }
    pub(crate) fn actor101ReverseFinish(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor101Steps + 8, 1, 0);
        }
    }
    pub(crate) fn actor101Straight(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                self.queueCombo(
                    actor,
                    data::actor101Steps + 8,
                    1,
                    data::actor101StraightChain3,
                );
            } else {
                self.queueCombo(actor, data::actor101Steps, 0, data::actor101StraightFinish);
            }
        }
    }
    pub(crate) fn actor101StraightChain3(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(
                actor,
                data::actor101Steps + 16,
                2,
                data::actor101StraightChain4,
            );
        }
    }
    pub(crate) fn actor101StraightChain4(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor101Steps + 24, 3, 0);
        }
    }
    pub(crate) fn actor101StraightFinish(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor101Steps + 8, 1, 0);
        }
    }
    pub(crate) fn actor101Attack51(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                    self.beginCombo(actor, data::actor101Steps + 8, 1, data::actor101Reverse);
                } else {
                    self.beginCombo(actor, data::actor101Steps, 0, data::actor101Straight);
                }
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor21Chain3(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor21Steps + 16, 2, 0);
        }
    }
    pub(crate) fn actor21Chain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor21Steps + 8, 1, data::actor21Chain3);
        }
    }
    pub(crate) fn actor21Combo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                    self.beginCombo(actor, data::actor21Steps + 24, 3, 0);
                } else {
                    self.beginCombo(actor, data::actor21Steps, 0, data::actor21Chain2);
                }
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor21Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor21Combo);
                self.actor21Combo(actor);
            }
        }
    }
    pub(crate) fn actor21Attack53(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonAttack53);
                self.commonAttack53(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor21Combo);
                self.actor21Combo(actor);
            }
        }
    }
    pub(crate) fn actor05AltChain3(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor05AltSteps + 16, 2, 0);
        }
    }
    pub(crate) fn actor05AltChain2(&self, actor: i32) {
        if (self.u32(actor + field::Actor_recentPresses) & 1) != 0 {
            self.queueCombo(actor, data::actor05AltSteps + 8, 1, data::actor05AltChain3);
        }
    }
    pub(crate) fn actor05AltCombo(&self, actor: i32) {
        let mut i: i32 = 0;
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.beginCombo(actor, data::actor05AltSteps, 0, data::actor05AltChain2);
                i = 0;
                'cycle2: while i < 3 {
                    self.put_i32((actor + field::Actor_hitTargets) + i * 4, 0);
                    i = i.wrapping_add(1);
                }
                self.put_i8(actor + field::Actor_followUpStep, 0);
                self.put_i8(actor + field::Actor_hitStep, 0);
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor05Attack53(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonAttack53);
                self.commonAttack53(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor05AltCombo);
                self.actor05AltCombo(actor);
            }
        }
    }
    pub(crate) fn actor12AutoTurnEnd(&self, actor: i32) {}
    pub(crate) fn actor12AutoEnd(&self, actor: i32) {}
    pub(crate) fn actor12StraightEnd(&self, actor: i32) {}
    pub(crate) fn actor12RepeatEnd(&self, actor: i32) {}
    pub(crate) fn actor12ReverseEnd(&self, actor: i32) {}
    pub(crate) fn actor12AutoFinish(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0) {
            self.queueCombo(actor, data::actor12Steps + 32, 4, data::actor12AutoEnd);
        }
    }
    pub(crate) fn actor12AutoTurn(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0) {
            if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                self.queueCombo(actor, data::actor12Steps + 16, 2, data::actor12AutoTurnEnd);
            } else {
                self.queueCombo(actor, data::actor12Steps + 24, 3, data::actor12AutoFinish);
            }
        }
    }
    pub(crate) fn actor12StraightFinish(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor12Steps + 32, 4, data::actor12StraightEnd);
        }
    }
    pub(crate) fn actor12Straight(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                self.queueCombo(actor, data::actor12Steps + 16, 2, data::actor12AutoTurn);
            } else {
                self.queueCombo(
                    actor,
                    data::actor12Steps + 24,
                    3,
                    data::actor12StraightFinish,
                );
            }
        }
    }
    pub(crate) fn actor12RepeatFinish(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor12Steps + 32, 4, data::actor12RepeatEnd);
        }
    }
    pub(crate) fn actor12RepeatTwice(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                self.queueCombo(actor, data::actor12Steps + 16, 2, data::actor12RepeatFinish);
            } else {
                self.queueCombo(actor, data::actor12Steps + 32, 4, data::actor12RepeatEnd);
            }
        }
    }
    pub(crate) fn actor12Repeat(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                self.queueCombo(actor, data::actor12Steps + 16, 2, data::actor12RepeatTwice);
            } else {
                self.queueCombo(actor, data::actor12Steps + 32, 4, data::actor12RepeatEnd);
            }
        }
    }
    pub(crate) fn actor12ReverseFinish(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor12Steps + 32, 4, data::actor12ReverseEnd);
        }
    }
    pub(crate) fn actor12ReverseFourth(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(
                actor,
                data::actor12Steps + 24,
                3,
                data::actor12ReverseFinish,
            );
        }
    }
    pub(crate) fn actor12ReverseThird(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(
                actor,
                data::actor12Steps + 16,
                2,
                data::actor12ReverseFourth,
            );
        }
    }
    pub(crate) fn actor12Reverse(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                self.queueCombo(actor, data::actor12Steps + 16, 2, data::actor12Repeat);
            } else {
                self.queueCombo(actor, data::actor12Steps + 24, 3, data::actor12ReverseThird);
            }
        }
    }
    pub(crate) fn actor12Combo(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                    self.beginCombo(actor, data::actor12Steps + 8, 1, data::actor12Reverse);
                } else {
                    self.beginCombo(actor, data::actor12Steps, 0, data::actor12Straight);
                }
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
    pub(crate) fn actor12Attack51(&self, actor: i32) {
        match self.u16(self.i32(actor + field::Actor_equipment) + field::ActorEquipment_id) as i32 {
            21 | 32 => {
                self.put_i32(actor + field::Actor_updateAction, data::commonCombo);
                self.commonCombo(actor);
            }
            _ => {
                self.put_i32(actor + field::Actor_updateAction, data::actor12Combo);
                self.actor12Combo(actor);
            }
        }
    }
    pub(crate) fn actor51AutoTurnEnd(&self, actor: i32) {}
    pub(crate) fn actor51AutoEnd(&self, actor: i32) {}
    pub(crate) fn actor51StraightEnd(&self, actor: i32) {}
    pub(crate) fn actor51RepeatEnd(&self, actor: i32) {}
    pub(crate) fn actor51ReverseEnd(&self, actor: i32) {}
    pub(crate) fn actor51AutoFinish(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0) {
            self.queueCombo(actor, data::actor51Steps + 32, 4, data::actor51AutoEnd);
        }
    }
    pub(crate) fn actor51AutoTurn(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0) {
            if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                self.queueCombo(actor, data::actor51Steps + 16, 2, data::actor51AutoTurnEnd);
            } else {
                self.queueCombo(actor, data::actor51Steps + 24, 3, data::actor51AutoFinish);
            }
        }
    }
    pub(crate) fn actor51StraightFinish(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor51Steps + 32, 4, data::actor51StraightEnd);
        }
    }
    pub(crate) fn actor51Straight(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                self.queueCombo(actor, data::actor51Steps + 16, 2, data::actor51AutoTurn);
            } else {
                self.queueCombo(
                    actor,
                    data::actor51Steps + 24,
                    3,
                    data::actor51StraightFinish,
                );
            }
        }
    }
    pub(crate) fn actor51RepeatFinish(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor51Steps + 32, 4, data::actor51RepeatEnd);
        }
    }
    pub(crate) fn actor51RepeatTwice(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                self.queueCombo(actor, data::actor51Steps + 16, 2, data::actor51RepeatFinish);
            } else {
                self.queueCombo(actor, data::actor51Steps + 32, 4, data::actor51RepeatEnd);
            }
        }
    }
    pub(crate) fn actor51Repeat(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                self.queueCombo(actor, data::actor51Steps + 16, 2, data::actor51RepeatTwice);
            } else {
                self.queueCombo(actor, data::actor51Steps + 32, 4, data::actor51RepeatEnd);
            }
        }
    }
    pub(crate) fn actor51ReverseFinish(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(actor, data::actor51Steps + 32, 4, data::actor51ReverseEnd);
        }
    }
    pub(crate) fn actor51ReverseFourth(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(
                actor,
                data::actor51Steps + 24,
                3,
                data::actor51ReverseFinish,
            );
        }
    }
    pub(crate) fn actor51ReverseThird(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            self.queueCombo(
                actor,
                data::actor51Steps + 16,
                2,
                data::actor51ReverseFourth,
            );
        }
    }
    pub(crate) fn actor51Reverse(&self, actor: i32) {
        if !(self.tryComboMove(actor) != 0)
            && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
        {
            if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                self.queueCombo(actor, data::actor51Steps + 16, 2, data::actor51Repeat);
            } else {
                self.queueCombo(actor, data::actor51Steps + 24, 3, data::actor51ReverseThird);
            }
        }
    }
    pub(crate) fn actor51Attack51(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                if self.inputOffAxis(actor, 1.5f32 * 1.5707963705062866f32) != 0 {
                    self.beginCombo(actor, data::actor51Steps + 8, 1, data::actor51Reverse);
                } else {
                    self.beginCombo(actor, data::actor51Steps, 0, data::actor51Straight);
                }
            }
            _ => {}
        }
        self.updateCombo(actor);
    }
}
