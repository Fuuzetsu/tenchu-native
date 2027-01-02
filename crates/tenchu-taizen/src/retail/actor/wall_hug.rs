use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn absoluteAngle(&self, mut angle: f32) -> f32 {
        angle = angle.abs();
        angle
    }
}
