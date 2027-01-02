use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn startDebugConfig(&self) {
        let locals = self.locals(128);
        let defaults = locals.at(0);
        let mut config: i32 = 0;
        self.memset(defaults, 0, 128);
        self.put_u32(defaults + 0, 0x8000);
        self.put_i32(defaults + 4, 0);
        self.put_u32(defaults + 8, 0x4000);
        self.put_i32(defaults + 12, 1);
        self.put_u32(defaults + 16, 4096);
        self.put_i32(defaults + 20, 2);
        self.put_u32(defaults + 24, 8192);
        self.put_i32(defaults + 28, 3);
        self.put_u32(defaults + 32, (256 | 512) as u32);
        self.put_i32(defaults + 36, 4);
        self.put_u32(defaults + 40, 512);
        self.put_i32(defaults + 44, 5);
        self.put_u32(defaults + 48, 8192);
        self.put_i32(defaults + 52, 6);
        self.put_u32(defaults + 56, 0);
        self.put_i32(defaults + 60, 7);
        self.put_u32(defaults + 64, 256);
        self.put_i32(defaults + 68, 8);
        self.put_u32(defaults + 72, 512);
        self.put_i32(defaults + 76, 9);
        self.put_u32(defaults + 80, 8192);
        self.put_i32(defaults + 84, 10);
        self.put_u32(defaults + 88, 1);
        self.put_i32(defaults + 92, 11);
        self.put_u32(defaults + 96, 8);
        self.put_i32(defaults + 100, 12);
        self.put_u32(defaults + 104, 8192);
        self.put_i32(defaults + 108, 13);
        self.put_i32(defaults + 112, 0);
        self.put_i32(defaults + 116, 100);
        self.put_i32(defaults + 120, 0);
        self.put_i32(defaults + 124, 100);
        config = self.put_i32(
            data::debugConfig,
            self.createTask(
                data::updateDebugConfig,
                0x7fbc,
                212,
                1,
                2,
                data::debugConfigName,
                data::cleanupDebugConfig,
                data::cleanupDebugConfig,
                0,
            ),
        );
        self.memcpy(config + field::DebugConfig_bindings, defaults, 128);
        self.put_i32(config + field::DebugConfig_step, 0);
        self.put_i32(config + field::DebugConfig_selection, 0);
        self.put_i32(config + field::DebugConfig_open, 0);
        self.put_i32(config + field::DebugConfig_rows, 16);
        self.put_i32(config + field::DebugConfig_timer, 0);
    }
    pub(crate) fn stopDebugConfig(&self) {
        if self.i32(data::debugConfig) != 0 {
            self.endTask(self.i32(data::debugConfig) + field::DebugConfig_task);
        }
        self.put_i32(data::debugConfig, 0);
    }
    pub(crate) fn updateDebugConfig(&self, task: i32) {
        let config: i32 = task;
        let pressed: u32 = self.u32(data::buttonsPressed);
        match self.i32(config + field::DebugConfig_step) {
            0 => {
                self.put_i32(config + field::DebugConfig_step, 1);
            }
            1 => {
                if self.i32(config + field::DebugConfig_open) == 1 {
                    self.put_i32(config + field::DebugConfig_step, 2);
                    self.put_i32(config + field::DebugConfig_rows, 16);
                }
                return;
            }
            2 => {
                self.displayDebugBindings(config + field::DebugConfig_bindings);
                self.reloadDebugBindings();
                self.put_i32(config + field::DebugConfig_step, 3);
            }
            3 => {
                self.put_i32(
                    config + field::DebugConfig_timer,
                    self.i32(config + field::DebugConfig_timer).wrapping_add(1),
                );
                if self.i32(config + field::DebugConfig_timer) > 20 {
                    self.put_i32(config + field::DebugConfig_timer, 0);
                }
                if (pressed & 8192) != 0 {
                    self.put_i32(config + field::DebugConfig_open, 0);
                    self.put_i32(config + field::DebugConfig_timer, 0);
                    self.put_i32(config + field::DebugConfig_step, 1);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn cleanupDebugConfig(&self, task: i32) -> i32 {
        self.endTask(task);
        1
    }
    pub(crate) fn displayDebugBindings(&self, bindings: i32) {}
    pub(crate) fn reloadDebugBindings(&self) {
        let player: i32 = self.i32(data::players);
        if player != 0 {
            self.loadDebugBindings(player + field::Actor_bindings);
            self.sortPlayerBindings(player + field::Actor_bindings);
        }
    }
    pub(crate) fn loadDebugBindings(&self, bindings: i32) -> i32 {
        0
    }
}
