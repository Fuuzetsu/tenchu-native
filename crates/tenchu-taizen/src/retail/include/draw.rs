use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn setScreenVertex(&self, v: i32, x: i16, y: i16, z: i16, color: u32) {
        self.put_u32(v + field::ScreenVertex_color, color);
        self.put_i16(v + field::ScreenVertex_x, x);
        self.put_i16(v + field::ScreenVertex_y, y);
        self.put_i16(v + field::ScreenVertex_z, z);
    }
    pub(crate) fn setSpriteVertex(
        &self,
        dst: i32,
        u: u16,
        v: u16,
        color: u32,
        x: i16,
        y: i16,
        z: i16,
    ) {
        self.put_u16(dst + field::SpriteVertex_u, u);
        self.put_u16(dst + field::SpriteVertex_v, v);
        self.put_u32(dst + field::SpriteVertex_color, color);
        self.put_i16(dst + field::SpriteVertex_x, x);
        self.put_i16(dst + field::SpriteVertex_y, y);
        self.put_i16(dst + field::SpriteVertex_z, z);
    }
}
