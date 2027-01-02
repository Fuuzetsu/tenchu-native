use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn placeOnTerrain(
        &self,
        actor: i32,
        start: i32,
        delta: i32,
        player: i32,
        mut grounded: i32,
        mut correction: f32,
    ) {
        let point: i32 = start;
        self.storeVector(point, actor + field::Actor_position);
        self.put_f32(
            start + field::Vec4_y,
            self.f32((actor + field::Actor_position) + field::Vec4_y) - 90.0f32,
        );
        if (self.traceTerrainWithNormal(
            start,
            self.f32((actor + 80) + field::Actor_radius),
            delta,
            actor + field::Actor_ground,
            0x20080,
            0,
            1,
        ) != 0)
            && (self.i16((actor + field::Actor_ground) + field::TerrainHit_count) != 0)
        {
            if (self.u32(
                ((actor + field::Actor_ground) + field::TerrainHit_face) + field::TerrainFace_tags,
            ) & 32)
                != 0
            {
                {
                    let place = actor + field::Actor_flags;
                    self.put_u32(place, self.u32(place) | 4096);
                };
            }
            if (self.u32(
                ((actor + field::Actor_ground) + field::TerrainHit_face) + field::TerrainFace_tags,
            ) & 128)
                != 0
            {
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) | 0x4000);
                };
            } else {
                {
                    let place = actor + field::Actor_statusFlags;
                    self.put_u64(place, self.u64(place) & !0x4000);
                };
            }
            if (self.u32(
                ((actor + field::Actor_ground) + field::TerrainHit_face) + field::TerrainFace_tags,
            ) & 0x20000)
                != 0
            {
                correction = self.f32((actor + field::Actor_position) + field::Vec4_y)
                    - self.f32(
                        ((actor + field::Actor_ground) + field::TerrainHit_point) + field::Vec4_y,
                    );
                self.put_f32(
                    (actor + field::Actor_landingPoint) + field::Vec4_x,
                    self.f32(
                        ((actor + field::Actor_ground) + field::TerrainHit_point) + field::Vec4_x,
                    ),
                );
                self.put_f32(
                    (actor + field::Actor_landingPoint) + field::Vec4_y,
                    self.f32(
                        ((actor + field::Actor_ground) + field::TerrainHit_point) + field::Vec4_y,
                    ),
                );
                self.put_f32(
                    (actor + field::Actor_landingPoint) + field::Vec4_z,
                    self.f32(
                        ((actor + field::Actor_ground) + field::TerrainHit_point) + field::Vec4_z,
                    ),
                );
                self.put_u8(
                    actor + field::Actor_terrainIndex,
                    (self
                        .u32(
                            ((actor + field::Actor_ground) + field::TerrainHit_face)
                                + field::TerrainFace_tags,
                        )
                        .wrapping_shr(8)
                        & 7) as u8,
                );
                if (player != 0)
                    && ((self.u32(
                        ((actor + field::Actor_ground) + field::TerrainHit_face)
                            + field::TerrainFace_tags,
                    ) & 0x4000000)
                        != 0)
                {
                    self.touchNearbySurfaces(actor + field::Actor_landingPoint);
                }
                grounded = 1;
            }
        }
        if ((self.f32((actor + field::Actor_displacement) + field::Vec4_x)
            * self.f32((actor + field::Actor_displacement) + field::Vec4_x))
            + (self.f32((actor + field::Actor_displacement) + field::Vec4_z)
                * self.f32((actor + field::Actor_displacement) + field::Vec4_z)))
            < 100.0f32
        {
            if correction
                < -(if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                    21.600000381469727f32 * 1.2000000476837158f32
                } else {
                    21.600000381469727f32
                })
            {
                correction = -(if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                    21.600000381469727f32 * 1.2000000476837158f32
                } else {
                    21.600000381469727f32
                });
            } else if correction
                > (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                    21.600000381469727f32 * 1.2000000476837158f32
                } else {
                    21.600000381469727f32
                })
            {
                correction = if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                    21.600000381469727f32 * 1.2000000476837158f32
                } else {
                    21.600000381469727f32
                };
            }
        }
        {
            let place = (actor + field::Actor_position) + field::Vec4_y;
            self.put_f32(place, self.f32(place) - correction);
        };
        if !(grounded != 0) {
            if ((self.u64(actor + field::Actor_statusFlags) & 32) != 0)
                || (self.f32(actor + field::Actor_health) < 1.0f32)
            {
                {
                    let place = actor + field::Actor_actionFlags;
                    self.put_u64(place, self.u64(place) | 4);
                };
                self.unlinkActors(actor);
            } else {
                {
                    let place = actor + field::Actor_actionFlags;
                    self.put_u64(place, self.u64(place) & !0x40000);
                };
                self.setActorAction(actor, 25);
            }
        }
    }
    pub(crate) fn placeEnemyOnTerrain(&self, actor: i32) {
        let locals = self.locals(32);
        let delta = locals.at(0);
        let mut grounded: i32 = 0;
        let mut correction: f32 = 0.0f32;
        let start = locals.at(16);
        let mut recheck: i32 = 0;
        let mut distance: f32 = 0.0f32;
        self.memset(delta, 0, 16);
        self.put_f32(delta + 0, 0.0f32);
        self.put_f32(delta + 4, 150.0f32);
        self.put_f32(delta + 8, 0.0f32);
        self.put_f32(delta + 12, 0.0f32);
        grounded = 0;
        correction = 0.0f32;
        self.defaultVector(start);
        if !(self.i32(actor + field::Actor_partner) != 0) {
            recheck = 0;
            if (self.u64(actor + field::Actor_statusFlags) & 0x4000) != 0 {
                if ((self
                    .u32(data::gameFrame)
                    .wrapping_add(self.u16(actor + field::Actor_instanceId) as u32)
                    as u32)
                    .wrapping_add(1)
                    & 15)
                    == 0
                {
                    recheck = 1;
                }
            }
            if (self.u64(actor + field::Actor_statusFlags) & 0x200000000000) != 0 {
                recheck = 1;
            }
            distance = self.totalDisplacement(actor + field::Actor_displacement);
            if !(recheck != 0) && (0.0f32 == distance) {
                return;
            }
        }
        self.placeOnTerrain(actor, start, delta, 0, grounded, correction);
    }
    pub(crate) fn placePlayerOnTerrain(&self, actor: i32) {
        let locals = self.locals(32);
        let delta = locals.at(0);
        let mut grounded: i32 = 0;
        let start = locals.at(16);
        let mut correction: f32 = 0.0f32;
        self.memset(delta, 0, 16);
        self.put_f32(delta + 0, 0.0f32);
        self.put_f32(delta + 4, 150.0f32);
        self.put_f32(delta + 8, 0.0f32);
        self.put_f32(delta + 12, 0.0f32);
        grounded = 0;
        self.defaultVector(start);
        correction = 0.0f32;
        self.placeOnTerrain(actor, start, delta, 1, grounded, correction);
    }
}
