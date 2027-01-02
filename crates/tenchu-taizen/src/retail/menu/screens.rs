use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn startScreenManager(&self) {
        let manager: i32 = self.createTask(
            data::updateScreenManager,
            -32766,
            76,
            0,
            2,
            data::screenManagerName,
            0,
            0,
            0,
        );
        self.put_u8((manager + field::ScreenManager_task) + field::Task_type, 1);
        self.put_i32(manager + field::ScreenManager_step, 0);
        self.put_i32(manager + field::ScreenManager_next, 0);
        self.put_i8(manager + field::ScreenManager_status, 0);
        self.startEchoes();
        self.initProfile();
    }
    pub(crate) fn updateScreenManager(&self, task: i32) {
        let mut next: i32 = 0;
        let manager: i32 = task;
        let mut choice1 = self.i32(manager + field::ScreenManager_step);
        'cases1: loop {
            match choice1 {
                0 => {
                    self.markSoundReady();
                    self.put_i32(
                        manager + field::ScreenManager_step,
                        self.i32(manager + field::ScreenManager_step)
                            .wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if self.isSoundReady() != 0 {
                        self.put_i32(
                            manager + field::ScreenManager_step,
                            self.i32(manager + field::ScreenManager_step)
                                .wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                2 => {
                    self.put_i8(manager + field::ScreenManager_status, 0);
                    self.loadSoundBank(manager + field::ScreenManager_status, 0, 0);
                    self.put_i32(
                        manager + field::ScreenManager_step,
                        self.i32(manager + field::ScreenManager_step)
                            .wrapping_add(1),
                    );
                    break 'cases1;
                }
                3 => {
                    if (self.i8(manager + field::ScreenManager_status) as i32) >= 0 {
                        self.put_i32(
                            manager + field::ScreenManager_step,
                            self.i32(manager + field::ScreenManager_step)
                                .wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                4 => {
                    self.put_i8(manager + field::ScreenManager_status, 0);
                    self.loadSoundBank(manager + field::ScreenManager_status, 0x3000, 0);
                    self.put_i32(
                        manager + field::ScreenManager_step,
                        self.i32(manager + field::ScreenManager_step)
                            .wrapping_add(1),
                    );
                    break 'cases1;
                }
                5 => {
                    if (self.i8(manager + field::ScreenManager_status) as i32) >= 0 {
                        self.put_i32(
                            manager + field::ScreenManager_step,
                            self.i32(manager + field::ScreenManager_step)
                                .wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                6 => {
                    self.put_i8(manager + field::ScreenManager_status, 0);
                    self.loadTextureGroup(
                        data::commonTextures,
                        data::commonTextureFile,
                        manager + field::ScreenManager_loaded,
                    );
                    self.put_i32(
                        manager + field::ScreenManager_step,
                        self.i32(manager + field::ScreenManager_step)
                            .wrapping_add(1),
                    );
                    break 'cases1;
                }
                7 => {
                    if self.i8(manager + field::ScreenManager_status) != 0 {
                        self.put_i32(
                            manager + field::ScreenManager_step,
                            self.i32(manager + field::ScreenManager_step)
                                .wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                8 => {
                    if !(self.readCameraClips() != 0) {
                        return;
                    }
                    self.put_i32(
                        manager + field::ScreenManager_step,
                        self.i32(manager + field::ScreenManager_step)
                            .wrapping_add(1),
                    );
                    choice1 = 9;
                    continue 'cases1;
                }
                9 => {
                    if self.unpackCameraClips() != 0 {
                        self.put_i32(
                            manager + field::ScreenManager_step,
                            self.i32(manager + field::ScreenManager_step)
                                .wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                10 => {
                    if !(self.loadItemPack(69) != 0) {
                        return;
                    }
                    self.put_i32(
                        manager + field::ScreenManager_step,
                        self.i32(manager + field::ScreenManager_step)
                            .wrapping_add(1),
                    );
                    choice1 = 11;
                    continue 'cases1;
                }
                11 => {
                    if self.modelAvailable(69) != 0 {
                        self.put_i32(
                            manager + field::ScreenManager_step,
                            self.i32(manager + field::ScreenManager_step)
                                .wrapping_add(1),
                        );
                    } else {
                        return;
                    }
                    break 'cases1;
                }
                12 => {
                    if !(self.loadItemPack(70) != 0) {
                        break 'cases1;
                    }
                    self.put_i32(
                        manager + field::ScreenManager_step,
                        self.i32(manager + field::ScreenManager_step)
                            .wrapping_add(1),
                    );
                    choice1 = 13;
                    continue 'cases1;
                }
                13 => {
                    if self.modelAvailable(70) != 0 {
                        self.put_i32(
                            manager + field::ScreenManager_step,
                            self.i32(manager + field::ScreenManager_step)
                                .wrapping_add(1),
                        );
                    } else {
                        return;
                    }
                    break 'cases1;
                }
                14 => {
                    if !(self.requestModelResource(68) != 0) {
                        break 'cases1;
                    }
                    self.put_i32(
                        manager + field::ScreenManager_step,
                        self.i32(manager + field::ScreenManager_step)
                            .wrapping_add(1),
                    );
                    choice1 = 15;
                    continue 'cases1;
                }
                15 => {
                    if self.modelAvailable(68) != 0 {
                        self.put_i32(manager + field::ScreenManager_step, 100);
                    }
                    break 'cases1;
                }
                100 => {
                    self.dispatch(
                        self.i32(data::screens + 4),
                        &[(manager + field::ScreenManager_next) as i32],
                    );
                    self.put_i32(manager + field::ScreenManager_step, 1000);
                    break 'cases1;
                }
                1000 => {
                    if self.i32(manager + field::ScreenManager_next) != 0 {
                        self.put_i32(
                            manager + field::ScreenManager_step,
                            self.i32(manager + field::ScreenManager_step)
                                .wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                1001 => {
                    next = self.i32(manager + field::ScreenManager_next);
                    self.put_i32(manager + field::ScreenManager_next, 0);
                    self.dispatch(
                        self.i32(data::screens + next * 4),
                        &[(manager + field::ScreenManager_next) as i32],
                    );
                    self.put_i32(manager + field::ScreenManager_step, 1000);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn startDebugScreen(&self, next: i32) {
        let screen: i32 = self.createTask(
            data::updateDebugScreen,
            0x7fbc,
            76,
            0,
            2,
            data::debugScreenName,
            0,
            0,
            0,
        );
        self.put_i32(screen + field::DebugScreen_next, next);
        self.put_i32(screen + field::DebugScreen_done, 0);
        self.put_i32(screen + field::DebugScreen_step, 0);
    }
    pub(crate) fn updateDebugScreen(&self, task: i32) {
        let screen: i32 = task;
        match self.i32(screen + field::DebugScreen_step) {
            0 => {
                self.put_i32(
                    screen + field::DebugScreen_step,
                    self.i32(screen + field::DebugScreen_step).wrapping_add(1),
                );
            }
            1 => {
                if self.i32(screen + field::DebugScreen_done) != 0 {
                    self.put_i32(self.i32(screen + field::DebugScreen_next), 2);
                    self.endTask(task);
                }
            }
            _ => {}
        }
    }
}
