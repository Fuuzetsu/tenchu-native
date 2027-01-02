use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor06Grabbed67(&self, actor: i32) {
        self.actor06Thrown(actor, 66);
    }
    pub(crate) fn actor06Grabbed71(&self, actor: i32) {
        self.actor06Thrown(actor, 70);
    }
    pub(crate) fn actor102Grabbed67(&self, actor: i32) {
        self.actor102Thrown(actor, 66);
    }
    pub(crate) fn actor102Grabbed71(&self, actor: i32) {
        self.actor102Thrown(actor, 70);
    }
    pub(crate) fn actor17BackReaction(&self, actor: i32) {
        self.thrownBack(actor, 64, 60);
    }
    pub(crate) fn actor48BackReaction(&self, actor: i32) {
        self.thrownBack(actor, 62, 65);
    }
    pub(crate) fn actor68BackReaction(&self, actor: i32) {
        self.actor68ThrownBack(actor, 64, 61);
    }
    pub(crate) fn actor69BackReaction(&self, actor: i32) {
        self.thrownBack(actor, 62, 62);
    }
    pub(crate) fn actor73BackReaction(&self, actor: i32) {
        self.thrownBack(actor, 64, 60);
    }
    pub(crate) fn actor75BackReaction(&self, actor: i32) {
        self.thrownBack(actor, 64, 61);
    }
    pub(crate) fn actor76BackReaction(&self, actor: i32) {
        self.thrownBack(actor, 62, 62);
    }
    pub(crate) fn actor80BackReaction(&self, actor: i32) {
        self.thrownBack(actor, 62, -1);
    }
}
