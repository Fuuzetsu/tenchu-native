use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn measureFrameTime(&self) {
        self.put_u32(
            data::frameElapsed,
            (self.sceKernelGetSystemTimeWide() as u32).wrapping_sub(self.u32(data::frameStartTime)),
        );
    }
    pub(crate) fn tickGameClock(&self, arg: i32) -> u32 {
        let interval: u32 = 0x186a0;
        self.put_i32(data::totalTicks, self.i32(data::totalTicks).wrapping_add(1));
        self.put_i32(
            data::elapsedTicks,
            self.i32(data::elapsedTicks).wrapping_add(1),
        );
        if !((self.u32(data::gameFlags) & 0x80000000) != 0) {
            self.put_i32(
                data::activeTicks,
                self.i32(data::activeTicks).wrapping_add(1),
            );
            if !((self.u32(data::combatFlags) & 1) != 0) {
                self.put_i32(
                    data::missionTime,
                    self.i32(data::missionTime).wrapping_add(1),
                );
            }
        }
        if self.i32(data::clockAlarm) != 0 {
            interval
        } else {
            0
        }
    }
    pub(crate) fn startGameClock(&self) {
        let interval: u32 = 0x186a0;
        self.put_i32(data::clockAlarm, 0);
        self.put_i32(data::totalTicks, 0);
        self.put_i32(data::elapsedTicks, 0);
        self.put_i32(data::activeTicks, 0);
        self.put_i32(data::missionTime, 0);
        self.put_i32(
            data::clockAlarm,
            self.sceKernelSetAlarm(interval, data::tickGameClock, 0),
        );
    }
}
