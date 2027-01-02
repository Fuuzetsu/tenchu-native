use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn selectMotionTrack(&self, track: i32, model: i16, clip: i16) {
        let offsets: i32 = self
            .i32((data::modelResources + (model as i32) * 340) + field::ModelResource_eventOffsets);
        if self.i32(offsets + (clip as i32) * 4) == -1 {
            self.put_i32(track + field::MotionTrack_masks, 0);
            self.put_i32(track + field::MotionTrack_next, 0);
        } else {
            self.put_i32(
                track + field::MotionTrack_masks,
                offsets + self.i32(offsets + (clip as i32) * 4) * 1,
            );
            self.put_i32(
                track + field::MotionTrack_next,
                self.i32(track + field::MotionTrack_masks) + 32,
            );
        }
    }
}
