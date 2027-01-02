use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn spawnHitEffect(&self, actor: i32, joint: i32) {
        let locals = self.locals(32);
        let mut sound: i32 = 0;
        let point = locals.at(0);
        let rotation = locals.at(16);
        sound = -1;
        self.defaultVector(point);
        self.defaultVector(rotation);
        if !((self.u32(actor + field::Actor_receivedHitFlags) & 8192) != 0) {
            self.zeroVector(rotation);
            self.put_f32(
                rotation + field::Vec4_y,
                if self.i32(actor + field::Actor_hitOwner) != 0 {
                    self.wrapAngle(
                        3.1415927410125732f32
                            + self.f32(
                                (self.i32(actor + field::Actor_hitOwner)
                                    + field::Actor_collisionRotation)
                                    + field::Vec4_y,
                            ),
                    )
                } else {
                    self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                },
            );
            self.jointPosition(point, actor + field::Actor_model, joint);
            self.createEffect(35, point, 0, actor, 0);
            if self.i8(data::profileData + field::SaveProfile_bloodEffects) != 0 {
                self.playSoundAtActor(46, actor);
            }
        }
        if (self.u32(actor + field::Actor_receivedHitFlags) & 0x400000) != 0 {
            self.zeroVector(rotation);
            self.put_f32(
                rotation + field::Vec4_y,
                if self.i32(actor + field::Actor_hitOwner) != 0 {
                    self.wrapAngle(
                        3.1415927410125732f32
                            + self.f32(
                                (self.i32(actor + field::Actor_hitOwner)
                                    + field::Actor_collisionRotation)
                                    + field::Vec4_y,
                            ),
                    )
                } else {
                    self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                },
            );
            self.jointPosition(point, actor + field::Actor_model, joint);
            self.createEffect(38, point, rotation, 0, 0);
        }
        if (self.u32(actor + field::Actor_receivedHitFlags) & 0x4000) != 0 {
            self.createEffect(41, 0, 0, actor, 0);
        }
        match self.u32(actor + field::Actor_receivedHitFlags) & 63 {
            1 | 2 => sound = self.chooseActorSound(actor, 0),
            12 | 14 | 15 | 16 => sound = self.i16(self.i32(data::actorSounds) + 0) as i32,
            3 | 6 | 7 => sound = self.i16(self.i32(data::actorSounds + 24) + 6) as i32,
            4 | 5 => sound = self.chooseActorSound(actor, 6),
            8 | 9 => sound = self.i16(self.i32(data::actorSounds + 24) + 4) as i32,
            11 => sound = 42,
            10 | 13 | 17 | 18 | 19 | 20 | 21 | 22 => {}
            _ => {}
        }
        if sound != -1 {
            self.playSoundAtActor((sound as u16) as u32, actor);
        }
    }
    pub(crate) fn applyAilment(
        &self,
        actor: i32,
        duration: i16,
        delay: i16,
        type_: u8,
        mut source: i32,
    ) {
        let locals = self.locals(16);
        let point = locals.at(0);
        self.defaultVector(point);
        self.put_i16(
            actor + field::Actor_afflictionTimer,
            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                (((((duration as i32) + 2) * 60) / 2) * 50) / 60
            } else {
                (((duration as i32) + 2) * 60) / 2
            }) as i16,
        );
        self.put_i16(
            actor + field::Actor_ailmentDelay,
            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                (((delay as i32) / 2) * 50) / 60
            } else {
                (delay as i32) / 2
            }) as i16,
        );
        if !(((self.u8(actor + field::Actor_ailments) as i32) & (type_ as i32)) != 0) {
            self.jointPosition(point, actor + field::Actor_model, 11);
            self.createEffect(
                56,
                point,
                (actor + field::Actor_model) + field::ActorModel_rotation,
                actor,
                0,
            );
        }
        {
            let place = actor + field::Actor_ailments;
            self.put_u8(place, ((self.u8(place) as i32) | (type_ as i32)) as u8);
        };
        source = if self.isPlayer(actor) != 0 { 0 } else { source };
        self.put_i32(actor + field::Actor_afflictionSource, source);
        if self.isLocalPlayer(actor) != 0 {
            {
                let place = ((data::playerHud + field::PlayerHud_players)
                    + (self.i16(actor + field::Actor_slot) as i32) * 28)
                    + field::PlayerHealth_flags;
                self.put_u32(place, self.u32(place) & ((!16) as u32));
            };
            {
                let place = ((data::playerHud + field::PlayerHud_players)
                    + (self.i16(actor + field::Actor_slot) as i32) * 28)
                    + field::PlayerHealth_flags;
                self.put_u32(place, self.u32(place) | 32);
            };
        }
    }
}
