use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn updateAttackLatch(&self, actor: i32) {
        if (self.i8(actor + field::Actor_attackLatch) as i32) != 1 {
            if (self.u64(actor + field::Actor_actionFlags) & 16) != 0 {
                self.setAttackTimer(
                    actor,
                    (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        16
                    } else {
                        20
                    }) as i16,
                );
                self.put_i8(
                    actor + field::Actor_attackLatch,
                    self.i8(actor + field::Actor_attackLatch).wrapping_add(1),
                );
            }
        } else if !((self.u64(actor + field::Actor_actionFlags) & 16) != 0) {
            self.put_i8(actor + field::Actor_attackLatch, 0);
        }
    }
    pub(crate) fn checkAilmentAction(&self, actor: i32) -> i32 {
        let mut blocked: u32 = 0;
        if ((self.u8(actor + field::Actor_ailments) as i32) & 3) != 0 {
            if ((self.u16(data::ailmentRules) as i32) & 4) != 0 {
                return 0;
            }
            if (self.u32(data::gameFlags) & 0x2000000) != 0 {
                return 0;
            }
            if (self.isPlayer(actor) != 0)
                && ((self.u32(data::controlMask)
                    & ((1 as i32).wrapping_shl((self.i16(actor + field::Actor_slot) as i32) as u32)
                        as u32))
                    != 0)
            {
                return 0;
            }
            if (self.i16(actor + field::Actor_ailmentDelay) as i32) <= 0 {
                blocked = 0xc14e620;
                if !((self.u64(actor + field::Actor_actionFlags) & (blocked as u64)) != 0)
                    && !((self.u64(actor + field::Actor_statusFlags) & 0x8800000) != 0)
                {
                    if (self.i16(actor + field::Actor_recoveryTimer) as i32) > 0 {
                        return 0;
                    }
                    if ((self.u8(actor + field::Actor_ailments) as i32) & 2) != 0 {
                        self.setActorAction(actor, 38);
                        self.put_i16(
                            actor + field::Actor_ailmentDelay,
                            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                75
                            } else {
                                90
                            }) as i16,
                        );
                    } else {
                        self.setActorAction(actor, 43);
                        self.put_i16(
                            actor + field::Actor_ailmentDelay,
                            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                37
                            } else {
                                45
                            }) as i16,
                        );
                    }
                    return 4;
                }
            }
        }
        0
    }
    pub(crate) fn checkPlayerRemoval(&self, actor: i32) -> i32 {
        let mut i: i32 = 0;
        if self.u8(actor + field::Actor_preservePosition) != 0 {
            return 1;
        }
        if (self.onRemovalSurface(actor) != 0)
            && !((self.u64(actor + field::Actor_actionFlags) & 64) != 0)
        {
            i = 0;
            'cycle1: while i < 3 {
                if self.dropMissionItem(actor) != 0 {
                    break 'cycle1;
                }
                i = i.wrapping_add(1);
            }
            self.put_u8(actor + field::Actor_preservePosition, 1);
            self.put_f32(
                actor + field::Actor_resumeHeight,
                self.f32((actor + field::Actor_position) + field::Vec4_y),
            );
            self.hideActor(actor);
            return 1;
        }
        0
    }
    pub(crate) fn onRemovalSurface(&self, actor: i32) -> i32 {
        let locals = self.locals(272);
        let hit = locals.at(0);
        let delta = locals.at(240);
        let origin = locals.at(256);
        self.memset(delta, 0, 16);
        self.put_f32(delta + 0, 0.0f32);
        self.put_f32(delta + 4, 150.0f32);
        self.put_f32(delta + 8, 0.0f32);
        self.put_f32(delta + 12, 0.0f32);
        self.defaultVector(origin);
        self.getActorPosition(actor, origin);
        self.put_f32(
            origin + field::Vec4_y,
            self.f32((actor + field::Actor_position) + field::Vec4_y) - 90.0f32,
        );
        (self.traceTerrain(origin, delta, hit, 0x2000000, 0, 1) != 0) as i32
    }
    pub(crate) fn checkTerrain15Action(&self, actor: i32) -> i32 {
        let mut action: i32 = 0;
        let mut block_id = 40;
        'jump: loop {
            match block_id {
                0 => {
                    break;
                }
                1 => {
                    self.setActorAction(actor, 91);
                    return 1;
                    block_id = 0;
                    continue 'jump;
                }
                2 => {
                    self.playMotion(actor, 204, 0);
                    block_id = 1;
                    continue 'jump;
                    block_id = 1;
                    continue 'jump;
                }
                3 => {
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & !4);
                    };
                    block_id = 2;
                    continue 'jump;
                }
                4 => {
                    return 0;
                    block_id = 3;
                    continue 'jump;
                }
                5 => {
                    block_id = if !((self.u64(actor + field::Actor_statusFlags) & 128) != 0) {
                        4
                    } else {
                        3
                    };
                }
                6 => {
                    block_id = 5;
                    continue 'jump;
                }
                7 => {
                    return 0;
                    block_id = 6;
                    continue 'jump;
                }
                8 => {
                    block_id = if !((self.u64(actor + field::Actor_statusFlags) & 64) != 0) {
                        7
                    } else {
                        6
                    };
                }
                9 => {
                    block_id = 8;
                    continue 'jump;
                }
                10 => {
                    block_id = if (self.u64(actor + field::Actor_actionFlags) & 4) != 0 {
                        9
                    } else {
                        2
                    };
                }
                11 => {
                    block_id = 10;
                    continue 'jump;
                }
                12 => {
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & !4);
                    };
                    self.playMotion(actor, 203, 0);
                    block_id = 1;
                    continue 'jump;
                    block_id = 11;
                    continue 'jump;
                }
                13 => {
                    block_id = 12;
                    continue 'jump;
                }
                14 => {
                    block_id = 13;
                    continue 'jump;
                }
                15 => {
                    block_id = 14;
                    continue 'jump;
                }
                16 => {
                    block_id = 15;
                    continue 'jump;
                }
                17 => {
                    block_id = 16;
                    continue 'jump;
                }
                18 => {
                    block_id = 17;
                    continue 'jump;
                }
                19 => {
                    block_id = 18;
                    continue 'jump;
                }
                20 => {
                    block_id = 19;
                    continue 'jump;
                }
                21 => {
                    block_id = 20;
                    continue 'jump;
                }
                22 => {
                    block_id = 21;
                    continue 'jump;
                }
                23 => {
                    block_id = 22;
                    continue 'jump;
                }
                24 => {
                    block_id = 23;
                    continue 'jump;
                }
                25 => {
                    block_id = match self.i32(actor + field::Actor_motion) {
                        6 => 12,
                        5 => 13,
                        4 => 14,
                        3 => 15,
                        115 => 16,
                        114 => 17,
                        113 => 18,
                        112 => 19,
                        111 => 20,
                        110 => 21,
                        109 => 22,
                        108 => 23,
                        107 => 24,
                        _ => 11,
                    };
                }
                26 => {
                    block_id = 25;
                    continue 'jump;
                }
                27 => {
                    self.setActorAction(actor, 94);
                    return 1;
                    block_id = 26;
                    continue 'jump;
                }
                28 => {
                    block_id = if self.f32(actor + field::Actor_health) < 1.0f32 {
                        27
                    } else {
                        26
                    };
                }
                29 => {
                    return 0;
                    block_id = 28;
                    continue 'jump;
                }
                30 => {
                    block_id = 29;
                    continue 'jump;
                }
                31 => {
                    block_id = 30;
                    continue 'jump;
                }
                32 => {
                    self.setActorAction(actor, 14);
                    return 1;
                    block_id = 31;
                    continue 'jump;
                }
                33 => {
                    block_id = if (self.i32(actor + field::Actor_motion) == 195)
                        && !(self.onLevelTerrain15(actor) != 0)
                    {
                        32
                    } else {
                        31
                    };
                }
                34 => {
                    block_id = 33;
                    continue 'jump;
                }
                35 => {
                    block_id = 28;
                    continue 'jump;
                    block_id = 30;
                    continue 'jump;
                }
                36 => {
                    block_id = if self.onLevelTerrain15(actor) != 0 {
                        35
                    } else {
                        30
                    }
                }
                37 => {
                    block_id = if ((action == 92) || (action == 91))
                        || ((self.u64(actor + field::Actor_actionFlags) & 0x20000000) != 0)
                    {
                        34
                    } else {
                        36
                    };
                }
                38 => {
                    block_id = 37;
                    continue 'jump;
                }
                39 => block_id = if action != 14 { 38 } else { 29 },
                40 => {
                    action = self.i32(actor + field::Actor_action);
                    block_id = 39;
                    continue 'jump;
                }
                _ => unreachable!(),
            }
        }
        0
    }
    pub(crate) fn checkEnemyTerrain15(&self, actor: i32) -> i32 {
        if !((self.u64(actor + field::Actor_actionFlags) & 0x20000000) != 0)
            && (self.onLevelTerrain15(actor) != 0)
        {
            self.setActorAction(actor, 94);
            return 1;
        }
        0
    }
    pub(crate) fn onLevelTerrain15(&self, actor: i32) -> i32 {
        let locals = self.locals(272);
        let hit = locals.at(0);
        let delta = locals.at(240);
        let origin = locals.at(256);
        let mut min: f32 = 0.0f32;
        let mut max: f32 = 0.0f32;
        if (self.actorTerrainType(actor) as i32) == 15 {
            self.defaultVector(delta);
            self.defaultVector(origin);
            self.getActorPosition(actor, origin);
            {
                let place = origin + field::Vec4_y;
                self.put_f32(place, self.f32(place) - 60.0f32);
            };
            self.put_f32(delta + field::Vec4_x, 0.0f32);
            self.put_f32(delta + field::Vec4_y, 800.0f32);
            self.put_f32(delta + field::Vec4_z, 0.0f32);
            if !(self.traceTerrain(origin, delta, hit, 0x20000, 0, 1) != 0) {
                return 0;
            }
            if (self.terrainType(
                ((self
                    .u32((hit + field::TerrainHit_face) + field::TerrainFace_tags)
                    .wrapping_shr(8)
                    & 7) as i8) as u8,
            ) as i32)
                != 15
            {
                return 0;
            }
            min = {
                max = self
                    .f32(((hit + field::TerrainHit_face) + field::TerrainFace_a) + field::Vec4_y);
                max
            };
            if self.f32(((hit + field::TerrainHit_face) + field::TerrainFace_b) + field::Vec4_y)
                < min
            {
                min = self
                    .f32(((hit + field::TerrainHit_face) + field::TerrainFace_b) + field::Vec4_y);
            } else if self
                .f32(((hit + field::TerrainHit_face) + field::TerrainFace_b) + field::Vec4_y)
                > max
            {
                max = self
                    .f32(((hit + field::TerrainHit_face) + field::TerrainFace_b) + field::Vec4_y);
            }
            if self.f32(((hit + field::TerrainHit_face) + field::TerrainFace_c) + field::Vec4_y)
                < min
            {
                min = self
                    .f32(((hit + field::TerrainHit_face) + field::TerrainFace_c) + field::Vec4_y);
            } else if self
                .f32(((hit + field::TerrainHit_face) + field::TerrainFace_c) + field::Vec4_y)
                > max
            {
                max = self
                    .f32(((hit + field::TerrainHit_face) + field::TerrainFace_c) + field::Vec4_y);
            }
            if (((min - max) as f32).abs() < 5.0f32)
                && ((self.f32((actor + field::Actor_position) + field::Vec4_y) - max) > -30.0f32)
            {
                return 1;
            }
        }
        0
    }
    pub(crate) fn tryGuardStance(&self, actor: i32) -> i32 {
        if (self.u32(actor + field::Actor_inputFlags) & 1024) != 0 {
            if ((self.u32(actor + field::Actor_abilities) & 4096) != 0)
                && (self.tryVolleyGrab(actor) != 0)
            {
                return 1;
            }
            if self.hasActorAction(actor, 0) != 0 {
                self.setActorAction(actor, 0);
                return 1;
            }
        }
        0
    }
}
