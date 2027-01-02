use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn quaternionMatrix(&self, dest: i32, rotation: i32) {
        let out: i32 = dest;
        let q: i32 = rotation;
        self.joint_matrix(out, q);
    }
}
