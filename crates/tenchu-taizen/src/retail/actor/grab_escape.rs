use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn tryGrabEscape(&self, actor: i32) -> i32 {
        let mut chance: f32 = 0.0f32;
        if self.isPlayer(actor) != 0 {
            if (!(((self.i8(actor + field::Actor_motionEvents) as i32) & 2) != 0)
                && (((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0))
                && ((self.u32(actor + field::Actor_pressed) & 512) != 0)
            {
                self.stopKillCamera(actor, 0);
                self.setActorAction(actor, 72);
                return 1;
            }
        } else {
            if ((self.u8(actor + field::Actor_damageFlags) as i32) & 128) != 0 {
                self.setActorAction(actor, 72);
                return 1;
            }
            if !((self.u32(actor + field::Actor_flags) & 0x800000) != 0) {
                if (self.i16(actor + field::Actor_escapeBonus) as i32) > 0 {
                    match self.i16(data::difficulty) as i32 {
                        0 => chance = 10.0f32,
                        1 => chance = 40.0f32,
                        2 => {
                            self.setActorAction(actor, 72);
                            return 1;
                        }
                        _ => {}
                    }
                }
                if !((self.u32(actor + field::Actor_flags) & 0x800000) != 0) {
                    chance = chance
                        + ((self.f32(
                            self.i32(actor + field::Actor_profile)
                                + field::ActorProfile_escapeChance,
                        ) + self.f32(data::stageChanceBonus + field::DifficultyRates_escape))
                            * self.f32(
                                (data::difficultyRates + (self.i16(data::difficulty) as i32) * 12)
                                    + field::DifficultyRates_escape,
                            ));
                    if self.randomBelow(100) < (chance as i32) {
                        self.setActorAction(actor, 72);
                        return 1;
                    }
                }
                {
                    let place = actor + field::Actor_motionEvents;
                    self.put_i8(place, ((self.i8(place) as i32) & !1) as i8);
                };
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 0x800000);
                };
            }
        }
        0
    }
    pub(crate) fn rollEnemyGuard(&self, actor: i32) -> i32 {
        let mut chance: f32 = 0.0f32;
        if (self.u32(actor + field::Actor_flags) & 0x8000) != 0 {
            if (self.u32(actor + field::Actor_flags) & 32) != 0 {
                return 1;
            }
            if ((self.i16(actor + field::Actor_escapeBonus) as i32) > 0)
                && (self
                    .f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_guardChance)
                    > 0.0f32)
            {
                if (self.i16(actor + field::Actor_escapeBonus) as i32) < 30 {
                    self.put_i16(actor + field::Actor_escapeBonus, 60);
                    return 1;
                }
                self.put_i16(actor + field::Actor_escapeBonus, 60);
                match self.i16(data::difficulty) as i32 {
                    0 => chance = 10.0f32,
                    1 => chance = 30.0f32,
                    2 => {
                        return 1;
                    }
                    _ => {}
                }
            }
            chance = chance
                + (self.f32(
                    (data::difficultyRates + (self.i16(data::difficulty) as i32) * 12)
                        + field::DifficultyRates_guard,
                ) * (self.f32(
                    self.i32(actor + field::Actor_profile) + field::ActorProfile_guardChance,
                ) + self.f32(
                    (data::stageChanceBonus + self.stageIndex() * 12)
                        + field::DifficultyRates_guard,
                )));
            if self.randomBelow(100) < (chance as i32) {
                return 1;
            }
        }
        0
    }
}
