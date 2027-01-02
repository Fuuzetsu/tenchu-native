use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn trySelectedItem(&self, actor: i32) -> i32 {
        let mut id: i32 = 0;
        let mut state: u32 = self.u64(actor + field::Actor_actionFlags) as u32;
        if ((self.u16(actor + field::Actor_modifiers) as i32) & 8) != 0 {
            state = state | 256;
        } else if ((self.u16(actor + field::Actor_modifiers) as i32) & 32) != 0 {
            state = state | 0x80000;
        } else if ((self.u16(actor + field::Actor_modifiers) as i32) & 16) != 0 {
            state = state | 0x20000000;
        }
        id = self.useSelectedItem(state, actor + field::Actor_inventory);
        if (((((self.u8(actor + field::Actor_specialMoves) as i32) & 2) != 0) || (id == 0x274f))
            || (id == 0x2724))
            || (id == 0x2711)
        {
            return (self.tryActorCommand(actor, id) != 0) as i32;
        }
        0
    }
    pub(crate) fn actor97Attack53(&self, actor: i32) {
        if !(self.tryActorCommand(actor, 0x2742) != 0) {
            self.returnToIdle(actor, 5);
        }
    }
    pub(crate) fn retreatWithItem(&self, actor: i32, item: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 0x30000);
                };
                self.put_u64(actor + field::Actor_actionFlags, 2);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                self.playMotion(actor, 112, 0);
                self.put_i16(actor + field::Actor_throwItem, item as i16);
                self.put_f32(actor + field::Actor_slideSpeed, -15.5f32);
                self.put_f32(actor + field::Actor_slideDecay, 0.9350000023841858f32);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                self.moveActorForward(
                    actor,
                    self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                    self.f32(actor + field::Actor_slideSpeed),
                );
                {
                    let place = actor + field::Actor_slideSpeed;
                    self.put_f32(
                        place,
                        self.f32(place) * self.f32(actor + field::Actor_slideDecay),
                    );
                };
                if self.motionEnded(actor) != 0 {
                    if !(self.itemQuantity(
                        self.i16(actor + field::Actor_throwItem) as i32,
                        actor + field::Actor_inventory,
                    ) != 0)
                    {
                        if (self.itemQuantity(0x276b, actor + field::Actor_inventory) != 0)
                            && (self.consumeItem(0x276b, actor + field::Actor_inventory) != 0)
                        {
                            self.put_i16(
                                actor + field::Actor_throwItem,
                                self.u16(
                                    self.i32(actor + field::Actor_profile)
                                        + field::ActorProfile_fallbackItem,
                                ) as i16,
                            );
                            if self.tryActorCommand(
                                actor,
                                self.i16(actor + field::Actor_throwItem) as i32,
                            ) != 0
                            {
                                return;
                            }
                        }
                    } else if self.consumeItem(
                        self.i16(actor + field::Actor_throwItem) as i32,
                        actor + field::Actor_inventory,
                    ) != 0
                    {
                        if (self.i16(actor + field::Actor_throwItem) as i32) == 0x276b {
                            self.put_i16(
                                actor + field::Actor_throwItem,
                                self.u16(
                                    self.i32(actor + field::Actor_profile)
                                        + field::ActorProfile_fallbackItem,
                                ) as i16,
                            );
                        }
                        if self
                            .tryActorCommand(actor, self.i16(actor + field::Actor_throwItem) as i32)
                            != 0
                        {
                            return;
                        }
                    }
                    self.blendToIdle(actor, 4, 4);
                }
            }
            _ => {}
        }
        if !(self.isPlayer(actor) != 0)
            && ((self.u32(actor + field::Actor_flags) & 0x80000000) != 0)
        {
            self.turnTowardTarget(actor);
        }
    }
    pub(crate) fn actor97Attack64(&self, actor: i32) {
        self.retreatWithItem(
            actor,
            if (self.u16(self.i32(actor + field::Actor_profile) + field::ActorProfile_id) as i32)
                == 107
            {
                0x2742
            } else {
                0x274d
            },
        );
    }
    pub(crate) fn actor97Attack65(&self, actor: i32) {
        self.retreatWithItem(actor, 0x276b);
    }
    pub(crate) fn tryActorCommand(&self, actor: i32, command: i32) -> i32 {
        let mut choice1 = command;
        'cases1: loop {
            match choice1 {
                0x2711 | 0x2712 | 0x2744 | 0x2750 | 0x274f | 0x2715 | 0x2723 | 0x2724 | 0x2719
                | 0x2722 | 0x2718 | 0x2716 | 0x2713 | 0x272f | 0x2742 | 0x2745 | 0x2714
                | 0x2730 | 0x2748 | 0x2737 | 0x271c | 0x271f | 0x2720 | 0x2721 | 0x2736
                | 0x274d | 0x2749 | 0x2731 | 0x274b | 0x2746 | 0x271a | 0x2766 | 0x2767
                | 0x2738 | 0x2765 | 0x2761 | 0x2762 | 0x2763 | 0x276b => {
                    if self.isPlayer(actor) != 0 {
                        self.recordItemUse(self.i16(actor + field::Actor_slot) as i32);
                    }
                    choice1 = 10000;
                    continue 'cases1;
                }
                10000 | 0x273a => {
                    if ((self.u64(actor + field::Actor_actionFlags) & 2) != 0)
                        && !((self.u64(actor + field::Actor_actionFlags) & 8) != 0)
                    {
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !2);
                        };
                        self.put_i16(actor + field::Actor_singleBlend, 5);
                    } else {
                        self.put_i16(actor + field::Actor_singleBlend, 0);
                    }
                    if (self.u64(actor + field::Actor_actionFlags) & 0x40000) != 0 {
                        self.put_i16(actor + field::Actor_itemJoint, 3);
                    } else if !((self.u64(actor + field::Actor_actionFlags) & 0xa0000008) != 0) {
                        self.put_i16(actor + field::Actor_itemJoint, 0);
                    }
                    self.put_i16(actor + field::Actor_throwItem, command as i16);
                    self.setActorMode(actor, 6);
                    self.setActorAction(actor, 97);
                    self.dispatch(self.i32(actor + field::Actor_updateAction), &[actor as i32]);
                    return 1;
                }
                0x2739 => {
                    self.playRandomItemSound(actor, 0);
                    return 0;
                }
                0x2760 => {
                    if !(((self.u16(actor + field::Actor_modifiers) as i32) & 256) != 0) {
                        self.attachKnuckle(actor, 5);
                        self.attachKnuckle(actor, 7);
                        {
                            let place = actor + field::Actor_modifiers;
                            self.put_u16(place, ((self.u16(place) as i32) | 256) as u16);
                        };
                    }
                    return 0;
                }
                _ => {}
            }
            break;
        }
        0
    }
}
