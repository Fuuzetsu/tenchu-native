use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn playItem10017Loop(&self, item: i32) {
        self.requestItemLoop(self.i32(data::itemLoops + 4), item);
    }
}
