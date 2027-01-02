use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn placementBlocked(&self, item: i32, delta: i32) -> i32 {
        let locals = self.locals(288);
        let hit = locals.at(0);
        let start = locals.at(240);
        let normal = locals.at(256);
        let point = locals.at(272);
        let mut center: i32 = 0;
        self.defaultVector(start);
        self.defaultVector(normal);
        self.defaultVector(point);
        center = (self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner) + 80)
            + field::Actor_collisionCenter;
        self.storeVector(start, center);
        {
            let place = start + field::Vec4_y;
            self.put_f32(place, self.f32(place) + -100.0f32);
        };
        if (self.traceTerrain(start, delta, hit, 0x40000, 0, 0) != 0)
            && (self.i16(hit + field::TerrainHit_count) != 0)
        {
            return 1;
        }
        0
    }
    pub(crate) fn placementFloor(
        &self,
        item: i32,
        position: i32,
        distance: f32,
        height: i32,
    ) -> i32 {
        let locals = self.locals(256);
        let hit = locals.at(0);
        let down = locals.at(240);
        let mut floor: i32 = 0;
        self.put_f32(
            down + field::Vec4_x,
            self.put_f32(
                down + field::Vec4_z,
                self.put_f32(down + field::Vec4_w, 0.0f32),
            ),
        );
        self.put_f32(down + field::Vec4_y, distance);
        if self.traceTerrain(position, down, hit, 0x60000, 0, 0) != 0 {
            if (self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 0x20000) != 0 {
                if (self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags) & 128) != 0 {
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) | 0x20000);
                    };
                }
                floor = 1;
            }
        } else {
            self.put_f32(
                (hit + field::TerrainHit_point) + field::Vec4_y,
                self.f32(position + field::Vec4_y) + self.f32(down + field::Vec4_y),
            );
        }
        if floor != 0 {
            self.put_f32(
                height,
                self.f32((hit + field::TerrainHit_point) + field::Vec4_y),
            );
            return 1;
        }
        0
    }
}
