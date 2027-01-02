use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn tryCombatMove(&self, actor: i32) -> i32 {
        if (self.u32(actor + field::Actor_inputFlags) & 4096) != 0 {
            if (self.u32(actor + field::Actor_inputFlags) & 240) != 0 {
                self.setActorAction(actor, 2);
                return 1;
            }
        } else {
            if (self.u32(actor + field::Actor_inputFlags) & 16) != 0 {
                self.setActorAction(actor, 3);
                return 1;
            }
            if (self.u32(actor + field::Actor_inputFlags) & ((128 | 32) as u32)) != 0 {
                self.put_i16(actor + field::Actor_actionTimer, 0);
                self.setActorAction(actor, 4);
                return 1;
            }
        }
        if ((((self.u32(actor + field::Actor_recentPresses) & 4) != 0)
            && ((self.i16(actor + field::Actor_enemyItem) as i32) >= 10000))
            && ((self.i16(actor + field::Actor_enemyItem) as i32) <= 0x2773))
            && (self.consumeItem(
                self.i16(actor + field::Actor_enemyItem) as i32,
                actor + field::Actor_inventory,
            ) != 0)
        {
            if (self.i16(actor + field::Actor_enemyItem) as i32) == 0x276b {
                self.put_i16(
                    actor + field::Actor_enemyItem,
                    self.u16(
                        self.i32(actor + field::Actor_profile) + field::ActorProfile_fallbackItem,
                    ) as i16,
                );
            }
            if self.tryActorCommand(actor, self.i16(actor + field::Actor_enemyItem) as i32) != 0 {
                return 1;
            }
        }
        0
    }
    pub(crate) fn tryPatrolMove(&self, actor: i32) -> i32 {
        if (self.u32(actor + field::Actor_inputFlags) & 16) != 0 {
            self.setActorAction(actor, 6);
            return 1;
        }
        if (self.u32(actor + field::Actor_inputFlags) & ((128 | 32) as u32)) != 0 {
            self.put_i16(actor + field::Actor_actionTimer, 4);
            self.setActorAction(actor, 7);
            return 1;
        }
        if ((((self.u32(actor + field::Actor_recentPresses) & 4) != 0)
            && ((self.i16(actor + field::Actor_enemyItem) as i32) >= 10000))
            && ((self.i16(actor + field::Actor_enemyItem) as i32) <= 0x2773))
            && (self.consumeItem(
                self.i16(actor + field::Actor_enemyItem) as i32,
                actor + field::Actor_inventory,
            ) != 0)
        {
            if (self.i16(actor + field::Actor_enemyItem) as i32) == 0x276b {
                self.put_i16(
                    actor + field::Actor_enemyItem,
                    self.u16(
                        self.i32(actor + field::Actor_profile) + field::ActorProfile_fallbackItem,
                    ) as i16,
                );
            }
            if self.tryActorCommand(actor, self.i16(actor + field::Actor_enemyItem) as i32) != 0 {
                return 1;
            }
        }
        0
    }
}
