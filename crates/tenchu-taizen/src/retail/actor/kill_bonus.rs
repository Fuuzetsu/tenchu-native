use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn updateKillBonus(
        &self,
        actor: i32,
        victim: i32,
        other: i32,
        motion: i32,
        extra: i32,
    ) {
        let mut choice1 = self.i16(actor + field::Actor_bonusStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i8(actor + field::Actor_bonusPrompt, 0);
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 64) != 0 {
                        self.put_i16(actor + field::Actor_bonusStep, 1);
                    }
                    break 'cases1;
                }
                1 => {
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 128) != 0 {
                        if self.isLocalPlayer(actor) != 0 {
                            self.createEffect(92, 0, 0, 0, 0);
                        }
                        self.put_i8(actor + field::Actor_bonusPrompt, 1);
                        self.put_i16(
                            actor + field::Actor_bonusStep,
                            self.i16(actor + field::Actor_bonusStep).wrapping_add(1),
                        );
                    }
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if (self.u32(actor + field::Actor_pressed) & 1) != 0 {
                        if ((self.i8(actor + field::Actor_motionEvents) as i32) & 128) != 0 {
                            if self.isLocalPlayer(actor) != 0 {
                                self.createEffect(93, 0, 0, 0, 0);
                            }
                            self.put_i16(
                                victim + field::Actor_killBonus,
                                self.i16(victim + field::Actor_killBonus).wrapping_add(1),
                            );
                            if other != 0 {
                                self.put_i16(
                                    other + field::Actor_killBonus,
                                    self.i16(other + field::Actor_killBonus).wrapping_add(1),
                                );
                            }
                            self.addBonusPoints(self.i16(actor + field::Actor_slot) as i32, 5);
                            self.put_i16(actor + field::Actor_bonusStep, 10);
                        } else {
                            self.put_i16(actor + field::Actor_bonusStep, 5);
                        }
                    }
                    break 'cases1;
                }
                5 => {
                    if (((self.i8(actor + field::Actor_motionEvents) as i32) & 128) != 0)
                        && !(self.i8(actor + field::Actor_bonusPrompt) != 0)
                    {
                        self.put_i8(actor + field::Actor_bonusPrompt, 1);
                        self.put_i16(
                            actor + field::Actor_bonusStep,
                            self.i16(actor + field::Actor_bonusStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                10 => {
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 64) != 0 {
                        break 'cases1;
                    }
                    if !(self.isLocalPlayer(actor) != 0) && !(self.isLocalPlayer(victim) != 0) {
                        self.put_i16(actor + field::Actor_bonusStep, 11);
                        break 'cases1;
                    }
                    if (self.u16(self.i32(actor + field::Actor_profile) + field::ActorProfile_id)
                        as i32)
                        == 0
                    {
                        match motion {
                            156 => {
                                self.createEffect(77, 0, 0, actor, 0);
                            }
                            154 => {
                                self.createEffect(78, 0, 0, actor, 0);
                            }
                            158 => {
                                self.createEffect(79, 0, 0, actor, 0);
                            }
                            160 => {
                                self.createEffect(80, 0, 0, actor, 0);
                            }
                            164 => {
                                self.createEffect(82, 0, 0, actor, 0);
                            }
                            162 => {
                                self.createEffect(81, 0, 0, actor, 0);
                            }
                            _ => {}
                        }
                    } else if (self
                        .u16(self.i32(actor + field::Actor_profile) + field::ActorProfile_id)
                        as i32)
                        == 3
                    {
                        'cases3: {
                            match motion {
                                156 => {
                                    self.createEffect(83, 0, 0, actor, 0);
                                }
                                154 => {
                                    self.createEffect(84, 0, 0, actor, 0);
                                }
                                158 => {
                                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 8)
                                        != 0
                                    {
                                        self.createEffect(85, 0, 0, actor, 0);
                                    } else if ((self.i8(actor + field::Actor_motionEvents) as i32)
                                        & 16)
                                        != 0
                                    {
                                        self.createEffect(86, 0, 0, actor, 0);
                                    } else if ((self.i8(actor + field::Actor_motionEvents) as i32)
                                        & 32)
                                        != 0
                                    {
                                        self.createEffect(87, 0, 0, actor, 0);
                                        self.put_i16(actor + field::Actor_bonusStep, 11);
                                        break 'cases3;
                                    }
                                    return;
                                }
                                160 => {
                                    self.createEffect(88, 0, 0, actor, 0);
                                }
                                164 => {
                                    self.createEffect(90, 0, 0, actor, 0);
                                }
                                162 => {
                                    self.createEffect(89, 0, 0, actor, 0);
                                }
                                _ => {}
                            }
                        }
                    }
                    self.put_i16(actor + field::Actor_bonusStep, 11);
                    break 'cases1;
                }
                11 => {
                    break 'cases1;
                }
                12 => {
                    self.put_i16(actor + field::Actor_bonusStep, 11);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
}
