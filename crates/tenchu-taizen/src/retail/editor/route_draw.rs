use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn routeVertex(&self, vertex: i32, u: u16, v: u16, x: f32, z: f32) {
        self.put_u16(vertex + field::TextureVertex_u, u);
        self.put_u16(vertex + field::TextureVertex_v, v);
        self.put_u32(vertex + field::TextureVertex_color, 0xffffffff);
        self.put_f32(vertex + field::TextureVertex_x, x);
        self.put_f32(vertex + field::TextureVertex_y, 0.0f32);
        self.put_f32(vertex + field::TextureVertex_z, z);
    }
    pub(crate) fn drawRouteMarker(
        &self,
        layer: i32,
        z: i32,
        x: i32,
        icon: i32,
        rotation: i32,
        lift: f32,
        slope: i32,
    ) {
        let locals = self.locals(208);
        let transform = locals.at(0);
        let turn = locals.at(64);
        let tilt = locals.at(128);
        let position = locals.at(192);
        let mut u0: u16 = 0;
        let mut u1: u16 = 0;
        let mut v0: u16 = 0;
        let mut v1: u16 = 0;
        let mut vertex: i32 = 0;
        let mut translation: i32 = 0;
        let farEdge: f32 = 100.0f32;
        let nearEdge: f32 = -100.0f32;
        let mut tile: i32 = self.stageTileAt(layer, z, x);
        let height: i32 =
            self.i32(data::tileHeights) + (self.u8(tile + field::MapTile_model) as i32) * 8;
        let y: f32 = lift
            + (((self.i16((data::stageMap + field::MapData_layerHeights) + layer * 2) as i32)
                + (self.i16(height + field::TileHeight_height) as i32)) as f32);
        let sprite: i32 = data::routeIcons + icon * 48;
        self.bindTexture((self.i16(sprite + field::Sprite_texture) as i32) + 248);
        u0 = (32768.0f32 * (self.f32(sprite + field::Sprite_u) / 256.0f32)) as u16;
        u1 = (32768.0f32
            * ((self.f32(sprite + field::Sprite_u) + self.f32(sprite + field::Sprite_du))
                / 256.0f32)) as u16;
        if !(self.i16(sprite + field::Sprite_texture) != 0) {
            v0 = (32768.0f32 * (self.f32(sprite + field::Sprite_v) / 256.0f32)) as u16;
            v1 = (32768.0f32
                * ((self.f32(sprite + field::Sprite_v) + self.f32(sprite + field::Sprite_dv))
                    / 256.0f32)) as u16;
        } else {
            v0 = (32768.0f32 * (self.f32(sprite + field::Sprite_v) / 128.0f32)) as u16;
            v1 = (32768.0f32
                * ((self.f32(sprite + field::Sprite_v) + self.f32(sprite + field::Sprite_dv))
                    / 128.0f32)) as u16;
        }
        self.bindTexture((self.i16(sprite + field::Sprite_texture) as i32) + 248);
        self.clearBytes(position, 16);
        self.put_f32(position + field::Vec4_x, 200.0f32 * (x as f32));
        self.put_f32(position + field::Vec4_y, y);
        self.put_f32(position + field::Vec4_z, -200.0f32 * (z as f32));
        if !(self.u8(tile + field::MapTile_type) != 0) {
            tile = self.stageTileAt(layer - 1, z, x);
        }
        self.rotateMatrixY(
            turn,
            data::identityMatrix,
            0.01745329238474369f32
                * (((if -(rotation + (self.i8(tile + field::MapTile_rotation) as i32)) < 0 {
                    -(rotation + (self.i8(tile + field::MapTile_rotation) as i32)) + 4
                } else if -(rotation + (self.i8(tile + field::MapTile_rotation) as i32)) > 3 {
                    -(rotation + (self.i8(tile + field::MapTile_rotation) as i32)) - 4
                } else {
                    -(rotation + (self.i8(tile + field::MapTile_rotation) as i32))
                }) * 90) as f32),
        );
        self.rotateMatrixZ(
            tilt,
            data::identityMatrix,
            0.01745329238474369f32 * (self.i32(data::slopeAngles + slope * 4) as f32),
        );
        self.multiplyMatrices(transform, tilt, turn);
        self.rotateMatrixY(
            turn,
            data::identityMatrix,
            0.01745329238474369f32
                * (((self.i8(tile + field::MapTile_rotation) as i32) * 90) as f32),
        );
        self.multiplyMatrices(transform, turn, transform);
        translation = (transform + field::Matrix_column) + 48;
        self.accumulateVector(translation, position);
        self.sceGuSetMatrix(2, transform);
        vertex = self.textureVertices();
        self.routeVertex(vertex + 0, u0, v0, nearEdge, nearEdge);
        self.routeVertex(vertex + 20, u1, v0, farEdge, nearEdge);
        self.routeVertex(vertex + 40, u0, v1, nearEdge, farEdge);
        self.routeVertex(vertex + 60, u1, v1, farEdge, farEdge);
        self.drawTextureQuad();
    }
}
