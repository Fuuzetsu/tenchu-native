use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn updateNetworkResults(&self, task: i32) {
        let mut i: i32 = 0;
        let mut count: i32 = 0;
        let delay: i32 = 2;
        let mode: i8 = self.i8(data::currentStage + field::MissionStage_gameMode);
        let mut pressed: u32 = self.u32(data::buttonsPressed);
        let screen: i32 = task;
        if self.networkBusy() != 0 {
            pressed = 0;
        }
        let mut choice1 = self.i32(screen + field::NetworkResults_step);
        'cases1: loop {
            match choice1 {
                0 => {
                    self.setNetworkState(0x40000028);
                    self.setupNetworkPlayers();
                    {
                        let place = data::gameFlags;
                        self.put_u32(place, self.u32(place) | 0x1000000);
                    };
                    self.put_i32(screen + field::NetworkResults_ready, 0);
                    if self.i32(
                        (data::mission + field::MissionState_results)
                            + self.i32(data::localPlayerSlot) * 4,
                    ) == 1
                    {
                        self.startMusic(data::resultTrack, 1);
                    } else {
                        self.startMusic(data::lossTrack, 1);
                    }
                    self.loadTextureGroup(
                        data::networkResultTextures,
                        data::networkResultArchive,
                        screen + field::NetworkResults_ready,
                    );
                    if (mode as i32) == 1 {
                        if self.i32(
                            (data::mission + field::MissionState_results)
                                + self.i32(data::localPlayerSlot) * 4,
                        ) == 1
                        {
                            self.put_i32(
                                data::profileData + field::SaveProfile_versusWins,
                                self.i32(data::profileData + field::SaveProfile_versusWins)
                                    .wrapping_add(1),
                            );
                        } else if self.i32(
                            (data::mission + field::MissionState_results)
                                + self.i32(data::localPlayerSlot) * 4,
                        ) == 2
                        {
                            self.put_i32(
                                data::profileData + field::SaveProfile_versusLosses,
                                self.i32(data::profileData + field::SaveProfile_versusLosses)
                                    .wrapping_add(1),
                            );
                        }
                        self.put_i32(
                            data::profileData + field::SaveProfile_versusMatches,
                            self.i32(data::profileData + field::SaveProfile_versusMatches)
                                .wrapping_add(1),
                        );
                    } else {
                        self.put_i32(
                            data::profileData + field::SaveProfile_coopAttempts,
                            self.i32(data::profileData + field::SaveProfile_coopAttempts)
                                .wrapping_add(1),
                        );
                        if self.i32(
                            (data::mission + field::MissionState_results)
                                + self.i32(data::localPlayerSlot) * 4,
                        ) == 1
                        {
                            self.put_i32(
                                data::profileData + field::SaveProfile_coopClears,
                                self.i32(data::profileData + field::SaveProfile_coopClears)
                                    .wrapping_add(1),
                            );
                        }
                    }
                    self.put_i32(
                        screen + field::NetworkResults_step,
                        self.i32(screen + field::NetworkResults_step)
                            .wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if self.i32(screen + field::NetworkResults_ready) != 0 {
                        self.put_i32(
                            screen + field::NetworkResults_step,
                            self.i32(screen + field::NetworkResults_step)
                                .wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                2 => {
                    if self.i32(screen + field::NetworkResults_ready) != 0 {
                        {
                            let place = data::gameFlags;
                            self.put_u32(
                                place,
                                self.u32(place) & ((!(0x1000000 | 0x800000)) as u32),
                            );
                        };
                        self.put_i32(screen + field::NetworkResults_step, 100);
                    }
                    break 'cases1;
                }
                100 => {
                    self.requestFade(5, 0x20000000);
                    self.put_i32(
                        screen + field::NetworkResults_step,
                        self.i32(screen + field::NetworkResults_step)
                            .wrapping_add(1),
                    );
                    break 'cases1;
                }
                101 => {
                    if self.fadeFinished() != 0 {
                        self.put_i32(screen + field::NetworkResults_step, 200);
                    }
                    break 'cases1;
                }
                200 => {
                    self.put_i32(screen + field::NetworkResults_step, 300);
                    break 'cases1;
                }
                300 => {
                    self.put_i32(screen + field::NetworkResults_delay, delay);
                    self.put_i32(screen + field::NetworkResults_showTitle, 1);
                    self.put_i32(screen + field::NetworkResults_step, 301);
                    break 'cases1;
                }
                301 => {
                    if (pressed & 8192) != 0 {
                        self.put_i32(screen + field::NetworkResults_delay, 0);
                        self.put_i32(screen + field::NetworkResults_step, 302);
                    } else if {
                        let place = screen + field::NetworkResults_delay;
                        let prior_value = self.i32(place);
                        let changed = self.put_i32(place, prior_value.wrapping_sub(1));
                        changed
                    } < 0
                    {
                        self.put_i32(screen + field::NetworkResults_step, 302);
                    }
                    break 'cases1;
                }
                302 => {
                    self.put_i32(screen + field::NetworkResults_step, 400);
                    break 'cases1;
                }
                400 => {
                    i = 0;
                    'cycle2: while i < 8 {
                        self.put_i32((screen + field::NetworkResults_timers) + i * 4, 0);
                        self.put_i32((screen + field::NetworkResults_sounds) + i * 4, -1);
                        i = i.wrapping_add(1);
                    }
                    self.put_i32(screen + field::NetworkResults_step, 401);
                    break 'cases1;
                }
                401 => {
                    count = 0;
                    i = 0;
                    'cycle3: while i < 8 {
                        if !(self.i32((screen + field::NetworkResults_visible) + i * 4) != 0) {
                            if {
                                let place = (screen + field::NetworkResults_timers) + i * 4;
                                let prior_value = self.i32(place);
                                let changed = self.put_i32(place, prior_value.wrapping_sub(1));
                                changed
                            } < 0
                            {
                                self.put_i32((screen + field::NetworkResults_visible) + i * 4, 1);
                                if self.i32((screen + field::NetworkResults_sounds) + i * 4) != -1 {
                                    self.playSound(
                                        (self.i32((screen + field::NetworkResults_sounds) + i * 4)
                                            as u16) as u32,
                                        4095,
                                        4095,
                                    );
                                }
                            }
                        } else {
                            count = count.wrapping_add(1)
                        }
                        i = i.wrapping_add(1);
                    }
                    if count == 8 {
                        self.put_i32(screen + field::NetworkResults_step, 402);
                    }
                    break 'cases1;
                }
                402 => {
                    self.put_i32(screen + field::NetworkResults_step, 403);
                    break 'cases1;
                }
                403 => {
                    self.put_i32(screen + field::NetworkResults_selection, 0);
                    self.put_i32(screen + field::NetworkResults_step, 500);
                    break 'cases1;
                }
                500 => {
                    if self.networkExitMode() != 0 {
                        self.put_i32(screen + field::NetworkResults_selection, 1);
                    } else if (pressed & 16) != 0 {
                        self.playSound(21, 4095, 4095);
                        self.put_i32(
                            screen + field::NetworkResults_selection,
                            self.i32(screen + field::NetworkResults_selection)
                                .wrapping_sub(1),
                        );
                    } else if (pressed & 64) != 0 {
                        self.playSound(21, 4095, 4095);
                        self.put_i32(
                            screen + field::NetworkResults_selection,
                            self.i32(screen + field::NetworkResults_selection)
                                .wrapping_add(1),
                        );
                    }
                    if self.i32(screen + field::NetworkResults_selection) < 0 {
                        self.put_i32(screen + field::NetworkResults_selection, 1);
                    } else if self.i32(screen + field::NetworkResults_selection) > 1 {
                        self.put_i32(screen + field::NetworkResults_selection, 0);
                    }
                    if (pressed & 8192) != 0 {
                        self.playSound(22, 4095, 4095);
                        if self.i32(screen + field::NetworkResults_selection) == 0 {
                            self.put_i32(screen + field::NetworkResults_destination, 1);
                            self.put_i32(screen + field::NetworkResults_step, 503);
                        } else if self.i32(screen + field::NetworkResults_selection) == 1 {
                            self.put_i32(screen + field::NetworkResults_destination, 4);
                            self.put_i32(screen + field::NetworkResults_step, 501);
                        }
                    }
                    break 'cases1;
                }
                501 => {
                    self.startNetworkLogout(screen + field::NetworkResults_ready);
                    self.put_i32(
                        screen + field::NetworkResults_step,
                        self.i32(screen + field::NetworkResults_step)
                            .wrapping_add(1),
                    );
                    break 'cases1;
                }
                502 => {
                    if self.i32(screen + field::NetworkResults_ready) != 0 {
                        self.put_i32(
                            screen + field::NetworkResults_step,
                            self.i32(screen + field::NetworkResults_step)
                                .wrapping_add(1),
                        );
                    } else {
                        return;
                    }
                    break 'cases1;
                }
                503 => {
                    self.startSaveTask(2, 0, screen + field::NetworkResults_saved);
                    self.put_i32(
                        screen + field::NetworkResults_step,
                        self.i32(screen + field::NetworkResults_step)
                            .wrapping_add(1),
                    );
                    choice1 = 504;
                    continue 'cases1;
                }
                504 => {
                    if self.i32(screen + field::NetworkResults_saved) != 0 {
                        self.put_i32(screen + field::NetworkResults_step, 900);
                    }
                    break 'cases1;
                }
                900 => {
                    self.requestFade(5, 0x40000000);
                    self.stopMusic(1);
                    self.put_i32(
                        screen + field::NetworkResults_step,
                        self.i32(screen + field::NetworkResults_step)
                            .wrapping_add(1),
                    );
                    break 'cases1;
                }
                901 => {
                    if self.fadeFinished() != 0 {
                        self.put_i32(screen + field::NetworkResults_step, 999);
                    }
                    break 'cases1;
                }
                999 => {
                    self.freeTextureGroup(data::resultTextures);
                    if (self.u32(data::missionRules) & 4) != 0 {
                        match self.i32(screen + field::NetworkResults_destination) {
                            1 => {
                                if !(self.networkExitMode() != 0) {
                                    self.put_i32(self.i32(screen + field::NetworkResults_next), 13);
                                    self.endTask(task);
                                    return;
                                }
                                if !(self.networkShutdownPending() != 0) {
                                    self.put_i32(screen + field::NetworkResults_step, 1001);
                                } else {
                                    self.put_i32(screen + field::NetworkResults_step, 1000);
                                }
                            }
                            2 => {
                                self.put_i32(self.i32(screen + field::NetworkResults_next), 3);
                                self.endTask(task);
                                return;
                            }
                            4 => {
                                self.put_i32(self.i32(screen + field::NetworkResults_next), 2);
                                self.endTask(task);
                                return;
                            }
                            _ => {}
                        }
                    } else {
                        self.put_i32(
                            self.i32(screen + field::NetworkResults_next),
                            self.i32(screen + field::NetworkResults_destination),
                        );
                        self.endTask(task);
                        return;
                    }
                    choice1 = 1000;
                    continue 'cases1;
                }
                1000 => {
                    if !(self.networkBusy() != 0) {
                        self.put_i32(screen + field::NetworkResults_step, 1001);
                    }
                    return;
                }
                1001 => {
                    self.put_i32(screen + field::NetworkResults_ready, 0);
                    self.startNetworkLogout(screen + field::NetworkResults_ready);
                    self.put_i32(screen + field::NetworkResults_step, 1002);
                    choice1 = 1002;
                    continue 'cases1;
                }
                1002 => {
                    if self.i32(screen + field::NetworkResults_ready) != 0 {
                        self.put_i32(self.i32(screen + field::NetworkResults_next), 2);
                        self.endTask(task);
                        return;
                    }
                    return;
                }
                _ => {}
            }
            break;
        }
        self.updateNetworkResultEffect(screen, self.i32(screen + field::NetworkResults_reserved50));
        self.drawNetworkResults(screen);
    }
}
