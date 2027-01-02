use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn interpolateVector(&self, dst: i32, start: i32, end: i32, t: f32) {
        let locals = self.locals(32);
        let a = locals.at(0);
        let b = locals.at(16);
        let weight: f32 = 1.0f32 - t;
        if t >= 1.0f32 {
            self.storeVector(dst, end);
        } else if t <= 0.0f32 {
            self.storeVector(dst, start);
        } else {
            self.scaleVector(a, start, weight);
            self.scaleVector(b, end, t);
            self.addVector(dst, a, b);
        }
    }
}
