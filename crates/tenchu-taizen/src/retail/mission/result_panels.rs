use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn openScoreDetail(&self, detail: i32, active: i32) -> i32 {
        match self.i32(detail + field::ScoreDetail_step) {
            0 => {
                self.put_i32(active, 1);
                self.put_i32(detail + field::ScoreDetail_step, 200);
            }
            200 => {
                self.put_i32(detail + field::ScoreDetail_remaining, 168);
                self.put_i32(detail + field::ScoreDetail_showStats, 0);
                self.put_i32(detail + field::ScoreDetail_sliding, 1);
                self.put_i32(detail + field::ScoreDetail_step, 201);
            }
            201 => {
                self.put_f32(detail + field::ScoreDetail_speed, -24.0f32);
                {
                    let place = detail + field::ScoreDetail_remaining;
                    self.put_i32(
                        place,
                        ((self.i32(place) as f32) + self.f32(detail + field::ScoreDetail_speed))
                            as i32,
                    );
                };
                if self.i32(detail + field::ScoreDetail_remaining) < 0 {
                    self.put_i32(detail + field::ScoreDetail_step, 202);
                }
            }
            202 => {
                self.put_i32(detail + field::ScoreDetail_showStats, 1);
                self.put_i32(detail + field::ScoreDetail_showHints, 1);
                self.put_i32(detail + field::ScoreDetail_sliding, 0);
                self.put_f32(detail + field::ScoreDetail_offset, -168.0f32);
                self.put_i32(detail + field::ScoreDetail_step, 999);
            }
            999 => {
                return 1;
            }
            _ => {}
        }
        2
    }
    pub(crate) fn closeScoreDetail(&self, detail: i32, active: i32) -> i32 {
        match self.i32(detail + field::ScoreDetail_step) {
            0 => {
                self.put_i32(detail + field::ScoreDetail_step, 500);
            }
            500 => {
                self.put_i32(detail + field::ScoreDetail_remaining, 168);
                self.put_i32(detail + field::ScoreDetail_showStats, 0);
                self.put_i32(detail + field::ScoreDetail_sliding, 1);
                self.put_i32(detail + field::ScoreDetail_step, 501);
            }
            501 => {
                self.put_f32(detail + field::ScoreDetail_speed, 24.0f32);
                {
                    let place = detail + field::ScoreDetail_remaining;
                    self.put_i32(
                        place,
                        ((self.i32(place) as f32) - self.f32(detail + field::ScoreDetail_speed))
                            as i32,
                    );
                };
                if self.i32(detail + field::ScoreDetail_remaining) < 0 {
                    self.put_i32(detail + field::ScoreDetail_step, 502);
                }
            }
            502 => {
                self.put_i32(active, 0);
                self.put_i32(detail + field::ScoreDetail_sliding, 0);
                self.put_f32(detail + field::ScoreDetail_offset, 0.0f32);
                self.put_i32(detail + field::ScoreDetail_step, 999);
            }
            999 => {
                return 1;
            }
            _ => {}
        }
        2
    }
    pub(crate) fn updateRewardPanel(&self, destination: i32, panel: i32) -> i32 {
        match self.i32(panel + field::RewardPanel_step) {
            0 => {
                self.requestFade(5, 0x20000000);
                self.put_i32(panel + field::RewardPanel_destination, destination);
                self.grantMissionRewards(panel);
                self.put_i32(panel + field::RewardPanel_step, 200);
            }
            200 => {
                if self.fadeFinished() != 0 {
                    self.put_i32(panel + field::RewardPanel_step, 400);
                }
            }
            400 => {
                if (self.u32(data::buttonsPressed) & 8192) != 0 {
                    if self.i32(panel + field::RewardPanel_canContinue) == 1 {
                        self.put_i32(panel + field::RewardPanel_result, 5);
                        self.playSound(22, 4095, 4095);
                        self.put_i32(panel + field::RewardPanel_step, 999);
                    }
                } else if (self.u32(data::buttonsPressed) & 0x8000) != 0 {
                    self.put_i32(self.i32(panel + field::RewardPanel_destination), 10);
                    self.put_i32(panel + field::RewardPanel_result, 4);
                    self.playSound(22, 4095, 4095);
                    self.put_i32(panel + field::RewardPanel_step, 999);
                } else if (self.u32(data::buttonsPressed) & 4096) != 0 {
                    self.put_i32(self.i32(panel + field::RewardPanel_destination), 9);
                    self.put_i32(panel + field::RewardPanel_result, 4);
                    self.playSound(22, 4095, 4095);
                    self.put_i32(panel + field::RewardPanel_step, 999);
                } else if (self.u32(data::buttonsPressed) & 8) != 0 {
                    self.put_i32(self.i32(panel + field::RewardPanel_destination), 2);
                    self.put_i32(panel + field::RewardPanel_result, 4);
                    self.playSound(22, 4095, 4095);
                    self.put_i32(panel + field::RewardPanel_step, 999);
                }
            }
            500 => {
                self.put_i32(panel + field::RewardPanel_step, 999);
            }
            999 => {
                return self.i32(panel + field::RewardPanel_result);
            }
            _ => {}
        }
        2
    }
    pub(crate) fn updateResultHelp(&self, help: i32) -> i32 {
        let held: u32 = self.u32(data::analogHeld) | self.u32(data::buttonsHeld);
        match self.i32(help + field::ResultHelp_step) {
            0 => {
                self.requestFade(5, 0x20000000);
                self.put_f32(help + field::ResultHelp_scroll, 0.0f32);
                self.put_i32(help + field::ResultHelp_step, 200);
            }
            200 => {
                self.put_i32(help + field::ResultHelp_step, 201);
            }
            201 => {
                if self.fadeFinished() != 0 {
                    self.put_i32(help + field::ResultHelp_step, 400);
                }
            }
            400 => {
                if (held & 16) != 0 {
                    self.put_f32(
                        help + field::ResultHelp_scroll,
                        if (self.f32(help + field::ResultHelp_scroll) - 8.0f32) > 0.0f32 {
                            self.f32(help + field::ResultHelp_scroll) - 8.0f32
                        } else {
                            0.0f32
                        },
                    );
                } else if (held & 64) != 0 {
                    self.put_f32(
                        help + field::ResultHelp_scroll,
                        if (self.f32(help + field::ResultHelp_scroll) + 8.0f32) < 272.0f32 {
                            self.f32(help + field::ResultHelp_scroll) + 8.0f32
                        } else {
                            272.0f32
                        },
                    );
                }
                if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                    self.put_i32(help + field::ResultHelp_result, 3);
                    self.playSound(84, 4095, 4095);
                    self.put_i32(help + field::ResultHelp_step, 600);
                }
            }
            600 => {
                self.requestFade(5, 0x40000000);
                self.put_i32(help + field::ResultHelp_step, 601);
            }
            601 => {
                if self.fadeFinished() != 0 {
                    self.put_i32(help + field::ResultHelp_step, 999);
                }
            }
            999 => {
                return self.i32(help + field::ResultHelp_result);
            }
            _ => {}
        }
        2
    }
    pub(crate) fn updateResultExit(&self, detail: i32, destination: i32, panel: i32) -> i32 {
        match self.i32(panel + field::ResultExit_step) {
            0 => {
                self.requestFade(5, 0x20000000);
                self.put_i32(panel + field::ResultExit_destination, destination);
                self.put_i32(panel + field::ResultExit_detail, detail);
                self.put_i32(panel + field::ResultExit_step, 200);
            }
            200 => {
                if self.fadeFinished() != 0 {
                    self.put_i32(panel + field::ResultExit_step, 400);
                }
            }
            400 => {
                if (self.u32(data::buttonsPressed) & 8192) != 0 {
                    self.put_i32(self.i32(panel + field::ResultExit_destination), 4);
                    self.put_i32(panel + field::ResultExit_result, 4);
                    self.playSound(22, 4095, 4095);
                    self.put_i32(panel + field::ResultExit_step, 999);
                } else if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                    self.put_i32(panel + field::ResultExit_result, 3);
                    self.playSound(84, 4095, 4095);
                    self.put_i32(panel + field::ResultExit_step, 600);
                } else if (self.u32(data::buttonsPressed) & 4096) != 0 {
                    self.put_i32(self.i32(panel + field::ResultExit_destination), 10);
                    self.put_i32(panel + field::ResultExit_result, 4);
                    self.playSound(22, 4095, 4095);
                    self.put_i32(panel + field::ResultExit_step, 999);
                } else if (self.u32(data::buttonsPressed) & 8) != 0 {
                    self.put_i32(self.i32(panel + field::ResultExit_destination), 2);
                    self.put_i32(panel + field::ResultExit_result, 4);
                    self.playSound(22, 4095, 4095);
                    self.put_i32(panel + field::ResultExit_step, 999);
                }
            }
            500 => {
                self.put_i32(panel + field::ResultExit_step, 999);
            }
            600 => {
                self.requestFade(5, 0x40000000);
                self.put_i32(panel + field::ResultExit_step, 601);
            }
            601 => {
                if self.fadeFinished() != 0 {
                    self.put_i32(panel + field::ResultExit_step, 999);
                }
            }
            999 => {
                return self.i32(panel + field::ResultExit_result);
            }
            _ => {}
        }
        2
    }
}
