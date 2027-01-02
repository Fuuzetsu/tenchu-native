use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn collectItem(&self, actor: i32, object: i32) {
        let mut id: u16 = 0;
        let mut quantity: u16 = 0;
        let mut bonus: i32 = 0;
        if self.isPlayer(actor) != 0 {
            bonus = 0;
            match self.i16((object + field::HeldObject_hit) + field::Hitbox_id) as i32 {
                0x2777 => bonus = 1,
                0x277a => bonus = 2,
                0x277b => bonus = 3,
                0x277c => bonus = 4,
                0x277d => bonus = 5,
                0x2782 => bonus = 6,
                _ => {}
            }
            if bonus != 0 {
                if self.isPlayer(actor) != 0 {
                    self.incrementMissionEvent(
                        self.i16(actor + field::Actor_slot) as i32,
                        self.i16((object + field::HeldObject_hit) + field::Hitbox_id) as i32,
                    );
                }
                {
                    let place = actor + field::Actor_killBonus;
                    self.put_i16(
                        place,
                        ((self.i16(place) as i32) + ((bonus as i16) as i32)) as i16,
                    );
                };
                return;
            }
        }
        if (self.i16((object + field::HeldObject_hit) + field::Hitbox_id) as i32) == 0x2774 {
            id = self.u16(object + field::HeldObject_pickupId);
            quantity = self.u16(object + field::HeldObject_pickupCount);
        } else {
            id = self.i16((object + field::HeldObject_hit) + field::Hitbox_id) as u16;
            quantity = 1;
        }
        if (id as i32) == 0x2743 {
            {
                let place = actor + field::Actor_modifiers;
                self.put_u16(place, ((self.u16(place) as i32) | 64) as u16);
            };
        }
        if self.addItem(id as i32, actor + field::Actor_inventory, quantity as i32) != -1 {
            if self.isPlayer(actor) != 0 {
                self.notifyItemPickup(id as i32);
            } else {
                self.reactToPickup(
                    actor,
                    self.i16((object + field::HeldObject_hit) + field::Hitbox_id) as i32,
                );
            }
        }
    }
    pub(crate) fn pickupMotion(&self, actor: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    self.setActorMode(actor, 5);
                    self.playMotion(
                        actor,
                        116,
                        if (self.u64(actor + field::Actor_actionFlags) & 2) != 0 {
                            8
                        } else {
                            0
                        },
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 14 {
                        self.playSoundAtActor(81, actor);
                        self.collectItem(actor, self.i32(actor + field::Actor_heldObject));
                        self.removeHeldItem(actor);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if self.motionEnded(actor) != 0 {
                        if (self.u32(actor + field::Actor_inputFlags) & 512) != 0 {
                            self.playMotion(actor, 106, 4);
                            self.setActorAction(actor, 8);
                        } else {
                            self.returnToIdle(actor, 25);
                        }
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn stancePickup(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_i16(actor + field::Actor_actionTimer, 0);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if ({
                    let place = actor + field::Actor_actionTimer;
                    let prior_value = self.i16(place);
                    self.put_i16(place, prior_value.wrapping_add(1));
                    prior_value
                } as i32)
                    >= 28
                {
                    self.playSoundAtActor(81, actor);
                    self.collectItem(actor, self.i32(actor + field::Actor_heldObject));
                    self.removeHeldItem(actor);
                    self.put_i16(actor + field::Actor_actionTimer, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                if ({
                    let place = actor + field::Actor_actionTimer;
                    let prior_value = self.i16(place);
                    self.put_i16(place, prior_value.wrapping_add(1));
                    prior_value
                } as i32)
                    >= 28
                {
                    self.resumeItemStance(actor);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn pickupItem(&self, actor: i32) {
        if (self.u64(actor + field::Actor_actionFlags) & 0x40000) != 0 {
            self.put_i32(actor + field::Actor_updateAction, data::stancePickup);
            self.stancePickup(actor);
        } else {
            self.put_i32(actor + field::Actor_updateAction, data::pickupMotion);
            self.pickupMotion(actor);
        }
    }
    pub(crate) fn resumeItemStance(&self, actor: i32) {
        self.setActorAction(actor, 10);
        self.put_i16(actor + field::Actor_stance, 20);
        self.put_u64(actor + field::Actor_actionFlags, 0x40000);
        self.put_i16(actor + field::Actor_actionStep, 13);
    }
    pub(crate) fn removeHeldItem(&self, actor: i32) {
        if self.i32(actor + field::Actor_heldObject) != 0 {
            self.markItemForRemoval(self.i32(actor + field::Actor_heldObject));
            self.put_i32(actor + field::Actor_heldObject, 0);
        }
    }
    pub(crate) fn reactToPickup(&self, actor: i32, item: i32) {
        if ((self.i16(actor + field::Actor_id) as i32) >= 5100)
            && ((self.i16(actor + field::Actor_id) as i32) <= 5300)
        {
            return;
        }
        match item {
            0x2711 | 0x2750 | 0x274f => {
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) & !(1 as u64).wrapping_shl(43));
                };
            }
            10000 | 0x273a | 0x2716 | 0x2714 | 0x2722 | 0x2719 | 0x2712 | 0x274d | 0x2732
            | 0x2742 | 0x2764 => {}
            0x2713 | 0x2715 | 0x2723 | 0x2718 | 0x272f | 0x2734 | 0x2731 | 0x274b | 0x2749
            | 0x2738 => {
                self.alertOnPickup(actor);
            }
            _ => {}
        }
    }
    pub(crate) fn alertOnPickup(&self, actor: i32) {
        if !(self.isPlayer(actor) != 0)
            && (((self.u8(actor + field::Actor_faction) as i32) == 1)
                || !(self.u8(actor + field::Actor_faction) != 0))
        {
            if (self.u16(actor + field::Actor_reaction) as i32) <= 7 {
                self.put_u16(actor + field::Actor_reaction, 10);
                self.put_u16(actor + field::Actor_reactionStep, 0);
                self.put_i32(actor + field::Actor_reactionTimer, 0);
            }
            self.signalPickup(actor, 1);
        }
    }
    pub(crate) fn signalPickup(&self, actor: i32, enabled: i32) {
        if enabled != 0 {
            self.postDetectionEvent(
                actor,
                10,
                0,
                0,
                actor + field::Actor_position,
                actor + field::Actor_position,
            );
        }
    }
    pub(crate) fn reserveWeaponPickup(&self, item: i32, actor: i32) {
        if (self.i16(item + field::HeldObject_step) as i32) > 1 {
            return;
        }
        self.put_i32(
            ((item + field::HeldObject_hit) + 80) + field::Hitbox_owner,
            actor,
        );
        self.put_i16(
            item + field::HeldObject_parameter,
            self.i32(actor + field::Actor_action) as i16,
        );
        {
            let place = item + field::HeldObject_flags;
            self.put_u32(place, self.u32(place) | 32);
        };
        self.put_i16(item + field::HeldObject_step, 1);
    }
}
