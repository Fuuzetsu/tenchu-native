use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn cleanupFootprints(&self, task: i32) -> i32 {
        self.endTask(task);
        self.put_i32(data::footprintTask, 0);
        1
    }
    pub(crate) fn updateFootprints(&self, task: i32) {
        let mut index: i32 = 0;
        let mut remaining: i32 = self.i32(data::footprintCount);
        if remaining != 0 {
            'cycle1: while remaining != 0 {
                remaining = remaining.wrapping_sub(1);
                index = self.i32(data::lastFootprint) - remaining;
                index = index & (64 - 1);
                if !(remaining != 0) {
                    self.put_u32(data::footprintTime + index * 4, 0);
                }
                if 0u32.wrapping_sub(self.u32(data::footprintTime + index * 4)) > 300 {
                    self.put_i32(
                        data::footprintCount,
                        self.i32(data::footprintCount).wrapping_sub(1),
                    );
                    self.put_f32(
                        (data::footprintPosition + index * 16) + field::Vec4_y,
                        10000.0f32,
                    );
                }
            }
        }
    }
    pub(crate) fn startFootprints(&self) {
        let mut i: i32 = 0;
        self.put_i32(data::lastFootprint, 0);
        self.put_i32(data::footprintCount, 0);
        self.put_f32(data::footprintSpacing, 200.0f32);
        i = 0;
        'cycle1: while i < 64 {
            self.put_f32(
                (data::footprintPosition + i * 16) + field::Vec4_y,
                10000.0f32,
            );
            i = i.wrapping_add(1);
        }
        self.put_i32(
            data::footprintTask,
            self.createTask(
                data::updateFootprints,
                0,
                64,
                0,
                2,
                data::footprintName,
                data::cleanupFootprints,
                data::cleanupFootprints,
                0,
            ),
        );
    }
    pub(crate) fn stopFootprints(&self) {
        if self.i32(data::footprintTask) != 0 {
            self.endTask(self.i32(data::footprintTask));
            self.put_i32(data::footprintTask, 0);
        }
    }
}
