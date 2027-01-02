use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn quaternionDot(&self, a: i32, b: i32) -> f32 {
        let mut dot: f32 = 0.0f32;
        dot = self.vec4(b).dot(self.vec4(a));
        dot
    }
    pub(crate) fn weightedRotation(
        &self,
        out: i32,
        from: i32,
        to: i32,
        a: f32,
        b: f32,
        scale: f32,
    ) {
        self.write4(
            out,
            (self.vec4(from) * a + self.vec4(to) * b) * scale.recip(),
        );
    }
    pub(crate) fn interpolateQuaternion(&self, dst: i32, from: i32, to: i32, t: f32) {
        let locals = self.locals(16);
        let end = locals.at(0);
        let mut angle: f32 = 0.0f32;
        let mut sine: f32 = 0.0f32;
        let mut right: f32 = 0.0f32;
        let mut left: f32 = 0.0f32;
        let mut p: i32 = 0;
        if t <= 0.0f32 {
            self.storeVector(dst, from);
            return;
        }
        if t >= 1.0f32 {
            self.storeVector(dst, to);
            return;
        }
        angle = self.quaternionDot(from, to);
        angle = if angle > 1.0f32 {
            0.0f32
        } else {
            (angle as f32).acos()
        };
        if angle == 0.0f32 {
            self.storeVector(dst, to);
            return;
        }
        if angle > 1.5707963705062866f32 {
            angle = 3.1415927410125732f32 - angle;
            p = end;
            self.scaleVector(p, to, -1.0f32);
        } else {
            self.storeVector(end, to);
        }
        sine = (angle as f32).sin();
        right = ((angle * t) as f32).sin();
        left = ((angle * (1.0f32 - t)) as f32).sin();
        self.weightedRotation(dst, from, end, left, right, sine);
    }
}
