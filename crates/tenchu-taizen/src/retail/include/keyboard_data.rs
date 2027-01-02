use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn keyboardWord(&self, page: i32, row: i32, column: i32) -> i32 {
        match page {
            6 => {
                return (data::actorWords + row * 260) + column * 10;
            }
            7 => {
                return (data::itemWords + row * 190) + column * 10;
            }
            8 => {
                return (data::mapWords + row * 320) + column * 10;
            }
            9 => {
                return (data::eventWords + row * 400) + column * 10;
            }
            10 => {
                return (data::properNames + row * 110) + column * 10;
            }
            _ => {}
        }
        0
    }
}
