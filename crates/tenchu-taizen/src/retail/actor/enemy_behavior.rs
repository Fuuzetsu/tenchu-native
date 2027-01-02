use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn checkReactionTriggers(&self, actor: i32) -> i32 {
        let mut triggered: i32 = 0;
        if (self.u32(actor + field::Actor_reactionFlags).wrapping_shr(7) & 7) != 0 {
            match self.u32(actor + field::Actor_reactionFlags).wrapping_shr(7) & 7 {
                1 => {
                    if ((self.i16(actor + field::Actor_reactionTriggers) as i32) & 7) != 0 {
                        triggered = 1;
                    }
                }
                2 => {
                    if ((self.i16(actor + field::Actor_reactionTriggers) as i32) & 13) != 0 {
                        triggered = 1;
                    }
                }
                4 => {
                    if ((self.i16(actor + field::Actor_reactionTriggers) as i32) & 17) != 0 {
                        triggered = 1;
                    }
                }
                3 => {
                    if ((self.i16(actor + field::Actor_reactionTriggers) as i32) & 15) != 0 {
                        triggered = 1;
                    }
                }
                5 => {
                    if ((self.i16(actor + field::Actor_reactionTriggers) as i32) & 23) != 0 {
                        triggered = 1;
                    }
                }
                6 => {
                    if ((self.i16(actor + field::Actor_reactionTriggers) as i32) & 29) != 0 {
                        triggered = 1;
                    }
                }
                7 => {
                    if ((self.i16(actor + field::Actor_reactionTriggers) as i32) & 31) != 0 {
                        triggered = 1;
                    }
                }
                _ => {}
            }
            if triggered != 0 {
                self.put_u16(actor + field::Actor_routeIndex, 1);
                self.put_u16(actor + field::Actor_routeStep, 0);
                self.put_i16(actor + field::Actor_reactionTriggers, 0);
                {
                    let place = actor + field::Actor_reactionFlags;
                    self.put_u32(place, self.u32(place) | 512);
                };
            }
        }
        0
    }
    pub(crate) fn chooseEnemyInput(&self, actor: i32) -> u32 {
        let mut input: u32 = 0;
        let behavior: i32 =
            data::enemyBehaviors + (self.u16(actor + field::Actor_spawnVariant) as i32) * 48;
        'cases1: {
            match self.u16(actor + field::Actor_reaction) as i32 {
                1 => {
                    if !((self.u32(actor + field::Actor_reactionFlags) & 512) != 0) {
                        self.checkReactionTriggers(actor);
                    }
                    if ((self.u32(actor + field::Actor_flags) & 0x40000) != 0)
                        && !((self.u32(actor + field::Actor_flags) & 0x80000) != 0)
                    {
                        input = self.runPatrol(actor);
                        break 'cases1;
                    }
                    if (((self.u32(actor + field::Actor_flags) & 0x40000) != 0)
                        && (({
                            let place = actor + field::Actor_searchTimer;
                            let prior_value = self.i16(place);
                            self.put_i16(place, prior_value.wrapping_sub(1));
                            prior_value
                        } as i32)
                            < 0))
                        && !((self.u32(actor + field::Actor_flags) & 0x30000) != 0)
                    {
                        self.put_u16(actor + field::Actor_reactionStep, 0);
                        {
                            let place = actor + field::Actor_routeFlags;
                            self.put_u32(place, self.u32(place) & !0x80000000);
                        };
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!0x80000) as u32));
                        };
                    } else {
                        {
                            let place = actor + field::Actor_reactionFlags;
                            self.put_u32(place, self.u32(place) | 1024);
                        };
                        input = self.dispatch(
                            self.i32(behavior + field::EnemyBehavior_idle),
                            &[actor as i32],
                        ) as u32;
                    }
                }
                2 => input = self.approachVisibleItem(actor),
                3 => input = self.investigateTrackedItem(actor),
                4 => input = self.reactToItemTimer(actor),
                5 => {
                    input = self.dispatch(
                        self.i32(behavior + field::EnemyBehavior_react5),
                        &[actor as i32],
                    ) as u32;
                }
                6 => {
                    input = self.dispatch(
                        self.i32(behavior + field::EnemyBehavior_react6),
                        &[actor as i32],
                    ) as u32;
                }
                7 => {
                    {
                        let place = actor + field::Actor_reactionTriggers;
                        self.put_i16(place, ((self.i16(place) as i32) | 7) as i16);
                    };
                    input = self.dispatch(
                        self.i32(behavior + field::EnemyBehavior_react7),
                        &[actor as i32],
                    ) as u32;
                }
                8 => {
                    {
                        let place = actor + field::Actor_reactionTriggers;
                        self.put_i16(place, ((self.i16(place) as i32) | 13) as i16);
                    };
                    input = self.dispatch(
                        self.i32(behavior + field::EnemyBehavior_react8),
                        &[actor as i32],
                    ) as u32;
                }
                9 => {
                    {
                        let place = actor + field::Actor_reactionTriggers;
                        self.put_i16(place, ((self.i16(place) as i32) | 13) as i16);
                    };
                    input = self.dispatch(
                        self.i32(behavior + field::EnemyBehavior_react9),
                        &[actor as i32],
                    ) as u32;
                }
                10 => {
                    {
                        let place = actor + field::Actor_reactionTriggers;
                        self.put_i16(place, ((self.i16(place) as i32) | 13) as i16);
                    };
                    input = self.dispatch(
                        self.i32(behavior + field::EnemyBehavior_react10),
                        &[actor as i32],
                    ) as u32;
                }
                11 => {
                    {
                        let place = actor + field::Actor_reactionTriggers;
                        self.put_i16(place, ((self.i16(place) as i32) | 13) as i16);
                    };
                    input = self.dispatch(
                        self.i32(behavior + field::EnemyBehavior_react11),
                        &[actor as i32],
                    ) as u32;
                }
                12 => {
                    {
                        let place = actor + field::Actor_reactionTriggers;
                        self.put_i16(place, ((self.i16(place) as i32) | 13) as i16);
                    };
                    input = self.dispatch(
                        self.i32(behavior + field::EnemyBehavior_react12),
                        &[actor as i32],
                    ) as u32;
                }
                13 => {
                    {
                        let place = actor + field::Actor_reactionTriggers;
                        self.put_i16(place, ((self.i16(place) as i32) | 13) as i16);
                    };
                    input = self.dispatch(
                        self.i32(behavior + field::EnemyBehavior_react13),
                        &[actor as i32],
                    ) as u32;
                }
                14 => {
                    {
                        let place = actor + field::Actor_reactionTriggers;
                        self.put_i16(place, ((self.i16(place) as i32) | 13) as i16);
                    };
                    input = self.dispatch(
                        self.i32(behavior + field::EnemyBehavior_combat),
                        &[actor as i32],
                    ) as u32;
                }
                15 => {
                    {
                        let place = actor + field::Actor_reactionTriggers;
                        self.put_i16(place, ((self.i16(place) as i32) | 13) as i16);
                    };
                    input = self.followReaction(actor);
                }
                16 => {
                    {
                        let place = actor + field::Actor_reactionTriggers;
                        self.put_i16(place, ((self.i16(place) as i32) | 13) as i16);
                    };
                    input = self.waitReaction(actor);
                }
                17 => {
                    {
                        let place = actor + field::Actor_reactionTriggers;
                        self.put_i16(place, ((self.i16(place) as i32) | 17) as i16);
                    };
                    input = self.dispatch(
                        self.i32(behavior + field::EnemyBehavior_combat),
                        &[actor as i32],
                    ) as u32;
                }
                _ => {}
            }
        }
        input
    }
    pub(crate) fn recoveryInput(&self, actor: i32) -> u32 {
        if (self.u16(actor + field::Actor_reaction) as i32) > 7 {
            if self.i8(actor + field::Actor_retreatOnHit) != 0 {
                if !(self.unsafeGround(
                    actor,
                    self.wrapAngle(
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                            - 3.1415927410125732f32,
                    ),
                    30.0f32,
                ) != 0)
                {
                    return 64;
                }
                self.put_u32(actor + field::Actor_reactionInput, 0);
                return 16;
            }
            self.put_i8(
                actor + field::Actor_behaviorDelay,
                (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                    25
                } else {
                    30
                }) as i8,
            );
        }
        self.put_u32(actor + field::Actor_reactionInput, 0);
        16
    }
    pub(crate) fn movementInput(&self, actor: i32) -> u32 {
        0
    }
    pub(crate) fn runEnemyBehavior(&self, actor: i32) {
        let mut behavior: i32 = 0;
        let mut input: u32 = 0;
        self.put_u32(actor + field::Actor_inputFlags, 0);
        match self.i8(actor + field::Actor_mode) as i32 {
            0 => {
                self.put_u16(
                    actor + field::Actor_attackDecisionStep,
                    self.put_u16(actor + field::Actor_movementDecisionStep, 0),
                );
                self.put_u32(
                    actor + field::Actor_inputFlags,
                    self.chooseEnemyInput(actor),
                );
            }
            1 | 2 => {
                self.put_u16(
                    actor + field::Actor_attackDecisionStep,
                    self.put_u16(actor + field::Actor_movementDecisionStep, 0),
                );
                self.put_u32(actor + field::Actor_inputFlags, 0);
            }
            3 => {
                self.put_u32(actor + field::Actor_inputFlags, self.recoveryInput(actor));
            }
            9 => {
                self.put_u16(
                    actor + field::Actor_attackDecisionStep,
                    self.put_u16(actor + field::Actor_movementDecisionStep, 0),
                );
            }
            4 => {
                self.put_u16(actor + field::Actor_movementDecisionStep, 0);
                self.put_u16(
                    actor + field::Actor_reactionStep,
                    self.put_u16(actor + field::Actor_reactionSubstep, 0),
                );
                behavior = data::enemyBehaviors
                    + (self.u16(actor + field::Actor_spawnVariant) as i32) * 48;
                self.put_u32(
                    actor + field::Actor_inputFlags,
                    self.dispatch(
                        self.i32(behavior + field::EnemyBehavior_attack),
                        &[actor as i32],
                    ) as u32,
                );
            }
            5 => {
                self.put_u16(
                    actor + field::Actor_attackDecisionStep,
                    self.put_u16(actor + field::Actor_movementDecisionStep, 0),
                );
            }
            8 => {
                self.put_u16(
                    actor + field::Actor_attackDecisionStep,
                    self.put_u16(actor + field::Actor_movementDecisionStep, 0),
                );
                self.put_u32(actor + field::Actor_inputFlags, 0);
            }
            13 => {
                self.put_u16(actor + field::Actor_attackDecisionStep, 0);
                self.put_u16(
                    actor + field::Actor_reactionStep,
                    self.put_u16(actor + field::Actor_reactionSubstep, 0),
                );
                input = self.movementInput(actor);
                self.put_u32(actor + field::Actor_inputFlags, input);
            }
            10 => {
                self.put_u16(
                    actor + field::Actor_attackDecisionStep,
                    self.put_u16(actor + field::Actor_movementDecisionStep, 0),
                );
            }
            11 => {
                self.put_u16(actor + field::Actor_reactionStep, 10);
                self.put_u16(
                    actor + field::Actor_attackDecisionStep,
                    self.put_u16(actor + field::Actor_movementDecisionStep, 0),
                );
            }
            12 => {
                self.put_u16(
                    actor + field::Actor_attackDecisionStep,
                    self.put_u16(actor + field::Actor_movementDecisionStep, 0),
                );
            }
            _ => {
                self.put_u16(
                    actor + field::Actor_attackDecisionStep,
                    self.put_u16(actor + field::Actor_movementDecisionStep, 0),
                );
            }
        }
    }
}
