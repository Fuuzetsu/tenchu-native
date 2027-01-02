use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn checkPatrolOrder(&self, actor: i32) -> i32 {
        if (self.u32(actor + field::Actor_inputFlags) & 0x4000000) != 0 {
            if self.tryEnemyStealthKill(actor) != 0 {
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
            } else {
                self.setActorAction(actor, 1);
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 0x30000);
                };
            }
            return 1;
        }
        if (self.u32(actor + field::Actor_inputFlags) & 0x80000) != 0 {
            self.setActorAction(actor, 1);
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) | 0x30000);
            };
            return 1;
        }
        if (self.u32(actor + field::Actor_inputFlags) & 0x2000000) != 0 {
            self.setActorAction(actor, 5);
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) | 0x10000);
            };
            self.put_i16(actor + field::Actor_actionStep, 80);
            return 1;
        }
        if ((self.u32(actor + field::Actor_inputFlags) & 0x80000000) != 0)
            && (self.hasActorMotion(actor, 14) != 0)
        {
            self.setActorAction(actor, 5);
            self.playMotion(actor, 14, 8);
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) | 0x10000);
            };
            self.put_i16(actor + field::Actor_actionStep, 5);
            return 1;
        }
        if ((self.u32(actor + field::Actor_inputFlags) & 0x40000000) != 0)
            && (self.hasActorMotion(actor, 143) != 0)
        {
            self.setActorAction(actor, 5);
            self.playMotion(actor, 143, 12);
            self.playProfileSound(actor, if (self.nextRandom() & 1) != 0 { 12 } else { 13 });
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) | 0x10000);
            };
            self.put_i16(actor + field::Actor_actionStep, 5);
            return 1;
        }
        if (self.u32(actor + field::Actor_inputFlags) & 0x800000) != 0 {
            self.setActorAction(actor, 5);
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) | 0x10000);
            };
            self.put_i16(actor + field::Actor_actionStep, 100);
            return 1;
        }
        if (self.u32(actor + field::Actor_inputFlags) & 0x1000000) != 0 {
            self.setActorAction(actor, 5);
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) | 0x10000);
            };
            self.put_i16(actor + field::Actor_actionStep, 120);
            return 1;
        }
        if (self.u32(actor + field::Actor_inputFlags) & 0x10000000) != 0 {
            self.setActorAction(actor, 5);
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) | 0x10000);
            };
            self.put_i16(
                actor + field::Actor_actionStep,
                (if self.isCivilianId(self.i16(actor + field::Actor_id)) != 0 {
                    150
                } else {
                    140
                }) as i16,
            );
            return 1;
        }
        if (self.u32(actor + field::Actor_inputFlags) & 0x200000) != 0 {
            self.setActorAction(actor, 5);
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) | 0x10000);
            };
            self.put_i16(actor + field::Actor_actionStep, 160);
            return 1;
        }
        0
    }
    pub(crate) fn checkVariant83Order(&self, actor: i32) -> i32 {
        if (self.u32(actor + field::Actor_inputFlags) & 0x4000000) != 0 {
            if self.tryEnemyStealthKill(actor) != 0 {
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
            } else {
                self.setActorAction(actor, 1);
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 0x30000);
                };
            }
            return 1;
        }
        if (self.u32(actor + field::Actor_inputFlags) & 0x80000) != 0 {
            self.setActorAction(actor, 1);
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) | 0x30000);
            };
            return 1;
        }
        if (self.u32(actor + field::Actor_inputFlags) & 0x2000000) != 0 {
            self.setActorAction(actor, 5);
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) | 0x10000);
            };
            self.put_i16(actor + field::Actor_actionStep, 80);
            return 1;
        }
        if ((self.u32(actor + field::Actor_inputFlags) & 0x80000000) != 0)
            && (self.hasActorMotion(actor, 14) != 0)
        {
            self.setActorAction(actor, 5);
            self.playMotion(actor, 14, 8);
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) | 0x10000);
            };
            self.put_i16(actor + field::Actor_actionStep, 5);
            return 1;
        }
        if ((self.u32(actor + field::Actor_inputFlags) & 0x40000000) != 0)
            && (self.hasActorMotion(actor, 143) != 0)
        {
            self.setActorAction(actor, 5);
            self.playMotion(actor, 143, 12);
            self.playProfileSound(actor, if (self.nextRandom() & 1) != 0 { 12 } else { 13 });
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) | 0x10000);
            };
            self.put_i16(actor + field::Actor_actionStep, 5);
            return 1;
        }
        if (self.u32(actor + field::Actor_inputFlags) & 0x800000) != 0 {
            self.setActorAction(actor, 5);
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) | 0x10000);
            };
            self.put_i16(actor + field::Actor_actionStep, 100);
            return 1;
        }
        if (self.u32(actor + field::Actor_inputFlags) & 0x1000000) != 0 {
            self.setActorAction(actor, 5);
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) | 0x10000);
            };
            self.put_i16(actor + field::Actor_actionStep, 120);
            return 1;
        }
        if (self.u32(actor + field::Actor_inputFlags) & 0x10000000) != 0 {
            self.setActorAction(actor, 5);
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) | 0x10000);
            };
            self.put_i16(
                actor + field::Actor_actionStep,
                (if self.isCivilianId(self.i16(actor + field::Actor_id)) != 0 {
                    150
                } else {
                    140
                }) as i16,
            );
            return 1;
        }
        if (self.u32(actor + field::Actor_inputFlags) & 0x200000) != 0 {
            self.setActorAction(actor, 5);
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) | 0x10000);
            };
            self.put_i16(actor + field::Actor_actionStep, 160);
            return 1;
        }
        if ((self.u32(actor + field::Actor_recentPresses) & 0x400000) != 0)
            && (self.hasActorMotion(actor, 145) != 0)
        {
            self.setActorAction(actor, 1);
            {
                let place = (actor + field::Actor_model) + field::ActorModel_flags;
                self.put_u32(place, self.u32(place) | 1);
            };
            self.playMotion(actor, 145, 4);
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) | 0x30000);
            };
            self.put_i16(actor + field::Actor_actionStep, 15);
            return 1;
        }
        if (self.u32(actor + field::Actor_inputFlags) & 0x100241) == 0x100241 {
            if self.hasActorAction(actor, 64) != 0 {
                self.setActorAction(actor, 64);
                return 1;
            }
        }
        if (self.u32(actor + field::Actor_inputFlags) & 0x100221) == 0x100221 {
            if self.hasActorAction(actor, 65) != 0 {
                self.setActorAction(actor, 65);
                return 1;
            }
        }
        0
    }
}
