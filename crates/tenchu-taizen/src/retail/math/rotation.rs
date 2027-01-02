use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn rotateMatrix(&self, dst: i32, src: i32, radians: i32) {
        self.rotateMatrixX(dst, src, self.f32(radians + field::Vec4_x));
        self.rotateMatrixY(dst, dst, self.f32(radians + field::Vec4_y));
        if self.u32(radians + field::Vec4_zBits) != 0 {
            self.rotateMatrixZ(dst, dst, self.f32(radians + field::Vec4_z));
        }
    }
    pub(crate) fn rotationBetween(&self, out: i32, from: i32, to: i32) {
        let locals = self.locals(16);
        let delta = locals.at(0);
        self.zeroVector(out);
        self.subtractVector(delta, to, from);
        self.put_f32(
            out + field::Vec4_y,
            ((-self.f32(delta + field::Vec4_x)) as f32).atan2(-self.f32(delta + field::Vec4_z)),
        );
        self.put_f32(
            out + field::Vec4_x,
            self.f32(delta + field::Vec4_y).atan2(
                (((self.f32(delta + field::Vec4_x) * self.f32(delta + field::Vec4_x))
                    + (self.f32(delta + field::Vec4_z) * self.f32(delta + field::Vec4_z)))
                    as f32)
                    .sqrt(),
            ),
        );
    }
    pub(crate) fn multiplyVector(&self, dst: i32, a: i32, b: i32) {
        self.write4(dst, self.vec4(a) * self.vec4(b));
    }
    pub(crate) fn directionRotation(&self, out: i32, direction: i32) {
        let locals = self.locals(16);
        let squared = locals.at(0);
        self.zeroVector(out);
        self.multiplyVector(squared, direction, direction);
        self.put_f32(
            out + field::Vec4_y,
            ((-self.f32(direction + field::Vec4_x)) as f32)
                .atan2(-self.f32(direction + field::Vec4_z)),
        );
        self.put_f32(
            out + field::Vec4_x,
            self.f32(direction + field::Vec4_y).atan2(
                ((self.f32(squared + field::Vec4_x) + self.f32(squared + field::Vec4_z)) as f32)
                    .sqrt(),
            ),
        );
    }
}
