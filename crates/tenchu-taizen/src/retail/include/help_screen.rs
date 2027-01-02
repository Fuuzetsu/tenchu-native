use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn startConstructionHelp(&self, parent: i32) {
        let help: i32 = self.createTask(
            data::updateConstructionHelp,
            0x3a98,
            84,
            1,
            2,
            0x3d13a0,
            0,
            0,
            0,
        );
        self.put_i32(help + field::HelpScreen_step, 0);
        self.put_i32(help + field::HelpScreen_parent, parent);
    }
    pub(crate) fn startEditorHelp(&self, parent: i32) {
        let help: i32 =
            self.createTask(data::updateEditorHelp, 0x3a98, 84, 1, 2, 0x3d08b4, 0, 0, 0);
        self.put_i32(help + field::HelpScreen_step, 0);
        self.put_i32(help + field::HelpScreen_parent, parent);
    }
    pub(crate) fn startTitleHelp(&self, parent: i32) {
        let help: i32 = self.createTask(data::updateTitleHelp, 0x3a98, 84, 1, 2, 0x3d0790, 0, 0, 0);
        self.put_i32(help + field::HelpScreen_step, 0);
        self.put_i32(help + field::HelpScreen_parent, parent);
    }
    pub(crate) fn updateConstructionHelp(&self, task: i32) {
        let locals = self.locals(256);
        let mut help: i32 = 0;
        let mut delta: i32 = 0;
        let previousSection = locals.at(0);
        let nextSection = locals.at(128);
        help = task;
        delta = 0;
        if (self.u32(data::buttonsRepeated) & 128) != 0 {
            delta = delta.wrapping_sub(1);
        } else if (self.u32(data::buttonsRepeated) & 32) != 0 {
            delta = delta.wrapping_add(1);
        }
        match self.i32(help + field::HelpScreen_step) {
            0 => {
                {
                    let place = data::gameFlags;
                    self.put_u32(place, self.u32(place) | 0x1000000);
                };
                self.put_i32(help + field::HelpScreen_loaded, 0);
                self.loadTextureGroup(
                    data::constructionHelpTextures,
                    0x3d14a8,
                    help + field::HelpScreen_loaded,
                );
                self.put_i32(
                    help + field::HelpScreen_step,
                    self.i32(help + field::HelpScreen_step).wrapping_add(1),
                );
            }
            1 => {
                if self.i32(help + field::HelpScreen_loaded) != 0 {
                    self.put_i32(help + field::HelpScreen_step, 100);
                }
            }
            100 => {
                {
                    let place = data::gameFlags;
                    self.put_u32(place, self.u32(place) & ((!(0x1000000 | 0x800000)) as u32));
                };
                self.requestFade(5, 0x20000000);
                self.put_i32(
                    help + field::HelpScreen_step,
                    self.i32(help + field::HelpScreen_step).wrapping_add(1),
                );
                self.startMusic(0x333134, 0);
            }
            101 => {
                if self.fadeFinished() != 0 {
                    self.put_i32(help + field::HelpScreen_step, 200);
                }
            }
            200 => {
                if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                    self.put_i32(help + field::HelpScreen_step, 300);
                    self.playSound(84, 4095, 4095);
                } else if delta != 0 {
                    self.put_i32(
                        help + field::HelpScreen_page,
                        if (self.i32(help + field::HelpScreen_page) + delta) < 0 {
                            0
                        } else if (self.i32(help + field::HelpScreen_page) + delta) > (32 - 1) {
                            32 - 1
                        } else {
                            self.i32(help + field::HelpScreen_page) + delta
                        },
                    );
                    self.playSound(21, 4095, 4095);
                } else if (self.u32(data::buttonsRepeated) & 16) != 0 {
                    self.memset(previousSection, 0, 128);
                    self.put_i32(previousSection + 0, 0);
                    self.put_i32(previousSection + 4, 0);
                    self.put_i32(previousSection + 8, 0);
                    self.put_i32(previousSection + 12, 0);
                    self.put_i32(previousSection + 16, 0);
                    self.put_i32(previousSection + 20, 0);
                    self.put_i32(previousSection + 24, 0);
                    self.put_i32(previousSection + 28, 0);
                    self.put_i32(previousSection + 32, 0);
                    self.put_i32(previousSection + 36, 0);
                    self.put_i32(previousSection + 40, 9);
                    self.put_i32(previousSection + 44, 9);
                    self.put_i32(previousSection + 48, 9);
                    self.put_i32(previousSection + 52, 9);
                    self.put_i32(previousSection + 56, 9);
                    self.put_i32(previousSection + 60, 14);
                    self.put_i32(previousSection + 64, 14);
                    self.put_i32(previousSection + 68, 14);
                    self.put_i32(previousSection + 72, 17);
                    self.put_i32(previousSection + 76, 17);
                    self.put_i32(previousSection + 80, 17);
                    self.put_i32(previousSection + 84, 20);
                    self.put_i32(previousSection + 88, 20);
                    self.put_i32(previousSection + 92, 20);
                    self.put_i32(previousSection + 96, 20);
                    self.put_i32(previousSection + 100, 20);
                    self.put_i32(previousSection + 104, 25);
                    self.put_i32(previousSection + 108, 25);
                    self.put_i32(previousSection + 112, 25);
                    self.put_i32(previousSection + 116, 25);
                    self.put_i32(previousSection + 120, 25);
                    self.put_i32(previousSection + 124, 25);
                    self.put_i32(
                        help + field::HelpScreen_page,
                        self.i32(previousSection + self.i32(help + field::HelpScreen_page) * 4),
                    );
                    self.playSound(43, 4095, 4095);
                } else if (self.u32(data::buttonsRepeated) & 64) != 0 {
                    self.memset(nextSection, 0, 128);
                    self.put_i32(nextSection + 0, 9);
                    self.put_i32(nextSection + 4, 9);
                    self.put_i32(nextSection + 8, 9);
                    self.put_i32(nextSection + 12, 9);
                    self.put_i32(nextSection + 16, 9);
                    self.put_i32(nextSection + 20, 9);
                    self.put_i32(nextSection + 24, 9);
                    self.put_i32(nextSection + 28, 9);
                    self.put_i32(nextSection + 32, 9);
                    self.put_i32(nextSection + 36, 14);
                    self.put_i32(nextSection + 40, 14);
                    self.put_i32(nextSection + 44, 14);
                    self.put_i32(nextSection + 48, 14);
                    self.put_i32(nextSection + 52, 14);
                    self.put_i32(nextSection + 56, 17);
                    self.put_i32(nextSection + 60, 17);
                    self.put_i32(nextSection + 64, 17);
                    self.put_i32(nextSection + 68, 20);
                    self.put_i32(nextSection + 72, 20);
                    self.put_i32(nextSection + 76, 20);
                    self.put_i32(nextSection + 80, 25);
                    self.put_i32(nextSection + 84, 25);
                    self.put_i32(nextSection + 88, 25);
                    self.put_i32(nextSection + 92, 25);
                    self.put_i32(nextSection + 96, 25);
                    self.put_i32(nextSection + 100, 25);
                    self.put_i32(nextSection + 104, 26);
                    self.put_i32(nextSection + 108, 27);
                    self.put_i32(nextSection + 112, 28);
                    self.put_i32(nextSection + 116, 29);
                    self.put_i32(nextSection + 120, 30);
                    self.put_i32(nextSection + 124, 31);
                    self.put_i32(
                        help + field::HelpScreen_page,
                        self.i32(nextSection + self.i32(help + field::HelpScreen_page) * 4),
                    );
                    self.playSound(43, 4095, 4095);
                }
            }
            300 => {
                self.requestFade(5, 0x40000000);
                self.put_i32(
                    help + field::HelpScreen_step,
                    self.i32(help + field::HelpScreen_step).wrapping_add(1),
                );
                self.stopMusic(1);
            }
            301 => {
                if self.fadeFinished() != 0 {
                    self.put_i32(help + field::HelpScreen_step, 999);
                }
            }
            999 => {
                self.freeTextureGroup(data::constructionHelpTextures);
                self.put_i32(self.i32(help + field::HelpScreen_parent), 4);
                self.endTask(task);
                return;
            }
            _ => {}
        }
        self.drawConstructionHelp(help);
    }
    pub(crate) fn updateEditorHelp(&self, task: i32) {
        let help: i32 = task;
        let mut delta: i32 = 0;
        if (self.u32(data::buttonsRepeated) & 128) != 0 {
            delta = delta.wrapping_sub(1);
        } else if (self.u32(data::buttonsRepeated) & 32) != 0 {
            delta = delta.wrapping_add(1);
        }
        match self.i32(help + field::HelpScreen_step) {
            0 => {
                {
                    let place = data::gameFlags;
                    self.put_u32(place, self.u32(place) | 0x1000000);
                };
                self.put_i32(help + field::HelpScreen_loaded, 0);
                self.loadTextureGroup(
                    data::editorHelpTextures,
                    0x3d08bc,
                    help + field::HelpScreen_loaded,
                );
                self.put_i32(
                    help + field::HelpScreen_step,
                    self.i32(help + field::HelpScreen_step).wrapping_add(1),
                );
            }
            1 => {
                if self.i32(help + field::HelpScreen_loaded) != 0 {
                    self.put_i32(help + field::HelpScreen_step, 100);
                }
            }
            100 => {
                {
                    let place = data::gameFlags;
                    self.put_u32(place, self.u32(place) & ((!(0x1000000 | 0x800000)) as u32));
                };
                self.requestFade(5, 0x20000000);
                self.put_i32(
                    help + field::HelpScreen_step,
                    self.i32(help + field::HelpScreen_step).wrapping_add(1),
                );
                self.startMusic(0x333134, 0);
            }
            101 => {
                if self.fadeFinished() != 0 {
                    self.put_i32(help + field::HelpScreen_step, 200);
                }
            }
            200 => {
                if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                    self.put_i32(help + field::HelpScreen_step, 300);
                    self.playSound(84, 4095, 4095);
                }
            }
            300 => {
                self.requestFade(5, 0x40000000);
                self.put_i32(
                    help + field::HelpScreen_step,
                    self.i32(help + field::HelpScreen_step).wrapping_add(1),
                );
                self.stopMusic(1);
            }
            301 => {
                if self.fadeFinished() != 0 {
                    self.put_i32(help + field::HelpScreen_step, 999);
                }
            }
            999 => {
                self.freeTextureGroup(data::editorHelpTextures);
                self.put_i32(self.i32(help + field::HelpScreen_parent), 1);
                self.endTask(task);
                return;
            }
            _ => {}
        }
        self.drawEditorHelp(help);
    }
    pub(crate) fn updateTitleHelp(&self, task: i32) {
        let locals = self.locals(256);
        let mut help: i32 = 0;
        let mut delta: i32 = 0;
        let previousSection = locals.at(0);
        let nextSection = locals.at(128);
        help = task;
        delta = 0;
        if (self.u32(data::buttonsRepeated) & 128) != 0 {
            delta = delta.wrapping_sub(1);
        } else if (self.u32(data::buttonsRepeated) & 32) != 0 {
            delta = delta.wrapping_add(1);
        }
        match self.i32(help + field::HelpScreen_step) {
            0 => {
                {
                    let place = data::gameFlags;
                    self.put_u32(place, self.u32(place) | 0x1000000);
                };
                self.put_i32(help + field::HelpScreen_loaded, 0);
                self.loadTextureGroup(
                    data::titleHelpTextures,
                    0x3d0890,
                    help + field::HelpScreen_loaded,
                );
                self.put_i32(
                    help + field::HelpScreen_step,
                    self.i32(help + field::HelpScreen_step).wrapping_add(1),
                );
            }
            1 => {
                if self.i32(help + field::HelpScreen_loaded) != 0 {
                    self.put_i32(help + field::HelpScreen_step, 100);
                }
            }
            100 => {
                {
                    let place = data::gameFlags;
                    self.put_u32(place, self.u32(place) & ((!(0x1000000 | 0x800000)) as u32));
                };
                self.requestFade(5, 0x20000000);
                self.put_i32(
                    help + field::HelpScreen_step,
                    self.i32(help + field::HelpScreen_step).wrapping_add(1),
                );
                self.startMusic(0x333134, 0);
            }
            101 => {
                if self.fadeFinished() != 0 {
                    self.put_i32(help + field::HelpScreen_step, 200);
                }
            }
            200 => {
                if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                    self.put_i32(help + field::HelpScreen_step, 300);
                    self.playSound(84, 4095, 4095);
                } else if delta != 0 {
                    self.put_i32(
                        help + field::HelpScreen_page,
                        if (self.i32(help + field::HelpScreen_page) + delta) < 0 {
                            0
                        } else if (self.i32(help + field::HelpScreen_page) + delta) > (31 - 1) {
                            31 - 1
                        } else {
                            self.i32(help + field::HelpScreen_page) + delta
                        },
                    );
                    self.playSound(21, 4095, 4095);
                } else if (self.u32(data::buttonsRepeated) & 16) != 0 {
                    self.memset(previousSection, 0, 124);
                    self.put_i32(previousSection + 0, 0);
                    self.put_i32(previousSection + 4, 0);
                    self.put_i32(previousSection + 8, 0);
                    self.put_i32(previousSection + 12, 0);
                    self.put_i32(previousSection + 16, 0);
                    self.put_i32(previousSection + 20, 0);
                    self.put_i32(previousSection + 24, 5);
                    self.put_i32(previousSection + 28, 5);
                    self.put_i32(previousSection + 32, 5);
                    self.put_i32(previousSection + 36, 5);
                    self.put_i32(previousSection + 40, 5);
                    self.put_i32(previousSection + 44, 10);
                    self.put_i32(previousSection + 48, 10);
                    self.put_i32(previousSection + 52, 10);
                    self.put_i32(previousSection + 56, 10);
                    self.put_i32(previousSection + 60, 10);
                    self.put_i32(previousSection + 64, 15);
                    self.put_i32(previousSection + 68, 15);
                    self.put_i32(previousSection + 72, 15);
                    self.put_i32(previousSection + 76, 18);
                    self.put_i32(previousSection + 80, 18);
                    self.put_i32(previousSection + 84, 18);
                    self.put_i32(previousSection + 88, 18);
                    self.put_i32(previousSection + 92, 18);
                    self.put_i32(previousSection + 96, 23);
                    self.put_i32(previousSection + 100, 23);
                    self.put_i32(previousSection + 104, 23);
                    self.put_i32(previousSection + 108, 26);
                    self.put_i32(previousSection + 112, 26);
                    self.put_i32(previousSection + 116, 28);
                    self.put_i32(previousSection + 120, 28);
                    self.put_i32(
                        help + field::HelpScreen_page,
                        self.i32(previousSection + self.i32(help + field::HelpScreen_page) * 4),
                    );
                    self.playSound(43, 4095, 4095);
                } else if (self.u32(data::buttonsRepeated) & 64) != 0 {
                    self.memset(nextSection, 0, 124);
                    self.put_i32(nextSection + 0, 5);
                    self.put_i32(nextSection + 4, 5);
                    self.put_i32(nextSection + 8, 5);
                    self.put_i32(nextSection + 12, 5);
                    self.put_i32(nextSection + 16, 5);
                    self.put_i32(nextSection + 20, 10);
                    self.put_i32(nextSection + 24, 10);
                    self.put_i32(nextSection + 28, 10);
                    self.put_i32(nextSection + 32, 10);
                    self.put_i32(nextSection + 36, 10);
                    self.put_i32(nextSection + 40, 15);
                    self.put_i32(nextSection + 44, 15);
                    self.put_i32(nextSection + 48, 15);
                    self.put_i32(nextSection + 52, 15);
                    self.put_i32(nextSection + 56, 15);
                    self.put_i32(nextSection + 60, 18);
                    self.put_i32(nextSection + 64, 18);
                    self.put_i32(nextSection + 68, 18);
                    self.put_i32(nextSection + 72, 23);
                    self.put_i32(nextSection + 76, 23);
                    self.put_i32(nextSection + 80, 23);
                    self.put_i32(nextSection + 84, 23);
                    self.put_i32(nextSection + 88, 23);
                    self.put_i32(nextSection + 92, 26);
                    self.put_i32(nextSection + 96, 26);
                    self.put_i32(nextSection + 100, 26);
                    self.put_i32(nextSection + 104, 28);
                    self.put_i32(nextSection + 108, 28);
                    self.put_i32(nextSection + 112, 28);
                    self.put_i32(nextSection + 116, 29);
                    self.put_i32(nextSection + 120, 30);
                    self.put_i32(
                        help + field::HelpScreen_page,
                        self.i32(nextSection + self.i32(help + field::HelpScreen_page) * 4),
                    );
                    self.playSound(43, 4095, 4095);
                }
            }
            300 => {
                self.requestFade(5, 0x40000000);
                self.put_i32(
                    help + field::HelpScreen_step,
                    self.i32(help + field::HelpScreen_step).wrapping_add(1),
                );
                self.stopMusic(1);
            }
            301 => {
                if self.fadeFinished() != 0 {
                    self.put_i32(help + field::HelpScreen_step, 999);
                }
            }
            999 => {
                self.freeTextureGroup(data::titleHelpTextures);
                self.put_i32(self.i32(help + field::HelpScreen_parent), 2);
                self.endTask(task);
            }
            _ => {}
        }
        self.drawTitleHelp(help);
    }
    pub(crate) fn drawConstructionHelp(&self, help: i32) {
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.bindTexture(self.i32(help + field::HelpScreen_page) + 209);
        self.drawSprite(0, 0, 0, 480, 272, 0, 0, 480, 272, 0xffffffff);
    }
    pub(crate) fn drawEditorHelp(&self, help: i32) {
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.bindTexture(self.i32(help + field::HelpScreen_page) + 241);
        self.drawSprite(0, 0, 0, 480, 272, 0, 0, 480, 272, 0xffffffff);
    }
    pub(crate) fn drawTitleHelp(&self, help: i32) {
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.bindTexture(self.i32(help + field::HelpScreen_page) + 178);
        self.drawSprite(0, 0, 0, 480, 272, 0, 0, 480, 272, 0xffffffff);
    }
}
