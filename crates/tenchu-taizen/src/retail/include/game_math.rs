use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn absoluteFloat(&self, value: f32) -> f32 {
        let result: f32 = value.abs();
        result
    }
}
