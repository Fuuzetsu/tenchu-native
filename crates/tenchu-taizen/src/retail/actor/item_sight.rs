use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn drawItemSight(&self, visible: i32, inRange: i32, actor: i32) {
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut halfWidth: i32 = 0;
        let mut halfHeight: i32 = 0;
        let mut vertices: i32 = 0;
        if !(self.isHudPlayer(actor) != 0) {
            return;
        }
        halfWidth = 16;
        y = 136;
        halfHeight = 16;
        x = 240;
        if visible != 0 {
            vertices = self.spriteVertices();
            self.bindTexture(11);
            self.setDepthMode(1, 0);
            self.put_i16(
                (vertices + 0) + field::SpriteVertex_x,
                (x - halfWidth) as i16,
            );
            self.put_i16(
                (vertices + 0) + field::SpriteVertex_y,
                (y - halfHeight) as i16,
            );
            self.put_u16((vertices + 0) + field::SpriteVertex_u, 233);
            self.put_u16((vertices + 0) + field::SpriteVertex_v, 65);
            self.put_i16((vertices + 0) + field::SpriteVertex_z, 0);
            self.put_u32(
                (vertices + 0) + field::SpriteVertex_color,
                if inRange != 0 { 0xc6f0f0f0 } else { 0xc6303030 },
            );
            self.put_i16(
                (vertices + 16) + field::SpriteVertex_x,
                (x + halfWidth) as i16,
            );
            self.put_i16(
                (vertices + 16) + field::SpriteVertex_y,
                (y + halfHeight) as i16,
            );
            self.put_u16((vertices + 16) + field::SpriteVertex_u, 255);
            self.put_u16((vertices + 16) + field::SpriteVertex_v, 87);
            self.put_i16((vertices + 16) + field::SpriteVertex_z, 0);
            self.put_u32(
                (vertices + 16) + field::SpriteVertex_color,
                if inRange != 0 { 0xc6f0f0f0 } else { 0xc6303030 },
            );
            self.drawSprites(2);
        }
    }
    pub(crate) fn detectItemTarget(&self, item: i32, rangeSquared: f32, halfAngle: f32) -> i32 {
        let mut i: i32 = 0;
        'cycle1: while i < (self.i16(data::actorCount) as i32) {
            if self.inItemCone(
                self.i32(self.i32(data::actorList) + i * 4),
                item,
                rangeSquared,
                halfAngle,
            ) != 0
            {
                return 1;
            }
            i = i.wrapping_add(1);
        }
        0
    }
}
