use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn readCameraClips(&self) -> i32 {
        self.freeCameraClips();
        self.put_i32(data::clipBuffer, self.gameAlloc(0xc800, 1));
        self.put_i8(data::clipsReady, 0);
        if self.requestRead(
            data::clipPath,
            self.i32(data::clipBuffer),
            0,
            0xc800,
            data::clipsReady,
        ) > 0
        {
            return 1;
        }
        self.gameFree(self.i32(data::clipBuffer));
        self.put_i32(data::clipBuffer, 0);
        0
    }
    pub(crate) fn unpackCameraClips(&self) -> i32 {
        let mut header: i32 = 0;
        let mut i: i32 = 0;
        let mut cut: i32 = 0;
        if self.i8(data::clipsReady) != 0 {
            header = self.i32(data::clipBuffer);
            self.put_i32(data::cameraShots, self.i32(data::clipBuffer) + 16);
            self.put_i32(
                data::cameraCuts,
                self.i32(data::cameraShots)
                    + (self.i16(header + field::ClipHeader_shots) as i32) * 80,
            );
            {
                i = 0;
                cut = self.i32(data::cameraCuts);
            };
            'cycle1: while i < (self.i16(header + field::ClipHeader_cuts) as i32) {
                {
                    let place = cut + field::CameraCut_duration;
                    self.put_i16(place, ((self.i16(place) as i32) / 2) as i16);
                };
                {
                    i = i.wrapping_add(1);
                    {
                        let prior_value = cut;
                        cut = prior_value.wrapping_add(8);
                    }
                };
            }
            self.put_i32(
                data::cameraClips,
                self.i32(data::cameraCuts) + (self.i16(header + field::ClipHeader_cuts) as i32) * 8,
            );
            return 1;
        }
        0
    }
    pub(crate) fn freeCameraClips(&self) {
        if self.i32(data::clipBuffer) != 0 {
            self.gameFree(self.i32(data::clipBuffer));
        }
        self.put_i32(data::cameraClips, 0);
        self.put_i32(data::cameraCuts, 0);
        self.put_i32(data::cameraShots, 0);
        self.put_i32(data::clipBuffer, 0);
    }
}
