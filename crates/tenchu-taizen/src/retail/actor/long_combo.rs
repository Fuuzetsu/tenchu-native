use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn clearComboContact(&self, actor: i32) {
        self.put_i16(actor + field::Actor_comboContact, 0);
        self.put_i32(actor + field::Actor_trackedContact, 0);
        self.put_i8(actor + field::Actor_contactStep, 0);
    }
    pub(crate) fn followUp(&self, actor: i32, active: i32) {
        self.put_u16(
            actor + field::Actor_attackDecisionStep,
            (if self.u32(actor + field::Actor_reactionInput) != 0 {
                active
            } else {
                active - 1
            }) as u16,
        );
    }
    pub(crate) fn chooseEvasion(&self, actor: i32) {
        let direction: i32 = self.randomBelow(100);
        self.put_u32(actor + field::Actor_reactionInput, 2);
        if direction < 30 {
            {
                let place = actor + field::Actor_reactionInput;
                self.put_u32(place, self.u32(place) | 128);
            };
        } else if direction < 60 {
            {
                let place = actor + field::Actor_reactionInput;
                self.put_u32(place, self.u32(place) | 32);
            };
        } else {
            {
                let place = actor + field::Actor_reactionInput;
                self.put_u32(place, self.u32(place) | 64);
            };
        }
    }
    pub(crate) fn actor102ComboInput(&self, actor: i32) -> u32 {
        let mut roll: i32 = 0;
        let mut input: u32 = 0;
        let mut close: i32 = 0;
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
                    self.clearComboContact(actor);
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.put_u16(
                        actor + field::Actor_attackDecisionStep,
                        (if self.randomBelow(100) < 50 { 3 } else { 10 }) as u16,
                    );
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
                    'cases2: {
                        match self.i16(actor + field::Actor_comboIndex) as i32 {
                            0 => {
                                self.put_u32(
                                    actor + field::Actor_reactionInput,
                                    ((self.randomBelow(100) < 60) as i32) as u32,
                                );
                                self.followUp(actor, 5);
                            }
                            1 => {
                                if ((self.i16(actor + field::Actor_comboContact) as i32) & 6) != 0 {
                                    close = 1;
                                } else if self.nearbyBehind(
                                    actor,
                                    self.i32(actor + field::Actor_target),
                                    40000.0f32,
                                    1.5707963705062866f32,
                                ) != 0
                                {
                                    close = 1;
                                }
                                if !(close != 0) && (self.randomBelow(100) < 70) {
                                    self.put_u16(actor + field::Actor_attackDecisionStep, 4);
                                }
                                roll = self.randomBelow(100);
                                if roll < 30 {
                                    self.put_u32(actor + field::Actor_reactionInput, 2);
                                    if self.randomBelow(100) < 30 {
                                        {
                                            let place = actor + field::Actor_reactionInput;
                                            self.put_u32(
                                                place,
                                                self.u32(place)
                                                    | (if (self.nextRandom() & 1) != 0 {
                                                        128
                                                    } else {
                                                        32
                                                    }),
                                            );
                                        };
                                    } else {
                                        {
                                            let place = actor + field::Actor_reactionInput;
                                            self.put_u32(place, self.u32(place) | 64);
                                        };
                                    }
                                } else if roll < 70 {
                                    self.put_u32(actor + field::Actor_reactionInput, 1);
                                } else if roll < 90 {
                                    self.put_u32(actor + field::Actor_reactionInput, 65);
                                }
                                self.followUp(actor, 5);
                            }
                            2 => {
                                if (((self.i16(actor + field::Actor_comboContact) as i32) & 2) != 0)
                                    && (self.randomBelow(100) < 80)
                                {
                                    self.put_u32(actor + field::Actor_reactionInput, 1);
                                    self.put_u16(actor + field::Actor_attackDecisionStep, 5);
                                    break 'cases2;
                                }
                                roll = self.randomBelow(100);
                                if roll < 30 {
                                    self.put_u32(actor + field::Actor_reactionInput, 1);
                                } else if roll < 70 {
                                    self.chooseEvasion(actor);
                                }
                                self.followUp(actor, 5);
                            }
                            3 => {
                                if self.randomBelow(100) < 70 {
                                    self.put_u32(actor + field::Actor_reactionInput, 1);
                                }
                                self.followUp(actor, 5);
                            }
                            7 => {
                                if self.randomBelow(100) < 80 {
                                    self.put_u32(actor + field::Actor_reactionInput, 65);
                                }
                                self.followUp(actor, 5);
                            }
                            _ => {}
                        }
                    }
                    break 'cases1;
                }
                4 => {
                    break 'cases1;
                }
                5 => {
                    if (self.i16(actor + field::Actor_decisionComboIndex) as i32)
                        != (self.i16(actor + field::Actor_comboIndex) as i32)
                    {
                        self.put_u16(actor + field::Actor_attackDecisionStep, 1);
                    } else if !((self.u32(actor + field::Actor_flags) & 0x20000) != 0) {
                        input = self.u32(actor + field::Actor_reactionInput);
                    }
                    break 'cases1;
                }
                10 => {
                    self.clearComboContact(actor);
                    choice1 = 11;
                    continue 'cases1;
                }
                11 => {
                    self.put_u16(
                        actor + field::Actor_attackDecisionStep,
                        self.u16(actor + field::Actor_attackDecisionStep)
                            .wrapping_add(1),
                    );
                    break 'cases1;
                }
                12 => {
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
                    'cases3: {
                        match self.i16(actor + field::Actor_comboIndex) as i32 {
                            0 => {
                                self.put_u32(actor + field::Actor_reactionInput, 1);
                                self.followUp(actor, 15);
                            }
                            1 => {
                                if ((self.i16(actor + field::Actor_comboContact) as i32) & 6) != 0 {
                                    close = 1;
                                } else if self.nearbyBehind(
                                    actor,
                                    self.i32(actor + field::Actor_target),
                                    40000.0f32,
                                    1.5707963705062866f32,
                                ) != 0
                                {
                                    close = 1;
                                }
                                if !(close != 0) && (self.randomBelow(100) < 70) {
                                    self.put_u16(actor + field::Actor_attackDecisionStep, 14);
                                }
                                self.put_u32(actor + field::Actor_reactionInput, 1);
                                self.followUp(actor, 15);
                            }
                            2 => {
                                self.chooseEvasion(actor);
                                self.followUp(actor, 15);
                            }
                            7 => {
                                if self.randomBelow(100) < 70 {
                                    self.put_u32(actor + field::Actor_reactionInput, 1);
                                }
                                self.followUp(actor, 15);
                            }
                            8 => {
                                roll = self.randomBelow(100);
                                if roll < 50 {
                                    self.put_u32(actor + field::Actor_reactionInput, 1);
                                } else if roll < 70 {
                                    self.put_u32(actor + field::Actor_reactionInput, 65);
                                } else if roll < 101 {
                                    self.put_u32(actor + field::Actor_reactionInput, 2);
                                    {
                                        let place = actor + field::Actor_reactionInput;
                                        self.put_u32(
                                            place,
                                            self.u32(place)
                                                | (if (self.nextRandom() & 1) != 0 {
                                                    128
                                                } else {
                                                    32
                                                }),
                                        );
                                    };
                                }
                                self.followUp(actor, 15);
                            }
                            9 => {
                                if ((self.i16(actor + field::Actor_comboContact) as i32) & 6) != 0 {
                                    close = 1;
                                } else if self.nearbyBehind(
                                    actor,
                                    self.i32(actor + field::Actor_target),
                                    40000.0f32,
                                    1.5707963705062866f32,
                                ) != 0
                                {
                                    close = 1;
                                }
                                if !(close != 0) && (self.randomBelow(100) < 70) {
                                    self.put_u16(actor + field::Actor_attackDecisionStep, 14);
                                }
                                roll = self.randomBelow(100);
                                if roll < 40 {
                                    self.put_u32(actor + field::Actor_reactionInput, 1);
                                } else if roll < 60 {
                                    self.put_u32(actor + field::Actor_reactionInput, 65);
                                } else if roll < 90 {
                                    self.put_u32(actor + field::Actor_reactionInput, 66);
                                }
                                self.followUp(actor, 15);
                            }
                            10 => {
                                if (((self.i16(actor + field::Actor_comboContact) as i32) & 2) != 0)
                                    && (self.randomBelow(100) < 80)
                                {
                                    self.put_u32(actor + field::Actor_reactionInput, 1);
                                    self.put_u16(actor + field::Actor_attackDecisionStep, 15);
                                    break 'cases3;
                                }
                                if self.randomBelow(100) < 40 {
                                    self.put_u32(actor + field::Actor_reactionInput, 1);
                                }
                                self.followUp(actor, 15);
                            }
                            11 => {
                                if self.randomBelow(100) < 70 {
                                    self.put_u32(actor + field::Actor_reactionInput, 2);
                                }
                                self.followUp(actor, 15);
                            }
                            12 => {
                                roll = self.randomBelow(100);
                                if roll < 50 {
                                    self.put_u32(actor + field::Actor_reactionInput, 1);
                                } else if roll < 80 {
                                    self.put_u32(actor + field::Actor_reactionInput, 65);
                                }
                                self.followUp(actor, 15);
                            }
                            _ => {}
                        }
                    }
                    break 'cases1;
                }
                14 => {
                    break 'cases1;
                }
                15 => {
                    if (self.i16(actor + field::Actor_decisionComboIndex) as i32)
                        != (self.i16(actor + field::Actor_comboIndex) as i32)
                    {
                        self.put_u16(actor + field::Actor_attackDecisionStep, 10);
                    } else if !((self.u32(actor + field::Actor_flags) & 0x20000) != 0) {
                        input = self.u32(actor + field::Actor_reactionInput);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        input
    }
    pub(crate) fn actor105ComboInput(&self, actor: i32) -> u32 {
        let mut roll: i32 = 0;
        let mut input: u32 = 0;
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
                    self.clearComboContact(actor);
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.put_u16(
                        actor + field::Actor_attackDecisionStep,
                        (if self.randomBelow(100) < 50 { 3 } else { 10 }) as u16,
                    );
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
                    match self.i16(actor + field::Actor_comboIndex) as i32 {
                        0 => {
                            self.put_u32(actor + field::Actor_reactionInput, 1);
                            self.followUp(actor, 5);
                        }
                        1 => {
                            if self.randomBelow(100) < 70 {
                                self.put_u32(actor + field::Actor_reactionInput, 1);
                            } else {
                                self.put_u32(actor + field::Actor_reactionInput, 2);
                            }
                            self.followUp(actor, 5);
                        }
                        2 => {
                            if ((self.i16(actor + field::Actor_comboContact) as i32) & 2) != 0 {
                                if self.randomBelow(100) < 80 {
                                    self.put_u32(actor + field::Actor_reactionInput, 65);
                                }
                            }
                            if !(self.u32(actor + field::Actor_reactionInput) != 0) {
                                roll = self.randomBelow(100);
                                if roll < 30 {
                                    self.put_u32(actor + field::Actor_reactionInput, 65);
                                } else if roll < 90 {
                                    self.put_u32(actor + field::Actor_reactionInput, 1);
                                }
                            }
                            self.followUp(actor, 5);
                        }
                        4 => {
                            if ((self.i16(actor + field::Actor_comboContact) as i32) & 2) != 0 {
                                if self.randomBelow(100) < 80 {
                                    self.put_u32(actor + field::Actor_reactionInput, 1);
                                }
                            }
                            if !(self.u32(actor + field::Actor_reactionInput) != 0) {
                                roll = self.randomBelow(100);
                                if roll < 60 {
                                    self.put_u32(actor + field::Actor_reactionInput, 1);
                                } else if roll < 90 {
                                    self.chooseEvasion(actor);
                                }
                            }
                            self.followUp(actor, 5);
                        }
                        5 => {
                            roll = self.randomBelow(100);
                            if roll < 30 {
                                self.put_u32(actor + field::Actor_reactionInput, 65);
                            } else if roll < 80 {
                                self.put_u32(actor + field::Actor_reactionInput, 1);
                            }
                            self.followUp(actor, 5);
                        }
                        6 => {
                            if ((self.i16(actor + field::Actor_comboContact) as i32) & 2) != 0 {
                                if self.randomBelow(100) < 80 {
                                    self.put_u32(actor + field::Actor_reactionInput, 65);
                                }
                            } else if ((self.i16(actor + field::Actor_comboContact) as i32) & 4)
                                != 0
                            {
                                if self.randomBelow(100) < 70 {
                                    self.put_u32(actor + field::Actor_reactionInput, 1);
                                }
                            }
                            if !(self.u32(actor + field::Actor_reactionInput) != 0) {
                                roll = self.randomBelow(100);
                                if roll < 30 {
                                    self.put_u32(actor + field::Actor_reactionInput, 65);
                                } else if roll < 80 {
                                    self.put_u32(actor + field::Actor_reactionInput, 1);
                                }
                            }
                            self.followUp(actor, 5);
                        }
                        _ => {}
                    }
                    break 'cases1;
                }
                4 => {
                    break 'cases1;
                }
                5 => {
                    if (self.i16(actor + field::Actor_decisionComboIndex) as i32)
                        != (self.i16(actor + field::Actor_comboIndex) as i32)
                    {
                        self.put_u16(actor + field::Actor_attackDecisionStep, 1);
                    } else if !((self.u32(actor + field::Actor_flags) & 0x20000) != 0) {
                        input = self.u32(actor + field::Actor_reactionInput);
                    }
                    break 'cases1;
                }
                10 => {
                    self.clearComboContact(actor);
                    choice1 = 11;
                    continue 'cases1;
                }
                11 | 12 => {
                    self.put_u16(
                        actor + field::Actor_attackDecisionStep,
                        self.u16(actor + field::Actor_attackDecisionStep)
                            .wrapping_add(1),
                    );
                    break 'cases1;
                }
                13 => {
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
                    match self.i16(actor + field::Actor_comboIndex) as i32 {
                        0 => {
                            self.put_u32(actor + field::Actor_reactionInput, 1);
                            self.followUp(actor, 15);
                        }
                        1 => {
                            self.put_u32(actor + field::Actor_reactionInput, 1);
                            self.followUp(actor, 15);
                        }
                        2 => {
                            if !((((self.i16(actor + field::Actor_comboContact) as i32) & 2) | 4)
                                != 0)
                            {
                                if self.randomBelow(100) < 70 {
                                    self.chooseEvasion(actor);
                                }
                            }
                            if !(self.u32(actor + field::Actor_reactionInput) != 0) {
                                if self.randomBelow(100) < 50 {
                                    self.put_u32(actor + field::Actor_reactionInput, 1);
                                } else {
                                    self.chooseEvasion(actor);
                                }
                            }
                            self.followUp(actor, 15);
                        }
                        6 => {
                            self.chooseEvasion(actor);
                            self.followUp(actor, 15);
                        }
                        10 => {
                            if self.randomBelow(100) < 80 {
                                self.put_u32(actor + field::Actor_reactionInput, 1);
                            }
                            self.followUp(actor, 15);
                        }
                        11 => {
                            self.put_u32(actor + field::Actor_reactionInput, 1);
                            self.followUp(actor, 15);
                        }
                        12 => {
                            if (((self.i16(actor + field::Actor_comboContact) as i32) & 2) != 0)
                                && (self.randomBelow(100) < 70)
                            {
                                self.chooseEvasion(actor);
                            }
                            roll = self.randomBelow(100);
                            if roll < 30 {
                                self.put_u32(actor + field::Actor_reactionInput, 65);
                            } else if roll < 60 {
                                self.put_u32(actor + field::Actor_reactionInput, 1);
                            } else if roll < 90 {
                                self.chooseEvasion(actor);
                            }
                            self.followUp(actor, 15);
                        }
                        14 => {
                            roll = self.randomBelow(100);
                            if roll < 40 {
                                self.put_u32(actor + field::Actor_reactionInput, 65);
                            } else if roll < 80 {
                                self.put_u32(actor + field::Actor_reactionInput, 1);
                            }
                            self.followUp(actor, 15);
                        }
                        _ => {}
                    }
                    break 'cases1;
                }
                14 => {
                    break 'cases1;
                }
                15 => {
                    if (self.i16(actor + field::Actor_decisionComboIndex) as i32)
                        != (self.i16(actor + field::Actor_comboIndex) as i32)
                    {
                        self.put_u16(actor + field::Actor_attackDecisionStep, 10);
                    } else if !((self.u32(actor + field::Actor_flags) & 0x20000) != 0) {
                        input = self.u32(actor + field::Actor_reactionInput);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        input
    }
}
