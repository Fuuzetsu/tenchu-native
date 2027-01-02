use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn tryEnemyAttack(&self, actor: i32) -> i32 {
        if (self.u32(actor + field::Actor_inputFlags) & 1) != 0 {
            if (self.u32(actor + field::Actor_inputFlags) & 0x100000) != 0 {
                if (self.u32(actor + field::Actor_inputFlags) & 16) != 0 {
                    if self.hasActorAction(actor, 56 + 1) != 0 {
                        self.setActorAction(actor, 56 + 1);
                        return 1;
                    }
                } else if (self.u32(actor + field::Actor_inputFlags) & 128) != 0 {
                    if self.hasActorAction(actor, 56 + 2) != 0 {
                        self.setActorAction(actor, 56 + 2);
                        return 1;
                    }
                } else if (self.u32(actor + field::Actor_inputFlags) & 64) != 0 {
                    if self.hasActorAction(actor, 56 + 3) != 0 {
                        self.setActorAction(actor, 56 + 3);
                        return 1;
                    }
                } else if (self.u32(actor + field::Actor_inputFlags) & 32) != 0 {
                    if self.hasActorAction(actor, 56 + 4) != 0 {
                        self.setActorAction(actor, 56 + 4);
                        return 1;
                    }
                } else if self.hasActorAction(actor, 56) != 0 {
                    self.setActorAction(actor, 56);
                    return 1;
                }
            } else if (self.u32(actor + field::Actor_inputFlags) & 512) != 0 {
                if (self.u32(actor + field::Actor_inputFlags) & 16) != 0 {
                    if self.hasActorAction(actor, 61 + 1) != 0 {
                        self.setActorAction(actor, 61 + 1);
                        return 1;
                    }
                } else if (self.u32(actor + field::Actor_inputFlags) & 128) != 0 {
                    if self.hasActorAction(actor, 61 + 2) != 0 {
                        self.setActorAction(actor, 61 + 2);
                        return 1;
                    }
                } else if (self.u32(actor + field::Actor_inputFlags) & 64) != 0 {
                    if self.hasActorAction(actor, 61 + 3) != 0 {
                        self.setActorAction(actor, 61 + 3);
                        return 1;
                    }
                } else if (self.u32(actor + field::Actor_inputFlags) & 32) != 0 {
                    if self.hasActorAction(actor, 61 + 4) != 0 {
                        self.setActorAction(actor, 61 + 4);
                        return 1;
                    }
                } else if self.hasActorAction(actor, 61) != 0 {
                    self.setActorAction(actor, 61);
                    return 1;
                }
            } else if (self.u32(actor + field::Actor_inputFlags) & 16) != 0 {
                if self.hasActorAction(actor, 51 + 1) != 0 {
                    self.setActorAction(actor, 51 + 1);
                    return 1;
                }
            } else if (self.u32(actor + field::Actor_inputFlags) & 128) != 0 {
                if self.hasActorAction(actor, 51 + 2) != 0 {
                    self.setActorAction(actor, 51 + 2);
                    return 1;
                }
            } else if (self.u32(actor + field::Actor_inputFlags) & 64) != 0 {
                if self.hasActorAction(actor, 51 + 3) != 0 {
                    self.setActorAction(actor, 51 + 3);
                    return 1;
                }
            } else if (self.u32(actor + field::Actor_inputFlags) & 32) != 0 {
                if self.hasActorAction(actor, 51 + 4) != 0 {
                    self.setActorAction(actor, 51 + 4);
                    return 1;
                }
            } else if self.hasActorAction(actor, 51) != 0 {
                self.setActorAction(actor, 51);
                return 1;
            }
        }
        if (self.u32(actor + field::Actor_recentPresses) & 8) != 0 {
            if self.tryPlayerGrab(actor) != 0 {
                if (((self.u32(actor + field::Actor_inputFlags) & 0x100000) != 0)
                    || ((self.u16(actor + field::Actor_spawnVariant) as i32) == 40))
                    && (self.hasActorAction(actor, 70) != 0)
                {
                    self.put_i32(
                        actor + field::Actor_updateAction,
                        self.i32(
                            self.i32(
                                self.i32(actor + field::Actor_profile)
                                    + field::ActorProfile_actions,
                            ) + 280,
                        ),
                    );
                    self.put_i32(
                        self.i32(actor + field::Actor_victim) + field::Actor_updateAction,
                        self.i32(
                            self.i32(
                                self.i32(actor + field::Actor_profile)
                                    + field::ActorProfile_actions,
                            ) + 284,
                        ),
                    );
                }
                return 1;
            }
        }
        0
    }
    pub(crate) fn tryEnemyJump(&self, actor: i32) -> i32 {
        if (self.u32(actor + field::Actor_recentPresses) & 2) != 0 {
            if (self.u32(actor + field::Actor_inputFlags) & 4096) != 0 {
                if (self.u32(actor + field::Actor_inputFlags) & 16) != 0 {
                    self.setActorAction(actor, 11);
                } else if (self.u32(actor + field::Actor_inputFlags) & 128) != 0 {
                    self.setActorAction(actor, 13);
                } else if (self.u32(actor + field::Actor_inputFlags) & 32) != 0 {
                    self.setActorAction(actor, 14);
                } else if (self.u32(actor + field::Actor_inputFlags) & 64) != 0 {
                    self.setActorAction(actor, 12);
                } else {
                    self.setActorAction(actor, 21);
                }
            } else if (self.u32(actor + field::Actor_inputFlags) & 16) != 0 {
                self.setActorAction(actor, 20);
            } else if (self.u32(actor + field::Actor_inputFlags) & 64) != 0 {
                self.setActorAction(actor, 23);
            } else if (self.u32(actor + field::Actor_inputFlags) & 0x100000) != 0 {
                self.setActorAction(actor, 22);
            } else {
                self.setActorAction(actor, 19);
            }
            return 1;
        }
        0
    }
}
