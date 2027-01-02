use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn selectNetworkStage(&self, menu: i32) {
        let mut i: i32 = 0;
        let mut choice1 = self.i32(menu + field::NetworkMenu_step);
        'cases1: loop {
            match choice1 {
                0 => {
                    self.advertiseSession(0);
                    self.put_i32(menu + field::NetworkMenu_step, 1);
                    self.put_i32(menu + field::NetworkMenu_loaded, 0);
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.put_i32(menu + field::NetworkMenu_step, 1000);
                    self.put_i32(
                        (menu + field::NetworkMenu_panels) + 16,
                        self.openNetworkPanel(14, 0, menu + field::NetworkMenu_stage, 20),
                    );
                    choice1 = 1000;
                    continue 'cases1;
                }
                1000 => {
                    i = 0;
                    'cycle2: while i < 4 {
                        self.put_i32(
                            ((menu + field::NetworkMenu_stage) + field::StageChoices_value) + i * 4,
                            -1,
                        );
                        i = i.wrapping_add(1);
                    }
                    self.put_i32(
                        (menu + field::NetworkMenu_stage) + field::StageChoices_current,
                        0,
                    );
                    self.put_i32(
                        (menu + field::NetworkMenu_panels) + 0,
                        self.openNetworkPanel(8, 0, data::stageSourceLayout, 28),
                    );
                    self.put_i32(
                        self.i32((menu + field::NetworkMenu_panels) + 0)
                            + field::NetworkPanel_result,
                        -1,
                    );
                    self.put_i32(menu + field::NetworkMenu_hint, 8);
                    self.put_i32(menu + field::NetworkMenu_allowQuit, 1);
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 1001;
                    continue 'cases1;
                }
                1001 => {
                    if self.i32(
                        self.i32((menu + field::NetworkMenu_panels) + 0)
                            + field::NetworkPanel_result,
                    ) == -1
                    {
                        break 'cases1;
                    }
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                    break 'cases1;
                }
                1002 => {
                    if self.i32(
                        self.i32((menu + field::NetworkMenu_panels) + 0)
                            + field::NetworkPanel_result,
                    ) == -2
                    {
                        self.put_i32(menu + field::NetworkMenu_step, 3000);
                    } else {
                        self.put_i32(menu + field::NetworkMenu_step, 1100);
                        self.put_i32(
                            ((menu + field::NetworkMenu_stage) + field::StageChoices_value) + 0,
                            self.i32(
                                self.i32((menu + field::NetworkMenu_panels) + 0)
                                    + field::NetworkPanel_result,
                            ),
                        );
                    }
                    break 'cases1;
                }
                1100 => {
                    if self.i32(menu + field::NetworkMenu_previousStage)
                        == self.i32(
                            ((menu + field::NetworkMenu_stage) + field::StageChoices_value) + 0,
                        )
                    {
                        self.put_i32(menu + field::NetworkMenu_step, 1120);
                    } else {
                        if self.i32(
                            ((menu + field::NetworkMenu_stage) + field::StageChoices_value) + 0,
                        ) == 0
                        {
                            self.loadMissionStage(menu + field::NetworkMenu_loaded, 40);
                        } else {
                            self.loadMissionStage(menu + field::NetworkMenu_loaded, 44);
                        }
                        self.put_i32(
                            menu + field::NetworkMenu_previousStage,
                            self.i32(
                                ((menu + field::NetworkMenu_stage) + field::StageChoices_value) + 0,
                            ),
                        );
                        self.put_i32(
                            menu + field::NetworkMenu_step,
                            self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                1101 => {
                    if !(self.i32(menu + field::NetworkMenu_loaded) != 0) {
                        break 'cases1;
                    }
                    self.loadConstructionMap(menu + field::NetworkMenu_loaded);
                    self.put_i32(menu + field::NetworkMenu_step, 1120);
                    break 'cases1;
                }
                1110 => {
                    self.put_i32(
                        ((menu + field::NetworkMenu_stage) + field::StageChoices_value) + 4,
                        -1,
                    );
                    self.put_i32(
                        (menu + field::NetworkMenu_stage) + field::StageChoices_current,
                        1,
                    );
                    self.requestFade(5, 0x40000000);
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 1111;
                    continue 'cases1;
                }
                1111 => {
                    if !(self.fadeFinished() != 0) {
                        break 'cases1;
                    }
                    if self.i32(
                        self.i32((menu + field::NetworkMenu_panels) + 0)
                            + field::NetworkPanel_result,
                    ) == 0
                    {
                        self.startNetworkStageSelect(menu + field::NetworkMenu_stageResult, 1);
                    } else {
                        self.startNetworkStageSelect(menu + field::NetworkMenu_stageResult, 2);
                    }
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 1112;
                    continue 'cases1;
                }
                1112 => {
                    if !(self.i32(menu + field::NetworkMenu_stageResult) != 0) {
                        break 'cases1;
                    }
                    self.requestFade(5, 0x20000000);
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 1113;
                    continue 'cases1;
                }
                1113 => {
                    if !(self.fadeFinished() != 0) {
                        break 'cases1;
                    }
                    if self.i32(menu + field::NetworkMenu_stageResult) == 1 {
                        self.put_i32(menu + field::NetworkMenu_step, 1120);
                        self.put_i32(menu + field::NetworkMenu_stageResult, -1);
                        self.startMusic(data::networkTrack, 0);
                    } else if self.i32(menu + field::NetworkMenu_stageResult) == 2 {
                        self.put_i32(menu + field::NetworkMenu_step, 1000);
                        self.put_i32(menu + field::NetworkMenu_stageResult, -1);
                        self.startMusic(data::networkTrack, 0);
                    }
                    break 'cases1;
                }
                1120 => {
                    self.put_i32(menu + field::NetworkMenu_hint, 3);
                    self.put_i32(menu + field::NetworkMenu_allowQuit, 1);
                    self.put_u16(
                        (data::modeText + 12) + field::LobbyText_length,
                        self.put_u16(
                            data::modeText + field::LobbyText_length,
                            self.u16(data::currentStage + field::MissionStage_titleLength),
                        ),
                    );
                    self.put_i32(
                        (data::modeText + 12) + field::LobbyText_text,
                        self.put_i32(
                            data::modeText + field::LobbyText_text,
                            data::currentStage + field::MissionStage_title,
                        ),
                    );
                    self.put_i32(
                        ((menu + field::NetworkMenu_stage) + field::StageChoices_value) + 4,
                        if (self.i8(data::currentStage + field::MissionStage_gameMode) as i32) == 1
                        {
                            0
                        } else {
                            1
                        },
                    );
                    self.put_i32(
                        (menu + field::NetworkMenu_panels) + 4,
                        self.openNetworkPanel(9, 0, data::modeLayout, 40),
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 1121;
                    continue 'cases1;
                }
                1121 => {
                    if self.i32(
                        self.i32((menu + field::NetworkMenu_panels) + 4)
                            + field::NetworkPanel_result,
                    ) == -1
                    {
                        break 'cases1;
                    }
                    self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                    if self.i32(
                        self.i32((menu + field::NetworkMenu_panels) + 4)
                            + field::NetworkPanel_result,
                    ) == 0
                    {
                        self.put_i32(menu + field::NetworkMenu_step, 1200);
                    } else if self.i32(
                        self.i32((menu + field::NetworkMenu_panels) + 4)
                            + field::NetworkPanel_result,
                    ) == 1
                    {
                        self.put_i32(menu + field::NetworkMenu_step, 1110);
                    } else {
                        self.put_i32(menu + field::NetworkMenu_step, 1000);
                    }
                    break 'cases1;
                }
                1200 => {
                    self.put_i32(
                        ((menu + field::NetworkMenu_stage) + field::StageChoices_value) + 8,
                        -1,
                    );
                    self.put_i32(
                        (menu + field::NetworkMenu_stage) + field::StageChoices_current,
                        2,
                    );
                    self.put_i32(
                        (menu + field::NetworkMenu_panels) + 8,
                        self.openNetworkPanel(10, 0, data::difficultyLayout, 28),
                    );
                    self.put_i32(
                        self.i32((menu + field::NetworkMenu_panels) + 8)
                            + field::NetworkPanel_result,
                        -1,
                    );
                    self.put_i32(menu + field::NetworkMenu_hint, 3);
                    self.put_i32(menu + field::NetworkMenu_allowQuit, 1);
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 1201;
                    continue 'cases1;
                }
                1201 => {
                    if self.i32(
                        self.i32((menu + field::NetworkMenu_panels) + 8)
                            + field::NetworkPanel_result,
                    ) == -1
                    {
                        break 'cases1;
                    }
                    self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    self.put_i32(
                        ((menu + field::NetworkMenu_stage) + field::StageChoices_value) + 8,
                        self.i32(
                            self.i32((menu + field::NetworkMenu_panels) + 8)
                                + field::NetworkPanel_result,
                        ),
                    );
                    choice1 = 1202;
                    continue 'cases1;
                }
                1202 => {
                    if self.i32(
                        self.i32((menu + field::NetworkMenu_panels) + 8)
                            + field::NetworkPanel_result,
                    ) == -2
                    {
                        self.put_i32(menu + field::NetworkMenu_step, 1100);
                    } else {
                        self.put_i32(
                            ((menu + field::NetworkMenu_stage) + field::StageChoices_value) + 8,
                            self.i32(
                                self.i32((menu + field::NetworkMenu_panels) + 8)
                                    + field::NetworkPanel_result,
                            ),
                        );
                        self.put_i32(menu + field::NetworkMenu_step, 1300);
                    }
                    break 'cases1;
                }
                1300 => {
                    self.put_i32(
                        ((menu + field::NetworkMenu_stage) + field::StageChoices_value) + 12,
                        -1,
                    );
                    self.put_i32(
                        (menu + field::NetworkMenu_stage) + field::StageChoices_current,
                        3,
                    );
                    self.put_i32(
                        (menu + field::NetworkMenu_panels) + 12,
                        self.openNetworkPanel(11, 0, data::stageConfirmLayout, 28),
                    );
                    self.put_i32(
                        self.i32((menu + field::NetworkMenu_panels) + 12)
                            + field::NetworkPanel_result,
                        -1,
                    );
                    self.put_i32(menu + field::NetworkMenu_hint, 3);
                    self.put_i32(menu + field::NetworkMenu_allowQuit, 1);
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 1301;
                    continue 'cases1;
                }
                1301 => {
                    if self.i32(
                        self.i32((menu + field::NetworkMenu_panels) + 12)
                            + field::NetworkPanel_result,
                    ) == -1
                    {
                        break 'cases1;
                    }
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    self.put_i32(menu + field::NetworkMenu_allowQuit, 0);
                    break 'cases1;
                }
                1302 => {
                    if (self.i32(
                        self.i32((menu + field::NetworkMenu_panels) + 12)
                            + field::NetworkPanel_result,
                    ) == -2)
                        || (self.i32(
                            self.i32((menu + field::NetworkMenu_panels) + 12)
                                + field::NetworkPanel_result,
                        ) == 1)
                    {
                        self.put_i32(menu + field::NetworkMenu_step, 1200);
                    } else {
                        self.put_i32(
                            ((menu + field::NetworkMenu_stage) + field::StageChoices_value) + 12,
                            self.i32(
                                self.i32((menu + field::NetworkMenu_panels) + 12)
                                    + field::NetworkPanel_result,
                            ),
                        );
                        self.put_i32(menu + field::NetworkMenu_step, 2000);
                    }
                    break 'cases1;
                }
                2000 => {
                    self.closeWindow(
                        self.i32((data::networkPanels + 280) + field::NetworkPanel_window),
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 2001;
                    continue 'cases1;
                }
                2001 => {
                    if self.i32((data::networkPanels + 280) + field::NetworkPanel_window) != 0 {
                        break 'cases1;
                    }
                    self.publishSession(
                        (self.i32(
                            self.i32((menu + field::NetworkMenu_panels) + 8)
                                + field::NetworkPanel_result,
                        ) as i8) as i32,
                        self.i8(data::profileData + field::SaveProfile_mode) as i32,
                    );
                    self.put_i32(menu + field::NetworkMenu_nextPage, 6);
                    self.setNetworkState(0x8000016);
                    break 'cases1;
                }
                4000 => {
                    self.closeWindow(
                        self.i32((data::networkPanels + 280) + field::NetworkPanel_window),
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 4001;
                    continue 'cases1;
                }
                4001 => {
                    self.put_i32(menu + field::NetworkMenu_nextPage, 2);
                    break 'cases1;
                }
                3000 => {
                    self.closeWindow(
                        self.i32((data::networkPanels + 280) + field::NetworkPanel_window),
                    );
                    self.put_i32(
                        menu + field::NetworkMenu_step,
                        self.i32(menu + field::NetworkMenu_step).wrapping_add(1),
                    );
                    choice1 = 3001;
                    continue 'cases1;
                }
                3001 => {
                    self.put_i32(
                        menu + field::NetworkMenu_page,
                        self.i32(menu + field::NetworkMenu_previousPage),
                    );
                    self.put_i32(menu + field::NetworkMenu_step, 0);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.drawNetworkMenu(menu);
    }
}
