use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn useItem10040(&self, actor: i32) {
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    self.playMotion(
                        actor,
                        235,
                        self.i16(actor + field::Actor_singleBlend) as i32,
                    );
                    self.put_i32(
                        actor + field::Actor_heldObject,
                        self.createHeldObject(
                            actor,
                            0x2738,
                            0,
                            7,
                            self.i32(actor + field::Actor_action) as i16,
                        ),
                    );
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                        if self.i32(actor + field::Actor_heldObject) != 0 {
                            self.markItemForRemoval(self.i32(actor + field::Actor_heldObject));
                            self.put_i32(actor + field::Actor_heldObject, 0);
                        }
                        self.playSoundAtActor(61, actor);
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
                        self.blendToIdle(actor, 4, 4);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn useItem10033(&self, actor: i32) {
        let locals = self.locals(16);
        let down = locals.at(0);
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_u64(actor + field::Actor_actionFlags, 256);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                self.playMotion(
                    actor,
                    122,
                    self.i16(actor + field::Actor_singleBlend) as i32,
                );
                self.put_i32(
                    actor + field::Actor_heldObject,
                    self.createHeldObject(
                        actor,
                        0x2731,
                        0,
                        7,
                        self.i32(actor + field::Actor_action) as i16,
                    ),
                );
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.memset(down, 0, 16);
                    self.put_f32(down + 0, 0.0f32);
                    self.put_f32(down + 4, -1.0f32);
                    self.put_f32(down + 8, 0.0f32);
                    self.put_f32(down + 12, 0.0f32);
                    self.actorEffectCue(4, 10);
                    self.playSoundAtActor(62, actor);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_state;
                        self.put_u32(place, self.u32(place) | 0x20000);
                    };
                    self.put_i16(
                        actor + field::Actor_concealTimer,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            375
                        } else {
                            450
                        }) as i16,
                    );
                    {
                        let place = actor + field::Actor_modifiers;
                        self.put_u16(place, ((self.u16(place) as i32) | 8) as u16);
                    };
                    self.put_i16(
                        actor + field::Actor_actionTimer,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            12
                        } else {
                            15
                        }) as i16,
                    );
                    if self.i32(actor + field::Actor_heldObject) != 0 {
                        self.markItemForRemoval(self.i32(actor + field::Actor_heldObject));
                        self.put_i32(actor + field::Actor_heldObject, 0);
                    }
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
                    let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                    changed
                } as i32)
                    < 0
                {
                    self.blendToIdle(actor, 4, 4);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn useItem10032(&self, actor: i32) {
        let locals = self.locals(32);
        let models = locals.at(0);
        let mut profiles: i32 = 0;
        let mut count: i32 = 0;
        let mut i: i32 = 0;
        let mut model: i32 = 0;
        let down = locals.at(16);
        self.memset(models, 0, 5);
        self.put_u8(models + 0, 0);
        profiles = (data::currentStage + 100) + field::MissionStage_disguiseProfiles;
        count = 0;
        match self.i16(actor + field::Actor_actionStep) as i32 {
            0 => {
                self.put_u64(actor + field::Actor_actionFlags, 0x80000);
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 8);
                };
                self.playMotion(
                    actor,
                    122,
                    self.i16(actor + field::Actor_singleBlend) as i32,
                );
                self.put_i32(
                    actor + field::Actor_heldObject,
                    self.createHeldObject(
                        actor,
                        0x2730,
                        0,
                        7,
                        self.i32(actor + field::Actor_action) as i16,
                    ),
                );
                {
                    let place = (actor + field::Actor_model) + field::ActorModel_flags;
                    self.put_u32(place, self.u32(place) | 1);
                };
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            1 => {
                if self.motionEnded(actor) != 0 {
                    self.memset(down, 0, 16);
                    self.put_f32(down + 0, 0.0f32);
                    self.put_f32(down + 4, -1.0f32);
                    self.put_f32(down + 8, 0.0f32);
                    self.put_f32(down + 12, 0.0f32);
                    self.createEffect(61, (actor + 80) + field::Actor_collisionCenter, 0, 0, 0);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_state;
                        self.put_u32(place, self.u32(place) | 4096);
                    };
                    if self.isLocalPlayer(actor) != 0 {
                        self.startScreenFade(14, 0x20000000, 0xffffffff);
                    }
                    self.playSoundAtActor(62, actor);
                    if self.i32(actor + field::Actor_heldObject) != 0 {
                        self.markItemForRemoval(self.i32(actor + field::Actor_heldObject));
                        self.put_i32(actor + field::Actor_heldObject, 0);
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                }
            }
            2 => {
                i = 0;
                'cycle2: while i < 5 {
                    if ((((((self.u8(profiles + i) as i32) == 29)
                        || ((self.u8(profiles + i) as i32) == 30))
                        || ((self.u8(profiles + i) as i32) == 84))
                        || ((self.u8(profiles + i) as i32) == 85))
                        || ((self.u8(profiles + i) as i32) == 134))
                        || ((self.u8(profiles + i) as i32) == 135)
                    {
                        i = i.wrapping_add(1);
                        continue 'cycle2;
                    }
                    model = self.profileModel(self.u8(profiles + i) as i32);
                    if self.modelAvailable(model) != 0 {
                        self.put_u8(
                            models + {
                                let prior_value = count;
                                count = prior_value.wrapping_add(1);
                                prior_value
                            } * 1,
                            model as u8,
                        );
                    }
                    i = i.wrapping_add(1);
                }
                if count > 0 {
                    self.changeActorModel(
                        actor + field::Actor_model,
                        self.u8(models + (self.nextRandom() % count) * 1) as i32,
                    );
                    self.put_i16(actor + field::Actor_disguiseTimer, 600);
                    {
                        let place = actor + field::Actor_modifiers;
                        self.put_u16(place, ((self.u16(place) as i32) | 32) as u16);
                    };
                }
                self.put_i16(actor + field::Actor_actionTimer, 15);
                self.put_i16(
                    actor + field::Actor_actionStep,
                    self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                );
            }
            3 => {
                if ({
                    let place = actor + field::Actor_actionTimer;
                    let prior_value = self.i16(place);
                    let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                    changed
                } as i32)
                    < 0
                {
                    self.blendToIdle(actor, 4, 4);
                }
            }
            _ => {}
        }
    }
}
