use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn addWallNormal(&self, actor: i32, normal: i32) {
        let sum: i32 = actor + field::Actor_wallNormal;
        self.addXYZ(sum, sum, normal);
    }
}
