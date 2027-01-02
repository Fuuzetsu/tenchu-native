use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn resetMotionState(&self, track: i32, model: i32, clip: i32) {
        self.selectMotionTrack(track, model as i16, clip as i16);
    }
    pub(crate) fn motionCue(&self, actor: i32, first: i16, second: i16, third: i32) {}
}
