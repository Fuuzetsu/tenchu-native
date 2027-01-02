use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn reserveDecal(&self) -> i32 {
        if !(self.i32(data::effectManager) != 0) {
            return 0;
        }
        if self.i32(
            (self.i32(data::effectManager) + field::EffectManager_cooldown)
                + self.i32(self.i32(data::effectManager) + field::EffectManager_nextSlot) * 4,
        ) != 0
        {
            return 0;
        }
        self.put_i32(
            (self.i32(data::effectManager) + field::EffectManager_cooldown)
                + self.i32(self.i32(data::effectManager) + field::EffectManager_nextSlot) * 4,
            self.i16((data::effectTypes + 10304) + field::EffectType_maxLife) as i32,
        );
        {
            let place = self.i32(data::effectManager) + field::EffectManager_nextSlot;
            self.put_i32(place, self.i32(place).wrapping_add(1));
        };
        {
            let place = self.i32(data::effectManager) + field::EffectManager_nextSlot;
            self.put_i32(place, self.i32(place) % 8);
        };
        1
    }
    pub(crate) fn createEffect(
        &self,
        id: i32,
        position: i32,
        rotation: i32,
        owner: i32,
        joint: i32,
    ) -> i32 {
        let locals = self.locals(352);
        let point = locals.at(0);
        let angles = locals.at(16);
        let mut i: i32 = 0;
        let mut k: i32 = 0;
        let mut effect: i32 = 0;
        let mut mode: i8 = 0;
        let origin = locals.at(32);
        let mut box_: i32 = 0;
        let mut preset: i32 = 0;
        let mut result: i32 = 0;
        let mut source: i32 = 0;
        let mut result2: i32 = 0;
        let mut source2: i32 = 0;
        let mut preset2: i32 = 0;
        let offset = locals.at(48);
        let rotation2 = locals.at(64);
        let mut result3: i32 = 0;
        let mut first: i32 = 0;
        let mut second: i32 = 0;
        let mut preset3: i32 = 0;
        let offset2 = locals.at(128);
        let rotation3 = locals.at(144);
        let mut result4: i32 = 0;
        let mut first2: i32 = 0;
        let mut second2: i32 = 0;
        let mut preset4: i32 = 0;
        let offset3 = locals.at(208);
        let rotation4 = locals.at(224);
        let mut result5: i32 = 0;
        let mut first3: i32 = 0;
        let mut second3: i32 = 0;
        let joints = locals.at(288);
        let mut preset5: i32 = 0;
        let offset4 = locals.at(320);
        let mut result6: i32 = 0;
        let mut source3: i32 = 0;
        let mut result7: i32 = 0;
        let mut source4: i32 = 0;
        let mut result8: i32 = 0;
        let mut first4: i32 = 0;
        let mut second4: i32 = 0;
        let mut result9: i32 = 0;
        let mut source5: i32 = 0;
        let mut result10: i32 = 0;
        let mut first5: i32 = 0;
        let mut second5: i32 = 0;
        let mut preset6: i32 = 0;
        let offset5 = locals.at(336);
        let mut result11: i32 = 0;
        let mut source6: i32 = 0;
        let mut result12: i32 = 0;
        let mut source7: i32 = 0;
        let mut result13: i32 = 0;
        let mut first6: i32 = 0;
        let mut second6: i32 = 0;
        let mut result14: i32 = 0;
        let mut source8: i32 = 0;
        let mut result15: i32 = 0;
        let mut first7: i32 = 0;
        let mut second7: i32 = 0;
        let mut preset7: i32 = 0;
        effect = 0;
        mode = self.i8(data::currentStage + field::MissionStage_mapMode);
        if position != 0 {
            self.put_f32(point + field::Vec4_x, self.f32(position + field::Vec4_x));
            self.put_f32(point + field::Vec4_y, -self.f32(position + field::Vec4_y));
            self.put_f32(point + field::Vec4_z, -self.f32(position + field::Vec4_z));
            self.put_f32(point + field::Vec4_w, 1.0f32);
        }
        if rotation != 0 {
            self.put_f32(angles + field::Vec4_x, self.f32(rotation + field::Vec4_x));
            self.put_f32(angles + field::Vec4_y, -self.f32(rotation + field::Vec4_y));
            self.put_f32(angles + field::Vec4_z, -self.f32(rotation + field::Vec4_z));
            self.put_f32(angles + field::Vec4_w, 1.0f32);
        }
        let mut choice1 = id;
        'cases1: loop {
            match choice1 {
                0 => {
                    break 'cases1;
                }
                1 => {
                    effect = self.spawnEffect(id, 1, point, angles, owner, 1, joint, 0);
                    break 'cases1;
                }
                2 => {
                    effect = self.spawnEffect(id, 1, point, angles, owner, 2, joint, 0);
                    break 'cases1;
                }
                3 => {
                    effect = self.spawnEffect(id, 1, point, angles, owner, 3, joint, 0);
                    break 'cases1;
                }
                4 => {
                    effect = self.spawnEffect(id, 2, point, 0, owner, 0, joint, 0);
                    break 'cases1;
                }
                5 => {
                    effect = self.spawnEffect(id, 3, point, 0, owner, 0, joint, 0);
                    break 'cases1;
                }
                6 => {
                    effect = self.spawnEffect(id, 4, point, 0, owner, 0, joint, 0);
                    break 'cases1;
                }
                7 => {
                    effect = self.spawnEffect(id, 12, point, 0, owner, 0, joint, 0);
                    break 'cases1;
                }
                8 => {
                    effect = self.spawnEffect(id, 9, point, 0, owner, 0, joint, 0);
                    break 'cases1;
                }
                9 => {
                    effect = self.spawnEffect(id, 11, point, 0, owner, 0, joint, 0);
                    break 'cases1;
                }
                10 => {
                    effect = self.spawnEffect(id, 13, point, 0, owner, 0, joint, 0);
                    break 'cases1;
                }
                13 => {
                    effect = self.spawnEffect(id, 20, point, 0, owner, 0, joint, 0);
                    break 'cases1;
                }
                14 => {
                    self.spawnEffect(id, 21, point, 0, owner, 0, joint, 0);
                    if (mode as i32) == 4 {
                        effect = self.spawnEffect(id, 26, point, 0, owner, 0, joint, 0);
                    } else {
                        effect = self.spawnEffect(id, 25, point, 0, owner, 0, joint, 0)
                    }
                    break 'cases1;
                }
                15 => {
                    self.spawnEffect(id, 23, point, 0, owner, 0, joint, 0);
                    if (mode as i32) == 4 {
                        effect = self.spawnEffect(id, 26, point, 0, owner, 0, joint, 0);
                    } else {
                        effect = self.spawnEffect(id, 28, point, 0, owner, 0, joint, 0)
                    }
                    break 'cases1;
                }
                16 => {
                    self.spawnEffect(id, 24, point, 0, owner, 0, joint, 0);
                    if (mode as i32) == 4 {
                        effect = self.spawnEffect(id, 26, point, 0, owner, 0, joint, 0);
                    } else {
                        effect = self.spawnEffect(id, 28, point, 0, owner, 0, joint, 0)
                    }
                    break 'cases1;
                }
                17 => {
                    self.spawnEffect(id, 22, point, 0, owner, 0, joint, 0);
                    if (mode as i32) == 4 {
                        effect = self.spawnEffect(id, 26, point, 0, owner, 0, joint, 0);
                    } else {
                        effect = self.spawnEffect(id, 27, point, 0, owner, 0, joint, 0)
                    }
                    break 'cases1;
                }
                18 => {
                    self.put_f32(point + field::Vec4_y, -60.0f32);
                    effect = self.spawnEffect(id, 29, point, 0, owner, 0, joint, 0);
                    break 'cases1;
                }
                19 => {
                    self.put_f32(point + field::Vec4_y, -60.0f32);
                    effect = self.spawnEffect(id, 30, point, 0, owner, 0, joint, 0);
                    break 'cases1;
                }
                20 => {
                    self.put_f32(point + field::Vec4_y, -60.0f32);
                    self.spawnEffect(id, 32, point, 0, owner, 0, joint, 0);
                    effect = self.spawnEffect(id, 34, point, 0, owner, 0, joint, 0);
                    break 'cases1;
                }
                21 => {
                    self.put_f32(point + field::Vec4_y, -60.0f32);
                    self.spawnEffect(id, 33, point, 0, owner, 0, joint, 0);
                    effect = self.spawnEffect(id, 34, point, 0, owner, 0, joint, 0);
                    break 'cases1;
                }
                22 => {
                    self.put_f32(point + field::Vec4_y, -60.0f32);
                    self.spawnEffect(id, 31, point, 0, owner, 0, joint, 0);
                    effect = self.spawnEffect(id, 34, point, 0, owner, 0, joint, 0);
                    break 'cases1;
                }
                23 => {
                    self.put_f32(point + field::Vec4_y, -60.0f32);
                    effect = self.spawnEffect(id, 38, point, 0, owner, 0, joint, 0);
                    break 'cases1;
                }
                24 => {
                    self.put_f32(point + field::Vec4_y, -60.0f32);
                    effect = self.spawnEffect(id, 39, point, 0, owner, 0, joint, 0);
                    break 'cases1;
                }
                25 => {
                    self.put_f32(point + field::Vec4_y, -60.0f32);
                    effect = self.spawnEffect(id, 40, point, 0, owner, 1, 0, 0);
                    break 'cases1;
                }
                26 => {
                    effect = self.spawnEffect(id, 20, point, 0, owner, 0, joint, 0);
                    break 'cases1;
                }
                29 => {
                    self.spawnEffect(id, 42, 0, 0, owner, 1, 2, 0);
                    self.spawnEffect(id, 42, 0, 0, owner, 1, 3, 0);
                    self.spawnEffect(id, 42, 0, 0, owner, 1, 15, 0);
                    effect = self.spawnEffect(id, 42, 0, 0, owner, 1, 19, 0);
                    break 'cases1;
                }
                30 => {
                    effect = self.spawnEffect(id, 35, point, 0, owner, 0, joint, 0);
                    break 'cases1;
                }
                31 => {
                    effect = self.spawnEffect(id, 36, point, 0, owner, 0, joint, 0);
                    break 'cases1;
                }
                32 => {
                    effect = self.spawnEffect(id, 37, point, 0, owner, 0, joint, 0);
                    break 'cases1;
                }
                33 => {
                    self.spawnEffect(id, 43, point, 0, owner, 0, joint, 0);
                    effect = self.spawnEffect(id, 44, point, 0, owner, 0, joint, 0);
                    break 'cases1;
                }
                34 => {
                    self.display
                        .contacts
                        .borrow_mut()
                        .push((34, self.vec3(point)));
                    if self.i8(data::profileData + field::SaveProfile_bloodEffects) != 0 {
                        {
                            let place = position + field::Vec4_y;
                            self.put_f32(place, self.f32(place) - 50.0f32);
                        };
                        self.put_f32(
                            point + field::Vec4_y,
                            1.5f32 - self.terrainHeight(position, 0, 0xfffffff, 0),
                        );
                        effect = self.spawnEffect(id, 45, point, 0, 0, 0, joint, 0x4e20);
                    }
                    break 'cases1;
                }
                35 => {
                    self.display
                        .contacts
                        .borrow_mut()
                        .push((35, self.vec3(point)));
                    if self.i8(data::profileData + field::SaveProfile_bloodEffects) != 0 {
                        self.spawnEffect(id, 46, point, 0, owner, 1, 20, 0);
                        effect = self.spawnEffect(id, 48, point, 0, owner, 1, 20, 0);
                        if self.isLocalPlayer(owner) != 1 {
                            effect = self.spawnEffect(id, 50, point, 0, owner, 1, 20, 0);
                        }
                        if self.reserveDecal() != 0 {
                            {
                                let place = position + field::Vec4_y;
                                self.put_f32(place, self.f32(place) - 50.0f32);
                            };
                            self.put_f32(
                                point + field::Vec4_y,
                                1.5f32 - self.terrainHeight(position, 0, 0xfffffff, 0),
                            );
                            effect = self.spawnEffect(id, 56, point, 0, owner, 0, joint, 0x4e20);
                        }
                    }
                    break 'cases1;
                }
                36 => {
                    self.display
                        .contacts
                        .borrow_mut()
                        .push((36, self.vec3(point)));
                    if self.i8(data::profileData + field::SaveProfile_bloodEffects) != 0 {
                        self.spawnEffect(id, 52, point, 0, owner, 1, 8, 0);
                        effect = self.spawnEffect(id, 54, point, 0, owner, 1, 8, 0);
                    }
                    break 'cases1;
                }
                38 => {
                    self.display
                        .contacts
                        .borrow_mut()
                        .push((38, self.vec3(point)));
                    self.spawnEffect(id, 58, point, angles, 0, 0, joint, 0);
                    self.spawnEffect(id, 59, point, angles, 0, 0, joint, 0);
                    break 'cases1;
                }
                39 | 40 => {
                    self.spawnEffect(id, 61, point, angles, 0, 0, joint, 0);
                    self.spawnEffect(id, 62, point, angles, 0, 0, joint, 0);
                    break 'cases1;
                }
                41 => {
                    self.igniteModel(owner + field::Actor_model);
                    break 'cases1;
                }
                42 => {
                    self.spawnEffect(id, 67, point, angles, 0, 0, joint, 0);
                    break 'cases1;
                }
                43 => {
                    self.spawnEffect(id, 69, point, angles, 0, 0, joint, 0);
                    self.spawnEffect(id, 70, point, angles, 0, 0, joint, 0);
                    self.spawnEffect(id, 68, point, angles, 0, 0, joint, 0);
                    break 'cases1;
                }
                44 => {
                    self.spawnEffect(id, 71, point, angles, 0, 0, joint, 0);
                    break 'cases1;
                }
                45 => {
                    self.spawnEffect(id, 73, point, angles, 0, 0, joint, 0);
                    break 'cases1;
                }
                46 => {
                    self.spawnEffect(id, 74, 0, 0, owner, 1, joint, 0);
                    self.spawnEffect(id, 75, 0, 0, owner, 1, joint, 0);
                    break 'cases1;
                }
                47 => {
                    self.spawnEffect(id, 76, point, angles, 0, 0, joint, 0);
                    self.spawnEffect(id, 77, point, angles, 0, 0, joint, 0);
                    break 'cases1;
                }
                48 | 49 | 50 | 51 | 52 => {
                    self.spawnEffect(id, 63, point, 0, 0, 0, joint, 0);
                    self.spawnEffect(id, 64, point, 0, 0, 0, joint, 0);
                    self.spawnEffect(id, 65, point, 0, 0, 0, joint, 0);
                    self.spawnEffect(id, 66, point, 0, 0, 0, joint, 0);
                    break 'cases1;
                }
                53 | 97 => {
                    effect = self.spawnEffect(id, 78, 0, 0, owner, 2, joint, 0);
                    if effect != 0 {
                        preset = data::effectTypes + 14352;
                        box_ = self.i32(effect + field::Effect_owner);
                        'cycle2: loop {
                            result = origin;
                            source = (box_ + 80) + field::Hitbox_position;
                            self.storeVector(result, source);
                            if !(0 != 0) {
                                break 'cycle2;
                            }
                        }
                        self.put_f32(origin + field::Vec4_y, -self.f32(origin + field::Vec4_y));
                        self.put_f32(origin + field::Vec4_z, -self.f32(origin + field::Vec4_z));
                        i = 0;
                        'cycle3: while i < (self.u8(preset + field::EffectType_count) as i32) {
                            'cycle4: loop {
                                result2 = ((effect + field::Effect_particles) + i * 128)
                                    + field::Particle_position;
                                source2 = origin;
                                self.storeVector(result2, source2);
                                if !(0 != 0) {
                                    break 'cycle4;
                                }
                            }
                            i = i.wrapping_add(1);
                        }
                    }
                    break 'cases1;
                }
                54 => {
                    self.defaultMatrix(rotation2);
                    self.rotateMatrix(rotation2, rotation2, angles);
                    self.loadTransform(rotation2);
                    i = 0;
                    'cycle5: while i < 7 {
                        self.zeroVector(offset);
                        self.put_f32(
                            offset + field::Vec4_x,
                            20.0f32 + (-40.0f32 * ((i & 1) as f32)),
                        );
                        self.put_f32(offset + field::Vec4_y, 23.0f32 * (i as f32));
                        self.transformInPlace(offset);
                        'cycle6: loop {
                            result3 = offset;
                            first = offset;
                            second = point;
                            self.addXYZ(result3, first, second);
                            if !(0 != 0) {
                                break 'cycle6;
                            }
                        }
                        preset2 = data::effectTypes + 14536;
                        effect = self.spawnEffect(id, 79, offset, 0, 0, 0, 0, 0);
                        if effect != 0 {
                            k = 0;
                            'cycle7: while k < (self.u8(preset2 + field::EffectType_count) as i32) {
                                {
                                    let place = ((effect + field::Effect_particles) + k * 128)
                                        + field::Particle_age;
                                    self.put_i16(
                                        place,
                                        ((self.i16(place) as i32) - ((i as i16) as i32)) as i16,
                                    );
                                };
                                k = k.wrapping_add(1);
                            }
                        }
                        preset2 = data::effectTypes + 14720;
                        effect = self.spawnEffect(id, 80, offset, 0, 0, 0, 0, 0);
                        if effect != 0 {
                            k = 0;
                            'cycle8: while k < (self.u8(preset2 + field::EffectType_count) as i32) {
                                {
                                    let place = ((effect + field::Effect_particles) + k * 128)
                                        + field::Particle_age;
                                    self.put_i16(
                                        place,
                                        ((self.i16(place) as i32) - ((i as i16) as i32)) as i16,
                                    );
                                };
                                k = k.wrapping_add(1);
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                    break 'cases1;
                }
                55 => {
                    self.defaultMatrix(rotation3);
                    self.rotateMatrix(rotation3, rotation3, angles);
                    self.loadTransform(rotation3);
                    i = 0;
                    'cycle9: while i < 7 {
                        self.zeroVector(offset2);
                        self.put_f32(
                            offset2 + field::Vec4_x,
                            20.0f32 + (-40.0f32 * ((i & 1) as f32)),
                        );
                        self.put_f32(offset2 + field::Vec4_y, 23.0f32 * (i as f32));
                        self.transformInPlace(offset2);
                        'cycle10: loop {
                            result4 = offset2;
                            first2 = offset2;
                            second2 = point;
                            self.addXYZ(result4, first2, second2);
                            if !(0 != 0) {
                                break 'cycle10;
                            }
                        }
                        preset3 = data::effectTypes + 14904;
                        effect = self.spawnEffect(id, 81, offset2, 0, 0, 0, 0, 0);
                        if effect != 0 {
                            k = 0;
                            'cycle11: while k < (self.u8(preset3 + field::EffectType_count) as i32)
                            {
                                {
                                    let place = ((effect + field::Effect_particles) + k * 128)
                                        + field::Particle_age;
                                    self.put_i16(
                                        place,
                                        ((self.i16(place) as i32) - ((i as i16) as i32)) as i16,
                                    );
                                };
                                k = k.wrapping_add(1);
                            }
                        }
                        preset3 = data::effectTypes + 15088;
                        effect = self.spawnEffect(id, 82, offset2, 0, 0, 0, 0, 0);
                        if effect != 0 {
                            k = 0;
                            'cycle12: while k < (self.u8(preset3 + field::EffectType_count) as i32)
                            {
                                {
                                    let place = ((effect + field::Effect_particles) + k * 128)
                                        + field::Particle_age;
                                    self.put_i16(
                                        place,
                                        ((self.i16(place) as i32) - ((i as i16) as i32)) as i16,
                                    );
                                };
                                k = k.wrapping_add(1);
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                    break 'cases1;
                }
                56 => {
                    self.spawnEffect(id, 83, 0, 0, owner, 1, 11, 0);
                    break 'cases1;
                }
                57 => {
                    self.defaultMatrix(rotation4);
                    self.rotateMatrix(rotation4, rotation4, angles);
                    self.loadTransform(rotation4);
                    i = 0;
                    'cycle13: while i < 7 {
                        self.zeroVector(offset3);
                        self.put_f32(
                            offset3 + field::Vec4_x,
                            20.0f32 + (-40.0f32 * ((i & 1) as f32)),
                        );
                        self.put_f32(offset3 + field::Vec4_y, 23.0f32 * (i as f32));
                        self.transformInPlace(offset3);
                        'cycle14: loop {
                            result5 = offset3;
                            first3 = offset3;
                            second3 = point;
                            self.addXYZ(result5, first3, second3);
                            if !(0 != 0) {
                                break 'cycle14;
                            }
                        }
                        preset4 = data::effectTypes + 15456;
                        effect = self.spawnEffect(id, 84, offset3, 0, 0, 0, 0, 0);
                        if effect != 0 {
                            k = 0;
                            'cycle15: while k < (self.u8(preset4 + field::EffectType_count) as i32)
                            {
                                {
                                    let place = ((effect + field::Effect_particles) + k * 128)
                                        + field::Particle_age;
                                    self.put_i16(
                                        place,
                                        ((self.i16(place) as i32) - ((i as i16) as i32)) as i16,
                                    );
                                };
                                k = k.wrapping_add(1);
                            }
                        }
                        preset4 = data::effectTypes + 15640;
                        effect = self.spawnEffect(id, 85, offset3, 0, 0, 0, 0, 0);
                        if effect != 0 {
                            k = 0;
                            'cycle16: while k < (self.u8(preset4 + field::EffectType_count) as i32)
                            {
                                {
                                    let place = ((effect + field::Effect_particles) + k * 128)
                                        + field::Particle_age;
                                    self.put_i16(
                                        place,
                                        ((self.i16(place) as i32) - ((i as i16) as i32)) as i16,
                                    );
                                };
                                k = k.wrapping_add(1);
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                    choice1 = 58;
                    continue 'cases1;
                }
                58 => {
                    i = 0;
                    'cycle17: while i < 5 {
                        self.memset(joints, 0, 20);
                        self.put_i32(joints + 0, 10);
                        self.put_i32(joints + 4, 14);
                        self.put_i32(joints + 8, 15);
                        self.put_i32(joints + 12, 18);
                        self.put_i32(joints + 16, 19);
                        self.spawnEffect(id, 86, 0, 0, owner, 1, self.i32(joints + i * 4), 0);
                        self.spawnEffect(id, 87, 0, 0, owner, 1, self.i32(joints + i * 4), 0);
                        i = i.wrapping_add(1);
                    }
                    break 'cases1;
                }
                59 => {
                    self.spawnEffect(id, 88, 0, 0, owner, 2, 0, 0);
                    self.spawnEffect(id, 89, 0, 0, owner, 2, 0, 0);
                    break 'cases1;
                }
                60 => {
                    self.spawnEffect(id, 90, point, 0, 0, 0, 0, 0);
                    break 'cases1;
                }
                61 => {
                    self.spawnEffect(id, 91, point, 0, 0, 0, 0, 0);
                    break 'cases1;
                }
                62 => {
                    self.spawnEffect(id, 92, 0, 0, owner, 2, 0, 0);
                    break 'cases1;
                }
                63 | 64 | 65 => {
                    self.spawnEffect(id, 119, point, 0, 0, 0, 0, 0x4e20);
                    self.spawnEffect(id, 120, point, 0, 0, 0, 0, 0);
                    self.spawnEffect(id, 121, point, 0, 0, 0, 0, 0x4e20);
                    i = 0;
                    'cycle18: while i < 4 {
                        self.spawnEffect(id, 122, point, 0, 0, 0, 0, 0);
                        i = i.wrapping_add(1);
                    }
                    self.spawnEffect(id, 123, point, 0, 0, 0, 0, 0x4e20);
                    self.spawnEffect(id, 124, point, 0, 0, 0, 0, 0);
                    self.spawnEffect(id, 125, point, 0, 0, 0, 0, 0);
                    i = 0;
                    'cycle19: while i < 5 {
                        self.spawnEffect(id, 126, point, 0, 0, 0, 0, 0);
                        i = i.wrapping_add(1);
                    }
                    self.spawnEffect(id, 127, point, 0, 0, 0, 0, 0x4e20);
                    break 'cases1;
                }
                66 => {
                    i = 0;
                    'cycle20: while i < 3 {
                        self.spawnEffect(id, 128, point, 0, 0, 0, 0, 0);
                        i = i.wrapping_add(1);
                    }
                    i = 0;
                    'cycle21: while i < 3 {
                        self.spawnEffect(id, 129, point, 0, 0, 0, 0, 0);
                        i = i.wrapping_add(1);
                    }
                    i = 0;
                    'cycle22: while i < 4 {
                        self.spawnEffect(id, 130, point, 0, 0, 0, 0, 0);
                        i = i.wrapping_add(1);
                    }
                    i = 0;
                    'cycle23: while i < 4 {
                        self.spawnEffect(id, 131, point, 0, 0, 0, 0, 0);
                        i = i.wrapping_add(1);
                    }
                    break 'cases1;
                }
                67 => {
                    self.spawnEffect(id, 93, 0, 0, owner, 2, 0, 0);
                    self.spawnEffect(id, 94, 0, 0, owner, 2, 0, 0);
                    self.spawnEffect(id, 95, 0, 0, owner, 2, 0, 0);
                    break 'cases1;
                }
                68 => {
                    'cycle24: loop {
                        result6 = angles;
                        source3 = angles;
                        self.normalizeXYZ(result6, source3);
                        if !(0 != 0) {
                            break 'cycle24;
                        }
                    }
                    'cycle25: loop {
                        result7 = offset4;
                        source4 = angles;
                        self.scaleXYZ(result7, 20.0f32, source4);
                        if !(0 != 0) {
                            break 'cycle25;
                        }
                    }
                    'cycle26: loop {
                        result8 = offset4;
                        first4 = point;
                        second4 = offset4;
                        self.addXYZ(result8, first4, second4);
                        if !(0 != 0) {
                            break 'cycle26;
                        }
                    }
                    self.spawnEffect(id, 96, offset4, 0, 0, 0, 0, 0);
                    self.spawnEffect(id, 96 + 1, offset4, 0, 0, 0, 0, 0);
                    self.spawnEffect(id, 96 + 2, offset4, 0, 0, 0, 0, 0);
                    i = 1;
                    'cycle27: while i < 6 {
                        'cycle28: loop {
                            result9 = offset4;
                            source5 = angles;
                            self.scaleXYZ(result9, 80.0f32 * (i as f32), source5);
                            if !(0 != 0) {
                                break 'cycle28;
                            }
                        }
                        'cycle29: loop {
                            result10 = offset4;
                            first5 = point;
                            second5 = offset4;
                            self.addXYZ(result10, first5, second5);
                            if !(0 != 0) {
                                break 'cycle29;
                            }
                        }
                        preset5 = data::effectTypes + (96 + 3) * 184;
                        effect = self.spawnEffect(id, 96 + 3, offset4, 0, 0, 0, 0, 0);
                        if effect != 0 {
                            k = 0;
                            'cycle30: while k < (self.u8(preset5 + field::EffectType_count) as i32)
                            {
                                {
                                    let place = ((effect + field::Effect_particles) + k * 128)
                                        + field::Particle_age;
                                    self.put_i16(
                                        place,
                                        ((self.i16(place) as i32) - ((i as i16) as i32)) as i16,
                                    );
                                };
                                k = k.wrapping_add(1);
                            }
                        }
                        preset5 = data::effectTypes + (96 + 4) * 184;
                        effect = self.spawnEffect(id, 96 + 4, offset4, 0, 0, 0, 0, 0);
                        if effect != 0 {
                            k = 0;
                            'cycle31: while k < (self.u8(preset5 + field::EffectType_count) as i32)
                            {
                                {
                                    let place = ((effect + field::Effect_particles) + k * 128)
                                        + field::Particle_age;
                                    self.put_i16(
                                        place,
                                        ((self.i16(place) as i32) - ((i as i16) as i32)) as i16,
                                    );
                                };
                                k = k.wrapping_add(1);
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                    break 'cases1;
                }
                69 => {
                    self.spawnEffect(id, 101, point, 0, 0, 0, 0, 0);
                    self.spawnEffect(id, 102, point, 0, 0, 0, 0, 0);
                    self.spawnEffect(id, 103, point, 0, 0, 0, 0, 0);
                    break 'cases1;
                }
                70 => {
                    'cycle32: loop {
                        result11 = angles;
                        source6 = angles;
                        self.normalizeXYZ(result11, source6);
                        if !(0 != 0) {
                            break 'cycle32;
                        }
                    }
                    'cycle33: loop {
                        result12 = offset5;
                        source7 = angles;
                        self.scaleXYZ(result12, 80.0f32, source7);
                        if !(0 != 0) {
                            break 'cycle33;
                        }
                    }
                    'cycle34: loop {
                        result13 = offset5;
                        first6 = point;
                        second6 = offset5;
                        self.addXYZ(result13, first6, second6);
                        if !(0 != 0) {
                            break 'cycle34;
                        }
                    }
                    self.spawnEffect(id, 104, offset5, 0, 0, 0, 0, 0);
                    self.spawnEffect(id, 104 + 1, offset5, 0, 0, 0, 0, 0);
                    self.spawnEffect(id, 104 + 2, offset5, 0, 0, 0, 0, 0);
                    i = 1;
                    'cycle35: while i < 6 {
                        'cycle36: loop {
                            result14 = offset5;
                            source8 = angles;
                            self.scaleXYZ(result14, 80.0f32 * (i as f32), source8);
                            if !(0 != 0) {
                                break 'cycle36;
                            }
                        }
                        'cycle37: loop {
                            result15 = offset5;
                            first7 = point;
                            second7 = offset5;
                            self.addXYZ(result15, first7, second7);
                            if !(0 != 0) {
                                break 'cycle37;
                            }
                        }
                        preset6 = data::effectTypes + (104 + 3) * 184;
                        effect = self.spawnEffect(id, 104 + 3, offset5, 0, 0, 0, 0, 0);
                        if effect != 0 {
                            k = 0;
                            'cycle38: while k < (self.u8(preset6 + field::EffectType_count) as i32)
                            {
                                {
                                    let place = ((effect + field::Effect_particles) + k * 128)
                                        + field::Particle_age;
                                    self.put_i16(
                                        place,
                                        ((self.i16(place) as i32) - (((i * 2) as i16) as i32))
                                            as i16,
                                    );
                                };
                                k = k.wrapping_add(1);
                            }
                        }
                        preset6 = data::effectTypes + (104 + 4) * 184;
                        effect = self.spawnEffect(id, 104 + 4, offset5, 0, 0, 0, 0, 0);
                        if effect != 0 {
                            k = 0;
                            'cycle39: while k < (self.u8(preset6 + field::EffectType_count) as i32)
                            {
                                {
                                    let place = ((effect + field::Effect_particles) + k * 128)
                                        + field::Particle_age;
                                    self.put_i16(
                                        place,
                                        ((self.i16(place) as i32) - (((i * 2) as i16) as i32))
                                            as i16,
                                    );
                                };
                                k = k.wrapping_add(1);
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                    break 'cases1;
                }
                71 => {
                    i = 0;
                    'cycle40: while i < 3 {
                        self.spawnEffect(id, 128, point, 0, 0, 0, 0, 0);
                        i = i.wrapping_add(1);
                    }
                    i = 0;
                    'cycle41: while i < 3 {
                        self.spawnEffect(id, 129, point, 0, 0, 0, 0, 0);
                        i = i.wrapping_add(1);
                    }
                    i = 0;
                    'cycle42: while i < 4 {
                        self.spawnEffect(id, 130, point, 0, 0, 0, 0, 0);
                        i = i.wrapping_add(1);
                    }
                    i = 0;
                    'cycle43: while i < 4 {
                        self.spawnEffect(id, 131, point, 0, 0, 0, 0, 0);
                        i = i.wrapping_add(1);
                    }
                    break 'cases1;
                }
                72 => {
                    self.spawnEffect(id, 109, point, angles, 0, 0, 0, 0);
                    self.spawnEffect(id, 110, point, angles, 0, 0, 0, 0);
                    self.spawnEffect(id, 111, point, angles, 0, 0, 0, 0);
                    i = 1;
                    'cycle44: while i < 6 {
                        effect = self.spawnEffect(id, 112, point, angles, 0, 0, 0, 0);
                        if effect != 0 {
                            preset7 = data::effectTypes + 20608;
                            if effect != 0 {
                                k = 0;
                                'cycle45: while k
                                    < (self.u8(preset7 + field::EffectType_count) as i32)
                                {
                                    {
                                        let place = ((effect + field::Effect_particles) + k * 128)
                                            + field::Particle_age;
                                        self.put_i16(
                                            place,
                                            ((self.i16(place) as i32) - (((i * 2) as i16) as i32))
                                                as i16,
                                        );
                                    };
                                    k = k.wrapping_add(1);
                                }
                            }
                        }
                        {
                            let place = point + field::Vec4_y;
                            self.put_f32(place, self.f32(place) + 250.0f32);
                        };
                        i = i.wrapping_add(1);
                    }
                    break 'cases1;
                }
                73 => {
                    i = 0;
                    'cycle46: while i < 10 {
                        effect = self.spawnEffect(id, 113, point, angles, 0, 0, 0, 0);
                        if effect != 0 {
                            self.spawnEffect(id, 114, point, angles, effect, 4, 0, 0);
                        }
                        effect = self.spawnEffect(id, 115, point, angles, 0, 0, 0, 0);
                        if effect != 0 {
                            self.spawnEffect(id, 116, point, angles, effect, 4, 0, 0);
                        }
                        i = i.wrapping_add(1);
                    }
                    break 'cases1;
                }
                74 => {
                    self.spawnEffect(id, 117, 0, 0, owner, 2, 0, 0);
                    self.spawnEffect(id, 118, 0, 0, owner, 2, 0, 0);
                    break 'cases1;
                }
                75 => {
                    self.spawnEffect(id, 132, 0, 0, 0, 0, 0, 0x61b2);
                    self.spawnEffect(id, 133, 0, 0, 0, 0, 0, 0x61b2);
                    self.spawnEffect(id, 134, 0, 0, 0, 0, 0, 0x61b2);
                    self.spawnEffect(id, 135, 0, 0, 0, 0, 0, 0x61b2);
                    self.spawnEffect(id, 136, 0, 0, 0, 0, 0, 0x61b2);
                    break 'cases1;
                }
                76 => {
                    self.spawnEffect(id, 137, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 138, 0, 0, owner, 0, 0, 0x61b2);
                    if self.i8(data::profileData + field::SaveProfile_bloodEffects) != 0 {
                        self.spawnEffect(id, 139, 0, 0, owner, 0, 0, 0x61b2);
                        self.spawnEffect(id, 140, 0, 0, owner, 0, 0, 0x61b2);
                        self.spawnEffect(id, 141, 0, 0, owner, 0, 0, 0x61b2);
                    }
                    break 'cases1;
                }
                77 => {
                    self.spawnEffect(id, 142, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 143, 0, 0, owner, 0, 0, 0x61b2);
                    break 'cases1;
                }
                78 => {
                    self.spawnEffect(id, 144, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 145, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 146, 0, 0, owner, 0, 0, 0x61b2);
                    break 'cases1;
                }
                79 => {
                    self.spawnEffect(id, 147, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 148, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 149, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 150, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 151, 0, 0, owner, 0, 0, 0x61b2);
                    break 'cases1;
                }
                80 => {
                    self.spawnEffect(id, 152, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 153, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 154, 0, 0, owner, 0, 0, 0x61b2);
                    break 'cases1;
                }
                81 => {
                    self.spawnEffect(id, 155, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 156, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 157, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 158, 0, 0, owner, 0, 0, 0x61b2);
                    break 'cases1;
                }
                82 => {
                    self.spawnEffect(id, 159, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 160, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 161, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 162, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 163, 0, 0, owner, 0, 0, 0x61b2);
                    break 'cases1;
                }
                83 => {
                    self.spawnEffect(id, 164, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 165, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 166, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 167, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 168, 0, 0, owner, 0, 0, 0x61b2);
                    break 'cases1;
                }
                84 | 90 => {
                    self.spawnEffect(id, 169, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 170, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 171, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 172, 0, 0, owner, 0, 0, 0x61b2);
                    break 'cases1;
                }
                85 => {
                    self.spawnEffect(id, 173, 0, 0, owner, 0, 0, 0);
                    self.spawnEffect(id, 174, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 175, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 176, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 177, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 178, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 179, 0, 0, owner, 0, 0, 0x61b2);
                    break 'cases1;
                }
                86 => {
                    self.spawnEffect(id, 180, 0, 0, owner, 0, 0, 0);
                    self.spawnEffect(id, 181, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 182, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 183, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 184, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 185, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 186, 0, 0, owner, 0, 0, 0x61b2);
                    break 'cases1;
                }
                87 => {
                    self.spawnEffect(id, 187, 0, 0, owner, 0, 0, 0);
                    self.spawnEffect(id, 188, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 189, 0, 0, owner, 0, 0, 0x61b2);
                    break 'cases1;
                }
                88 => {
                    self.spawnEffect(id, 190, 0, 0, owner, 0, 0, 0);
                    self.spawnEffect(id, 191, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 192, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 193, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 194, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 195, 0, 0, owner, 0, 0, 0x61b2);
                    break 'cases1;
                }
                89 => {
                    self.spawnEffect(id, 196, 0, 0, owner, 0, 0, 0);
                    self.spawnEffect(id, 197, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 198, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 199, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 200, 0, 0, owner, 0, 0, 0x61b2);
                    self.spawnEffect(id, 201, 0, 0, owner, 0, 0, 0x61b2);
                    break 'cases1;
                }
                91 => {
                    self.spawnEffect(id, 202, 0, 0, 0, 0, 0, 0x61b2);
                    break 'cases1;
                }
                92 => {
                    self.spawnEffect(id, 203, 0, 0, 0, 0, 0, 0x61b2);
                    self.spawnEffect(id, 204, 0, 0, 0, 0, 0, 0x61b2);
                    break 'cases1;
                }
                93 => {
                    self.spawnEffect(id, 205, 0, 0, 0, 0, 0, 0x61b2);
                    self.spawnEffect(id, 206, 0, 0, 0, 0, 0, 0x61b2);
                    break 'cases1;
                }
                95 => {
                    self.spawnEffect(id, 207, 0, 0, owner, 1, 10, 0);
                    break 'cases1;
                }
                96 => {
                    self.spawnEffect(id, 208, point, angles, owner, 1, 0, 0);
                    self.spawnEffect(id, 208, point, angles, owner, 1, 0, 0);
                    self.spawnEffect(id, 209, point, angles, owner, 1, 0, 0);
                    self.spawnEffect(id, 210, point, angles, owner, 1, 0, 0);
                    self.spawnEffect(id, 211, point, angles, owner, 1, 0, 0);
                    break 'cases1;
                }
                98 => {
                    self.spawnEffect(id, 212, 0, 0, owner, 1, 7, 0);
                    self.spawnEffect(id, 213, 0, 0, owner, 1, 7, 0);
                    self.spawnEffect(id, 214, 0, 0, owner, 1, 7, 0);
                    break 'cases1;
                }
                99 => {
                    self.spawnEffect(id, 215, point, angles, 0, 0, 0, 0);
                    self.spawnEffect(id, 216, point, angles, 0, 0, 0, 0);
                    break 'cases1;
                }
                100 => {
                    self.spawnEffect(id, 217, 0, 0, owner, 1, 0, 0);
                    self.spawnEffect(id, 218, 0, 0, owner, 1, 0, 0);
                    break 'cases1;
                }
                101 => {
                    self.spawnEffect(id, 220, point, 0, 0, 0, 0, 0);
                    break 'cases1;
                }
                102 => {
                    self.spawnEffect(id, 222, point, 0, 0, 0, 0, 0);
                    break 'cases1;
                }
                103 => {
                    self.spawnEffect(id, 223, point, 0, owner, 1, 15, 0);
                    self.spawnEffect(id, 224, point, 0, owner, 1, 15, 0);
                    break 'cases1;
                }
                104 => {
                    self.spawnEffect(id, 225, point, 0, owner, 1, 5, 0);
                    self.spawnEffect(id, 226, point, 0, owner, 1, 5, 0);
                    self.spawnEffect(id, 227, point, 0, owner, 1, 5, 0);
                    break 'cases1;
                }
                107 => {
                    self.spawnEffect(id, 228, point, angles, 0, 0, 0, 0);
                    self.spawnEffect(id, 229, point, angles, 0, 0, 0, 0);
                    break 'cases1;
                }
                108 => {
                    self.spawnEffect(id, 230, point, 0, owner, 3, 0, 0);
                    self.spawnEffect(id, 231, point, 0, 0, 0, 0, 0);
                    break 'cases1;
                }
                109 => {
                    self.spawnEffect(id, 232, point, 0, owner, 1, 12, 0);
                    self.spawnEffect(id, 232, point, 0, owner, 1, 16, 0);
                    self.spawnEffect(id, 233, point, 0, owner, 1, 19, 0);
                    self.spawnEffect(id, 233, point, 0, owner, 1, 19, 0);
                    self.spawnEffect(id, 234, point, 0, owner, 1, 19, 0);
                    break 'cases1;
                }
                110 => {
                    self.spawnEffect(id, 235, point, 0, owner, 1, 19, 0);
                    self.spawnEffect(id, 236, point, 0, owner, 1, 5, 0);
                    break 'cases1;
                }
                112 => {
                    self.spawnEffect(id, 237, point, 0, owner, 1, joint, 0);
                    break 'cases1;
                }
                105 => {
                    self.spawnEffect(id, 238, point, 0, owner, 1, 5, 0);
                    self.spawnEffect(id, 239, point, 0, owner, 1, 5, 0);
                    self.spawnEffect(id, 240, point, 0, owner, 1, 5, 0);
                    break 'cases1;
                }
                106 => {
                    self.spawnEffect(id, 241, point, 0, owner, 1, 5, 0);
                    self.spawnEffect(id, 242, point, 0, owner, 1, 5, 0);
                    self.spawnEffect(id, 243, point, 0, owner, 1, 5, 0);
                    break 'cases1;
                }
                113 => {
                    i = 0;
                    'cycle47: while i < 5 {
                        self.spawnEffect(id, 244, 0, 0, 0, 0, 0, 0);
                        i = i.wrapping_add(1);
                    }
                    break 'cases1;
                }
                114 => {
                    i = 0;
                    'cycle48: while i < 5 {
                        self.spawnEffect(id, 246, 0, 0, 0, 0, 0, 0);
                        i = i.wrapping_add(1);
                    }
                    break 'cases1;
                }
                115 => {
                    i = 0;
                    'cycle49: while i < 5 {
                        self.spawnEffect(id, 248, 0, 0, 0, 0, 0, 0);
                        i = i.wrapping_add(1);
                    }
                    break 'cases1;
                }
                116 => {
                    i = 0;
                    'cycle50: while i < 10 {
                        self.spawnEffect(id, 249, 0, 0, 0, 0, 0, 0);
                        i = i.wrapping_add(1);
                    }
                    break 'cases1;
                }
                117 => {
                    self.spawnEffect(id, 250, 0, 0, 0, 0, 0, 0);
                    break 'cases1;
                }
                118 => {
                    self.spawnEffect(id, 251, 0, 0, 0, 0, 0, 0);
                    break 'cases1;
                }
                94 => {
                    self.spawnEffect(id, 252, 0, 0, 0, 0, 0, 0x61b2);
                    self.spawnEffect(id, 253, 0, 0, 0, 0, 0, 0x61b2);
                    self.spawnEffect(id, 254, 0, 0, 0, 0, 0, 0x61b2);
                    break 'cases1;
                }
                119 => {
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        effect
    }
}
