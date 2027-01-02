use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn heightAhead(&self, actor: i32, yaw: f32, distance: f32) -> f32 {
        let locals = self.locals(272);
        let hit = locals.at(0);
        let down = locals.at(240);
        let start = locals.at(256);
        let mut point: i32 = 0;
        let mut height: f32 = 0.0f32;
        self.memset(down, 0, 16);
        self.put_f32(down + 0, 0.0f32);
        self.put_f32(down + 4, 800.0f32);
        self.put_f32(down + 8, 0.0f32);
        self.put_f32(down + 12, 1.0f32);
        height = 10000.0f32;
        self.defaultVector(start);
        point = start;
        self.storeVector(point, actor + field::Actor_position);
        {
            let place = start + field::Vec4_x;
            self.put_f32(place, self.f32(place) - (distance * self.angleSin(yaw)));
        };
        {
            let place = start + field::Vec4_z;
            self.put_f32(place, self.f32(place) - (distance * self.angleCos(yaw)));
        };
        {
            let place = start + field::Vec4_y;
            self.put_f32(place, self.f32(place) - 330.0f32);
        };
        if self.traceTerrain(start, down, hit, 0x20000, 0, 0) != 0 {
            height = self.f32((hit + field::TerrainHit_point) + field::Vec4_y);
        }
        height
    }
    pub(crate) fn dropAhead(&self, actor: i32, yaw: f32, distance: f32, maxDrop: f32) -> i32 {
        let locals = self.locals(272);
        let hit = locals.at(0);
        let start = locals.at(240);
        let down = locals.at(256);
        let mut point: i32 = 0;
        self.defaultVector(start);
        self.defaultVector(down);
        point = start;
        self.storeVector(point, actor + field::Actor_position);
        {
            let place = start + field::Vec4_x;
            self.put_f32(place, self.f32(place) - (distance * self.angleSin(yaw)));
        };
        {
            let place = start + field::Vec4_z;
            self.put_f32(place, self.f32(place) - (distance * self.angleCos(yaw)));
        };
        {
            let place = start + field::Vec4_y;
            self.put_f32(place, self.f32(place) - 70.0f32);
        };
        self.put_f32(
            down + field::Vec4_x,
            self.put_f32(
                down + field::Vec4_z,
                self.put_f32(down + field::Vec4_w, 0.0f32),
            ),
        );
        self.put_f32(down + field::Vec4_y, 70.0f32 + maxDrop);
        !(self.traceTerrain(start, down, hit, 0x20000, 0, 0) != 0) as i32
    }
    pub(crate) fn canAdvance(&self, actor: i32, yaw: f32) -> i32 {
        let locals = self.locals(272);
        let hit = locals.at(0);
        let start = locals.at(240);
        let delta = locals.at(256);
        let mut point: i32 = 0;
        let mut step: i32 = 0;
        let mut high: i32 = 0;
        self.defaultVector(start);
        self.defaultVector(delta);
        point = start;
        self.storeVector(point, actor + field::Actor_position);
        self.put_f32(delta + field::Vec4_x, 200.0f32 * -self.angleSin(yaw));
        self.put_f32(delta + field::Vec4_z, 200.0f32 * -self.angleCos(yaw));
        self.put_f32(
            delta + field::Vec4_y,
            self.put_f32(delta + field::Vec4_w, 0.0f32),
        );
        {
            let place = start + field::Vec4_x;
            self.put_f32(place, self.f32(place) + self.f32(delta + field::Vec4_x));
        };
        {
            let place = start + field::Vec4_z;
            self.put_f32(place, self.f32(place) + self.f32(delta + field::Vec4_z));
        };
        {
            let place = start + field::Vec4_y;
            self.put_f32(place, self.f32(place) + -200.0f32);
        };
        self.put_f32(
            start + field::Vec4_x,
            self.f32((actor + field::Actor_position) + field::Vec4_x),
        );
        self.put_f32(
            start + field::Vec4_z,
            self.f32((actor + field::Actor_position) + field::Vec4_z),
        );
        if self.traceTerrain(start, delta, hit, 0x860000, 0, 0) != 0 {
            if (self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 0x20000) != 0 {
                return 1;
            }
            if !((self.u32(actor + field::Actor_reactionFlags) & 1) != 0) {
                return 0;
            }
            if (self.f32((actor + field::Actor_position) + field::Vec4_y)
                - self.f32(((hit + field::TerrainHit_face) + field::TerrainFace_a) + field::Vec4_y))
                > 340.0f32
            {
                high = high.wrapping_add(1);
            }
            if (self.f32((actor + field::Actor_position) + field::Vec4_y)
                - self.f32(((hit + field::TerrainHit_face) + field::TerrainFace_b) + field::Vec4_y))
                > 340.0f32
            {
                high = high.wrapping_add(1);
            }
            if (self.f32((actor + field::Actor_position) + field::Vec4_y)
                - self.f32(((hit + field::TerrainHit_face) + field::TerrainFace_c) + field::Vec4_y))
                > 340.0f32
            {
                high = high.wrapping_add(1);
            }
            if high >= 2 {
                return 0;
            }
            {
                let place = start + field::Vec4_x;
                self.put_f32(
                    place,
                    self.f32(place)
                        - ((50.0f32 + self.f32((actor + 80) + field::Actor_radius))
                            * self.angleSin(yaw)),
                );
            };
            {
                let place = start + field::Vec4_z;
                self.put_f32(
                    place,
                    self.f32(place)
                        - ((50.0f32 + self.f32((actor + 80) + field::Actor_radius))
                            * self.angleCos(yaw)),
                );
            };
            self.put_f32(
                start + field::Vec4_y,
                (self.f32((actor + field::Actor_position) + field::Vec4_y) - 340.0f32) - 10.0f32,
            );
            self.put_f32(
                delta + field::Vec4_x,
                self.put_f32(delta + field::Vec4_z, 0.0f32),
            );
            self.put_f32(delta + field::Vec4_y, 550.0f32);
            if !(self.traceTerrainWithNormal(start, 20.0f32, delta, hit, 0x20000, 0, 0) != 0) {
                return 0;
            }
        } else {
            if self.unsafeGround(actor, yaw, 200.0f32) != 0 {
                return 0;
            }
            if !((self.u32(actor + field::Actor_reactionFlags).wrapping_shr(1) & 1) != 0) {
                step = start;
                self.accumulateVector(step, delta);
                self.put_f32(delta + field::Vec4_y, 440.0f32);
                if !(self.traceTerrain(start, delta, hit, 0x20000, 0, 0) != 0) {
                    return 0;
                }
            }
        }
        1
    }
    pub(crate) fn chooseSidestep(&self, actor: i32, distance: f32) -> i32 {
        let yaw: f32 = self.wrapAngle(
            1.5707963705062866f32 + self.f32((actor + field::Actor_rotation) + field::Vec4_y),
        );
        let left: i32 = self.unsafeGround(actor, yaw, -distance);
        let right: i32 = self.unsafeGround(actor, yaw, distance);
        if left != 0 {
            return if right != 0 { 0 } else { 2 };
        }
        if right != 0 {
            return 1;
        }
        (self.nextRandom() & 1) + 1
    }
    pub(crate) fn unsafeGround(&self, actor: i32, yaw: f32, distance: f32) -> i32 {
        let locals = self.locals(32);
        let surface = locals.at(0);
        let point = locals.at(16);
        let out: i32 = point;
        self.storeVector(out, actor + field::Actor_position);
        {
            let place = point + field::Vec4_x;
            self.put_f32(place, self.f32(place) - (distance * self.angleSin(yaw)));
        };
        {
            let place = point + field::Vec4_z;
            self.put_f32(place, self.f32(place) - (distance * self.angleCos(yaw)));
        };
        if self.terrainHeight(point, 0, 0x2000000, 0) < 10000.0f32 {
            return 1;
        }
        self.terrainHeight(point, surface, 0x20000, 0);
        if (self.terrainType(self.u8(surface)) as i32) == 15 {
            return 1;
        }
        0
    }
    pub(crate) fn facingClearOfWall(&self, actor: i32) -> i32 {
        let locals = self.locals(32);
        let facing = locals.at(0);
        let normal = locals.at(16);
        self.defaultVector(facing);
        self.defaultVector(normal);
        if (self.f32((actor + field::Actor_wallNormal) + field::Vec4_x) == 0.0f32)
            && (self.f32((actor + field::Actor_wallNormal) + field::Vec4_z) == 0.0f32)
        {
            return 1;
        }
        self.put_f32(
            normal + field::Vec4_x,
            self.f32((actor + field::Actor_wallNormal) + field::Vec4_x),
        );
        self.put_f32(
            normal + field::Vec4_z,
            self.f32((actor + field::Actor_wallNormal) + field::Vec4_z),
        );
        self.put_f32(
            normal + field::Vec4_y,
            self.put_f32(normal + field::Vec4_w, 0.0f32),
        );
        self.normalizeInPlace(normal);
        self.put_f32(
            facing + field::Vec4_x,
            -self.angleSin(self.f32((actor + field::Actor_rotation) + field::Vec4_y)),
        );
        self.put_f32(
            facing + field::Vec4_z,
            -self.angleCos(self.f32((actor + field::Actor_rotation) + field::Vec4_y)),
        );
        self.put_f32(
            facing + field::Vec4_y,
            self.put_f32(facing + field::Vec4_w, 0.0f32),
        );
        (self.dotXYZ(normal, facing) > -0.6000000238418579f32) as i32
    }
    pub(crate) fn probeHighGround(&self, actor: i32, range: f32, point: i32) -> i32 {
        let locals = self.locals(288);
        let hit = locals.at(0);
        let mut found: i32 = 0;
        let forward = locals.at(240);
        let ground = locals.at(256);
        let start = locals.at(272);
        let mut out: i32 = 0;
        self.defaultVector(forward);
        self.defaultVector(ground);
        self.defaultVector(start);
        out = start;
        self.storeVector(out, actor + field::Actor_position);
        {
            let place = start + field::Vec4_y;
            self.put_f32(
                place,
                self.f32(place)
                    + (0.8999999761581421f32
                        * self.f32((actor + 80) + field::Actor_collisionOffset)),
            );
        };
        self.zeroVector(forward);
        self.put_f32(
            forward + field::Vec4_x,
            -self.angleSin(self.f32((actor + field::Actor_collisionRotation) + field::Vec4_y)),
        );
        self.put_f32(
            forward + field::Vec4_z,
            -self.angleCos(self.f32((actor + field::Actor_collisionRotation) + field::Vec4_y)),
        );
        if self.sampleHighGround(start, forward, range, ground) != 0 {
            found = 1;
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) | 0x20000000);
            };
            if point != 0 {
                self.storeVector(point, ground);
            }
        } else {
            {
                let place = forward + field::Vec4_x;
                self.put_f32(place, self.f32(place) * range);
            };
            {
                let place = forward + field::Vec4_z;
                self.put_f32(place, self.f32(place) * range);
            };
            if self.traceTerrain(start, forward, hit, (!16) as u32, 16, 0) != 0 {
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 0x20000000);
                };
                if point != 0 {
                    self.storeVector(point, hit + field::TerrainHit_point);
                }
            }
            found = 0;
            {
                let place = actor + field::Actor_flags;
                self.put_u32(place, self.u32(place) & ((!0x20000000) as u32));
            };
        }
        found
    }
    pub(crate) fn sampleHighGround(
        &self,
        start: i32,
        direction: i32,
        range: f32,
        point: i32,
    ) -> i32 {
        let locals = self.locals(16);
        let step = locals.at(0);
        let mut cells: f32 = 0.0f32;
        let mut i: i32 = 0;
        let mut count: i32 = 0;
        self.defaultVector(step);
        self.storeVector(point, start);
        cells = range / self.f32(data::terrainCellSize);
        self.scaleXYZ(step, self.f32(data::terrainCellSize), direction);
        count = cells as i32;
        i = 0;
        'cycle1: while i <= count {
            if self.terrainHeight(point, 0, 0x20000, 0) <= self.f32(point + field::Vec4_y) {
                return 1;
            }
            self.accumulateVector(point, step);
            i = i.wrapping_add(1);
        }
        0
    }
    pub(crate) fn turnTowardYaw(&self, actor: i32, yaw: f32, limit: f32) {
        let limit = if self.orders(actor).quick_turns {
            limit * 2.
        } else {
            limit
        };
        let mut delta: f32 = 0.0f32;
        if self.i32(actor + field::Actor_target) != 0 {
            delta = self.wrapAngle(yaw - self.f32((actor + field::Actor_rotation) + field::Vec4_y));
            if delta < 0.0f32 {
                if delta < -limit {
                    delta = -limit;
                }
            } else if delta > limit {
                delta = limit;
            }
            self.turnActor(actor, delta);
            return;
        }
    }
    pub(crate) fn chooseRetreatTurn(&self, actor: i32, angle: f32) {
        if (self.nextRandom() & 1) != 0 {
            self.put_u32(actor + field::Actor_reactionInput, 128);
            self.put_f32(
                actor + field::Actor_retreatYaw,
                self.wrapAngle(self.f32((actor + field::Actor_rotation) + field::Vec4_y) - angle),
            );
        } else {
            self.put_u32(actor + field::Actor_reactionInput, 32);
            self.put_f32(
                actor + field::Actor_retreatYaw,
                self.wrapAngle(angle + self.f32((actor + field::Actor_rotation) + field::Vec4_y)),
            );
        }
    }
    pub(crate) fn retreatInput(&self, actor: i32, silent: i32) -> i32 {
        let mut input: i32 = 0;
        let mut yaw: f32 = 0.0f32;
        let mut angle: f32 = 0.0f32;
        let mut rate: f32 = 0.0f32;
        let mut block_id = 49;
        'jump: loop {
            match block_id {
                0 => {
                    break;
                }
                1 => {
                    block_id = 0;
                    continue 'jump;
                }
                2 => {
                    return input;
                    block_id = 1;
                    continue 'jump;
                }
                3 => {
                    block_id = 2;
                    continue 'jump;
                }
                4 => {
                    input = input | 16;
                    block_id = 3;
                    continue 'jump;
                    block_id = 3;
                    continue 'jump;
                }
                5 => {
                    self.put_i16(actor + field::Actor_retreatTurnTimer, 0);
                    self.put_i8(actor + field::Actor_retreatStep, 2);
                    block_id = 4;
                    continue 'jump;
                }
                6 => {
                    self.turnTowardYaw(
                        actor,
                        self.f32(actor + field::Actor_retreatYaw),
                        self.f32(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_turnLimit,
                        ),
                    );
                    block_id = 4;
                    continue 'jump;
                }
                7 => {
                    block_id = if ((self.f32(actor + field::Actor_retreatYaw)
                        - self.f32((actor + field::Actor_rotation) + field::Vec4_y))
                        as f32)
                        .abs()
                        <= (2.0f32 * 0.01745329238474369f32)
                    {
                        5
                    } else {
                        6
                    };
                }
                8 => {
                    block_id = 7;
                    continue 'jump;
                }
                9 => {
                    input = input | 16;
                    block_id = 3;
                    continue 'jump;
                    block_id = 8;
                    continue 'jump;
                }
                10 => {
                    self.chooseRetreatTurn(actor, 3.1415927410125732f32);
                    self.put_i8(actor + field::Actor_retreatStep, 3);
                    block_id = 9;
                    continue 'jump;
                }
                11 => {
                    block_id = 9;
                    continue 'jump;
                }
                12 => {
                    self.put_i8(actor + field::Actor_retreatStep, 3);
                    block_id = 11;
                    continue 'jump;
                }
                13 => {
                    self.chooseRetreatTurn(actor, 1.5707963705062866f32);
                    block_id = 12;
                    continue 'jump;
                }
                14 => {
                    block_id = 12;
                    continue 'jump;
                }
                15 => {
                    self.put_u32(actor + field::Actor_reactionInput, 128);
                    self.put_f32(
                        actor + field::Actor_retreatYaw,
                        self.wrapAngle(
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y)
                                - 1.5707963705062866f32,
                        ),
                    );
                    block_id = 14;
                    continue 'jump;
                }
                16 => {
                    self.put_u32(actor + field::Actor_reactionInput, 32);
                    self.put_f32(
                        actor + field::Actor_retreatYaw,
                        self.wrapAngle(
                            1.5707963705062866f32
                                + self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        ),
                    );
                    block_id = 14;
                    continue 'jump;
                }
                17 => {
                    block_id = if self.wrapAngle(
                        self.f32(actor + field::Actor_retreatYaw)
                            - self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                    ) < 0.0f32
                    {
                        15
                    } else {
                        16
                    };
                }
                18 => {
                    self.put_f32(
                        actor + field::Actor_retreatYaw,
                        self.bearing(
                            -self.f32((actor + field::Actor_wallNormal) + field::Vec4_x),
                            -self.f32((actor + field::Actor_wallNormal) + field::Vec4_z),
                        ),
                    );
                    block_id = 17;
                    continue 'jump;
                }
                19 => {
                    block_id = if (self.f32((actor + field::Actor_wallNormal) + field::Vec4_x)
                        == 0.0f32)
                        && (self.f32((actor + field::Actor_wallNormal) + field::Vec4_z) == 0.0f32)
                    {
                        13
                    } else {
                        18
                    };
                }
                20 => {
                    block_id = 19;
                    continue 'jump;
                }
                21 => {
                    block_id = if ({
                        let place = actor + field::Actor_retreatTurnTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_add(1));
                        changed
                    } as i32)
                        > 10
                    {
                        20
                    } else {
                        11
                    };
                }
                22 => {
                    block_id = 21;
                    continue 'jump;
                }
                23 => {
                    input = input | 18;
                    block_id = 3;
                    continue 'jump;
                    block_id = 22;
                    continue 'jump;
                }
                24 => {
                    block_id = if (!(self.isCivilianId(self.i16(actor + field::Actor_id)) != 0)
                        && !((self.u32(actor + field::Actor_flags) & 4096) != 0))
                        && (self.canAdvance(
                            actor,
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        ) != 0)
                    {
                        23
                    } else {
                        22
                    };
                }
                25 => {
                    block_id = 24;
                    continue 'jump;
                }
                26 => {
                    block_id = if (((self.u64(actor + field::Actor_statusFlags) & 1024) != 0)
                        || ((self.u32(actor + field::Actor_flags) & 16) != 0))
                        && !(self.facingClearOfWall(actor) != 0)
                    {
                        25
                    } else {
                        9
                    };
                }
                27 => {
                    block_id = if self.unsafeGround(
                        actor,
                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                        20.0f32,
                    ) != 0
                    {
                        10
                    } else {
                        26
                    };
                }
                28 => {
                    yaw = self.yawBetween(
                        (actor + 80) + field::Actor_collisionCenter,
                        (self.i32(actor + field::Actor_target) + 80) + field::Actor_collisionCenter,
                    );
                    self.turnTowardYaw(
                        actor,
                        yaw,
                        self.f32(
                            self.i32(actor + field::Actor_profile) + field::ActorProfile_turnLimit,
                        ),
                    );
                    block_id = 27;
                    continue 'jump;
                }
                29 => {
                    self.put_i8(
                        actor + field::Actor_retreatStep,
                        self.i8(actor + field::Actor_retreatStep).wrapping_add(1),
                    );
                    block_id = 28;
                    continue 'jump;
                }
                30 => {
                    block_id = 3;
                    continue 'jump;
                    block_id = 29;
                    continue 'jump;
                }
                31 => {
                    block_id = if ({
                        let place = actor + field::Actor_retreatTurnTimer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        > 0
                    {
                        30
                    } else {
                        29
                    };
                }
                32 => {
                    block_id = 31;
                    continue 'jump;
                }
                33 => {
                    rate = if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        0.20000000298023224f32 * 1.2000000476837158f32
                    } else {
                        0.20000000298023224f32
                    };
                    self.turnActor(actor, angle * rate);
                    block_id = 32;
                    continue 'jump;
                }
                34 => {
                    angle = angle - 6.2831854820251465f32;
                    block_id = 33;
                    continue 'jump;
                }
                35 => {
                    angle = angle + 6.2831854820251465f32;
                    block_id = 33;
                    continue 'jump;
                }
                36 => {
                    block_id = if angle < -3.1415927410125732f32 {
                        35
                    } else {
                        33
                    }
                }
                37 => {
                    block_id = if angle > 3.1415927410125732f32 {
                        34
                    } else {
                        36
                    }
                }
                38 => {
                    yaw = self.yawBetween(
                        (actor + 80) + field::Actor_collisionCenter,
                        (self.i32(actor + field::Actor_target) + 80) + field::Actor_collisionCenter,
                    );
                    angle = yaw - self.f32((actor + field::Actor_rotation) + field::Vec4_y);
                    block_id = 37;
                    continue 'jump;
                }
                39 => {
                    block_id = if self.i32(actor + field::Actor_target) != 0 {
                        38
                    } else {
                        32
                    };
                }
                40 => {
                    block_id = 39;
                    continue 'jump;
                }
                41 => {
                    self.put_i16(
                        actor + field::Actor_retreatTurnTimer,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            5
                        } else {
                            6
                        }) as i16,
                    );
                    self.put_i8(
                        actor + field::Actor_retreatStep,
                        self.i8(actor + field::Actor_retreatStep).wrapping_add(1),
                    );
                    block_id = 40;
                    continue 'jump;
                }
                42 => {
                    self.playProfileSound(actor, 16);
                    block_id = 41;
                    continue 'jump;
                }
                43 => block_id = if !(silent != 0) { 42 } else { 41 },
                44 => {
                    block_id = 43;
                    continue 'jump;
                }
                45 => {
                    block_id = match self.i8(actor + field::Actor_retreatStep) as i32 {
                        3 => 8,
                        2 => 28,
                        1 => 40,
                        0 => 44,
                        _ => 3,
                    };
                }
                46 => {
                    block_id = 45;
                    continue 'jump;
                }
                47 => {
                    block_id = 2;
                    continue 'jump;
                    block_id = 46;
                    continue 'jump;
                }
                48 => {
                    block_id = if (self.u32(actor + field::Actor_flags) & 0x10000) != 0 {
                        47
                    } else {
                        46
                    };
                }
                49 => {
                    input = 0;
                    block_id = 48;
                    continue 'jump;
                }
                _ => unreachable!(),
            }
        }
        0
    }
}
