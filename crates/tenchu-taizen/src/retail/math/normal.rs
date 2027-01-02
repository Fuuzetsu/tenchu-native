use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn triangleNormal(&self, out: i32, a: i32, b: i32, c: i32) {
        let valid: i32 = 0;
        self.triangle_normal(out, a, b, c);
    }
}
