use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn updateActorEffects(&self, actor: i32) -> i32 {
        let locals = self.locals(32);
        let direction = locals.at(0);
        let direction2 = locals.at(16);
        if ((self.u8(actor + field::Actor_ailments) as i32) & 3) != 0 {
            if self.isLocalPlayer(actor) != 0 {
                {
                    let place = ((data::playerHud + field::PlayerHud_players)
                        + (self.i16(actor + field::Actor_slot) as i32) * 28)
                        + field::PlayerHealth_flags;
                    self.put_u32(place, self.u32(place) | 32);
                };
            }
            if ({
                let place = actor + field::Actor_afflictionTimer;
                let prior_value = self.i16(place);
                self.put_i16(place, prior_value.wrapping_sub(1));
                prior_value
            } as i32)
                < 0
            {
                {
                    let place = actor + field::Actor_ailments;
                    self.put_u8(place, ((self.u8(place) as i32) & !3) as u8);
                };
                self.put_i32(actor + field::Actor_afflictionSource, 0);
                self.put_i16(actor + field::Actor_afflictionTimer, 0);
                if self.isLocalPlayer(actor) != 0 {
                    {
                        let place = ((data::playerHud + field::PlayerHud_players)
                            + (self.i16(actor + field::Actor_slot) as i32) * 28)
                            + field::PlayerHealth_flags;
                        self.put_u32(place, self.u32(place) & ((!32) as u32));
                    };
                }
            }
            if ((self.i16(actor + field::Actor_ailmentDelay) as i32) > 0)
                && !((self.u64(actor + field::Actor_actionFlags) & 0x2000000) != 0)
            {
                self.put_i16(
                    actor + field::Actor_ailmentDelay,
                    self.i16(actor + field::Actor_ailmentDelay).wrapping_sub(1),
                );
            }
        }
        if (((self.u16(actor + field::Actor_modifiers) as i32) & 2) != 0)
            && (self.f32(actor + field::Actor_health) != 1.0f32)
        {
            {
                let place = actor + field::Actor_modifiers;
                self.put_u16(place, ((self.u16(place) as i32) & !2) as u16);
            };
        }
        if ((self.u16(actor + field::Actor_modifiers) as i32) & 4) != 0 {
            if self.f32(actor + field::Actor_health) < 1.0f32 {
                self.put_i16(actor + field::Actor_modifierTimer, 0);
            }
            if ({
                let place = actor + field::Actor_modifierTimer;
                let prior_value = self.i16(place);
                let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                changed
            } as i32)
                < 0
            {
                {
                    let place = actor + field::Actor_modifiers;
                    self.put_u16(place, ((self.u16(place) as i32) & !4) as u16);
                };
                if ((self.u16(actor + field::Actor_modifiers) as i32) & 2) != 0 {
                    self.createEffect(
                        57,
                        actor + field::Actor_position,
                        actor + field::Actor_collisionRotation,
                        actor,
                        0,
                    );
                }
            }
        }
        if ((self.u16(actor + field::Actor_modifiers) as i32) & 32) != 0 {
            self.memset(direction, 0, 16);
            self.put_f32(direction + 0, 0.0f32);
            self.put_f32(direction + 4, -1.0f32);
            self.put_f32(direction + 8, 0.0f32);
            self.put_f32(direction + 12, 0.0f32);
            let mut choice1 = self.i16(actor + field::Actor_disguiseTimer) as i32;
            'cases1: loop {
                match choice1 {
                    0 => {
                        self.createEffect(61, (actor + 80) + field::Actor_collisionCenter, 0, 0, 0);
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_state;
                            self.put_u32(place, self.u32(place) | 4096);
                        };
                        choice1 = 999;
                        continue 'cases1;
                    }
                    -1 => {
                        self.changeActorModel(
                            actor + field::Actor_model,
                            self.u16(
                                self.i32(actor + field::Actor_profile) + field::ActorProfile_model,
                            ) as i32,
                        );
                        self.put_i16(
                            actor + field::Actor_disguiseTimer,
                            self.i16(actor + field::Actor_disguiseTimer).wrapping_sub(1),
                        );
                        {
                            let place = actor + field::Actor_modifiers;
                            self.put_u16(place, ((self.u16(place) as i32) & !32) as u16);
                        };
                        break 'cases1;
                    }
                    _ => {
                        self.put_i16(
                            actor + field::Actor_disguiseTimer,
                            self.i16(actor + field::Actor_disguiseTimer).wrapping_sub(1),
                        );
                        break 'cases1;
                    }
                }
                break;
            }
        }
        if ((self.u16(actor + field::Actor_modifiers) as i32) & 24) != 0 {
            if (({
                let place = actor + field::Actor_concealTimer;
                let prior_value = self.i16(place);
                let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                changed
            } as i32)
                < 0)
                || (self.f32(actor + field::Actor_health) < 1.0f32)
            {
                self.memset(direction2, 0, 16);
                self.put_f32(direction2 + 0, 0.0f32);
                self.put_f32(direction2 + 4, -1.0f32);
                self.put_f32(direction2 + 8, 0.0f32);
                self.put_f32(direction2 + 12, 0.0f32);
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_state;
                    self.put_u32(place, self.u32(place) & ((!0x20000) as u32));
                };
                self.playSoundAtActor(62, actor);
                {
                    let place = actor + field::Actor_modifiers;
                    self.put_u16(place, ((self.u16(place) as i32) & !24) as u16);
                };
            } else {
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_state;
                    self.put_u32(place, self.u32(place) | 0x20000);
                };
            }
        }
        if (self.i16(actor + field::Actor_attackTimer) as i32) > 0 {
            self.put_i16(
                actor + field::Actor_attackTimer,
                self.i16(actor + field::Actor_attackTimer).wrapping_sub(1),
            );
        }
        if (self.i16(actor + field::Actor_recoveryTimer) as i32) > 0 {
            self.put_i16(
                actor + field::Actor_recoveryTimer,
                self.i16(actor + field::Actor_recoveryTimer).wrapping_sub(1),
            );
        }
        if ((self.i16(actor + field::Actor_escapeBonus) as i32) > 0)
            && !((self.u64(actor + field::Actor_actionFlags) & 0x100000) != 0)
        {
            self.put_i16(
                actor + field::Actor_escapeBonus,
                self.i16(actor + field::Actor_escapeBonus).wrapping_sub(1),
            );
        }
        if ((self.u64(actor + field::Actor_statusFlags) & 0x20000000000) != 0)
            && (self.i32(actor + field::Actor_action) != 59)
        {
            if self.isLocalPlayer(actor) != 0 {
                self.put_i32(data::markerMode, 0);
            }
            {
                let place = actor + field::Actor_statusFlags;
                self.put_u64(place, self.u64(place) & !0x20000000000);
            };
        }
        if (((self.i16((actor + field::Actor_weapon) + field::WeaponState_flags) as i32) & 16) != 0)
            && (self.i32(actor + field::Actor_action) != 81)
        {
            {
                let place = (actor + field::Actor_weapon) + field::WeaponState_flags;
                self.put_i16(place, ((self.i16(place) as i32) & !16) as i16);
            };
        }
        0
    }
    pub(crate) fn recoverActionTimers(&self, actor: i32) {
        if self.i32(actor + field::Actor_action) != 29 {
            self.put_i16(
                actor + field::Actor_guardMeter,
                self.i16(actor + field::Actor_guardMeter).wrapping_add(1),
            );
            if (self.i16(actor + field::Actor_guardMeter) as i32)
                > ((self
                    .i16(self.i32(actor + field::Actor_profile) + field::ActorProfile_guardLimit)
                    as i32)
                    * 8)
            {
                self.put_i16(
                    actor + field::Actor_guardMeter,
                    ((self.i16(
                        self.i32(actor + field::Actor_profile) + field::ActorProfile_guardLimit,
                    ) as i32)
                        * 8) as i16,
                );
            }
        }
        if !((self.u64(actor + field::Actor_actionFlags) & 1024) != 0) {
            self.put_i16(
                actor + field::Actor_staggerResistance,
                self.i16(actor + field::Actor_staggerResistance)
                    .wrapping_add(1),
            );
            if (self.i16(actor + field::Actor_staggerResistance) as i32)
                > ((self
                    .i16(self.i32(actor + field::Actor_profile) + field::ActorProfile_staggerLimit)
                    as i32)
                    * 8)
            {
                self.put_i16(
                    actor + field::Actor_staggerResistance,
                    ((self.i16(
                        self.i32(actor + field::Actor_profile) + field::ActorProfile_staggerLimit,
                    ) as i32)
                        * 8) as i16,
                );
            }
        }
        if !((self.u64(actor + field::Actor_actionFlags) & 0x4080000004) != 0)
            && ((self.i16(actor + field::Actor_wallGripCharge) as i32) < 6000)
        {
            self.put_i16(actor + field::Actor_wallGripCharge, 6000);
        }
    }
}
