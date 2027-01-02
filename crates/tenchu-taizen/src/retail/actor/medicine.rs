use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn recoverActorHealth(&self, actor: i32, amount: f32) {
        self.put_f32(
            actor + field::Actor_previousHealth,
            self.f32(actor + field::Actor_health),
        );
        if {
            let place = actor + field::Actor_health;
            let changed = self.put_f32(place, self.f32(place) + amount);
            changed
        } > self.f32(actor + field::Actor_maxHealth)
        {
            self.put_f32(
                actor + field::Actor_health,
                self.f32(actor + field::Actor_maxHealth),
            );
        }
        if self.isPlayer(actor) != 0 {
            self.put_f32(
                ((data::playerHud + field::PlayerHud_players)
                    + (self.i16(actor + field::Actor_slot) as i32) * 28)
                    + field::PlayerHealth_previousHealth,
                self.f32(actor + field::Actor_previousHealth),
            );
            self.put_f32(
                ((data::playerHud + field::PlayerHud_players)
                    + (self.i16(actor + field::Actor_slot) as i32) * 28)
                    + field::PlayerHealth_health,
                self.f32(actor + field::Actor_health),
            );
        } else {
            self.showActorDamage(actor);
        }
        self.playSoundAtActor(59, actor);
    }
    pub(crate) fn useMedicine(&self, actor: i32, amount: f32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_u64(actor + field::Actor_actionFlags, 0x8000000);
                    self.playMotion(
                        actor,
                        117,
                        self.i16(actor + field::Actor_singleBlend) as i32,
                    );
                    self.put_i32(
                        actor + field::Actor_heldObject,
                        self.createHeldObject(
                            actor,
                            self.i16(actor + field::Actor_throwItem) as i32,
                            0,
                            7,
                            self.i32(actor + field::Actor_action) as i16,
                        ),
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 2) != 0 {
                        {
                            let place =
                                self.i32(actor + field::Actor_heldObject) + field::HeldObject_flags;
                            self.put_u32(place, self.u32(place) & ((!0x8000) as u32));
                        };
                        self.put_i16(actor + field::Actor_actionStep, 2);
                    }
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 8) != 0 {
                        self.playSoundAtActor(60, actor);
                        self.put_i16(actor + field::Actor_actionStep, 3);
                    }
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                        if self.i32(actor + field::Actor_heldObject) != 0 {
                            match self.i16(actor + field::Actor_throwItem) as i32 {
                                0x2724 => {
                                    {
                                        let place = self.i32(actor + field::Actor_heldObject)
                                            + field::HeldObject_flags;
                                        self.put_u32(place, self.u32(place) | 0x10000);
                                    };
                                    self.createEffect(
                                        55,
                                        actor + field::Actor_position,
                                        actor + field::Actor_collisionRotation,
                                        actor,
                                        0,
                                    );
                                    self.clearAilments(actor);
                                    if self.isPlayer(actor) != 0 {
                                        {
                                            let place = ((data::playerHud
                                                + field::PlayerHud_players)
                                                + (self.i16(actor + field::Actor_slot) as i32)
                                                    * 28)
                                                + field::PlayerHealth_flags;
                                            self.put_u32(place, self.u32(place) & ((!32) as u32));
                                        };
                                    }
                                    self.playSoundAtActor(59, actor);
                                }
                                0x2711 => {
                                    {
                                        let place = self.i32(actor + field::Actor_heldObject)
                                            + field::HeldObject_flags;
                                        self.put_u32(place, self.u32(place) | 0x10000);
                                    };
                                    self.createEffect(
                                        54,
                                        actor + field::Actor_position,
                                        actor + field::Actor_collisionRotation,
                                        actor,
                                        0,
                                    );
                                    self.recoverActorHealth(actor, amount);
                                }
                                0x2712 => {
                                    {
                                        let place = self.i32(actor + field::Actor_heldObject)
                                            + field::HeldObject_flags;
                                        self.put_u32(place, self.u32(place) | 0x10000);
                                    };
                                    if !(((self.u16(actor + field::Actor_modifiers) as i32) & 4)
                                        != 0)
                                    {
                                        {
                                            let place = actor + field::Actor_modifiers;
                                            self.put_u16(
                                                place,
                                                ((self.u16(place) as i32) | 4) as u16,
                                            );
                                        };
                                    }
                                    self.put_i16(actor + field::Actor_modifierTimer, 450);
                                    self.playSoundAtActor(59, actor);
                                }
                                0x2744 => {
                                    {
                                        let place = self.i32(actor + field::Actor_heldObject)
                                            + field::HeldObject_flags;
                                        self.put_u32(place, self.u32(place) | 0x10000);
                                    };
                                    if !(((self.u16(actor + field::Actor_modifiers) as i32) & 2)
                                        != 0)
                                    {
                                        self.createEffect(
                                            57,
                                            actor + field::Actor_position,
                                            actor + field::Actor_collisionRotation,
                                            actor,
                                            0,
                                        );
                                        {
                                            let place = actor + field::Actor_modifiers;
                                            self.put_u16(
                                                place,
                                                ((self.u16(place) as i32) | 2) as u16,
                                            );
                                        };
                                    }
                                    self.put_i16(actor + field::Actor_modifierTimer, 450);
                                    self.put_f32(
                                        actor + field::Actor_previousHealth,
                                        self.f32(actor + field::Actor_health),
                                    );
                                    self.put_f32(actor + field::Actor_health, 1.0f32);
                                    if self.isPlayer(actor) != 0 {
                                        self.put_f32(
                                            ((data::playerHud + field::PlayerHud_players)
                                                + (self.i16(actor + field::Actor_slot) as i32)
                                                    * 28)
                                                + field::PlayerHealth_previousHealth,
                                            self.f32(actor + field::Actor_previousHealth),
                                        );
                                        self.put_f32(
                                            ((data::playerHud + field::PlayerHud_players)
                                                + (self.i16(actor + field::Actor_slot) as i32)
                                                    * 28)
                                                + field::PlayerHealth_health,
                                            self.f32(actor + field::Actor_health),
                                        );
                                    } else {
                                        self.showActorDamage(actor);
                                    }
                                    self.playSoundAtActor(59, actor);
                                }
                                _ => {
                                    self.createEffect(
                                        54,
                                        actor + field::Actor_position,
                                        actor + field::Actor_collisionRotation,
                                        actor,
                                        0,
                                    );
                                    self.recoverActorHealth(actor, amount);
                                    if self.i32(actor + field::Actor_heldObject) != 0 {
                                        self.markItemForRemoval(
                                            self.i32(actor + field::Actor_heldObject),
                                        );
                                        self.put_i32(actor + field::Actor_heldObject, 0);
                                    }
                                }
                            }
                        }
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !0x8000000);
                        };
                        self.put_i16(actor + field::Actor_actionStep, 4);
                    }
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 4) != 0 {
                        if self.i32(actor + field::Actor_heldObject) != 0 {
                            self.throwHeldItem(self.i32(actor + field::Actor_heldObject));
                            self.playSoundAtActor(49, actor);
                            self.put_i32(actor + field::Actor_heldObject, 0);
                        }
                        self.put_i16(actor + field::Actor_actionStep, 5);
                    }
                    choice1 = 5;
                    continue 'cases1;
                }
                5 => {
                    if self.motionEnded(actor) != 0 {
                        self.returnToIdle(actor, 23);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn useItem10001(&self, actor: i32) {
        self.useMedicine(
            actor,
            self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_health),
        );
    }
    pub(crate) fn useItem10064(&self, actor: i32) {
        self.useMedicine(actor, 50.0f32);
    }
    pub(crate) fn useItem10063(&self, actor: i32) {
        self.useMedicine(actor, 30.0f32);
    }
    pub(crate) fn useItem10002(&self, actor: i32) {
        self.useMedicine(actor, 0.0f32);
    }
    pub(crate) fn useItem10052(&self, actor: i32) {
        self.useMedicine(actor, 0.0f32);
    }
    pub(crate) fn useItem10020(&self, actor: i32) {
        self.useMedicine(actor, 0.0f32);
    }
}
