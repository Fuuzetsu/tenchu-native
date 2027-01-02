use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn dialogOpen(&self) -> i32 {
        if self.networkBusy() != 0 {
            return 1;
        }
        if self.saveDialogActive() != 0 {
            return 1;
        }
        0
    }
}
