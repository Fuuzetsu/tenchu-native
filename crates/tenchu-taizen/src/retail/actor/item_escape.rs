use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn struggleToEscape(&self, actor: i32) {
        let mut attacker: i32 = 0;
        let input: u32 = self.u32(actor + field::Actor_pressed) & ((!2048) as u32);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 9);
                    self.put_u64(actor + field::Actor_actionFlags, 1024);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.playMotion(actor, 239, 0);
                    if self.isLocalPlayer(actor) != 0 {
                        self.startKillCamera(actor, 0, 64);
                    }
                    self.put_i16(
                        actor + field::Actor_actionTimer,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            75
                        } else {
                            90
                        }) as i16,
                    );
                    self.put_i16(actor + field::Actor_strugglePresses, 0);
                    if (self.i16(data::difficulty) as i32) == 2 {
                        self.put_i16(actor + field::Actor_escapeRoll, self.randomBelow(6) as i16);
                    } else {
                        self.put_i16(actor + field::Actor_escapeRoll, 1);
                    }
                    if !(self.u8(actor + field::Actor_killEligibility) != 0) {
                        self.put_i16(actor + field::Actor_escapeRoll, 0);
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if self.isPlayer(actor) != 0 {
                        if input != 0 {
                            if (input & 240) != 0 {
                                self.put_i16(
                                    actor + field::Actor_strugglePresses,
                                    self.i16(actor + field::Actor_strugglePresses)
                                        .wrapping_add(1),
                                );
                            } else {
                                {
                                    let place = actor + field::Actor_strugglePresses;
                                    self.put_i16(place, ((self.i16(place) as i32) + 2) as i16);
                                };
                            }
                        }
                    } else if !(self.i16(actor + field::Actor_escapeRoll) != 0)
                        && (self.f32((actor + field::Actor_model) + field::ActorModel_motionTime)
                            > (0.699999988079071f32
                                * (self.i32((actor + field::Actor_model) + field::ActorModel_frame)
                                    as f32)))
                    {
                        self.put_i16(actor + field::Actor_strugglePresses, 1000);
                    }
                    if (self.i16(actor + field::Actor_strugglePresses) as i32) > 30 {
                        self.playMotion(actor, 240, 0);
                        self.put_i16(actor + field::Actor_actionStep, 2);
                        break 'cases1;
                    }
                    if ({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        < 0
                    {
                        self.put_i32(
                            actor + field::Actor_attacker,
                            self.i32(actor + field::Actor_hitOwner),
                        );
                        attacker = self.i32(actor + field::Actor_attacker);
                        if (self.isLocalPlayer(actor) != 0) || (self.isLocalPlayer(attacker) != 0) {
                            self.createEffect(75, 0, 0, 0, 0);
                        }
                        self.damageGrabVictim(actor, 1000.0f32);
                        self.playMotion(actor, 21, 0);
                        self.setActorAction(actor, 33);
                    }
                    break 'cases1;
                }
                2 => {
                    if self.f32((actor + field::Actor_model) + field::ActorModel_motionTime)
                        > (0.5f32
                            * self
                                .f32((actor + field::Actor_model) + field::ActorModel_motionLength))
                    {
                        {
                            let place = actor + field::Actor_statusFlags;
                            self.put_u64(place, self.u64(place) | 0x200000000);
                        };
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    if self.motionEnded(actor) != 0 {
                        self.blendToIdle(actor, 4, 4);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn struggle(&self, actor: i32) {
        self.struggleToEscape(actor);
    }
    pub(crate) fn actor20Struggle(&self, actor: i32) {
        self.struggleToEscape(actor);
    }
}
