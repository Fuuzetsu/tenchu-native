use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn selectRankingMission(&self, ranking: i32) {
        if self.i32(ranking + field::Ranking_story) != 5 {
            self.put_i32(
                ranking + field::Ranking_mission,
                (self.i32(ranking + field::Ranking_story) * 8)
                    + self.i32(ranking + field::Ranking_stage),
            );
        } else {
            self.put_i32(
                ranking + field::Ranking_mission,
                self.i32(ranking + field::Ranking_stage) + 48,
            );
        }
    }
    pub(crate) fn startRanking(
        &self,
        parent: i32,
        mission: i32,
        scoreRow: i32,
        timeRow: i32,
        browse: i32,
    ) {
        let ranking: i32 =
            self.createTask(data::updateRanking, 0x3a99, 132, 1, 2, 0x3d14e4, 0, 0, 0);
        self.put_i32(ranking + field::Ranking_step, 0);
        self.put_i32(ranking + field::Ranking_parent, parent);
        self.put_i32(self.i32(ranking + field::Ranking_parent), 0);
        if mission < 8 {
            self.put_i32(ranking + field::Ranking_story, 0);
            self.put_i32(ranking + field::Ranking_stage, mission);
        } else if mission < 16 {
            self.put_i32(ranking + field::Ranking_story, 1);
            self.put_i32(ranking + field::Ranking_stage, mission - 8);
        } else if mission < 24 {
            self.put_i32(ranking + field::Ranking_story, 2);
            self.put_i32(ranking + field::Ranking_stage, mission - 16);
        } else if mission < 32 {
            self.put_i32(ranking + field::Ranking_story, 3);
            self.put_i32(ranking + field::Ranking_stage, mission - 24);
        } else if mission < 40 {
            self.put_i32(ranking + field::Ranking_story, 4);
            self.put_i32(ranking + field::Ranking_stage, mission - 32);
        } else {
            self.put_i32(ranking + field::Ranking_story, 5);
            self.put_i32(ranking + field::Ranking_stage, mission - 48);
        }
        self.put_i32(ranking + field::Ranking_scoreRow, scoreRow);
        self.put_i32(ranking + field::Ranking_timeRow, timeRow);
        self.put_i32(ranking + field::Ranking_browse, browse);
        self.selectRankingMission(ranking);
    }
    pub(crate) fn updateRanking(&self, task: i32) {
        let ranking: i32 = task;
        let profile: i32 = data::profileData;
        let mut vertical: i32 = 0;
        let mut horizontal: i32 = 0;
        let mut page: i32 = 0;
        if (self.u32(data::buttonsRepeated) & 16) != 0 {
            vertical = vertical.wrapping_sub(1);
        } else if (self.u32(data::buttonsRepeated) & 64) != 0 {
            vertical = vertical.wrapping_add(1);
        }
        if (self.u32(data::buttonsRepeated) & 128) != 0 {
            horizontal = horizontal.wrapping_sub(1);
        } else if (self.u32(data::buttonsRepeated) & 32) != 0 {
            horizontal = horizontal.wrapping_add(1);
        }
        if (self.u32(data::buttonsRepeated) & 256) != 0 {
            page = page.wrapping_sub(1);
        } else if (self.u32(data::buttonsRepeated) & 512) != 0 {
            page = page.wrapping_add(1);
        }
        match self.i32(ranking + field::Ranking_step) {
            0 => {
                self.put_i32(ranking + field::Ranking_loaded, 0);
                self.loadTextureGroup(
                    data::rankingTextures,
                    0x3d14ec,
                    ranking + field::Ranking_loaded,
                );
                self.put_i32(
                    ranking + field::Ranking_step,
                    self.i32(ranking + field::Ranking_step).wrapping_add(1),
                );
            }
            1 => {
                if self.i32(ranking + field::Ranking_loaded) != 0 {
                    self.put_i32(
                        ranking + field::Ranking_step,
                        self.i32(ranking + field::Ranking_step).wrapping_add(1),
                    );
                }
            }
            2 => {
                self.put_i32(ranking + field::Ranking_portraitLoaded, 0);
                self.put_i32(
                    ranking + field::Ranking_character,
                    self.i8(((((profile + field::SaveProfile_records)
                        + self.i32(ranking + field::Ranking_mission) * 360)
                        + field::MissionRecords_scores)
                        + 0)
                        + field::MissionRecord_character) as i32,
                );
                self.put_i32(
                    ranking + field::Ranking_portrait,
                    self.i32(ranking + field::Ranking_character),
                );
                self.loadTexture(
                    177,
                    0x37dd1c,
                    self.i32(
                        (data::rankingPortraits
                            + self.i32(ranking + field::Ranking_character) * 16)
                            + field::TextureEntry_offset,
                    ),
                    self.i32(
                        (data::rankingPortraits
                            + self.i32(ranking + field::Ranking_character) * 16)
                            + field::TextureEntry_size,
                    ),
                    0,
                    ranking + field::Ranking_portraitLoaded,
                );
                self.put_i32(
                    ranking + field::Ranking_step,
                    self.i32(ranking + field::Ranking_step).wrapping_add(1),
                );
            }
            3 => {
                if self.i32(ranking + field::Ranking_loaded) != 0 {
                    self.put_i32(ranking + field::Ranking_step, 100);
                }
            }
            100 => {
                {
                    let place = data::gameFlags;
                    self.put_u32(place, self.u32(place) & ((!(0x1000000 | 0x800000)) as u32));
                };
                self.requestFade(5, 0x20000000);
                self.put_i32(
                    ranking + field::Ranking_step,
                    self.i32(ranking + field::Ranking_step).wrapping_add(1),
                );
                self.startMusic(0x3330d4, 0);
            }
            101 => {
                if self.fadeFinished() != 0 {
                    self.put_i32(ranking + field::Ranking_step, 200);
                }
            }
            200 => {
                if (self.u32(data::buttonsPressed) & 0x4000) != 0 {
                    self.put_i32(ranking + field::Ranking_step, 900);
                    self.playSound(84, 4095, 4095);
                } else if vertical != 0 {
                    if self.i32(ranking + field::Ranking_column) == 0 {
                        self.put_i32(
                            ranking + field::Ranking_byTime,
                            if (self.i32(ranking + field::Ranking_byTime) + vertical) < 0 {
                                1
                            } else if (self.i32(ranking + field::Ranking_byTime) + vertical) > 1 {
                                0
                            } else {
                                self.i32(ranking + field::Ranking_byTime) + vertical
                            },
                        );
                    } else if self.i32(ranking + field::Ranking_column) == 1 {
                        if self.i8(profile + field::SaveProfile_storyComplete) != 0 {
                            self.put_i32(
                                ranking + field::Ranking_story,
                                if (self.i32(ranking + field::Ranking_story) + vertical) < 0 {
                                    5
                                } else if (self.i32(ranking + field::Ranking_story) + vertical) > 5
                                {
                                    0
                                } else {
                                    self.i32(ranking + field::Ranking_story) + vertical
                                },
                            );
                        } else if (((((self
                            .i8((data::profileData + field::SaveProfile_progress) + 0)
                            as i32)
                            + (self.i8((data::profileData + field::SaveProfile_progress) + 1)
                                as i32))
                            + (self.i8((data::profileData + field::SaveProfile_progress) + 2)
                                as i32))
                            + (self.i8((data::profileData + field::SaveProfile_progress) + 3)
                                as i32))
                            + (self.i8((data::profileData + field::SaveProfile_progress) + 4)
                                as i32))
                            >= 32
                        {
                            self.put_i32(
                                ranking + field::Ranking_story,
                                if (self.i32(ranking + field::Ranking_story) + vertical) < 0 {
                                    4
                                } else if (self.i32(ranking + field::Ranking_story) + vertical) > 4
                                {
                                    0
                                } else {
                                    self.i32(ranking + field::Ranking_story) + vertical
                                },
                            );
                        } else {
                            self.put_i32(
                                ranking + field::Ranking_story,
                                if (self.i32(ranking + field::Ranking_story) + vertical) < 0 {
                                    3
                                } else if (self.i32(ranking + field::Ranking_story) + vertical) > 3
                                {
                                    0
                                } else {
                                    self.i32(ranking + field::Ranking_story) + vertical
                                },
                            );
                        }
                        self.put_i32(ranking + field::Ranking_stage, 0);
                    } else {
                        match self.i32(ranking + field::Ranking_story) {
                            0 => {
                                self.put_i32(
                                    ranking + field::Ranking_stage,
                                    if (self.i32(ranking + field::Ranking_stage) + vertical) < 0 {
                                        if 0 > ((self
                                            .i8((profile + field::SaveProfile_progress) + 0)
                                            as i32)
                                            - 1)
                                        {
                                            0
                                        } else {
                                            (self.i8((profile + field::SaveProfile_progress) + 0)
                                                as i32)
                                                - 1
                                        }
                                    } else if (self.i32(ranking + field::Ranking_stage) + vertical)
                                        > (if 0
                                            > ((self.i8((profile + field::SaveProfile_progress) + 0)
                                                as i32)
                                                - 1)
                                        {
                                            0
                                        } else {
                                            (self.i8((profile + field::SaveProfile_progress) + 0)
                                                as i32)
                                                - 1
                                        })
                                    {
                                        0
                                    } else {
                                        self.i32(ranking + field::Ranking_stage) + vertical
                                    },
                                );
                            }
                            1 => {
                                self.put_i32(
                                    ranking + field::Ranking_stage,
                                    if (self.i32(ranking + field::Ranking_stage) + vertical) < 0 {
                                        if 0 > ((self
                                            .i8((profile + field::SaveProfile_progress) + 1)
                                            as i32)
                                            - 1)
                                        {
                                            0
                                        } else {
                                            (self.i8((profile + field::SaveProfile_progress) + 1)
                                                as i32)
                                                - 1
                                        }
                                    } else if (self.i32(ranking + field::Ranking_stage) + vertical)
                                        > (if 0
                                            > ((self.i8((profile + field::SaveProfile_progress) + 1)
                                                as i32)
                                                - 1)
                                        {
                                            0
                                        } else {
                                            (self.i8((profile + field::SaveProfile_progress) + 1)
                                                as i32)
                                                - 1
                                        })
                                    {
                                        0
                                    } else {
                                        self.i32(ranking + field::Ranking_stage) + vertical
                                    },
                                );
                            }
                            2 => {
                                self.put_i32(
                                    ranking + field::Ranking_stage,
                                    if (self.i32(ranking + field::Ranking_stage) + vertical) < 0 {
                                        if 0 > ((self
                                            .i8((profile + field::SaveProfile_progress) + 2)
                                            as i32)
                                            - 1)
                                        {
                                            0
                                        } else {
                                            (self.i8((profile + field::SaveProfile_progress) + 2)
                                                as i32)
                                                - 1
                                        }
                                    } else if (self.i32(ranking + field::Ranking_stage) + vertical)
                                        > (if 0
                                            > ((self.i8((profile + field::SaveProfile_progress) + 2)
                                                as i32)
                                                - 1)
                                        {
                                            0
                                        } else {
                                            (self.i8((profile + field::SaveProfile_progress) + 2)
                                                as i32)
                                                - 1
                                        })
                                    {
                                        0
                                    } else {
                                        self.i32(ranking + field::Ranking_stage) + vertical
                                    },
                                );
                            }
                            3 => {
                                self.put_i32(
                                    ranking + field::Ranking_stage,
                                    if (self.i32(ranking + field::Ranking_stage) + vertical) < 0 {
                                        if 0 > ((self
                                            .i8((profile + field::SaveProfile_progress) + 3)
                                            as i32)
                                            - 1)
                                        {
                                            0
                                        } else {
                                            (self.i8((profile + field::SaveProfile_progress) + 3)
                                                as i32)
                                                - 1
                                        }
                                    } else if (self.i32(ranking + field::Ranking_stage) + vertical)
                                        > (if 0
                                            > ((self.i8((profile + field::SaveProfile_progress) + 3)
                                                as i32)
                                                - 1)
                                        {
                                            0
                                        } else {
                                            (self.i8((profile + field::SaveProfile_progress) + 3)
                                                as i32)
                                                - 1
                                        })
                                    {
                                        0
                                    } else {
                                        self.i32(ranking + field::Ranking_stage) + vertical
                                    },
                                );
                            }
                            4 => {
                                self.put_i32(
                                    ranking + field::Ranking_stage,
                                    if (self.i32(ranking + field::Ranking_stage) + vertical) < 0 {
                                        if 0 > ((self
                                            .i8((profile + field::SaveProfile_progress) + 4)
                                            as i32)
                                            - 1)
                                        {
                                            0
                                        } else {
                                            (self.i8((profile + field::SaveProfile_progress) + 4)
                                                as i32)
                                                - 1
                                        }
                                    } else if (self.i32(ranking + field::Ranking_stage) + vertical)
                                        > (if 0
                                            > ((self.i8((profile + field::SaveProfile_progress) + 4)
                                                as i32)
                                                - 1)
                                        {
                                            0
                                        } else {
                                            (self.i8((profile + field::SaveProfile_progress) + 4)
                                                as i32)
                                                - 1
                                        })
                                    {
                                        0
                                    } else {
                                        self.i32(ranking + field::Ranking_stage) + vertical
                                    },
                                );
                            }
                            5 => {
                                self.put_i32(
                                    ranking + field::Ranking_stage,
                                    if (self.i32(ranking + field::Ranking_stage) + vertical) < 0 {
                                        self.i8((profile + field::SaveProfile_bonusClear) + 0)
                                            as i32
                                    } else if (self.i32(ranking + field::Ranking_stage) + vertical)
                                        > (self.i8((profile + field::SaveProfile_bonusClear) + 0)
                                            as i32)
                                    {
                                        0
                                    } else {
                                        self.i32(ranking + field::Ranking_stage) + vertical
                                    },
                                );
                            }
                            _ => {}
                        }
                    }
                    self.selectRankingMission(ranking);
                    self.playSound(21, 4095, 4095);
                } else if (horizontal != 0) && (self.i32(ranking + field::Ranking_browse) == 1) {
                    self.put_i32(
                        ranking + field::Ranking_column,
                        if (self.i32(ranking + field::Ranking_column) + horizontal) < 0 {
                            0
                        } else if (self.i32(ranking + field::Ranking_column) + horizontal) > 2 {
                            2
                        } else {
                            self.i32(ranking + field::Ranking_column) + horizontal
                        },
                    );
                    self.put_i32(ranking + field::Ranking_flash, 2);
                    self.playSound(21, 4095, 4095);
                } else if page != 0 {
                    self.put_i32(
                        ranking + field::Ranking_page,
                        if (self.i32(ranking + field::Ranking_page) + page) < 0 {
                            2
                        } else if (self.i32(ranking + field::Ranking_page) + page) > 2 {
                            0
                        } else {
                            self.i32(ranking + field::Ranking_page) + page
                        },
                    );
                    self.playSound(23, 4095, 4095);
                }
                if !(self.i32(ranking + field::Ranking_byTime) != 0) {
                    self.put_i32(
                        ranking + field::Ranking_character,
                        self.i8(((((profile + field::SaveProfile_records)
                            + self.i32(ranking + field::Ranking_mission) * 360)
                            + field::MissionRecords_scores)
                            + 0)
                            + field::MissionRecord_character) as i32,
                    );
                } else {
                    self.put_i32(
                        ranking + field::Ranking_character,
                        self.i8(((((profile + field::SaveProfile_records)
                            + self.i32(ranking + field::Ranking_mission) * 360)
                            + field::MissionRecords_times)
                            + 0)
                            + field::MissionRecord_character) as i32,
                    );
                }
                if (self.i32(ranking + field::Ranking_portrait)
                    != self.i32(ranking + field::Ranking_character))
                    && (self.i32(ranking + field::Ranking_portraitLoaded) != 0)
                {
                    self.put_i32(
                        ranking + field::Ranking_portrait,
                        self.i32(ranking + field::Ranking_character),
                    );
                    self.freeTexture(177);
                    self.put_i32(ranking + field::Ranking_portraitLoaded, 0);
                    self.loadTexture(
                        177,
                        0x37dd1c,
                        self.i32(
                            (data::rankingPortraits
                                + self.i32(ranking + field::Ranking_character) * 16)
                                + field::TextureEntry_offset,
                        ),
                        self.i32(
                            (data::rankingPortraits
                                + self.i32(ranking + field::Ranking_character) * 16)
                                + field::TextureEntry_size,
                        ),
                        0,
                        ranking + field::Ranking_portraitLoaded,
                    );
                }
            }
            900 => {
                self.requestFade(5, 0x40000000);
                self.put_i32(
                    ranking + field::Ranking_step,
                    self.i32(ranking + field::Ranking_step).wrapping_add(1),
                );
                self.stopMusic(1);
            }
            901 => {
                if self.fadeFinished() != 0 {
                    self.put_i32(ranking + field::Ranking_step, 999);
                }
            }
            999 => {
                self.freeTextureGroup(data::rankingTextures);
                self.freeTexture(177);
                self.put_i32(self.i32(ranking + field::Ranking_parent), 1);
                self.endTask(task);
            }
            _ => {}
        }
        self.drawRanking(ranking);
    }
}
