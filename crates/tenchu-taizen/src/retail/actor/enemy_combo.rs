use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn repeatComboInput(&self, actor: i32, input: i32) {
        if (self.i16(actor + field::Actor_decisionComboIndex) as i32)
            != (self.i16(actor + field::Actor_comboIndex) as i32)
        {
            self.put_u16(actor + field::Actor_attackDecisionStep, 1);
        } else if !((self.u32(actor + field::Actor_flags) & 0x20000) != 0) {
            self.put_u32(input, self.u32(actor + field::Actor_reactionInput));
        }
    }
    pub(crate) fn chooseComboInput(&self, actor: i32, chances: i32) -> u32 {
        let locals = self.locals(16);
        let input = locals.at(0);
        self.put_u32(input, 0);
        let mut choice1 = self.u16(actor + field::Actor_attackDecisionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_u16(
                        actor + field::Actor_attackDecisionStep,
                        self.u16(actor + field::Actor_attackDecisionStep)
                            .wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    self.put_i16(actor + field::Actor_comboContact, 0);
                    self.put_i32(actor + field::Actor_trackedContact, 0);
                    self.put_i8(actor + field::Actor_contactStep, 0);
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.put_u16(actor + field::Actor_attackDecisionStep, 3);
                    break 'cases1;
                }
                3 => {
                    {
                        let place = actor + field::Actor_comboContact;
                        self.put_i16(
                            place,
                            ((self.i16(place) as i32)
                                | ((self.trackAttackContact(actor) as i16) as i32))
                                as i16,
                        );
                    };
                    if (self.u32(actor + field::Actor_flags) & 0x20000) != 0 {
                        break 'cases1;
                    }
                    self.put_u32(actor + field::Actor_reactionInput, 0);
                    self.put_i16(
                        actor + field::Actor_decisionComboIndex,
                        self.i16(actor + field::Actor_comboIndex),
                    );
                    if (((self.i16(actor + field::Actor_comboContact) as i32) & 2) != 0)
                        && ((self
                            .i16(chances + (self.i16(actor + field::Actor_comboIndex) as i32) * 2)
                            as i32)
                            < 90)
                    {
                        self.put_u32(
                            actor + field::Actor_reactionInput,
                            ((self.randomBelow(100) < 90) as i32) as u32,
                        );
                    } else {
                        self.put_u32(
                            actor + field::Actor_reactionInput,
                            ((self.randomBelow(100)
                                < (self.i16(
                                    chances
                                        + (self.i16(actor + field::Actor_comboIndex) as i32) * 2,
                                ) as i32)) as i32) as u32,
                        );
                    }
                    self.put_u16(
                        actor + field::Actor_attackDecisionStep,
                        (if self.u32(actor + field::Actor_reactionInput) != 0 {
                            5
                        } else {
                            4
                        }) as u16,
                    );
                    break 'cases1;
                }
                4 => {
                    break 'cases1;
                }
                5 => {
                    self.repeatComboInput(actor, input);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.u32(input)
    }
    pub(crate) fn actor53ComboInput(&self, actor: i32) -> u32 {
        match self.i32(actor + field::Actor_action) {
            51 => {
                return self.chooseComboInput(actor, data::actor53Chances);
            }
            53 => {
                return self.chooseComboInput(actor, data::actor53Alternate);
            }
            _ => {}
        }
        0
    }
    pub(crate) fn actor62ComboInput(&self, actor: i32) -> u32 {
        self.chooseComboInput(actor, data::actor62Chances)
    }
    pub(crate) fn actor67ComboInput(&self, actor: i32) -> u32 {
        self.chooseComboInput(actor, data::actor67Chances)
    }
    pub(crate) fn actor68ComboInput(&self, actor: i32) -> u32 {
        self.chooseComboInput(actor, data::actor68Chances)
    }
    pub(crate) fn actor73ComboInput(&self, actor: i32) -> u32 {
        self.chooseComboInput(actor, data::actor73Chances)
    }
    pub(crate) fn actor74ComboInput(&self, actor: i32) -> u32 {
        match self.i32(actor + field::Actor_action) {
            51 => {
                return self.chooseComboInput(actor, data::actor74Chances);
            }
            53 => {
                return self.chooseComboInput(actor, data::actor74Alternate);
            }
            _ => {}
        }
        0
    }
    pub(crate) fn actor76ComboInput(&self, actor: i32) -> u32 {
        self.chooseComboInput(actor, data::actor76Chances)
    }
    pub(crate) fn actor80ComboInput(&self, actor: i32) -> u32 {
        match self.i32(actor + field::Actor_action) {
            51 => {
                return self.chooseComboInput(actor, data::actor80Chances);
            }
            53 => {
                return self.chooseComboInput(actor, data::actor80Alternate);
            }
            _ => {}
        }
        0
    }
    pub(crate) fn actor82ComboInput(&self, actor: i32) -> u32 {
        match self.i32(actor + field::Actor_action) {
            51 => {
                return self.chooseComboInput(actor, data::actor82Chances);
            }
            53 => {
                return self.chooseComboInput(actor, data::actor82Alternate);
            }
            _ => {}
        }
        0
    }
    pub(crate) fn actor83ComboInput(&self, actor: i32) -> u32 {
        self.chooseComboInput(actor, data::actor83Chances)
    }
    pub(crate) fn actor77ComboInput(&self, actor: i32) -> u32 {
        match self.i32(actor + field::Actor_action) {
            51 => {
                return self.chooseBranch77(actor);
            }
            52 => {
                return self.chooseComboInput(actor, data::actor77Alternate);
            }
            _ => {}
        }
        0
    }
    pub(crate) fn noComboInput(&self, actor: i32) -> u32 {
        0
    }
}
