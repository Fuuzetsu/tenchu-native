use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn readSoundBank(&self, task: i32) {
        let locals = self.locals(32);
        let mut size: i32 = 0;
        let mut offset: i32 = 0;
        let mut read: i32 = 0;
        let mut info: i32 = 0;
        let slot = locals.at(0);
        let needsLoad = locals.at(16);
        let mut id: i32 = 0;
        let mut category: i32 = 0;
        let mut second: i32 = 0;
        read = task;
        let mut choice1 = self.i32(read + field::SoundRead_step);
        'cases1: loop {
            match choice1 {
                0 => {
                    category = self.i32(read + field::SoundRead_request) & 0xf000;
                    match category {
                        0 | 4096 | 8192 | 0x3000 => {
                            self.put_i32(
                                read + field::SoundRead_sound,
                                self.i32(read + field::SoundRead_request),
                            );
                        }
                        _ => {}
                    }
                    self.put_i32(
                        read + field::SoundRead_step,
                        self.i32(read + field::SoundRead_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    category = self.i32(read + field::SoundRead_sound) & 0xf000;
                    match category {
                        4096 | 8192 => {
                            self.selectSoundBank(
                                self.i32(read + field::SoundRead_sound),
                                slot,
                                needsLoad,
                            );
                            if !(self.i32(needsLoad) != 0) {
                                self.put_i32(read + field::SoundRead_step, 4);
                                return;
                            }
                            self.put_i32(read + field::SoundRead_pair, self.i32(slot));
                        }
                        0 => {
                            self.put_i32(read + field::SoundRead_pair, 0);
                        }
                        0x3000 => {
                            self.put_i32(read + field::SoundRead_pair, 1);
                        }
                        _ => {}
                    }
                    self.put_i32(
                        read + field::SoundRead_step,
                        self.i32(read + field::SoundRead_step).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    category = self.i32(read + field::SoundRead_sound) & 0xf000;
                    id = self.i32(read + field::SoundRead_sound) & !0xf000;
                    info = self.i32(data::bankCatalog + (category as i32).wrapping_shr(12) * 4)
                        + id * 16;
                    if category == 4096 {
                        self.put_i32(
                            read + field::SoundRead_slot,
                            self.i32(read + field::SoundRead_pair) + 1,
                        );
                    } else {
                        self.put_i32(
                            read + field::SoundRead_slot,
                            self.i32(read + field::SoundRead_pair),
                        );
                    }
                    if !(self.i32(info + field::SoundBankInfo_path) != 0) {
                        {
                            let place = read + field::SoundRead_step;
                            self.put_i32(place, self.i32(place) + 2);
                        };
                        break 'cases1;
                    }
                    category = self.i32(read + field::SoundRead_sound) & 0xf000;
                    if !(self.i8(read + field::SoundRead_second) != 0) {
                        if category != 8192 {
                            size = self.u32(info + field::SoundBankInfo_size) as i32;
                            offset = self.u32(info + field::SoundBankInfo_offset) as i32;
                        } else {
                            second = self.i32(data::bankCatalog + 4) + id * 16;
                            size = self
                                .u32(info + field::SoundBankInfo_size)
                                .wrapping_add(self.u32(second + field::SoundBankInfo_size))
                                as i32;
                            offset = self.u32(info + field::SoundBankInfo_offset) as i32;
                        }
                        self.setBankOffset(self.i32(read + field::SoundRead_slot));
                        if self.requestRead(
                            self.i32(info + field::SoundBankInfo_path),
                            self.bankAddress(self.i32(read + field::SoundRead_slot)),
                            offset,
                            size,
                            read + field::SoundRead_ready,
                        ) > 0
                        {
                            self.put_i32(
                                read + field::SoundRead_step,
                                self.i32(read + field::SoundRead_step).wrapping_add(1),
                            );
                        }
                    } else if category == 4096 {
                        self.setBankOffset(self.i32(read + field::SoundRead_slot));
                        self.put_i32(
                            read + field::SoundRead_step,
                            self.i32(read + field::SoundRead_step).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                3 => {
                    if !(self.i8(read + field::SoundRead_second) != 0)
                        && !(self.i8(read + field::SoundRead_ready) != 0)
                    {
                        break 'cases1;
                    }
                    self.bindSoundBank(
                        self.i32(read + field::SoundRead_slot),
                        self.i32(read + field::SoundRead_sound),
                    );
                    self.put_i32(
                        read + field::SoundRead_step,
                        self.i32(read + field::SoundRead_step).wrapping_add(1),
                    );
                    choice1 = 4;
                    continue 'cases1;
                }
                4 => {
                    category = self.i32(read + field::SoundRead_sound) & 0xf000;
                    if category == 8192 {
                        id = self.i32(read + field::SoundRead_sound) & !0xf000;
                        self.put_i32(read + field::SoundRead_sound, id | 4096);
                        self.put_i32(read + field::SoundRead_step, 1);
                        self.put_i8(read + field::SoundRead_second, 1);
                    } else {
                        self.put_i8(
                            self.i32(read + field::SoundRead_result),
                            self.i32(read + field::SoundRead_pair) as i8,
                        );
                        self.endTask(read + field::SoundRead_task);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn loadSoundBank(&self, result: i32, sound: i32, mode: i32) {
        let read: i32 = self.createTask(
            data::readSoundBank,
            0,
            96,
            0,
            2,
            data::soundReadName,
            0,
            0,
            0,
        );
        self.put_i32(
            (read + field::SoundRead_task) + field::Task_alternate,
            data::readSoundBank,
        );
        self.put_i32(read + field::SoundRead_result, result);
        self.put_i8(self.i32(read + field::SoundRead_result), -1);
        self.put_i32(read + field::SoundRead_step, 0);
        self.put_i8(read + field::SoundRead_second, 0);
        self.put_i32(read + field::SoundRead_request, sound);
        self.put_i32(read + field::SoundRead_mode, mode);
    }
    pub(crate) fn loadSingleBank(&self, result: i32, id: i32) {
        self.loadSoundBank(result, id | 4096, 3);
    }
    pub(crate) fn loadBankPair(&self, result: i32, id: i32) {
        self.loadSoundBank(result, id | 8192, 2);
    }
}
