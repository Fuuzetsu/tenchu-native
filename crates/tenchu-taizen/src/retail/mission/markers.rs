use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn drawMiniMapMarker(&self, icon: i32, color: u32, x: f32, z: f32, yaw: f32) {
        let locals = self.locals(128);
        let rotation = locals.at(0);
        let corners = locals.at(64);
        let mut vertex: i32 = 0;
        let top: i32 = 136 - ((self.u8(data::stageMap + field::MapData_width) as i32) * 2);
        let left: i32 = 240 - ((self.u8(data::stageMap + field::MapData_depth) as i32) * 2);
        let sprite: i32 = data::miniMapIcons + icon * 48;
        let u0: u32 = ((self.f32(sprite + field::Sprite_u) / 256.0f32) * 32768.0f32) as u32;
        let u1: u32 = (((self.f32(sprite + field::Sprite_u) + self.f32(sprite + field::Sprite_du))
            / 256.0f32)
            * 32768.0f32) as u32;
        let v0: u32 = ((self.f32(sprite + field::Sprite_v) / 256.0f32) * 32768.0f32) as u32;
        let v1: u32 = (((self.f32(sprite + field::Sprite_v) + self.f32(sprite + field::Sprite_dv))
            / 256.0f32)
            * 32768.0f32) as u32;
        self.rotateMatrixZ(
            rotation,
            data::identityMatrix,
            self.wrapAngle(-1.5707963705062866f32 + yaw),
        );
        self.loadTransform(rotation);
        self.transformVector(corners + 0, data::markerTopLeft);
        self.transformVector(corners + 16, data::markerTopRight);
        self.transformVector(corners + 32, data::markerBottomLeft);
        self.transformVector(corners + 48, data::markerBottomRight);
        {
            let place = (corners + 0) + field::Vec4_y;
            self.put_f32(
                place,
                self.f32(place) + (((top + 6) as f32) + ((x * 4.0f32) / 200.0f32)),
            );
        };
        {
            let place = (corners + 0) + field::Vec4_x;
            self.put_f32(
                place,
                self.f32(place) + (((left + 3) as f32) + ((z * 4.0f32) / 200.0f32)),
            );
        };
        {
            let place = (corners + 16) + field::Vec4_y;
            self.put_f32(
                place,
                self.f32(place) + (((top + 6) as f32) + ((x * 4.0f32) / 200.0f32)),
            );
        };
        {
            let place = (corners + 16) + field::Vec4_x;
            self.put_f32(
                place,
                self.f32(place) + (((left + 2) as f32) + ((z * 4.0f32) / 200.0f32)),
            );
        };
        {
            let place = (corners + 32) + field::Vec4_y;
            self.put_f32(
                place,
                self.f32(place) + (((top + 6) as f32) + ((x * 4.0f32) / 200.0f32)),
            );
        };
        {
            let place = (corners + 32) + field::Vec4_x;
            self.put_f32(
                place,
                self.f32(place) + (((left + 2) as f32) + ((z * 4.0f32) / 200.0f32)),
            );
        };
        {
            let place = (corners + 48) + field::Vec4_y;
            self.put_f32(
                place,
                self.f32(place) + (((top + 6) as f32) + ((x * 4.0f32) / 200.0f32)),
            );
        };
        {
            let place = (corners + 48) + field::Vec4_x;
            self.put_f32(
                place,
                self.f32(place) + (((left + 2) as f32) + ((z * 4.0f32) / 200.0f32)),
            );
        };
        vertex = self.spriteVertices();
        self.setSpriteVertex(
            {
                let prior_value = vertex;
                vertex = prior_value.wrapping_add(16);
                prior_value
            },
            self.f32(sprite + field::Sprite_u) as u16,
            self.f32(sprite + field::Sprite_v) as u16,
            color,
            self.f32((corners + 0) + field::Vec4_x) as i16,
            self.f32((corners + 0) + field::Vec4_y) as i16,
            1,
        );
        self.setSpriteVertex(
            {
                let prior_value = vertex;
                vertex = prior_value.wrapping_add(16);
                prior_value
            },
            (self.f32(sprite + field::Sprite_u) + self.f32(sprite + field::Sprite_du)) as u16,
            self.f32(sprite + field::Sprite_v) as u16,
            color,
            self.f32((corners + 16) + field::Vec4_x) as i16,
            self.f32((corners + 16) + field::Vec4_y) as i16,
            1,
        );
        self.setSpriteVertex(
            {
                let prior_value = vertex;
                vertex = prior_value.wrapping_add(16);
                prior_value
            },
            self.f32(sprite + field::Sprite_u) as u16,
            (self.f32(sprite + field::Sprite_v) + self.f32(sprite + field::Sprite_dv)) as u16,
            color,
            self.f32((corners + 32) + field::Vec4_x) as i16,
            self.f32((corners + 32) + field::Vec4_y) as i16,
            1,
        );
        self.setSpriteVertex(
            {
                let prior_value = vertex;
                vertex = prior_value.wrapping_add(16);
                prior_value
            },
            (self.f32(sprite + field::Sprite_u) + self.f32(sprite + field::Sprite_du)) as u16,
            (self.f32(sprite + field::Sprite_v) + self.f32(sprite + field::Sprite_dv)) as u16,
            color,
            self.f32((corners + 48) + field::Vec4_x) as i16,
            self.f32((corners + 48) + field::Vec4_y) as i16,
            1,
        );
        self.drawSpriteQuad();
    }
}
