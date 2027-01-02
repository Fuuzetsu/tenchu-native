use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn weaponClash(&self, actor: i32) {
        if self.i32(actor + field::Actor_victim) != actor {
            self.put_i32(actor + field::Actor_updateAction, data::controlClash);
            self.controlClash(actor);
        } else {
            self.put_i32(actor + field::Actor_updateAction, data::respondToClash);
            self.respondToClash(actor);
        }
    }
    pub(crate) fn respondToClash(&self, actor: i32) {
        let mut center: i32 = 0;
        let attacker: i32 = self.i32(actor + field::Actor_attacker);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 13);
                    self.put_i16(actor + field::Actor_stance, 0);
                    self.put_u64(
                        actor + field::Actor_actionFlags,
                        (1 as u64).wrapping_shl(40),
                    );
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 24);
                    };
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 64);
                    };
                    self.put_f32(
                        actor + field::Actor_grabYaw,
                        self.bearing(
                            self.f32((actor + field::Actor_position) + field::Vec4_x)
                                - self.f32((attacker + field::Actor_position) + field::Vec4_x),
                            self.f32((actor + field::Actor_position) + field::Vec4_z)
                                - self.f32((attacker + field::Actor_position) + field::Vec4_z),
                        ),
                    );
                    self.setActorYaw(actor, self.f32(actor + field::Actor_grabYaw));
                    center = (actor + 80) + field::Actor_collisionCenter;
                    self.storeVector(center, attacker + field::Actor_position);
                    {
                        let place = ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_x;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + (110.0f32
                                    * self.angleSin(self.f32(actor + field::Actor_grabYaw))),
                        );
                    };
                    {
                        let place = ((actor + 80) + field::Actor_collisionCenter) + field::Vec4_z;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + (110.0f32
                                    * self.angleCos(self.f32(actor + field::Actor_grabYaw))),
                        );
                    };
                    self.setModelPosition(
                        actor + field::Actor_model,
                        (actor + 80) + field::Actor_collisionCenter,
                        actor,
                    );
                    self.playMotion(actor, 37, 0);
                    self.drawWeapon(actor);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & ((!512) as u64));
                    };
                    self.put_i16(actor + field::Actor_clashResult, 0);
                    self.put_i16(actor + field::Actor_clashPresses, 0);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    match self.i16(actor + field::Actor_clashResult) as i32 {
                        0 => {
                            self.put_i16(
                                actor + field::Actor_clashPresses,
                                (self.randomBelow(2) + 2) as i16,
                            );
                        }
                        1 => {
                            self.put_i16(actor + field::Actor_actionStep, 1);
                            return;
                        }
                        2 => {
                            self.playMotion(actor, 38, 0);
                            {
                                let place = actor + field::Actor_flags;
                                self.put_u32(place, self.u32(place) & ((!64) as u32));
                            };
                            self.put_i8(actor + field::Actor_clashBlend, 5);
                            self.put_i16(actor + field::Actor_actionStep, 3);
                            return;
                        }
                        3 => {
                            self.playMotion(actor, 39, 0);
                            {
                                let place = actor + field::Actor_flags;
                                self.put_u32(place, self.u32(place) & ((!64) as u32));
                            };
                            self.put_i8(actor + field::Actor_clashBlend, 16);
                            self.put_i16(actor + field::Actor_actionStep, 5);
                            return;
                        }
                        _ => {}
                    }
                    if !((self.getActorActionFlags(attacker) & (1 as u64).wrapping_shl(40)) != 0) {
                        self.playMotion(actor, 39, 0);
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!64) as u32));
                        };
                        self.put_i8(actor + field::Actor_clashBlend, 16);
                        self.put_i16(actor + field::Actor_actionStep, 5);
                    }
                    break 'cases1;
                }
                3 => {
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 8 {
                        self.playSoundAtActor(38, actor);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 14 {
                        if self.randomBelow(3) != 0 {
                            {
                                let place = (actor + field::Actor_model) + field::ActorModel_flags;
                                self.put_u32(place, self.u32(place) | 256);
                            };
                            self.setActorAction(actor, 51);
                            return;
                        }
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    choice1 = 5;
                    continue 'cases1;
                }
                5 => {
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) | 256);
                        };
                        self.blendToIdle(
                            actor,
                            self.i8(actor + field::Actor_clashBlend) as i32,
                            self.i8(actor + field::Actor_clashBlend) as i32,
                        );
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn loseClash(&self, actor: i32) {
        self.playMotion(actor, 39, 0);
        {
            let place = actor + field::Actor_actionFlags;
            self.put_u64(place, self.u64(place) & !(1 as u64).wrapping_shl(40));
        };
        self.put_i8(actor + field::Actor_clashBlend, 16);
        self.put_i16(actor + field::Actor_actionStep, 6);
    }
    pub(crate) fn controlClash(&self, actor: i32) {
        let locals = self.locals(16);
        let mut chance: i32 = 0;
        let mut difference: i32 = 0;
        let mut margin: i32 = 0;
        let mut other: i32 = 0;
        let point = locals.at(0);
        other = self.i32(actor + field::Actor_victim);
        self.defaultVector(point);
        let mut choice1 = self.i16(actor + field::Actor_actionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setActorMode(actor, 6);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 8);
                    };
                    if !(self.i16(other + field::Actor_actionStep) != 0) {
                        break 'cases1;
                    }
                    self.put_i16(actor + field::Actor_stance, 0);
                    self.setActorYaw(
                        actor,
                        self.wrapAngle(
                            3.1415927410125732f32
                                + self
                                    .f32((other + field::Actor_collisionRotation) + field::Vec4_y),
                        ),
                    );
                    self.playMotion(actor, 37, 0);
                    self.linkActors(actor, other);
                    {
                        let place = (actor + field::Actor_model) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                    self.put_u64(
                        actor + field::Actor_actionFlags,
                        (1 as u64).wrapping_shl(40),
                    );
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) | 64);
                    };
                    self.put_i16(actor + field::Actor_clashStrength, 40);
                    self.actorEffectCue(4, 10);
                    self.jointPosition(point, actor + field::Actor_model, 15);
                    self.createEffect(
                        39,
                        point,
                        (actor + field::Actor_model) + field::ActorModel_rotation,
                        0,
                        0,
                    );
                    self.drawWeapon(actor);
                    self.put_i16(actor + field::Actor_clashSoundTimer, 30);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & ((!512) as u64));
                    };
                    self.put_i16(actor + field::Actor_clashStep, 0);
                    self.put_i16(actor + field::Actor_clashPresses, 0);
                    if !((self.getActorActionFlags(other) & (1 as u64).wrapping_shl(40)) != 0) {
                        self.loseClash(actor);
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_actionTimer,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            100
                        } else {
                            120
                        }) as i16,
                    );
                    self.jointPosition(point, actor + field::Actor_model, 15);
                    self.createEffect(
                        45,
                        point,
                        (actor + field::Actor_model) + field::ActorModel_rotation,
                        0,
                        0,
                    );
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    if ({
                        let place = actor + field::Actor_clashSoundTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_sub(1));
                        prior_value
                    } as i32)
                        < 0
                    {
                        self.playSoundAtActor(40, actor);
                        self.put_i16(
                            actor + field::Actor_clashSoundTimer,
                            (self.randomBelow(8) + 70) as i16,
                        );
                    }
                    if !((self.getActorActionFlags(other) & (1 as u64).wrapping_shl(40)) != 0) {
                        self.loseClash(actor);
                        break 'cases1;
                    }
                    if ({
                        let place = actor + field::Actor_actionTimer;
                        let prior_value = self.i16(place);
                        self.put_i16(place, prior_value.wrapping_sub(1));
                        prior_value
                    } as i32)
                        > 0
                    {
                        if (self.u32(actor + field::Actor_pressed) & 1) != 0 {
                            self.put_i16(
                                actor + field::Actor_clashPresses,
                                self.i16(actor + field::Actor_clashPresses).wrapping_add(1),
                            );
                        }
                        break 'cases1;
                    }
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    difference = (self.i16(actor + field::Actor_clashPresses) as i32)
                        - (self.i16(other + field::Actor_clashPresses) as i32);
                    margin = if difference >= 0 {
                        difference
                    } else {
                        -difference
                    };
                    if margin <= 2 {
                        chance = 50;
                    } else if margin <= 5 {
                        chance = if difference >= 0 { 60 } else { 40 };
                    } else if margin <= 8 {
                        chance = if difference >= 0 { 70 } else { 30 };
                    } else if margin <= 11 {
                        chance = if difference >= 0 { 80 } else { 20 };
                    } else {
                        chance = if difference >= 0 { 90 } else { 10 }
                    }
                    if self.randomBelow(100) < chance {
                        self.playMotion(actor, 38, 0);
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !(1 as u64).wrapping_shl(40));
                        };
                        self.put_i16(other + field::Actor_clashResult, 3);
                        self.put_i8(actor + field::Actor_clashBlend, 5);
                        self.unlinkActors(actor);
                        self.put_i16(actor + field::Actor_actionStep, 4);
                    } else {
                        self.playMotion(actor, 39, 0);
                        {
                            let place = actor + field::Actor_actionFlags;
                            self.put_u64(place, self.u64(place) & !(1 as u64).wrapping_shl(40));
                        };
                        self.put_i16(other + field::Actor_clashResult, 2);
                        self.put_i8(actor + field::Actor_clashBlend, 16);
                        self.unlinkActors(actor);
                        self.put_i16(actor + field::Actor_actionStep, 6);
                    }
                    break 'cases1;
                }
                4 => {
                    self.put_i16(actor + field::Actor_stance, 0);
                    if self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 8 {
                        self.playSoundAtActor(38, actor);
                        self.put_i16(
                            actor + field::Actor_actionStep,
                            self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                        );
                    }
                    choice1 = 5;
                    continue 'cases1;
                }
                5 => {
                    if (self.i32((actor + field::Actor_model) + field::ActorModel_frame) >= 12)
                        && ((self.u32(actor + field::Actor_recentPresses) & 1) != 0)
                    {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!64) as u32));
                        };
                        self.setActorAction(actor, 51);
                        return;
                    }
                    choice1 = 6;
                    continue 'cases1;
                }
                6 => {
                    self.put_i16(actor + field::Actor_stance, 0);
                    if self.motionEnded(actor) != 0 {
                        {
                            let place = actor + field::Actor_flags;
                            self.put_u32(place, self.u32(place) & ((!64) as u32));
                        };
                        self.blendToIdle(
                            actor,
                            self.i8(actor + field::Actor_clashBlend) as i32,
                            self.i8(actor + field::Actor_clashBlend) as i32,
                        );
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
}
