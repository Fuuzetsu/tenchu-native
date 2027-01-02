use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn hasSteepDrop(&self, start: i32) -> i32 {
        let locals = self.locals(256);
        let hit = locals.at(0);
        let delta = locals.at(240);
        let mut min: f32 = 0.0f32;
        let mut max: f32 = 0.0f32;
        self.defaultVector(delta);
        self.put_f32(delta + field::Vec4_x, 0.0f32);
        self.put_f32(delta + field::Vec4_y, 10000.0f32);
        self.put_f32(delta + field::Vec4_z, 0.0f32);
        if !(self.traceTerrain(start, delta, hit, 0x2020000, 0, 1) != 0) {
            return 0;
        }
        min = {
            max = self.f32(((hit + field::TerrainHit_face) + field::TerrainFace_a) + field::Vec4_y);
            max
        };
        if self.f32(((hit + field::TerrainHit_face) + field::TerrainFace_b) + field::Vec4_y) < min {
            min = self.f32(((hit + field::TerrainHit_face) + field::TerrainFace_b) + field::Vec4_y);
        } else if self.f32(((hit + field::TerrainHit_face) + field::TerrainFace_b) + field::Vec4_y)
            > max
        {
            max = self.f32(((hit + field::TerrainHit_face) + field::TerrainFace_b) + field::Vec4_y);
        }
        if self.f32(((hit + field::TerrainHit_face) + field::TerrainFace_c) + field::Vec4_y) < min {
            min = self.f32(((hit + field::TerrainHit_face) + field::TerrainFace_c) + field::Vec4_y);
        } else if self.f32(((hit + field::TerrainHit_face) + field::TerrainFace_c) + field::Vec4_y)
            > max
        {
            max = self.f32(((hit + field::TerrainHit_face) + field::TerrainFace_c) + field::Vec4_y);
        }
        if (self.f32(start + field::Vec4_y) - min) < -120.0f32 {
            return 1;
        }
        if ((min - max) < -60.0f32) && ((min - self.f32(start + field::Vec4_y)) > -60.0f32) {
            return 1;
        }
        0
    }
    pub(crate) fn ledgePathBlocked(&self, actor: i32, ledge: i32, yaw: f32) -> i32 {
        let locals = self.locals(1088);
        let count = locals.at(0);
        let hit = locals.at(16);
        let delta = locals.at(256);
        let goal = locals.at(272);
        let start = locals.at(288);
        let normal = locals.at(304);
        let contacts = locals.at(320);
        let mut radius: f32 = 0.0f32;
        let mut point: i32 = 0;
        let mut i: i32 = 0;
        let mut contact: i32 = 0;
        self.jointPosition(start, actor + field::Actor_model, 10);
        self.put_f32(start + field::Vec4_w, 1.0f32);
        if (self.u64(actor + field::Actor_actionFlags) & 128) != 0 {
            self.put_f32(
                start + field::Vec4_y,
                if self.f32(
                    (((actor + field::Actor_model) + field::ActorModel_worldBounds) + 0)
                        + field::Vec4_y,
                ) < (self.f32(start + field::Vec4_y) - 50.0f32)
                {
                    self.f32(
                        (((actor + field::Actor_model) + field::ActorModel_worldBounds) + 0)
                            + field::Vec4_y,
                    )
                } else {
                    self.f32(start + field::Vec4_y) - 50.0f32
                },
            );
        }
        radius = 0.6000000238418579f32
            * self.f32(self.i32(actor + field::Actor_profile) + field::ActorProfile_bodyRadius);
        self.put_f32(
            goal + field::Vec4_x,
            self.f32(ledge + field::Vec4_x) + (radius * self.angleSin(yaw)),
        );
        self.put_f32(
            goal + field::Vec4_y,
            self.f32(ledge + field::Vec4_y)
                - (if self.isProfile30(actor) != 0 {
                    -220.0f32
                } else {
                    -180.0f32
                }),
        );
        self.put_f32(
            goal + field::Vec4_z,
            self.f32(ledge + field::Vec4_z) + (radius * self.angleCos(yaw)),
        );
        self.put_f32(goal + field::Vec4_w, 1.0f32);
        self.subtractVector(delta, goal, start);
        self.put_f32(delta + field::Vec4_w, 1.0f32);
        if self.traceTerrain(start, delta, hit, 0x860000, 0, 0) != 0 {
            return 1;
        }
        point = start;
        self.storeVector(point, goal);
        self.put_f32(
            delta + field::Vec4_x,
            self.put_f32(
                delta + field::Vec4_z,
                self.put_f32(delta + field::Vec4_w, 0.0f32),
            ),
        );
        self.put_f32(
            delta + field::Vec4_y,
            (if self.isProfile30(actor) != 0 {
                -220.0f32
            } else {
                -180.0f32
            }) - 30.0f32,
        );
        if self.traceTerrainContacts(
            start,
            self.f32((actor + 80) + field::Actor_radius),
            delta,
            hit,
            0x840000,
            0,
            contacts,
            16,
            count,
            0,
        ) != 0
        {
            if self.i16(hit + field::TerrainHit_count) != 0 {
                return 1;
            }
            i = 0;
            'cycle1: while i < self.i32(count) {
                contact = contacts + i * 48;
                self.copyTerrainFace(
                    hit + field::TerrainHit_otherFace,
                    self.i32(contact + field::Contact_triangle),
                );
                self.getFaceNormal(normal, hit + field::TerrainHit_otherFace);
                if (self.f32(normal + field::Vec4_y) > 0.699999988079071f32)
                    && (self.distanceSquaredXZ(start, contact + field::Contact_point)
                        < (radius * radius))
                {
                    return 1;
                }
                i = i.wrapping_add(1);
            }
        }
        0
    }
    pub(crate) fn alignFlatLedge(&self, actor: i32, ground: i32, useOther: i16) -> i32 {
        let locals = self.locals(288);
        let hit = locals.at(0);
        let delta = locals.at(240);
        let direction = locals.at(256);
        let start = locals.at(272);
        let mut point: i32 = 0;
        let mut out: i32 = 0;
        let mut face: i32 = 0;
        let mut x: f32 = 0.0f32;
        let mut z: f32 = 0.0f32;
        let mut yaw: f32 = 0.0f32;
        self.defaultVector(delta);
        self.defaultVector(direction);
        self.defaultVector(start);
        if useOther != 0 {
            point = ground + field::TerrainHit_otherPoint;
            face = ground + field::TerrainHit_otherFace;
        } else {
            point = ground + field::TerrainHit_point;
            face = ground + field::TerrainHit_face;
        }
        out = start;
        self.storeVector(out, actor + field::Actor_position);
        self.put_f32(
            delta + field::Vec4_x,
            self.f32(point + field::Vec4_x)
                - self.f32((actor + field::Actor_position) + field::Vec4_x),
        );
        self.put_f32(
            delta + field::Vec4_z,
            self.f32(point + field::Vec4_z)
                - self.f32((actor + field::Actor_position) + field::Vec4_z),
        );
        self.put_f32(
            delta + field::Vec4_y,
            self.put_f32(delta + field::Vec4_w, 0.0f32),
        );
        out = direction;
        self.normalizeXYZ(out, delta);
        x = self.f32(direction + field::Vec4_x) * self.f32((actor + 80) + field::Actor_radius);
        z = self.f32(direction + field::Vec4_z) * self.f32((actor + 80) + field::Actor_radius);
        {
            let place = start + field::Vec4_x;
            self.put_f32(place, self.f32(place) - x);
        };
        self.put_f32(
            start + field::Vec4_y,
            25.0f32 + self.f32(point + field::Vec4_y),
        );
        {
            let place = start + field::Vec4_z;
            self.put_f32(place, self.f32(place) - z);
        };
        {
            let place = delta + field::Vec4_x;
            self.put_f32(place, self.f32(place) + x);
        };
        {
            let place = delta + field::Vec4_z;
            self.put_f32(place, self.f32(place) + z);
        };
        if self.traceTerrain(start, delta, hit, 0x840000, 0, 1) != 0 {
            yaw = self.lockYaw(
                -self.f32(
                    ((hit + field::TerrainHit_face) + field::TerrainFace_normal) + field::Vec4_x,
                ),
                -self.f32(
                    ((hit + field::TerrainHit_face) + field::TerrainFace_normal) + field::Vec4_z,
                ),
            );
            if self.absoluteFloat(
                self.wrapAngle(self.f32((actor + field::Actor_rotation) + field::Vec4_y) - yaw),
            ) > 1.5707963705062866f32
            {
                return 0;
            }
            self.put_f32(
                (hit + field::TerrainHit_point) + field::Vec4_y,
                self.f32(point + field::Vec4_y),
            );
            if self.ledgePathBlocked(actor, hit + field::TerrainHit_point, yaw) != 0 {
                return 0;
            }
            out = actor + field::Actor_grappleGoal;
            self.storeVector(out, hit + field::TerrainHit_point);
            self.put_f32(actor + field::Actor_bodyYaw, yaw);
            self.put_u8(actor + field::Actor_ledgeSide, 0);
            return 1;
        }
        0
    }
    pub(crate) fn simpleLedgeFace(&self, face: i32) -> i32 {
        let locals = self.locals(32);
        let xAxis = locals.at(0);
        let zAxis = locals.at(16);
        let mut min: f32 = 0.0f32;
        let mut max: f32 = 0.0f32;
        self.memset(xAxis, 0, 16);
        self.put_f32(xAxis + 0, 1.0f32);
        self.put_f32(xAxis + 4, 0.0f32);
        self.put_f32(xAxis + 8, 0.0f32);
        self.put_f32(xAxis + 12, 0.0f32);
        self.memset(zAxis, 0, 16);
        self.put_f32(zAxis + 0, 0.0f32);
        self.put_f32(zAxis + 4, 0.0f32);
        self.put_f32(zAxis + 8, 1.0f32);
        self.put_f32(zAxis + 12, 0.0f32);
        if (self.u32(face + field::TerrainFace_tags) & 2) != 0 {
            return 1;
        }
        min = self.f32((face + field::TerrainFace_a) + field::Vec4_y);
        max = self.f32((face + field::TerrainFace_a) + field::Vec4_y);
        if self.f32((face + field::TerrainFace_b) + field::Vec4_y) < min {
            min = self.f32((face + field::TerrainFace_b) + field::Vec4_y);
        } else if self.f32((face + field::TerrainFace_b) + field::Vec4_y) > max {
            max = self.f32((face + field::TerrainFace_b) + field::Vec4_y);
        }
        if self.f32((face + field::TerrainFace_c) + field::Vec4_y) < min {
            min = self.f32((face + field::TerrainFace_c) + field::Vec4_y);
        } else if self.f32((face + field::TerrainFace_c) + field::Vec4_y) > max {
            max = self.f32((face + field::TerrainFace_c) + field::Vec4_y);
        }
        if self.absoluteFloat(min - max) < 20.0f32 {
            return 1;
        }
        if (self.absoluteFloat(self.f32((face + field::TerrainFace_normal) + field::Vec4_x))
            < 0.10000000149011612f32)
            || (self.absoluteFloat(self.f32((face + field::TerrainFace_normal) + field::Vec4_z))
                < 0.10000000149011612f32)
        {
            return 0;
        }
        1
    }
    pub(crate) fn checkLedge(&self, actor: i32, delta: i32, position: i32) -> i32 {
        let locals = self.locals(1024);
        let count = locals.at(0);
        let hit = locals.at(16);
        let contacts = locals.at(256);
        let mut face: i32 = 0;
        let mut found: i32 = 0;
        let mut useOther: i32 = 0;
        let mut blocked: i32 = 0;
        let mut direct: i32 = 0;
        let mut i: i32 = 0;
        let mut contact: i32 = 0;
        let mut out: i32 = 0;
        let mut minX: f32 = 0.0f32;
        let mut maxX: f32 = 0.0f32;
        let mut minZ: f32 = 0.0f32;
        let mut maxZ: f32 = 0.0f32;
        let mut height: f32 = 0.0f32;
        let mut block_id = 76;
        'jump: loop {
            match block_id {
                0 => {
                    break;
                }
                1 => {
                    return 0;
                    block_id = 0;
                    continue 'jump;
                }
                2 => {
                    self.setActorAction(actor, 26);
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) & !64);
                    };
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) | 64);
                    };
                    self.put_f32(
                        actor + field::Actor_ledgeYaw,
                        self.f32(actor + field::Actor_bodyYaw),
                    );
                    return 1;
                    block_id = 1;
                    continue 'jump;
                }
                3 => {
                    block_id = 2;
                    continue 'jump;
                }
                4 => {
                    return 0;
                    block_id = 3;
                    continue 'jump;
                }
                5 => {
                    block_id = if (self.f32((actor + field::Actor_grappleGoal) + field::Vec4_y)
                        - height)
                        > (if self.isProfile30(actor) != 0 {
                            -220.0f32
                        } else {
                            -180.0f32
                        }) {
                        4
                    } else {
                        3
                    };
                }
                6 => {
                    height = self.terrainHeight(actor + field::Actor_position, 0, 0x20000, 0);
                    block_id = 5;
                    continue 'jump;
                }
                7 => block_id = if self.isProfile30(actor) != 0 { 6 } else { 2 },
                8 => {
                    block_id = 7;
                    continue 'jump;
                }
                9 => block_id = if found != 0 { 8 } else { 1 },
                10 => {
                    block_id = 9;
                    continue 'jump;
                }
                11 => {
                    block_id = 10;
                    continue 'jump;
                }
                12 => {
                    block_id = 11;
                    continue 'jump;
                }
                13 => {
                    self.put_u8(actor + field::Actor_flatLedge, 1);
                    found = 1;
                    block_id = 12;
                    continue 'jump;
                }
                14 => {
                    {
                        let place = actor + field::Actor_ledgeFlags;
                        self.put_u16(place, ((self.u16(place) as i32) | 128) as u16);
                    };
                    block_id = 13;
                    continue 'jump;
                }
                15 => {
                    block_id = if (minX < 20.0f32) || (minZ < 20.0f32) {
                        14
                    } else {
                        13
                    };
                }
                16 => {
                    minX = maxX - minX;
                    minZ = maxZ - minZ;
                    block_id = 15;
                    continue 'jump;
                }
                17 => {
                    minZ = self.f32((face + field::TerrainFace_c) + field::Vec4_z);
                    block_id = 16;
                    continue 'jump;
                }
                18 => {
                    maxZ = self.f32((face + field::TerrainFace_c) + field::Vec4_z);
                    block_id = 16;
                    continue 'jump;
                }
                19 => {
                    block_id = if self.f32((face + field::TerrainFace_c) + field::Vec4_z) > maxZ {
                        18
                    } else {
                        16
                    };
                }
                20 => {
                    block_id = if self.f32((face + field::TerrainFace_c) + field::Vec4_z) < minZ {
                        17
                    } else {
                        19
                    };
                }
                21 => {
                    block_id = 20;
                    continue 'jump;
                }
                22 => {
                    minX = self.f32((face + field::TerrainFace_c) + field::Vec4_x);
                    block_id = 21;
                    continue 'jump;
                }
                23 => {
                    maxX = self.f32((face + field::TerrainFace_c) + field::Vec4_x);
                    block_id = 21;
                    continue 'jump;
                }
                24 => {
                    block_id = if self.f32((face + field::TerrainFace_c) + field::Vec4_x) > maxX {
                        23
                    } else {
                        21
                    };
                }
                25 => {
                    block_id = if self.f32((face + field::TerrainFace_c) + field::Vec4_x) < minX {
                        22
                    } else {
                        24
                    };
                }
                26 => {
                    block_id = 25;
                    continue 'jump;
                }
                27 => {
                    minZ = self.f32((face + field::TerrainFace_b) + field::Vec4_z);
                    block_id = 26;
                    continue 'jump;
                }
                28 => {
                    maxZ = self.f32((face + field::TerrainFace_b) + field::Vec4_z);
                    block_id = 26;
                    continue 'jump;
                }
                29 => {
                    block_id = if self.f32((face + field::TerrainFace_b) + field::Vec4_z) > maxZ {
                        28
                    } else {
                        26
                    };
                }
                30 => {
                    block_id = if self.f32((face + field::TerrainFace_b) + field::Vec4_z) < minZ {
                        27
                    } else {
                        29
                    };
                }
                31 => {
                    block_id = 30;
                    continue 'jump;
                }
                32 => {
                    minX = self.f32((face + field::TerrainFace_b) + field::Vec4_x);
                    block_id = 31;
                    continue 'jump;
                }
                33 => {
                    maxX = self.f32((face + field::TerrainFace_b) + field::Vec4_x);
                    block_id = 31;
                    continue 'jump;
                }
                34 => {
                    block_id = if self.f32((face + field::TerrainFace_b) + field::Vec4_x) > maxX {
                        33
                    } else {
                        31
                    };
                }
                35 => {
                    block_id = if self.f32((face + field::TerrainFace_b) + field::Vec4_x) < minX {
                        32
                    } else {
                        34
                    };
                }
                36 => {
                    minX = self.f32((face + field::TerrainFace_a) + field::Vec4_x);
                    maxX = self.f32((face + field::TerrainFace_a) + field::Vec4_x);
                    minZ = self.f32((face + field::TerrainFace_a) + field::Vec4_z);
                    maxZ = self.f32((face + field::TerrainFace_a) + field::Vec4_z);
                    self.put_u16(actor + field::Actor_ledgeFlags, 64);
                    block_id = 35;
                    continue 'jump;
                }
                37 => {
                    block_id = if self.alignFlatLedge(actor, hit, useOther as i16) != 0 {
                        36
                    } else {
                        12
                    };
                }
                38 => {
                    block_id = 37;
                    continue 'jump;
                }
                39 => {
                    self.put_u16(actor + field::Actor_ledgeFlags, 64);
                    self.put_u8(actor + field::Actor_flatLedge, 0);
                    found = 1;
                    block_id = 11;
                    continue 'jump;
                }
                40 => {
                    block_id = if self.alignSlopedLedge(actor, hit, useOther as i16) != 0 {
                        39
                    } else {
                        11
                    };
                }
                41 => {
                    block_id = if self.simpleLedgeFace(face) != 0 {
                        38
                    } else {
                        40
                    }
                }
                42 => {
                    self.put_u8(
                        actor + field::Actor_terrainIndex,
                        (self.u32(face + field::TerrainFace_tags).wrapping_shr(8) & 7) as u8,
                    );
                    block_id = 41;
                    continue 'jump;
                }
                43 => {
                    block_id = 42;
                    continue 'jump;
                }
                44 => {
                    block_id = 9;
                    continue 'jump;
                    block_id = 43;
                    continue 'jump;
                }
                45 => {
                    return 0;
                    block_id = 44;
                    continue 'jump;
                }
                46 => block_id = if blocked != 0 { 45 } else { 44 },
                47 => {
                    block_id = 46;
                    continue 'jump;
                }
                48 => block_id = if i >= self.i32(count) { 47 } else { 43 },
                49 => {
                    block_id = 48;
                    continue 'jump;
                }
                50 => block_id = if i < self.i32(count) { 55 } else { 49 },
                51 => {
                    i = i.wrapping_add(1);
                    block_id = 50;
                    continue 'jump;
                }
                52 => {
                    block_id = 51;
                    continue 'jump;
                }
                53 => {
                    out = hit + field::TerrainHit_otherPoint;
                    self.storeVector(out, contact + field::Contact_point);
                    block_id = 49;
                    continue 'jump;
                    block_id = 52;
                    continue 'jump;
                }
                54 => {
                    block_id = if !((self.u32(face + field::TerrainFace_tags) & 0x850000) != 0)
                        && (self.f32((contact + field::Contact_point) + field::Vec4_y)
                            <= (self.f32(position + field::Vec4_y)
                                + self.f32(delta + field::Vec4_y)))
                    {
                        53
                    } else {
                        52
                    };
                }
                55 => {
                    contact = contacts + i * 48;
                    self.copyTerrainFace(
                        hit + field::TerrainHit_otherFace,
                        self.i32(contact + field::Contact_triangle),
                    );
                    face = hit + field::TerrainHit_otherFace;
                    useOther = 1;
                    block_id = 54;
                    continue 'jump;
                }
                56 => {
                    i = 0;
                    block_id = 50;
                    continue 'jump;
                }
                57 => {
                    block_id = 56;
                    continue 'jump;
                }
                58 => block_id = if !(direct != 0) { 57 } else { 42 },
                59 => {
                    block_id = 58;
                    continue 'jump;
                }
                60 => {
                    block_id = 59;
                    continue 'jump;
                }
                61 => {
                    blocked = 1;
                    block_id = 60;
                    continue 'jump;
                }
                62 => {
                    direct = 1;
                    block_id = 60;
                    continue 'jump;
                }
                63 => {
                    block_id = if (self.u32(face + field::TerrainFace_tags) & 0x850000) != 0 {
                        61
                    } else {
                        62
                    };
                }
                64 => {
                    face = hit + field::TerrainHit_face;
                    block_id = 63;
                    continue 'jump;
                }
                65 => {
                    block_id = if self.i16(hit + field::TerrainHit_count) != 0 {
                        64
                    } else {
                        59
                    };
                }
                66 => {
                    block_id = 65;
                    continue 'jump;
                }
                67 => {
                    block_id = if self.traceTerrainContacts(
                        position,
                        self.f32((actor + 80) + field::Actor_radius),
                        delta,
                        hit,
                        0x860000,
                        0,
                        contacts,
                        16,
                        count,
                        1,
                    ) != 0
                    {
                        66
                    } else {
                        10
                    };
                }
                68 => {
                    block_id = 67;
                    continue 'jump;
                }
                69 => {
                    block_id = 68;
                    continue 'jump;
                }
                70 => {
                    return 0;
                    block_id = 69;
                    continue 'jump;
                }
                71 => {
                    block_id = if (self.u32(data::controlMask)
                        & ((1 as i32)
                            .wrapping_shl((self.i16(actor + field::Actor_slot) as i32) as u32)
                            as u32))
                        != 0
                    {
                        70
                    } else {
                        69
                    };
                }
                72 => {
                    block_id = 71;
                    continue 'jump;
                }
                73 => {
                    return 0;
                    block_id = 68;
                    continue 'jump;
                }
                74 => {
                    block_id = if (self.u32(data::controlMask) & 4) != 0 {
                        73
                    } else {
                        68
                    };
                }
                75 => block_id = if self.isPlayer(actor) != 0 { 72 } else { 74 },
                76 => {
                    found = 0;
                    useOther = 0;
                    blocked = 0;
                    direct = 0;
                    block_id = 75;
                    continue 'jump;
                }
                _ => unreachable!(),
            }
        }
        0
    }
    pub(crate) fn alignSlopedLedge(&self, actor: i32, ground: i32, useOther: i16) -> i32 {
        let locals = self.locals(32);
        let approach = locals.at(0);
        let goal = locals.at(16);
        let mut face: i32 = 0;
        let mut point: i32 = 0;
        let mut out: i32 = 0;
        let mut steep: i32 = 0;
        let mut minX: f32 = 0.0f32;
        let mut maxX: f32 = 0.0f32;
        let mut minZ: f32 = 0.0f32;
        let mut maxZ: f32 = 0.0f32;
        let mut minY: f32 = 0.0f32;
        let mut maxY: f32 = 0.0f32;
        let mut yAtMinX: f32 = 0.0f32;
        let mut yAtMaxX: f32 = 0.0f32;
        let mut yAtMinZ: f32 = 0.0f32;
        let mut yAtMaxZ: f32 = 0.0f32;
        let mut startX: f32 = 0.0f32;
        let mut endX: f32 = 0.0f32;
        let mut startZ: f32 = 0.0f32;
        let mut endZ: f32 = 0.0f32;
        let mut slope: f32 = 0.0f32;
        let mut intercept: f32 = 0.0f32;
        let mut yaw: f32 = 0.0f32;
        let mut x: f32 = 0.0f32;
        let mut z: f32 = 0.0f32;
        let mut block_id = 156;
        'jump: loop {
            match block_id {
                0 => {
                    break;
                }
                1 => {
                    return 1;
                    block_id = 0;
                    continue 'jump;
                }
                2 => {
                    self.put_u16(actor + field::Actor_ledgeFlags, 128);
                    block_id = 1;
                    continue 'jump;
                }
                3 => {
                    block_id = if ((maxX - minX) <= 25.0f32) || ((maxZ - minZ) <= 25.0f32) {
                        2
                    } else {
                        1
                    };
                }
                4 => {
                    out = actor + field::Actor_grappleGoal;
                    self.storeVector(out, goal);
                    self.put_f32(actor + field::Actor_bodyYaw, yaw);
                    self.put_u8(actor + field::Actor_ledgeSide, steep as u8);
                    block_id = 3;
                    continue 'jump;
                }
                5 => {
                    return 0;
                    block_id = 4;
                    continue 'jump;
                }
                6 => {
                    block_id = if self.ledgePathBlocked(actor, goal, yaw) != 0 {
                        5
                    } else {
                        4
                    };
                }
                7 => {
                    block_id = 6;
                    continue 'jump;
                }
                8 => {
                    return 0;
                    block_id = 7;
                    continue 'jump;
                }
                9 => {
                    block_id =
                        if self.absoluteFloat(self.wrapAngle(
                            self.f32((actor + field::Actor_rotation) + field::Vec4_y) - yaw,
                        )) > 1.5707963705062866f32
                        {
                            8
                        } else {
                            7
                        };
                }
                10 => {
                    block_id = 9;
                    continue 'jump;
                }
                11 => {
                    yaw = 3.1415927410125732f32;
                    self.put_f32(goal + field::Vec4_x, x);
                    self.put_f32(goal + field::Vec4_z, minZ);
                    block_id = 10;
                    continue 'jump;
                }
                12 => {
                    steep = 0;
                    block_id = 11;
                    continue 'jump;
                }
                13 => {
                    self.put_f32(
                        goal + field::Vec4_y,
                        yAtMinX + (((x - minX) * (yAtMaxX - yAtMinX)) / (maxX - minX)),
                    );
                    block_id = 12;
                    continue 'jump;
                }
                14 => {
                    self.put_f32(goal + field::Vec4_y, yAtMinX);
                    block_id = 12;
                    continue 'jump;
                }
                15 => block_id = if maxX != minX { 13 } else { 14 },
                16 => {
                    block_id = 15;
                    continue 'jump;
                }
                17 => {
                    self.put_f32(goal + field::Vec4_y, yAtMinZ);
                    steep = 1;
                    block_id = 11;
                    continue 'jump;
                }
                18 => {
                    return 0;
                    block_id = 17;
                    continue 'jump;
                }
                19 => {
                    block_id = if (steep != 0) && (yAtMinZ == minY) {
                        18
                    } else {
                        17
                    }
                }
                20 => {
                    block_id = 19;
                    continue 'jump;
                }
                21 => {
                    block_id = if (self.f32((face + field::TerrainFace_normal) + field::Vec4_z)
                        < 0.10000000149011612f32)
                        && (self.f32((face + field::TerrainFace_normal) + field::Vec4_z)
                            > -0.10000000149011612f32)
                    {
                        16
                    } else {
                        20
                    };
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
                    return 0;
                    block_id = 23;
                    continue 'jump;
                }
                25 => {
                    block_id = if !((((maxX
                        == self.f32((face + field::TerrainFace_a) + field::Vec4_x))
                        && (minZ == self.f32((face + field::TerrainFace_a) + field::Vec4_z)))
                        || ((maxX == self.f32((face + field::TerrainFace_b) + field::Vec4_x))
                            && (minZ == self.f32((face + field::TerrainFace_b) + field::Vec4_z))))
                        || ((maxX == self.f32((face + field::TerrainFace_c) + field::Vec4_x))
                            && (minZ == self.f32((face + field::TerrainFace_c) + field::Vec4_z))))
                    {
                        24
                    } else {
                        23
                    };
                }
                26 => {
                    block_id = 25;
                    continue 'jump;
                }
                27 => {
                    return 0;
                    block_id = 26;
                    continue 'jump;
                }
                28 => {
                    block_id = if !((((minX
                        == self.f32((face + field::TerrainFace_a) + field::Vec4_x))
                        && (minZ == self.f32((face + field::TerrainFace_a) + field::Vec4_z)))
                        || ((minX == self.f32((face + field::TerrainFace_b) + field::Vec4_x))
                            && (minZ == self.f32((face + field::TerrainFace_b) + field::Vec4_z))))
                        || ((minX == self.f32((face + field::TerrainFace_c) + field::Vec4_x))
                            && (minZ == self.f32((face + field::TerrainFace_c) + field::Vec4_z))))
                    {
                        27
                    } else {
                        26
                    };
                }
                29 => {
                    block_id = 28;
                    continue 'jump;
                }
                30 => {
                    block_id = if (self.u32(face + field::TerrainFace_tags) & 0x8000000) != 0 {
                        29
                    } else {
                        22
                    };
                }
                31 => {
                    block_id = 30;
                    continue 'jump;
                }
                32 => {
                    block_id = 108;
                    continue 'jump;
                    block_id = 31;
                    continue 'jump;
                }
                33 => {
                    block_id = if !((minX <= x) && (x <= maxX)) {
                        32
                    } else {
                        31
                    }
                }
                34 => {
                    x = if 0.0f32 != slope {
                        (minZ - intercept) / slope
                    } else {
                        self.f32(point + field::Vec4_x)
                    };
                    block_id = 33;
                    continue 'jump;
                }
                35 => {
                    yaw = 0.0f32;
                    self.put_f32(goal + field::Vec4_x, x);
                    self.put_f32(goal + field::Vec4_z, maxZ);
                    block_id = 10;
                    continue 'jump;
                }
                36 => {
                    steep = 0;
                    block_id = 35;
                    continue 'jump;
                }
                37 => {
                    self.put_f32(
                        goal + field::Vec4_y,
                        yAtMinX + (((x - minX) * (yAtMaxX - yAtMinX)) / (maxX - minX)),
                    );
                    block_id = 36;
                    continue 'jump;
                }
                38 => {
                    self.put_f32(goal + field::Vec4_y, yAtMinX);
                    block_id = 36;
                    continue 'jump;
                }
                39 => block_id = if maxX != minX { 37 } else { 38 },
                40 => {
                    block_id = 39;
                    continue 'jump;
                }
                41 => {
                    self.put_f32(goal + field::Vec4_y, yAtMaxZ);
                    steep = 1;
                    block_id = 35;
                    continue 'jump;
                }
                42 => {
                    return 0;
                    block_id = 41;
                    continue 'jump;
                }
                43 => {
                    block_id = if (steep != 0) && (yAtMaxZ == minY) {
                        42
                    } else {
                        41
                    }
                }
                44 => {
                    block_id = 43;
                    continue 'jump;
                }
                45 => {
                    block_id = if (self.f32((face + field::TerrainFace_normal) + field::Vec4_z)
                        < 0.10000000149011612f32)
                        && (self.f32((face + field::TerrainFace_normal) + field::Vec4_z)
                            > -0.10000000149011612f32)
                    {
                        40
                    } else {
                        44
                    };
                }
                46 => {
                    block_id = 45;
                    continue 'jump;
                }
                47 => {
                    block_id = 46;
                    continue 'jump;
                }
                48 => {
                    return 0;
                    block_id = 47;
                    continue 'jump;
                }
                49 => {
                    block_id = if !((((maxX
                        == self.f32((face + field::TerrainFace_a) + field::Vec4_x))
                        && (maxZ == self.f32((face + field::TerrainFace_a) + field::Vec4_z)))
                        || ((maxX == self.f32((face + field::TerrainFace_b) + field::Vec4_x))
                            && (maxZ == self.f32((face + field::TerrainFace_b) + field::Vec4_z))))
                        || ((maxX == self.f32((face + field::TerrainFace_c) + field::Vec4_x))
                            && (maxZ == self.f32((face + field::TerrainFace_c) + field::Vec4_z))))
                    {
                        48
                    } else {
                        47
                    };
                }
                50 => {
                    block_id = 49;
                    continue 'jump;
                }
                51 => {
                    return 0;
                    block_id = 50;
                    continue 'jump;
                }
                52 => {
                    block_id = if !((((minX
                        == self.f32((face + field::TerrainFace_a) + field::Vec4_x))
                        && (maxZ == self.f32((face + field::TerrainFace_a) + field::Vec4_z)))
                        || ((minX == self.f32((face + field::TerrainFace_b) + field::Vec4_x))
                            && (maxZ == self.f32((face + field::TerrainFace_b) + field::Vec4_z))))
                        || ((minX == self.f32((face + field::TerrainFace_c) + field::Vec4_x))
                            && (maxZ == self.f32((face + field::TerrainFace_c) + field::Vec4_z))))
                    {
                        51
                    } else {
                        50
                    };
                }
                53 => {
                    block_id = 52;
                    continue 'jump;
                }
                54 => {
                    block_id = if (self.u32(face + field::TerrainFace_tags) & 0x8000000) != 0 {
                        53
                    } else {
                        46
                    };
                }
                55 => {
                    block_id = 54;
                    continue 'jump;
                }
                56 => {
                    block_id = 108;
                    continue 'jump;
                    block_id = 55;
                    continue 'jump;
                }
                57 => {
                    block_id = if !((minX <= x) && (x <= maxX)) {
                        56
                    } else {
                        55
                    }
                }
                58 => {
                    x = if 0.0f32 != slope {
                        (maxZ - intercept) / slope
                    } else {
                        self.f32(point + field::Vec4_x)
                    };
                    block_id = 57;
                    continue 'jump;
                }
                59 => {
                    yaw = -1.5707963705062866f32;
                    self.put_f32(goal + field::Vec4_x, minX);
                    self.put_f32(goal + field::Vec4_z, z);
                    block_id = 10;
                    continue 'jump;
                }
                60 => {
                    steep = 0;
                    block_id = 59;
                    continue 'jump;
                }
                61 => {
                    self.put_f32(
                        goal + field::Vec4_y,
                        yAtMinZ + (((z - minZ) * (yAtMaxZ - yAtMinZ)) / (maxZ - minZ)),
                    );
                    block_id = 60;
                    continue 'jump;
                }
                62 => {
                    self.put_f32(goal + field::Vec4_y, yAtMinZ);
                    block_id = 60;
                    continue 'jump;
                }
                63 => block_id = if maxZ != minZ { 61 } else { 62 },
                64 => {
                    block_id = 63;
                    continue 'jump;
                }
                65 => {
                    self.put_f32(goal + field::Vec4_y, yAtMinX);
                    steep = 1;
                    block_id = 59;
                    continue 'jump;
                }
                66 => {
                    return 0;
                    block_id = 65;
                    continue 'jump;
                }
                67 => {
                    block_id = if (steep != 0) && (yAtMinX == minY) {
                        66
                    } else {
                        65
                    }
                }
                68 => {
                    block_id = 67;
                    continue 'jump;
                }
                69 => {
                    block_id = if (self.f32((face + field::TerrainFace_normal) + field::Vec4_x)
                        < 0.10000000149011612f32)
                        && (self.f32((face + field::TerrainFace_normal) + field::Vec4_x)
                            > -0.10000000149011612f32)
                    {
                        64
                    } else {
                        68
                    };
                }
                70 => {
                    block_id = 69;
                    continue 'jump;
                }
                71 => {
                    block_id = 70;
                    continue 'jump;
                }
                72 => {
                    return 0;
                    block_id = 71;
                    continue 'jump;
                }
                73 => {
                    block_id = if !((((minX
                        == self.f32((face + field::TerrainFace_a) + field::Vec4_x))
                        && (maxZ == self.f32((face + field::TerrainFace_a) + field::Vec4_z)))
                        || ((minX == self.f32((face + field::TerrainFace_b) + field::Vec4_x))
                            && (maxZ == self.f32((face + field::TerrainFace_b) + field::Vec4_z))))
                        || ((minX == self.f32((face + field::TerrainFace_c) + field::Vec4_x))
                            && (maxZ == self.f32((face + field::TerrainFace_c) + field::Vec4_z))))
                    {
                        72
                    } else {
                        71
                    };
                }
                74 => {
                    block_id = 73;
                    continue 'jump;
                }
                75 => {
                    return 0;
                    block_id = 74;
                    continue 'jump;
                }
                76 => {
                    block_id = if !((((minX
                        == self.f32((face + field::TerrainFace_a) + field::Vec4_x))
                        && (minZ == self.f32((face + field::TerrainFace_a) + field::Vec4_z)))
                        || ((minX == self.f32((face + field::TerrainFace_b) + field::Vec4_x))
                            && (minZ == self.f32((face + field::TerrainFace_b) + field::Vec4_z))))
                        || ((minX == self.f32((face + field::TerrainFace_c) + field::Vec4_x))
                            && (minZ == self.f32((face + field::TerrainFace_c) + field::Vec4_z))))
                    {
                        75
                    } else {
                        74
                    };
                }
                77 => {
                    block_id = 76;
                    continue 'jump;
                }
                78 => {
                    block_id = if (self.u32(face + field::TerrainFace_tags) & 0x8000000) != 0 {
                        77
                    } else {
                        70
                    };
                }
                79 => {
                    block_id = 78;
                    continue 'jump;
                }
                80 => {
                    block_id = 108;
                    continue 'jump;
                    block_id = 79;
                    continue 'jump;
                }
                81 => {
                    block_id = if !((minZ <= z) && (z <= maxZ)) {
                        80
                    } else {
                        79
                    }
                }
                82 => {
                    z = intercept + (slope * minX);
                    block_id = 81;
                    continue 'jump;
                }
                83 => {
                    yaw = 1.5707963705062866f32;
                    self.put_f32(goal + field::Vec4_x, maxX);
                    self.put_f32(goal + field::Vec4_z, z);
                    block_id = 10;
                    continue 'jump;
                }
                84 => {
                    steep = 0;
                    block_id = 83;
                    continue 'jump;
                }
                85 => {
                    self.put_f32(
                        goal + field::Vec4_y,
                        yAtMinZ + (((z - minZ) * (yAtMaxZ - yAtMinZ)) / (maxZ - minZ)),
                    );
                    block_id = 84;
                    continue 'jump;
                }
                86 => {
                    self.put_f32(goal + field::Vec4_y, yAtMinZ);
                    block_id = 84;
                    continue 'jump;
                }
                87 => block_id = if maxZ != minZ { 85 } else { 86 },
                88 => {
                    block_id = 87;
                    continue 'jump;
                }
                89 => {
                    self.put_f32(goal + field::Vec4_y, yAtMaxX);
                    steep = 1;
                    block_id = 83;
                    continue 'jump;
                }
                90 => {
                    return 0;
                    block_id = 89;
                    continue 'jump;
                }
                91 => {
                    block_id = if (steep != 0) && (yAtMaxX == minY) {
                        90
                    } else {
                        89
                    }
                }
                92 => {
                    block_id = 91;
                    continue 'jump;
                }
                93 => {
                    block_id = if (self.f32((face + field::TerrainFace_normal) + field::Vec4_x)
                        < 0.10000000149011612f32)
                        && (self.f32((face + field::TerrainFace_normal) + field::Vec4_x)
                            > -0.10000000149011612f32)
                    {
                        88
                    } else {
                        92
                    };
                }
                94 => {
                    block_id = 93;
                    continue 'jump;
                }
                95 => {
                    block_id = 94;
                    continue 'jump;
                }
                96 => {
                    return 0;
                    block_id = 95;
                    continue 'jump;
                }
                97 => {
                    block_id = if !((((maxX
                        == self.f32((face + field::TerrainFace_a) + field::Vec4_x))
                        && (maxZ == self.f32((face + field::TerrainFace_a) + field::Vec4_z)))
                        || ((maxX == self.f32((face + field::TerrainFace_b) + field::Vec4_x))
                            && (maxZ == self.f32((face + field::TerrainFace_b) + field::Vec4_z))))
                        || ((maxX == self.f32((face + field::TerrainFace_c) + field::Vec4_x))
                            && (maxZ == self.f32((face + field::TerrainFace_c) + field::Vec4_z))))
                    {
                        96
                    } else {
                        95
                    };
                }
                98 => {
                    block_id = 97;
                    continue 'jump;
                }
                99 => {
                    return 0;
                    block_id = 98;
                    continue 'jump;
                }
                100 => {
                    block_id = if !((((maxX
                        == self.f32((face + field::TerrainFace_a) + field::Vec4_x))
                        && (minZ == self.f32((face + field::TerrainFace_a) + field::Vec4_z)))
                        || ((maxX == self.f32((face + field::TerrainFace_b) + field::Vec4_x))
                            && (minZ == self.f32((face + field::TerrainFace_b) + field::Vec4_z))))
                        || ((maxX == self.f32((face + field::TerrainFace_c) + field::Vec4_x))
                            && (minZ == self.f32((face + field::TerrainFace_c) + field::Vec4_z))))
                    {
                        99
                    } else {
                        98
                    };
                }
                101 => {
                    block_id = 100;
                    continue 'jump;
                }
                102 => {
                    block_id = if (self.u32(face + field::TerrainFace_tags) & 0x8000000) != 0 {
                        101
                    } else {
                        94
                    };
                }
                103 => {
                    block_id = 102;
                    continue 'jump;
                }
                104 => {
                    block_id = 108;
                    continue 'jump;
                    block_id = 103;
                    continue 'jump;
                }
                105 => {
                    block_id = if !((minZ <= z) && (z <= maxZ)) {
                        104
                    } else {
                        103
                    }
                }
                106 => {
                    z = intercept + (slope * maxX);
                    block_id = 105;
                    continue 'jump;
                }
                107 => {
                    block_id = 10;
                    continue 'jump;
                }
                108 => {
                    return 0;
                    block_id = 107;
                    continue 'jump;
                }
                109 => {
                    block_id = 108;
                    continue 'jump;
                }
                110 => {
                    block_id = if (startX <= maxX) && (maxX <= endX) {
                        106
                    } else {
                        109
                    };
                }
                111 => {
                    block_id = if (startX <= minX) && (minX <= endX) {
                        82
                    } else {
                        110
                    };
                }
                112 => {
                    block_id = if (startZ <= maxZ) && (maxZ <= endZ) {
                        58
                    } else {
                        111
                    };
                }
                113 => {
                    block_id = if (startZ <= minZ) && (minZ <= endZ) {
                        34
                    } else {
                        112
                    };
                }
                114 => {
                    block_id = 113;
                    continue 'jump;
                }
                115 => {
                    startZ = self.f32(point + field::Vec4_z);
                    endZ = self.f32(approach + field::Vec4_z);
                    block_id = 114;
                    continue 'jump;
                }
                116 => {
                    startZ = self.f32(approach + field::Vec4_z);
                    endZ = self.f32(point + field::Vec4_z);
                    block_id = 114;
                    continue 'jump;
                }
                117 => {
                    block_id =
                        if self.f32(point + field::Vec4_z) < self.f32(approach + field::Vec4_z) {
                            115
                        } else {
                            116
                        };
                }
                118 => {
                    block_id = 117;
                    continue 'jump;
                }
                119 => {
                    startX = self.f32(point + field::Vec4_x);
                    endX = self.f32(approach + field::Vec4_x);
                    block_id = 118;
                    continue 'jump;
                }
                120 => {
                    startX = self.f32(approach + field::Vec4_x);
                    endX = self.f32(point + field::Vec4_x);
                    block_id = 118;
                    continue 'jump;
                }
                121 => {
                    block_id =
                        if self.f32(point + field::Vec4_x) < self.f32(approach + field::Vec4_x) {
                            119
                        } else {
                            120
                        };
                }
                122 => {
                    self.put_f32(
                        approach + field::Vec4_x,
                        self.f32(point + field::Vec4_x)
                            - (self.f32((actor + field::Actor_position) + field::Vec4_x)
                                + (100.0f32
                                    * self.angleSin(
                                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                                    ))),
                    );
                    self.put_f32(
                        approach + field::Vec4_z,
                        self.f32(point + field::Vec4_z)
                            - (self.f32((actor + field::Actor_position) + field::Vec4_z)
                                + (100.0f32
                                    * self.angleCos(
                                        self.f32((actor + field::Actor_rotation) + field::Vec4_y),
                                    ))),
                    );
                    self.put_f32(
                        approach + field::Vec4_y,
                        self.put_f32(approach + field::Vec4_w, 0.0f32),
                    );
                    slope = if 0.0f32 == self.f32(approach + field::Vec4_x) {
                        0.0f32
                    } else {
                        self.f32(approach + field::Vec4_z) / self.f32(approach + field::Vec4_x)
                    };
                    intercept =
                        self.f32(point + field::Vec4_z) - (slope * self.f32(point + field::Vec4_x));
                    self.normalizeInPlace(approach);
                    out = approach;
                    self.scaleVectorXYZ(out, -40.0f32);
                    {
                        let place = approach + field::Vec4_x;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + self.f32((actor + field::Actor_position) + field::Vec4_x),
                        );
                    };
                    {
                        let place = approach + field::Vec4_z;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + self.f32((actor + field::Actor_position) + field::Vec4_z),
                        );
                    };
                    block_id = 121;
                    continue 'jump;
                }
                123 => {
                    minZ = self.f32((face + field::TerrainFace_c) + field::Vec4_z);
                    yAtMinZ = self.f32((face + field::TerrainFace_c) + field::Vec4_y);
                    block_id = 122;
                    continue 'jump;
                }
                124 => {
                    maxZ = self.f32((face + field::TerrainFace_c) + field::Vec4_z);
                    yAtMaxZ = self.f32((face + field::TerrainFace_c) + field::Vec4_y);
                    block_id = 122;
                    continue 'jump;
                }
                125 => {
                    block_id = if self.f32((face + field::TerrainFace_c) + field::Vec4_z) > maxZ {
                        124
                    } else {
                        122
                    };
                }
                126 => {
                    block_id = if self.f32((face + field::TerrainFace_c) + field::Vec4_z) < minZ {
                        123
                    } else {
                        125
                    };
                }
                127 => {
                    block_id = 126;
                    continue 'jump;
                }
                128 => {
                    minX = self.f32((face + field::TerrainFace_c) + field::Vec4_x);
                    yAtMinX = self.f32((face + field::TerrainFace_c) + field::Vec4_y);
                    block_id = 127;
                    continue 'jump;
                }
                129 => {
                    maxX = self.f32((face + field::TerrainFace_c) + field::Vec4_x);
                    yAtMaxX = self.f32((face + field::TerrainFace_c) + field::Vec4_y);
                    block_id = 127;
                    continue 'jump;
                }
                130 => {
                    block_id = if self.f32((face + field::TerrainFace_c) + field::Vec4_x) > maxX {
                        129
                    } else {
                        127
                    };
                }
                131 => {
                    block_id = if self.f32((face + field::TerrainFace_c) + field::Vec4_x) < minX {
                        128
                    } else {
                        130
                    };
                }
                132 => {
                    block_id = 131;
                    continue 'jump;
                }
                133 => {
                    minZ = self.f32((face + field::TerrainFace_b) + field::Vec4_z);
                    yAtMinZ = self.f32((face + field::TerrainFace_b) + field::Vec4_y);
                    block_id = 132;
                    continue 'jump;
                }
                134 => {
                    maxZ = self.f32((face + field::TerrainFace_b) + field::Vec4_z);
                    yAtMaxZ = self.f32((face + field::TerrainFace_b) + field::Vec4_y);
                    block_id = 132;
                    continue 'jump;
                }
                135 => {
                    block_id = if self.f32((face + field::TerrainFace_b) + field::Vec4_z) > maxZ {
                        134
                    } else {
                        132
                    };
                }
                136 => {
                    block_id = if self.f32((face + field::TerrainFace_b) + field::Vec4_z) < minZ {
                        133
                    } else {
                        135
                    };
                }
                137 => {
                    block_id = 136;
                    continue 'jump;
                }
                138 => {
                    minX = self.f32((face + field::TerrainFace_b) + field::Vec4_x);
                    yAtMinX = self.f32((face + field::TerrainFace_b) + field::Vec4_y);
                    block_id = 137;
                    continue 'jump;
                }
                139 => {
                    maxX = self.f32((face + field::TerrainFace_b) + field::Vec4_x);
                    yAtMaxX = self.f32((face + field::TerrainFace_b) + field::Vec4_y);
                    block_id = 137;
                    continue 'jump;
                }
                140 => {
                    block_id = if self.f32((face + field::TerrainFace_b) + field::Vec4_x) > maxX {
                        139
                    } else {
                        137
                    };
                }
                141 => {
                    block_id = if self.f32((face + field::TerrainFace_b) + field::Vec4_x) < minX {
                        138
                    } else {
                        140
                    };
                }
                142 => {
                    block_id = 141;
                    continue 'jump;
                }
                143 => {
                    minY = self.f32((face + field::TerrainFace_c) + field::Vec4_y);
                    block_id = 142;
                    continue 'jump;
                }
                144 => {
                    maxY = self.f32((face + field::TerrainFace_c) + field::Vec4_y);
                    block_id = 142;
                    continue 'jump;
                }
                145 => {
                    block_id = if self.f32((face + field::TerrainFace_c) + field::Vec4_y) > maxY {
                        144
                    } else {
                        142
                    };
                }
                146 => {
                    block_id = if self.f32((face + field::TerrainFace_c) + field::Vec4_y) < minY {
                        143
                    } else {
                        145
                    };
                }
                147 => {
                    block_id = 146;
                    continue 'jump;
                }
                148 => {
                    minY = self.f32((face + field::TerrainFace_b) + field::Vec4_y);
                    block_id = 147;
                    continue 'jump;
                }
                149 => {
                    maxY = self.f32((face + field::TerrainFace_b) + field::Vec4_y);
                    block_id = 147;
                    continue 'jump;
                }
                150 => {
                    block_id = if self.f32((face + field::TerrainFace_b) + field::Vec4_y) > maxY {
                        149
                    } else {
                        147
                    };
                }
                151 => {
                    block_id = if self.f32((face + field::TerrainFace_b) + field::Vec4_y) < minY {
                        148
                    } else {
                        150
                    };
                }
                152 => {
                    steep = (self.f32((face + field::TerrainFace_normal) + field::Vec4_y)
                        > -0.9700000286102295f32) as i32;
                    minX = self.f32((face + field::TerrainFace_a) + field::Vec4_x);
                    yAtMinX = self.f32((face + field::TerrainFace_a) + field::Vec4_y);
                    maxX = self.f32((face + field::TerrainFace_a) + field::Vec4_x);
                    yAtMaxX = self.f32((face + field::TerrainFace_a) + field::Vec4_y);
                    minZ = self.f32((face + field::TerrainFace_a) + field::Vec4_z);
                    yAtMinZ = self.f32((face + field::TerrainFace_a) + field::Vec4_y);
                    maxZ = self.f32((face + field::TerrainFace_a) + field::Vec4_z);
                    yAtMaxZ = self.f32((face + field::TerrainFace_a) + field::Vec4_y);
                    minY = self.f32((face + field::TerrainFace_a) + field::Vec4_y);
                    maxY = self.f32((face + field::TerrainFace_a) + field::Vec4_y);
                    block_id = 151;
                    continue 'jump;
                }
                153 => {
                    point = ground + field::TerrainHit_otherPoint;
                    face = ground + field::TerrainHit_otherFace;
                    block_id = 152;
                    continue 'jump;
                }
                154 => {
                    point = ground + field::TerrainHit_point;
                    face = ground + field::TerrainHit_face;
                    block_id = 152;
                    continue 'jump;
                }
                155 => block_id = if useOther != 0 { 153 } else { 154 },
                156 => {
                    self.defaultVector(approach);
                    self.defaultVector(goal);
                    block_id = 155;
                    continue 'jump;
                }
                _ => unreachable!(),
            }
        }
        0
    }
}
