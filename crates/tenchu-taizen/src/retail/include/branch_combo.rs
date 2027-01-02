use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor69ComboInput(&self, actor: i32) -> u32 {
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
                    match self.i16(actor + field::Actor_comboIndex) as i32 {
                        0 => {
                            if ((self.i16(actor + field::Actor_comboContact) as i32) & 2) != 0 {
                                self.put_u32(
                                    actor + field::Actor_reactionInput,
                                    ((self.randomBelow(100) < 90) as i32) as u32,
                                );
                            } else {
                                self.put_u32(
                                    actor + field::Actor_reactionInput,
                                    ((self.randomBelow(100) < 67) as i32) as u32,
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
                        }
                        1 => {
                            if ((self.i16(actor + field::Actor_comboContact) as i32) & 2) != 0 {
                                self.put_u32(
                                    actor + field::Actor_reactionInput,
                                    (if self.randomBelow(100) < 90 {
                                        if (self.nextRandom() & 1) != 0 { 1 } else { 65 }
                                    } else {
                                        0
                                    }) as u32,
                                );
                            } else if self.randomBelow(100) < 33 {
                                self.put_u32(
                                    actor + field::Actor_reactionInput,
                                    (if (self.nextRandom() & 1) != 0 { 1 } else { 65 }) as u32,
                                );
                            } else {
                                self.put_u32(actor + field::Actor_reactionInput, 0);
                            }
                            self.put_u16(
                                actor + field::Actor_attackDecisionStep,
                                (if self.u32(actor + field::Actor_reactionInput) != 0 {
                                    5
                                } else {
                                    4
                                }) as u16,
                            );
                        }
                        _ => {}
                    }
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
    pub(crate) fn actor72ComboInput(&self, actor: i32) -> u32 {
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
                    match self.i16(actor + field::Actor_comboIndex) as i32 {
                        0 => {
                            if ((self.i16(actor + field::Actor_comboContact) as i32) & 2) != 0 {
                                self.put_u32(
                                    actor + field::Actor_reactionInput,
                                    ((self.randomBelow(100) < 90) as i32) as u32,
                                );
                            } else {
                                self.put_u32(
                                    actor + field::Actor_reactionInput,
                                    ((self.randomBelow(100) < 67) as i32) as u32,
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
                        }
                        1 => {
                            if ((self.i16(actor + field::Actor_comboContact) as i32) & 2) != 0 {
                                self.put_u32(
                                    actor + field::Actor_reactionInput,
                                    (if self.randomBelow(100) < 90 {
                                        if (self.nextRandom() & 1) != 0 { 1 } else { 65 }
                                    } else {
                                        0
                                    }) as u32,
                                );
                            } else if self.randomBelow(100) < 33 {
                                self.put_u32(
                                    actor + field::Actor_reactionInput,
                                    (if (self.nextRandom() & 1) != 0 { 1 } else { 65 }) as u32,
                                );
                            } else {
                                self.put_u32(actor + field::Actor_reactionInput, 0);
                            }
                            self.put_u16(
                                actor + field::Actor_attackDecisionStep,
                                (if self.u32(actor + field::Actor_reactionInput) != 0 {
                                    5
                                } else {
                                    4
                                }) as u16,
                            );
                        }
                        3 => {
                            if ((self.i16(actor + field::Actor_comboContact) as i32) & 2) != 0 {
                                self.put_u32(
                                    actor + field::Actor_reactionInput,
                                    ((self.randomBelow(100) < 90) as i32) as u32,
                                );
                            } else {
                                self.put_u32(
                                    actor + field::Actor_reactionInput,
                                    ((self.randomBelow(100) < 40) as i32) as u32,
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
                        }
                        _ => {}
                    }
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
    pub(crate) fn actor75ComboInput(&self, actor: i32) -> u32 {
        let locals = self.locals(16);
        let input = locals.at(0);
        let mut roll: i32 = 0;
        let mut roll2: i32 = 0;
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
                    match self.i16(actor + field::Actor_comboIndex) as i32 {
                        0 => {
                            if ((self.i16(actor + field::Actor_comboContact) as i32) & 2) != 0 {
                                self.put_u32(
                                    actor + field::Actor_reactionInput,
                                    ((self.randomBelow(100) < 90) as i32) as u32,
                                );
                            } else {
                                self.put_u32(
                                    actor + field::Actor_reactionInput,
                                    ((self.randomBelow(100) < 80) as i32) as u32,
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
                        }
                        1 => {
                            if ((self.i16(actor + field::Actor_comboContact) as i32) & 4) != 0 {
                                roll = self.randomBelow(100);
                                if roll < 40 {
                                    self.put_u32(actor + field::Actor_reactionInput, 65);
                                } else if roll <= 69 {
                                    self.put_u32(actor + field::Actor_reactionInput, 1);
                                }
                            } else if ((self.i16(actor + field::Actor_comboContact) as i32) & 2)
                                != 0
                            {
                                roll2 = self.randomBelow(100);
                                if roll2 < 60 {
                                    self.put_u32(actor + field::Actor_reactionInput, 65);
                                } else if roll2 <= 79 {
                                    self.put_u32(actor + field::Actor_reactionInput, 1);
                                }
                            } else if self.randomBelow(100) < 30 {
                                self.put_u32(
                                    actor + field::Actor_reactionInput,
                                    (if (self.nextRandom() & 1) != 0 { 1 } else { 65 }) as u32,
                                );
                            } else {
                                self.put_u32(actor + field::Actor_reactionInput, 0);
                            }
                            self.put_u16(
                                actor + field::Actor_attackDecisionStep,
                                (if self.u32(actor + field::Actor_reactionInput) != 0 {
                                    5
                                } else {
                                    4
                                }) as u16,
                            );
                        }
                        _ => {}
                    }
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
    pub(crate) fn chooseBranch77(&self, actor: i32) -> u32 {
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
                    match self.i16(actor + field::Actor_comboIndex) as i32 {
                        0 => {
                            if ((self.i16(actor + field::Actor_comboContact) as i32) & 2) != 0 {
                                self.put_u32(
                                    actor + field::Actor_reactionInput,
                                    ((self.randomBelow(100) < 90) as i32) as u32,
                                );
                            } else {
                                self.put_u32(
                                    actor + field::Actor_reactionInput,
                                    ((self.randomBelow(100) < 67) as i32) as u32,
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
                        }
                        1 => {
                            if ((self.i16(actor + field::Actor_comboContact) as i32) & 2) != 0 {
                                if self.randomBelow(100) < 90 {
                                    self.put_u32(
                                        actor + field::Actor_reactionInput,
                                        (if (self.nextRandom() & 1) != 0 { 1 } else { 65 }) as u32,
                                    );
                                } else {
                                    self.put_u32(actor + field::Actor_reactionInput, 0);
                                }
                            } else if self.randomBelow(100) < 33 {
                                self.put_u32(
                                    actor + field::Actor_reactionInput,
                                    (if (self.nextRandom() & 1) != 0 { 1 } else { 65 }) as u32,
                                );
                            } else {
                                self.put_u32(actor + field::Actor_reactionInput, 0);
                            }
                            self.put_u16(
                                actor + field::Actor_attackDecisionStep,
                                (if self.u32(actor + field::Actor_reactionInput) != 0 {
                                    5
                                } else {
                                    4
                                }) as u16,
                            );
                        }
                        2 => {
                            if ((self.i16(actor + field::Actor_comboContact) as i32) & 2) != 0 {
                                self.put_u32(
                                    actor + field::Actor_reactionInput,
                                    ((self.randomBelow(100) < 90) as i32) as u32,
                                );
                            } else {
                                self.put_u32(
                                    actor + field::Actor_reactionInput,
                                    ((self.randomBelow(100) < 67) as i32) as u32,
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
                        }
                        _ => {}
                    }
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
}
