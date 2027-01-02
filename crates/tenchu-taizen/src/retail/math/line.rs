use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn linePerpendicular(&self, a: i32, b: i32, point: i32, out: i32) {
        let locals = self.locals(32);
        let ab = locals.at(0);
        let ap = locals.at(16);
        self.subtractXYZ(ab, b, a);
        self.subtractXYZ(ap, point, a);
        self.crossProduct(ap, ab, ap);
        self.crossProduct(out, ab, ap);
    }
    pub(crate) fn distanceFromLine(&self, a: i32, b: i32, point: i32) -> f32 {
        let locals = self.locals(32);
        let normal = locals.at(0);
        let delta = locals.at(16);
        self.linePerpendicular(a, b, point, normal);
        self.normalizeInPlace(normal);
        self.subtractXYZ(delta, a, point);
        self.dotXYZ(normal, delta)
    }
    pub(crate) fn offsetByLineDistance(&self, a: i32, b: i32, point: i32, toward: i32, out: i32) {
        let distance: f32 = self.distanceFromLine(a, b, point);
        self.subtractXYZ(out, toward, point);
        self.normalizeInPlace(out);
        self.offsetPoint(out, point, out, distance);
        self.put_f32(out + field::Vec4_w, 1.0f32);
    }
}
