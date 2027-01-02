use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn combatIdle(&self, actor: i32) {
        let mut ready: i32 = 0;
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.resetActorMovement(actor);
                    self.setActorMode(actor, 0);
                    self.put_u64(actor + field::Actor_actionFlags, 0);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 0x30000);
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if !((self.u32(actor + field::Actor_flags) & 0x8000) != 0) {
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.playMotion(actor, 15, 8);
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 0x30000);
                        };
                        self.put_i16(actor + field::Actor_actionStep, 50);
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    ready = !((self.u32((actor + field::Actor_model) + field::ActorModel_flags)
                        & 64)
                        != 0) as i32;
                    if !(ready != 0) {
                        break 'cases1;
                    }
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & ((!0x30000) as u32));
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    if self.checkCombatOrder(actor) != 0 {
                        break 'cases1;
                    }
                    if self.checkCombatInput(actor) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 0x20000);
                        };
                    }
                    break 'cases1;
                }
                5 => {
                    if self.checkCombatOrder(actor) != 0 {
                        break 'cases1;
                    }
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, 0, 8);
                        self.put_i16(actor + field::Actor_actionStep, 2);
                    }
                    break 'cases1;
                }
                10 => {
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, 0, 8);
                        self.put_i16(actor + field::Actor_actionStep, 2);
                    }
                    break 'cases1;
                }
                12 => {
                    self.turnTowardTarget(actor);
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, 0, 4);
                        self.put_i16(actor + field::Actor_actionStep, 2);
                    }
                    break 'cases1;
                }
                15 => {
                    self.turnTowardTarget(actor);
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, 146, 0);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                16 => {
                    self.turnTowardTarget(actor);
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, 147, 0);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                17 => {
                    self.turnTowardTarget(actor);
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, 0, 8);
                        self.put_i16(actor + field::Actor_actionStep, 2);
                    }
                    break 'cases1;
                }
                50 => {
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 128) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 0x8000);
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    choice1 = 51;
                    continue 'cases1;
                }
                51 => {
                    if (self.i32((actor + field::Actor_model) + field::ActorModel_frame) <= 7)
                        && (self.tryEnemyStealthKill(actor) != 0)
                    {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 0x8000);
                        };
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 0x30000);
                        };
                        if !(((self.i16((actor + field::Actor_weapon) + field::WeaponState_restore)
                            as i32)
                            & 1)
                            != 0)
                        {
                            self.drawWeapon(actor);
                        }
                        break 'cases1;
                    }
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 0x8000);
                        };
                        self.playMotion(actor, 0, 10);
                        self.put_i16(actor + field::Actor_actionStep, 2);
                    }
                    break 'cases1;
                }
                _ => {
                    self.put_i16(actor + field::Actor_actionStep, 0);
                    break 'cases1;
                }
            }
            break;
        }
    }
    pub(crate) fn enterCombat(&self, actor: i32) {
        self.setActorAction(actor, 1);
        {
            let place = actor + field::Actor_flags;
            self.put_u32(place, self.u32(place) | 0x30000);
        };
    }
    pub(crate) fn patrolIdle(&self, actor: i32) {
        let mut ready: i32 = 0;
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.resetActorMovement(actor);
                    self.setActorMode(actor, 0);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 0x30000);
                    };
                    self.put_u64(actor + field::Actor_actionFlags, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if (self.u32(actor + field::Actor_flags) & 0x8000) != 0 {
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.playMotion(actor, 7, 10);
                        self.put_i16(actor + field::Actor_actionStep, 50);
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    ready = !((self.u32((actor + field::Actor_model) + field::ActorModel_flags)
                        & 64)
                        != 0) as i32;
                    if !(ready != 0) {
                        break 'cases1;
                    }
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & ((!0x30000) as u32));
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    if (self.u16(actor + field::Actor_spawnVariant) as i32) == 83 {
                        if self.checkVariant83Order(actor) != 0 {
                            break 'cases1;
                        }
                    } else if self.checkPatrolOrder(actor) != 0 {
                        break 'cases1;
                    }
                    if self.checkPatrolInput(actor) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) | 0x20000);
                        };
                    }
                    break 'cases1;
                }
                5 => {
                    if (self.u16(actor + field::Actor_spawnVariant) as i32) == 83 {
                        if self.checkVariant83Order(actor) != 0 {
                            break 'cases1;
                        }
                    } else if self.checkPatrolOrder(actor) != 0 {
                        break 'cases1;
                    }
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, 8, 8);
                        self.put_i16(actor + field::Actor_actionStep, 2);
                    }
                    break 'cases1;
                }
                15 => {
                    self.turnTowardTarget(actor);
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, 146, 0);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                16 => {
                    self.turnTowardTarget(actor);
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, 147, 0);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                17 => {
                    self.turnTowardTarget(actor);
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, 0, 8);
                        self.put_i16(actor + field::Actor_actionStep, 2);
                    }
                    break 'cases1;
                }
                50 => {
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 128) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!0x8000) as u32));
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    choice1 = 51;
                    continue 'cases1;
                }
                51 => {
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!0x8000) as u32));
                        };
                        self.playMotion(actor, 8, 8);
                        self.put_i16(actor + field::Actor_actionStep, 2);
                    }
                    break 'cases1;
                }
                80 => {
                    self.playMotion(actor, 141, 8);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 0x30000);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 81;
                    continue 'cases1;
                }
                81 => {
                    if (self.u32(actor + field::Actor_inputFlags) & 0x80000) != 0 {
                        self.enterCombat(actor);
                        return;
                    }
                    if self.itemTimer() != 0 {
                        break 'cases1;
                    }
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.playMotion(actor, 142, 4);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 82;
                    continue 'cases1;
                }
                82 => {
                    if (self.u32(actor + field::Actor_inputFlags) & 0x80000) != 0 {
                        self.enterCombat(actor);
                        return;
                    }
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, 8, 4);
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!0x30000) as u32));
                        };
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) & ((!1) as u32));
                        };
                        self.put_i16(actor + field::Actor_actionStep, 2);
                    }
                    break 'cases1;
                }
                100 => {
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 0x2000000000000);
                    };
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 0x30000);
                    };
                    self.playMotion(actor, 148, 4);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                101 => {
                    if (self.u32(actor + field::Actor_inputFlags) & 0x80000) != 0 {
                        self.enterCombat(actor);
                        return;
                    }
                    if (self.u32(actor + field::Actor_inputFlags) & 0x800000) != 0 {
                        self.playMotion(actor, 149, 0);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                102 => {
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, 8, 0);
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !0x2000000000000);
                        };
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) & ((!1) as u32));
                        };
                        self.put_i16(actor + field::Actor_actionStep, 3);
                    }
                    break 'cases1;
                }
                120 => {
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 0x2000000000000);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.playMotion(actor, 150, 4);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 121;
                    continue 'cases1;
                }
                121 => {
                    if (self.u32(actor + field::Actor_inputFlags) & 0x80000) != 0 {
                        self.enterCombat(actor);
                        return;
                    }
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, 152, 0);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) & ((!1) as u32));
                        };
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!0x30000) as u32));
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                122 => {
                    if (self.u32(actor + field::Actor_inputFlags) & 0x80000) != 0 {
                        self.enterCombat(actor);
                        return;
                    }
                    if (self.u32(actor + field::Actor_inputFlags) & 0x1000000) != 0 {
                        self.playMotion(actor, 153, 0);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    } else if (self.u32(actor + field::Actor_inputFlags) & 0x80000000) != 0 {
                        self.playMotion(actor, 151, 0);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_i16(actor + field::Actor_actionStep, 121);
                    }
                    break 'cases1;
                }
                123 => {
                    if (self.u32(actor + field::Actor_inputFlags) & 0x80000) != 0 {
                        self.enterCombat(actor);
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !0x2000000000000);
                        };
                        return;
                    }
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, 8, 0);
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !0x2000000000000);
                        };
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) & ((!1) as u32));
                        };
                        self.put_i16(actor + field::Actor_actionStep, 2);
                    }
                    break 'cases1;
                }
                140 => {
                    self.playMotion(actor, 230, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_i16(actor + field::Actor_actionSubstep, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 141;
                    continue 'cases1;
                }
                141 => {
                    if (self.u32(actor + field::Actor_inputFlags) & 0x80000) != 0 {
                        self.enterCombat(actor);
                        return;
                    }
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, 231, 0);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                142 => {
                    if (self.u32(actor + field::Actor_inputFlags) & 0x80000) != 0 {
                        self.enterCombat(actor);
                        return;
                    }
                    if !(self.motionEnded(actor) != 0) {
                        break 'cases1;
                    }
                    if ({
                        let place = actor + field::Actor_actionSubstep;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_add(1));
                        prior_value
                    } as i32)
                        < 2
                    {
                        self.put_i16(actor + field::Actor_actionStep, 141);
                        break 'cases1;
                    }
                    self.put_i16(actor + field::Actor_actionSubstep, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 143;
                    continue 'cases1;
                }
                143 => {
                    if (self.u32(actor + field::Actor_inputFlags) & 0x80000) != 0 {
                        self.enterCombat(actor);
                        return;
                    }
                    if self.motionEnded(actor) != 0 {
                        self.playMotion(actor, 232, 0);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                144 => {
                    if (self.u32(actor + field::Actor_inputFlags) & 0x80000) != 0 {
                        self.enterCombat(actor);
                        return;
                    }
                    if self.motionEnded(actor) != 0 {
                        if ({
                            let place = actor + field::Actor_actionSubstep;
                            let prior_value = self.i16(place);
                            self.put_i16(place, prior_value.wrapping_add(1));
                            prior_value
                        } as i32)
                            > 4
                        {
                            self.playMotion(actor, 233, 0);
                            self.put_i16(
                                actor + field::Actor_actionStep,
                                self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                            );
                        } else {
                            self.put_i16(actor + field::Actor_actionStep, 143);
                        }
                    }
                    break 'cases1;
                }
                145 => {
                    if (self.u32(actor + field::Actor_inputFlags) & 0x80000) != 0 {
                        self.enterCombat(actor);
                        return;
                    }
                    if self.motionEnded(actor) != 0 {
                        self.put_i16(actor + field::Actor_actionStep, 2);
                    }
                    break 'cases1;
                }
                150 => {
                    self.playMotion(actor, 230, 0);
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 0x30000);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_i16(actor + field::Actor_actionSubstep, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                151 => {
                    if (self.u32(actor + field::Actor_inputFlags) & 0x80000) != 0 {
                        self.setActorAction(actor, 1);
                        return;
                    }
                    if self.motionEnded(actor) != 0 {
                        self.put_i16(actor + field::Actor_actionStep, 2);
                    }
                    break 'cases1;
                }
                160 => {
                    self.playMotion(actor, 144, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 161;
                    continue 'cases1;
                }
                161 => {
                    if (self.u32(actor + field::Actor_inputFlags) & 0x80000) != 0 {
                        self.enterCombat(actor);
                        return;
                    }
                    if (self.u32(actor + field::Actor_inputFlags) & 0x1000000) != 0 {
                        self.put_i16(actor + field::Actor_actionStep, 2);
                    }
                    break 'cases1;
                }
                _ => {
                    self.put_i16(actor + field::Actor_actionStep, 0);
                    break 'cases1;
                }
            }
            break;
        }
    }
}
