use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn totalDisplacement(&self, v: i32) -> f32 {
        let distance: f32 = self.vec3(v).abs().element_sum();
        distance
    }
}
