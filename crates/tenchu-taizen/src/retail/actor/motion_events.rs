use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn shakeFromMotion(&self, actor: i32, event: i32) {
        self.shakeCameraAt(
            ((self.i16((event + field::MotionEvent_values) + 0) as i32) as f32) / 100.0f32,
            ((self.i16((event + field::MotionEvent_values) + 2) as i32) as f32) / 100.0f32,
            ((self.i16((event + field::MotionEvent_values) + 4) as i32) as f32) / 100.0f32,
            actor + field::Actor_position,
            self.i16((event + field::MotionEvent_values) + 6) as i32,
        );
    }
    pub(crate) fn advanceMotionTrack(&self, actor: i32) -> i32 {
        let locals = self.locals(160);
        let mut event: i32 = 0;
        let mut size: i32 = 0;
        let mut flags: u32 = 0;
        let position = locals.at(0);
        let rotation = locals.at(16);
        let mut localCue: i32 = 0;
        let direction = locals.at(32);
        let shot = locals.at(48);
        let position2 = locals.at(144);
        let mut point: i32 = 0;
        event = self.i32((actor + field::Actor_track) + field::MotionTrack_next);
        if !(self.i32((actor + field::Actor_track) + field::MotionTrack_masks) != 0) {
            return 0;
        }
        if self.i32((actor + field::Actor_model) + field::ActorModel_frame) < 0 {
            return 0;
        }
        if (self.i16(event + field::MotionEvent_frame) as i32) == -1 {
            if (self.motionEnded(actor) != 0)
                && !((self.u32((actor + field::Actor_model) + field::ActorModel_flags) & 1) != 0)
            {
                self.put_i32(
                    (actor + field::Actor_track) + field::MotionTrack_next,
                    self.i32((actor + field::Actor_track) + field::MotionTrack_masks) + 32,
                );
            } else {
                return 0;
            }
        }
        'cycle1: while ((self.i16(event + field::MotionEvent_frame) as i32)
            <= self.i32((actor + field::Actor_model) + field::ActorModel_frame))
            && ((self.i16(event + field::MotionEvent_frame) as i32)
                >= (self.i32((actor + field::Actor_model) + field::ActorModel_frame) - 1))
        {
            let mut choice2 = self.u16(event + field::MotionEvent_type) as i32;
            'cases2: loop {
                match choice2 {
                    0 => {
                        size = 12;
                        {
                            let place = actor + field::Actor_motionEvents;
                            self.put_i8(
                                place,
                                ((self.i8(place) as i32)
                                    | ((self.i16((event + field::MotionEvent_values) + 4) as i8)
                                        as i32)) as i8,
                            );
                        };
                        {
                            let place = actor + field::Actor_motionEvents;
                            self.put_i8(
                                place,
                                ((self.i8(place) as i32)
                                    & (((!(self.i8((event + field::MotionEvent_bytes) + 6) as i32))
                                        as i8) as i32)) as i8,
                            );
                        };
                        break 'cases2;
                    }
                    1 => {
                        size = 36;
                        flags = (((self
                            .i8((event + field::MotionEvent_hit) + field::MotionEvent_low)
                            as i32)
                            | (self.i8((event + field::MotionEvent_hit) + field::MotionEvent_high)
                                as i32)
                                .wrapping_shl(6)) as u32)
                            | self
                                .u32((event + field::MotionEvent_hit) + field::MotionEvent_flags)
                                .wrapping_shl(12);
                        self.setupWeaponHit(
                            actor,
                            self.i16((event + field::MotionEvent_hit) + field::MotionEvent_hand)
                                as i32,
                            self.i16((event + field::MotionEvent_hit) + field::MotionEvent_shape)
                                as i32,
                            self.i16((event + field::MotionEvent_hit) + field::MotionEvent_start),
                            self.i16((event + field::MotionEvent_hit) + field::MotionEvent_end),
                            self.i16((event + field::MotionEvent_hit) + field::MotionEvent_radius)
                                as f32,
                            self.i16((event + field::MotionEvent_hit) + field::MotionEvent_length)
                                as f32,
                            self.i16((event + field::MotionEvent_hit) + field::MotionEvent_x)
                                as f32,
                            self.i16((event + field::MotionEvent_hit) + field::MotionEvent_y)
                                as f32,
                            self.i16((event + field::MotionEvent_hit) + field::MotionEvent_z)
                                as f32,
                            flags,
                            self.player_power(
                                actor,
                                self.i16(
                                    (event + field::MotionEvent_hit) + field::MotionEvent_power,
                                ),
                            ) as f32,
                            self.i16(
                                (event + field::MotionEvent_hit) + field::MotionEvent_guardPower,
                            ),
                        );
                        break 'cases2;
                        choice2 = 2;
                        continue 'cases2;
                    }
                    2 => {
                        size = 12;
                        self.clearWeaponHit(actor, self.i32((event + field::MotionEvent_args) + 4));
                        break 'cases2;
                    }
                    3 => {
                        size = 8;
                        if (self.i16((event + 4) + field::MotionEvent_enabled) as i32) == 1 {
                            self.drawWeapon(actor);
                        } else {
                            self.sheatheWeapon(actor);
                        }
                        break 'cases2;
                    }
                    4 => {
                        size = 8;
                        if (self.i16((event + 4) + field::MotionEvent_enabled) as i32) == 1 {
                            self.startWeaponEffect(
                                actor,
                                self.i16((event + 4) + field::MotionEvent_side) as i32,
                            );
                        } else {
                            self.clearWeaponEffect(
                                actor,
                                self.i16((event + 4) + field::MotionEvent_side) as i32,
                            );
                        }
                        break 'cases2;
                    }
                    5 => {
                        size = 8;
                        self.playProfileSound(
                            actor,
                            (self.i32((event + field::MotionEvent_args) + 0) as u32) as i32,
                        );
                        break 'cases2;
                    }
                    6 => {
                        size = 8;
                        self.playTerrainSound(
                            actor,
                            self.i32((event + field::MotionEvent_args) + 0),
                        );
                        break 'cases2;
                    }
                    7 => {
                        size = 8;
                        self.playSoundAtActor(
                            (self.chooseActorSound(
                                actor,
                                self.i32((event + field::MotionEvent_args) + 0),
                            ) as u16) as u32,
                            actor,
                        );
                        break 'cases2;
                    }
                    8 => {
                        size = 8;
                        self.unlinkActors(actor);
                        break 'cases2;
                    }
                    9 => {
                        size = 8;
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_parts;
                            self.put_u32(
                                place,
                                self.u32(place)
                                    | (self.i32((event + field::MotionEvent_args) + 0) as u32),
                            );
                        };
                        break 'cases2;
                    }
                    10 => {
                        size = 8;
                        {
                            let place = (actor + field::Actor_model) + field::ActorModel_parts;
                            self.put_u32(
                                place,
                                self.u32(place) & !self.u32(event + field::MotionEvent_parts),
                            );
                        };
                        break 'cases2;
                    }
                    11 => {
                        size = 8;
                        self.damageGrabVictim(
                            actor,
                            self.i32((event + field::MotionEvent_args) + 0) as f32,
                        );
                        break 'cases2;
                    }
                    12 => {
                        size = 8;
                        self.spawnMotionEffect(actor, event);
                        break 'cases2;
                    }
                    13 => {
                        size = 16;
                        self.startSlide(
                            actor,
                            (self.i32((event + field::MotionEvent_args) + 4) as f32) / 1000.0f32,
                            (self.i32((event + field::MotionEvent_args) + 8) as f32) / 1000.0f32,
                            0.0f32,
                        );
                        break 'cases2;
                    }
                    42 => {
                        size = 20;
                        self.startSlide(
                            actor,
                            (self.i32((event + field::MotionEvent_args) + 8) as f32) / 1000.0f32,
                            (self.i32((event + field::MotionEvent_args) + 12) as f32) / 1000.0f32,
                            self.f32(
                                data::motionDirections
                                    + self.i32((event + field::MotionEvent_args) + 4) * 4,
                            ),
                        );
                        break 'cases2;
                    }
                    14 => {
                        size = 8;
                        self.stopSlide(actor);
                        break 'cases2;
                    }
                    15 => {
                        size = 8;
                        self.zeroVector(rotation);
                        self.jointPosition(
                            position,
                            actor + field::Actor_model,
                            self.i16((event + field::MotionEvent_values) + 0) as i32,
                        );
                        self.put_f32(
                            rotation + field::Vec4_y,
                            self.wrapAngle(
                                self.f32((actor + field::Actor_collisionRotation) + field::Vec4_y)
                                    + self.f32(
                                        data::motionDirections
                                            + (self.i8((event + field::MotionEvent_bytes) + 2)
                                                as i32)
                                                * 4,
                                    ),
                            ),
                        );
                        if (self.i8((event + field::MotionEvent_bytes) + 3) as i32) == 36 {
                            self.createEffect(36, position, rotation, actor, 0);
                        } else {
                            self.createEffect(35, position, 0, actor, 0);
                        }
                        if self.i8(data::profileData + field::SaveProfile_bloodEffects) != 0 {
                            self.playSoundAtActor(
                                ((if self.i8((event + field::MotionEvent_bytes) + 3) != 0 {
                                    45
                                } else {
                                    46
                                }) as u16) as u32,
                                actor,
                            );
                        }
                        break 'cases2;
                        choice2 = 16;
                        continue 'cases2;
                    }
                    16 => {
                        size = 8;
                        self.playProfileSoundMode(
                            actor,
                            self.i16((event + field::MotionEvent_values) + 0) as i32,
                            self.i16((event + field::MotionEvent_values) + 2) as i32,
                        );
                        break 'cases2;
                    }
                    17 => {
                        size = 8;
                        self.playSoundAtActor(
                            (self.i16(
                                self.i32(
                                    data::actorSounds
                                        + (self.i16((event + field::MotionEvent_values) + 0)
                                            as i32)
                                            * 4,
                                ) + (self.i16((event + field::MotionEvent_values) + 2) as i32) * 2,
                            ) as u16) as u32,
                            actor,
                        );
                        break 'cases2;
                    }
                    18 => {
                        size = 12;
                        self.shakeFromMotion(actor, event);
                        break 'cases2;
                    }
                    19 => {
                        size = 12;
                        if self.isLocalPlayer(actor) != 0 {
                            localCue = event;
                        }
                        break 'cases2;
                    }
                    47 => {
                        size = 12;
                        break 'cases2;
                    }
                    20 => {
                        size = 16;
                        self.spawnQuickHits(
                            actor,
                            self.i32((event + field::MotionEvent_args) + 0) as f32,
                            self.i32((event + field::MotionEvent_args) + 4) as f32,
                            self.i16((event + field::MotionEvent_values) + 8) as i32,
                        );
                        break 'cases2;
                    }
                    21 => {
                        size = 8;
                        break 'cases2;
                    }
                    22 => {
                        size = 12;
                        self.emitNoise(
                            actor + field::Actor_position,
                            (self.i32((event + field::MotionEvent_args) + 0) as f32)
                                * (self.i32((event + field::MotionEvent_args) + 0) as f32),
                            self.i16((event + field::MotionEvent_values) + 4),
                            self.i16((event + field::MotionEvent_values) + 6) as i32,
                        );
                        break 'cases2;
                    }
                    23 => {
                        size = 8;
                        break 'cases2;
                    }
                    24 => {
                        size = 8;
                        break 'cases2;
                    }
                    25 => {
                        size = 8;
                        break 'cases2;
                    }
                    26 => {
                        size = 12;
                        break 'cases2;
                    }
                    27 => {
                        size = 8;
                        break 'cases2;
                    }
                    28 => {
                        size = 8;
                        break 'cases2;
                    }
                    29 => {
                        size = 8;
                        break 'cases2;
                    }
                    30 => {
                        size = 8;
                        break 'cases2;
                    }
                    31 => {
                        size = 8;
                        break 'cases2;
                    }
                    32 => {
                        size = 8;
                        break 'cases2;
                    }
                    51 => {
                        size = 8;
                        break 'cases2;
                    }
                    33 => {
                        size = 8;
                        break 'cases2;
                    }
                    34 => {
                        size = 8;
                        break 'cases2;
                    }
                    35 => {
                        size = 8;
                        break 'cases2;
                    }
                    36 => {
                        size = 8;
                        break 'cases2;
                    }
                    37 => {
                        size = 8;
                        break 'cases2;
                    }
                    38 => {
                        size = 8;
                        self.put_f32(
                            direction + field::Vec4_x,
                            -self.angleSin(
                                self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                            ),
                        );
                        self.put_f32(
                            direction + field::Vec4_z,
                            -self.angleCos(
                                self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                            ),
                        );
                        self.put_f32(
                            direction + field::Vec4_y,
                            self.put_f32(direction + field::Vec4_w, 0.0f32),
                        );
                        self.jointPosition(
                            shot + field::FlyingHitSpec_position,
                            actor + field::Actor_model,
                            self.i16((event + field::MotionEvent_values) + 2) as i32,
                        );
                        {
                            let place = (shot + field::FlyingHitSpec_position) + field::Vec4_x;
                            self.put_f32(
                                place,
                                self.f32(place) + (60.0f32 * self.f32(direction + field::Vec4_x)),
                            );
                        };
                        {
                            let place = (shot + field::FlyingHitSpec_position) + field::Vec4_z;
                            self.put_f32(
                                place,
                                self.f32(place) + (60.0f32 * self.f32(direction + field::Vec4_z)),
                            );
                        };
                        self.memcpy(
                            shot + field::FlyingHitSpec_rotation,
                            actor + field::Actor_rotation,
                            16,
                        );
                        self.defaultVector(shot + field::FlyingHitSpec_velocity);
                        self.put_i32(shot + field::FlyingHitSpec_owner, actor);
                        self.put_u32(shot + field::FlyingHitSpec_flags, 0x22140);
                        self.put_f32(shot + field::FlyingHitSpec_power, 0.0f32);
                        self.put_f32(shot + field::FlyingHitSpec_radius, 60.0f32);
                        self.put_f32(shot + field::FlyingHitSpec_offset, 0.0f32);
                        self.put_i16(shot + field::FlyingHitSpec_priority, 0x59d9);
                        self.put_i32(shot + field::FlyingHitSpec_id, 0x278d);
                        self.put_i32(shot + field::FlyingHitSpec_initialEffect, 99);
                        self.put_i32(shot + field::FlyingHitSpec_trailEffect, -1);
                        self.put_i32(shot + field::FlyingHitSpec_delay, 0);
                        self.put_i32(shot + field::FlyingHitSpec_lifetime, 12);
                        self.spawnFlyingHit(shot);
                        break 'cases2;
                        choice2 = 39;
                        continue 'cases2;
                    }
                    39 => {
                        size = 8;
                        break 'cases2;
                    }
                    40 => {
                        size = 8;
                        self.sheatheForAction(actor);
                        break 'cases2;
                    }
                    41 => {
                        size = 8;
                        self.changeActionParts(
                            actor,
                            self.i8((event + field::MotionEvent_bytes) + 0) as i32,
                            self.i8((event + field::MotionEvent_bytes) + 2) as i32,
                        );
                        break 'cases2;
                    }
                    43 => {
                        size = 8;
                        if self.i16((event + field::MotionEvent_values) + 2) != 0 {
                            {
                                let place = actor + field::Actor_actionFlags;
                                self.put_u64(
                                    place,
                                    self.u64(place)
                                        | (self.u32(
                                            data::motionFlags
                                                + (self.i16((event + field::MotionEvent_values) + 0)
                                                    as i32)
                                                    * 4,
                                        ) as u64),
                                );
                            };
                        } else {
                            {
                                let place = actor + field::Actor_actionFlags;
                                self.put_u64(
                                    place,
                                    self.u64(place)
                                        & ((!self.u32(
                                            data::motionFlags
                                                + (self.i16((event + field::MotionEvent_values) + 0)
                                                    as i32)
                                                    * 4,
                                        )) as u64),
                                );
                            };
                        }
                        break 'cases2;
                    }
                    44 => {
                        size = 8;
                        point = position2;
                        self.storeVector(point, actor + field::Actor_position);
                        {
                            let place = position2 + field::Vec4_x;
                            self.put_f32(
                                place,
                                self.f32(place)
                                    - (70.0f32
                                        * self.angleSin(
                                            self.f32(
                                                (actor + field::Actor_rotation) + field::Vec4_y,
                                            ),
                                        )),
                            );
                        };
                        {
                            let place = position2 + field::Vec4_z;
                            self.put_f32(
                                place,
                                self.f32(place)
                                    - (70.0f32
                                        * self.angleCos(
                                            self.f32(
                                                (actor + field::Actor_rotation) + field::Vec4_y,
                                            ),
                                        )),
                            );
                        };
                        self.createEffect(
                            47,
                            position2,
                            (actor + field::Actor_model) + field::ActorModel_rotation,
                            0,
                            0,
                        );
                        break 'cases2;
                        choice2 = 45;
                        continue 'cases2;
                    }
                    45 => {
                        size = 8;
                        self.createEffect(
                            46,
                            0,
                            0,
                            actor,
                            self.i32((event + field::MotionEvent_args) + 0),
                        );
                        break 'cases2;
                    }
                    46 => {
                        size = 8;
                        break 'cases2;
                    }
                    48 => {
                        size = 8;
                        self.createEffect(95, 0, 0, actor, 0);
                        break 'cases2;
                    }
                    49 => {
                        size = 8;
                        self.put_i8(
                            actor + field::Actor_combatState,
                            self.i8((event + field::MotionEvent_bytes) + 0),
                        );
                        break 'cases2;
                    }
                    50 => {
                        size = 12;
                        if self.isLocalPlayer(actor) != 0 {
                            self.shakeFromMotion(actor, event);
                        }
                        break 'cases2;
                    }
                    52 => {
                        size = 12;
                        self.motionCue(
                            actor,
                            self.i16((event + field::MotionEvent_values) + 0),
                            self.i16((event + field::MotionEvent_values) + 2),
                            self.i16((event + field::MotionEvent_values) + 4) as i32,
                        );
                        break 'cases2;
                    }
                    _ => {
                        return 0;
                    }
                }
                break;
            }
            self.put_i32(
                (actor + field::Actor_track) + field::MotionTrack_next,
                self.i32((actor + field::Actor_track) + field::MotionTrack_next) + size,
            );
            event = self.i32((actor + field::Actor_track) + field::MotionTrack_next);
        }
        1
    }
    pub(crate) fn spawnMotionEffect(&self, actor: i32, event: i32) {
        let locals = self.locals(16);
        let position = locals.at(0);
        let mut terrain: i32 = 0;
        if self.f32((actor + field::Actor_model) + field::ActorModel_distanceSquared)
            < (1300.0f32 * 1300.0f32)
        {
            terrain = self.actorTerrainType(actor) as i32;
            if self.isPlayer(actor) != 1 {
                return;
            }
            match self.i16((event + field::MotionEvent_values) + 0) as i32 {
                0 | 10 | 20 => match terrain {
                    2 | 5 => {
                        self.jointPosition(
                            position,
                            actor + field::Actor_model,
                            self.i16((event + field::MotionEvent_values) + 2) as i32,
                        );
                        self.createEffect(13, position, 0, 0, 0);
                    }
                    13 | 15 => {
                        self.jointPosition(
                            position,
                            actor + field::Actor_model,
                            self.i16((event + field::MotionEvent_values) + 2) as i32,
                        );
                        self.createEffect(18, position, 0, 0, 0);
                    }
                    _ => {}
                },
                1 | 11 | 21 => match terrain {
                    2 | 5 => {
                        self.jointPosition(
                            position,
                            actor + field::Actor_model,
                            self.i16((event + field::MotionEvent_values) + 2) as i32,
                        );
                        self.createEffect(14, position, 0, 0, 0);
                    }
                    13 | 15 => {
                        self.jointPosition(
                            position,
                            actor + field::Actor_model,
                            self.i16((event + field::MotionEvent_values) + 2) as i32,
                        );
                        self.createEffect(19, position, 0, 0, 0);
                        self.createEffect(23, position, 0, 0, 0);
                    }
                    _ => {}
                },
                3 | 13 | 23 => match terrain {
                    2 | 5 => {
                        self.jointPosition(
                            position,
                            actor + field::Actor_model,
                            self.i16((event + field::MotionEvent_values) + 2) as i32,
                        );
                        self.createEffect(15, position, 0, 0, 0);
                    }
                    13 | 15 => {
                        self.jointPosition(
                            position,
                            actor + field::Actor_model,
                            self.i16((event + field::MotionEvent_values) + 2) as i32,
                        );
                        self.createEffect(20, position, 0, 0, 0);
                        self.createEffect(24, position, 0, 0, 0);
                        self.createEffect(30, position, 0, 0, 0);
                    }
                    _ => {}
                },
                4 | 14 | 24 | 5 | 15 | 25 => match terrain {
                    2 | 5 => {
                        self.jointPosition(
                            position,
                            actor + field::Actor_model,
                            self.i16((event + field::MotionEvent_values) + 2) as i32,
                        );
                        self.createEffect(16, position, 0, 0, 0);
                    }
                    13 | 15 => {
                        self.jointPosition(
                            position,
                            actor + field::Actor_model,
                            self.i16((event + field::MotionEvent_values) + 2) as i32,
                        );
                        self.createEffect(21, position, 0, 0, 0);
                        self.createEffect(24, position, 0, 0, 0);
                        self.createEffect(31, position, 0, 0, 0);
                    }
                    _ => {}
                },
                30 | 31 | 32 => match terrain {
                    2 | 5 => {
                        self.jointPosition(
                            position,
                            actor + field::Actor_model,
                            self.i16((event + field::MotionEvent_values) + 2) as i32,
                        );
                        self.createEffect(17, position, 0, 0, 0);
                        self.createEffect(28, 0, 0, actor, 0);
                    }
                    13 | 15 => {
                        self.jointPosition(
                            position,
                            actor + field::Actor_model,
                            self.i16((event + field::MotionEvent_values) + 2) as i32,
                        );
                        self.createEffect(22, position, 0, 0, 0);
                        self.createEffect(23, position, 0, 0, 0);
                        self.createEffect(29, 0, 0, actor, 0);
                    }
                    _ => {}
                },
                7 | 17 | 27 | 8 | 18 | 28 => match terrain {
                    2 | 5 => {
                        self.jointPosition(
                            position,
                            actor + field::Actor_model,
                            self.i16((event + field::MotionEvent_values) + 2) as i32,
                        );
                        self.createEffect(26, position, 0, 0, 0);
                    }
                    _ => {}
                },
                9 | 19 | 29 => match terrain {
                    13 | 15 => {
                        self.jointPosition(
                            position,
                            actor + field::Actor_model,
                            self.i16((event + field::MotionEvent_values) + 2) as i32,
                        );
                        self.createEffect(23, position, 0, 0, 0);
                    }
                    _ => {}
                },
                6 | 16 | 26 => match terrain {
                    15 => {
                        self.jointPosition(
                            position,
                            actor + field::Actor_model,
                            self.i16((event + field::MotionEvent_values) + 2) as i32,
                        );
                        self.createEffect(25, position, 0, actor, 0);
                    }
                    _ => {}
                },
                34 => match terrain {
                    15 => {
                        self.jointPosition(
                            position,
                            actor + field::Actor_model,
                            self.i16((event + field::MotionEvent_values) + 2) as i32,
                        );
                        self.createEffect(32, position, 0, 0, 0);
                    }
                    _ => {}
                },
                33 => {
                    self.jointPosition(
                        position,
                        actor + field::Actor_model,
                        self.i16((event + field::MotionEvent_values) + 2) as i32,
                    );
                    self.createEffect(33, position, 0, 0, 0);
                }
                _ => {}
            }
        }
    }
}
