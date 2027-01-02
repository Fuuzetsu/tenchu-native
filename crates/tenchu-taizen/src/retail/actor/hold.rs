use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor30Grab66(&self, actor: i32) {
        self.actor30Hold(actor, 67);
    }
    pub(crate) fn actor30Grab68(&self, actor: i32) {
        self.actor30Hold(actor, 69);
    }
    pub(crate) fn actor30Grabbed67(&self, actor: i32) {
        self.actor30Struggle(actor, 66);
    }
    pub(crate) fn actor30Grabbed69(&self, actor: i32) {
        self.actor30Struggle(actor, 68);
    }
    pub(crate) fn actor85Grab66(&self, actor: i32) {
        self.actor85Hold(actor, 67);
    }
    pub(crate) fn actor85Grabbed67(&self, actor: i32) {
        self.actor85Struggle(actor, 66);
    }
}
