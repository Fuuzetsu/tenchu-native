use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn resetMissionStats(&self) {
        let mut approach: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < 2 {
            self.put_i32(
                (data::missionStats + i * 80) + field::MissionStats_elapsed,
                0,
            );
            self.put_i32(
                (data::missionStats + i * 80) + field::MissionStats_alertTime,
                0,
            );
            self.put_i32(
                (data::missionStats + i * 80) + field::MissionStats_alertStart,
                0,
            );
            self.put_i16(
                (data::missionStats + i * 80) + field::MissionStats_reserved0C,
                0,
            );
            self.put_i16(
                (data::missionStats + i * 80) + field::MissionStats_enemies,
                0,
            );
            self.put_i16(
                (data::missionStats + i * 80) + field::MissionStats_civilians,
                0,
            );
            self.put_i16(
                (data::missionStats + i * 80) + field::MissionStats_stealthKills,
                0,
            );
            self.put_i16(
                (data::missionStats + i * 80) + field::MissionStats_normalKills,
                0,
            );
            self.put_i16(
                (data::missionStats + i * 80) + field::MissionStats_detections,
                0,
            );
            self.put_i16(
                (data::missionStats + i * 80) + field::MissionStats_civilianKills,
                0,
            );
            self.put_i16(
                (data::missionStats + i * 80) + field::MissionStats_otherEnemyDeaths,
                0,
            );
            self.put_i16(
                (data::missionStats + i * 80) + field::MissionStats_otherCivilianDeaths,
                0,
            );
            self.put_i16(
                (data::missionStats + i * 80) + field::MissionStats_retries,
                0,
            );
            self.put_i16(
                (data::missionStats + i * 80) + field::MissionStats_alertPenalty,
                0,
            );
            self.put_i16(
                (data::missionStats + i * 80) + field::MissionStats_extraPoints,
                0,
            );
            self.put_i16(
                (data::missionStats + i * 80) + field::MissionStats_bonusPoints,
                0,
            );
            self.put_i8(
                (data::missionStats + i * 80) + field::MissionStats_undamaged,
                1,
            );
            self.put_i8((data::missionStats + i * 80) + field::MissionStats_hits, 0);
            self.put_i8(
                (data::missionStats + i * 80) + field::MissionStats_undetected,
                1,
            );
            self.put_i8(
                (data::missionStats + i * 80) + field::MissionStats_untouched,
                1,
            );
            self.put_i8(
                (data::missionStats + i * 80) + field::MissionStats_noItems,
                1,
            );
            self.put_i8(
                (data::missionStats + i * 80) + field::MissionStats_allStealth,
                0,
            );
            self.put_i8(
                (data::missionStats + i * 80) + field::MissionStats_allNormal,
                0,
            );
            self.put_i8(
                (data::missionStats + i * 80) + field::MissionStats_specialBonus,
                0,
            );
            self.put_i8(
                (data::missionStats + i * 80) + field::MissionStats_markedKills,
                0,
            );
            self.put_i8(
                (data::missionStats + i * 80) + field::MissionStats_inAlert,
                0,
            );
            self.put_i8(
                (data::missionStats + i * 80) + field::MissionStats_reserved48,
                0,
            );
            self.put_i16(
                (data::missionStats + i * 80) + field::MissionStats_reserved4A,
                0,
            );
            self.put_i16(
                (data::missionStats + i * 80) + field::MissionStats_reserved4C,
                16,
            );
            self.put_u8(
                (data::missionStats + i * 80) + field::MissionStats_reserved4E,
                255,
            );
            self.put_i8(
                (data::missionStats + i * 80) + field::MissionStats_alertFlags,
                0,
            );
            approach = 0;
            'cycle2: while approach < 12 {
                self.put_i16(
                    ((data::missionStats + i * 80) + field::MissionStats_killsByApproach)
                        + approach * 2,
                    0,
                );
                approach = approach.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn countEnemy(&self) {
        let mut i: i32 = 0;
        'cycle1: while i < 2 {
            {
                let place = (data::missionStats + i * 80) + field::MissionStats_enemies;
                self.put_i16(place, self.i16(place).wrapping_add(1));
            };
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn countCivilian(&self) {
        let mut i: i32 = 0;
        'cycle1: while i < 2 {
            {
                let place = (data::missionStats + i * 80) + field::MissionStats_civilians;
                self.put_i16(place, self.i16(place).wrapping_add(1));
            };
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn recordMarkedKill(&self, slot: i32) {
        let mut i: i32 = 0;
        if (self.i8(data::currentStage + field::MissionStage_gameMode) as i32) == 2 {
            i = 0;
            'cycle1: while i < 2 {
                {
                    let place = (data::missionStats + i * 80) + field::MissionStats_markedKills;
                    self.put_i8(place, self.i8(place).wrapping_add(1));
                };
                i = i.wrapping_add(1);
            }
        } else {
            {
                let place = (data::missionStats + slot * 80) + field::MissionStats_markedKills;
                self.put_i8(place, self.i8(place).wrapping_add(1));
            };
        }
    }
    pub(crate) fn addBonusPoints(&self, slot: i32, points: i32) {
        {
            let place = (data::missionStats + slot * 80) + field::MissionStats_bonusPoints;
            self.put_i16(
                place,
                ((self.i16(place) as i32) + ((points as i16) as i32)) as i16,
            );
        };
    }
    pub(crate) fn recordStealthKill(&self, slot: i32, approach: i32) {
        let mut i: i32 = 0;
        let mut total: i32 = 0;
        if (self.i8(data::currentStage + field::MissionStage_gameMode) as i32) == 2 {
            total = 0;
            self.put_i8(
                (data::missionStats + slot * 80) + field::MissionStats_untouched,
                0,
            );
            {
                let place = (data::missionStats + slot * 80) + field::MissionStats_stealthKills;
                self.put_i16(place, self.i16(place).wrapping_add(1));
            };
            {
                let place = ((data::missionStats + slot * 80)
                    + field::MissionStats_killsByApproach)
                    + approach * 2;
                self.put_i16(place, self.i16(place).wrapping_add(1));
            };
            i = 0;
            'cycle1: while i < 2 {
                total = total
                    + (self.i16((data::missionStats + i * 80) + field::MissionStats_stealthKills)
                        as i32);
                i = i.wrapping_add(1);
            }
            i = 0;
            'cycle2: while i < 2 {
                if (total
                    + (self
                        .i16((data::missionStats + i * 80) + field::MissionStats_otherEnemyDeaths)
                        as i32))
                    == (self.i16((data::missionStats + i * 80) + field::MissionStats_enemies)
                        as i32)
                {
                    self.put_i8(
                        (data::missionStats + i * 80) + field::MissionStats_allStealth,
                        1,
                    );
                }
                i = i.wrapping_add(1);
            }
        } else {
            self.put_i8(
                (data::missionStats + slot * 80) + field::MissionStats_untouched,
                0,
            );
            {
                let place = (data::missionStats + slot * 80) + field::MissionStats_stealthKills;
                self.put_i16(place, self.i16(place).wrapping_add(1));
            };
            {
                let place = ((data::missionStats + slot * 80)
                    + field::MissionStats_killsByApproach)
                    + approach * 2;
                self.put_i16(place, self.i16(place).wrapping_add(1));
            };
            if ((self.i16((data::missionStats + slot * 80) + field::MissionStats_stealthKills)
                as i32)
                + (self.i16((data::missionStats + slot * 80) + field::MissionStats_otherEnemyDeaths)
                    as i32))
                == (self.i16((data::missionStats + slot * 80) + field::MissionStats_enemies) as i32)
            {
                self.put_i8(
                    (data::missionStats + slot * 80) + field::MissionStats_allStealth,
                    1,
                );
            }
        }
    }
    pub(crate) fn recordNormalKill(&self, slot: i32) {
        let mut total: i32 = 0;
        let mut i: i32 = 0;
        if (self.i8(data::currentStage + field::MissionStage_gameMode) as i32) == 2 {
            total = 0;
            self.put_i8(
                (data::missionStats + slot * 80) + field::MissionStats_untouched,
                0,
            );
            {
                let place = (data::missionStats + slot * 80) + field::MissionStats_normalKills;
                self.put_i16(place, self.i16(place).wrapping_add(1));
            };
            i = 0;
            'cycle1: while i < 2 {
                total = total
                    + (self.i16((data::missionStats + i * 80) + field::MissionStats_normalKills)
                        as i32);
                i = i.wrapping_add(1);
            }
            i = 0;
            'cycle2: while i < 2 {
                if total
                    == (self.i16((data::missionStats + i * 80) + field::MissionStats_enemies)
                        as i32)
                {
                    self.put_i8(
                        (data::missionStats + i * 80) + field::MissionStats_allNormal,
                        1,
                    );
                }
                i = i.wrapping_add(1);
            }
        } else {
            self.put_i8(
                (data::missionStats + slot * 80) + field::MissionStats_untouched,
                0,
            );
            {
                let place = (data::missionStats + slot * 80) + field::MissionStats_normalKills;
                self.put_i16(place, self.i16(place).wrapping_add(1));
            };
            if (self.i16((data::missionStats + slot * 80) + field::MissionStats_normalKills) as i32)
                == (self.i16((data::missionStats + slot * 80) + field::MissionStats_enemies) as i32)
            {
                self.put_i8(
                    (data::missionStats + slot * 80) + field::MissionStats_allNormal,
                    1,
                );
            }
        }
    }
    pub(crate) fn recordOtherEnemyDeath(&self) {
        let mut i: i32 = 0;
        'cycle1: while i < 2 {
            {
                let place = (data::missionStats + i * 80) + field::MissionStats_otherEnemyDeaths;
                self.put_i16(place, self.i16(place).wrapping_add(1));
            };
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn recordCivilianKill(&self, slot: i32) {
        let mut i: i32 = 0;
        if (self.i8(data::currentStage + field::MissionStage_gameMode) as i32) == 2 {
            i = 0;
            'cycle1: while i < 2 {
                self.put_i8(
                    (data::missionStats + i * 80) + field::MissionStats_untouched,
                    0,
                );
                {
                    let place = (data::missionStats + i * 80) + field::MissionStats_civilianKills;
                    self.put_i16(place, self.i16(place).wrapping_add(1));
                };
                i = i.wrapping_add(1);
            }
        } else {
            self.put_i8(
                (data::missionStats + slot * 80) + field::MissionStats_untouched,
                0,
            );
            {
                let place = (data::missionStats + slot * 80) + field::MissionStats_civilianKills;
                self.put_i16(place, self.i16(place).wrapping_add(1));
            };
        }
    }
    pub(crate) fn recordOtherCivilianDeath(&self) {
        let mut i: i32 = 0;
        'cycle1: while i < 2 {
            {
                let place = (data::missionStats + i * 80) + field::MissionStats_otherCivilianDeaths;
                self.put_i16(place, self.i16(place).wrapping_add(1));
            };
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn recordRetry(&self, slot: i32) {
        let mut i: i32 = 0;
        if (self.i8(data::currentStage + field::MissionStage_gameMode) as i32) == 2 {
            i = 0;
            'cycle1: while i < 2 {
                {
                    let place = (data::missionStats + i * 80) + field::MissionStats_retries;
                    self.put_i16(place, self.i16(place).wrapping_add(1));
                };
                i = i.wrapping_add(1);
            }
        } else {
            {
                let place = (data::missionStats + slot * 80) + field::MissionStats_retries;
                self.put_i16(place, self.i16(place).wrapping_add(1));
            };
        }
    }
    pub(crate) fn recordItemUse(&self, slot: i32) {
        let mut i: i32 = 0;
        if (self.i8(data::currentStage + field::MissionStage_gameMode) as i32) == 2 {
            i = 0;
            'cycle1: while i < 2 {
                self.put_i8(
                    (data::missionStats + i * 80) + field::MissionStats_noItems,
                    0,
                );
                i = i.wrapping_add(1);
            }
        } else {
            self.put_i8(
                (data::missionStats + slot * 80) + field::MissionStats_noItems,
                0,
            );
        }
    }
    pub(crate) fn recordDamageTaken(&self, slot: i32) {
        let mut i: i32 = 0;
        if (self.i8(data::currentStage + field::MissionStage_gameMode) as i32) == 2 {
            i = 0;
            'cycle1: while i < 2 {
                self.put_i8(
                    (data::missionStats + i * 80) + field::MissionStats_undamaged,
                    0,
                );
                i = i.wrapping_add(1);
            }
        } else {
            self.put_i8(
                (data::missionStats + slot * 80) + field::MissionStats_undamaged,
                0,
            );
        }
    }
    pub(crate) fn recordHit(&self, slot: i32) {
        let mut i: i32 = 0;
        if (self.i8(data::currentStage + field::MissionStage_gameMode) as i32) == 2 {
            i = 0;
            'cycle1: while i < 2 {
                {
                    let place = (data::missionStats + i * 80) + field::MissionStats_hits;
                    self.put_i8(place, self.i8(place).wrapping_add(1));
                };
                i = i.wrapping_add(1);
            }
        } else {
            {
                let place = (data::missionStats + slot * 80) + field::MissionStats_hits;
                self.put_i8(place, self.i8(place).wrapping_add(1));
            };
        }
    }
    pub(crate) fn clearAlertFlags(&self) {
        let mut i: i32 = 0;
        'cycle1: while i < 2 {
            if (self.i8((data::missionStats + i * 80) + field::MissionStats_alertFlags) as i32) != 1
            {
                self.put_i8(
                    (data::missionStats + i * 80) + field::MissionStats_alertFlags,
                    0,
                );
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn setAlertFlags(&self, mut slot: i32, flags: u32) {
        let mut i: i32 = 0;
        if slot < 0 {
            slot = 0;
        }
        if (self.i8(data::currentStage + field::MissionStage_gameMode) as i32) == 2 {
            i = 0;
            'cycle1: while i < 2 {
                if (flags & 2) != 0 {
                    {
                        let place = (data::missionStats + i * 80) + field::MissionStats_alertFlags;
                        self.put_i8(place, ((self.i8(place) as i32) | 1) as i8);
                    };
                } else {
                    {
                        let place = (data::missionStats + i * 80) + field::MissionStats_alertFlags;
                        self.put_i8(place, ((self.i8(place) as i32) | 2) as i8);
                    };
                }
                i = i.wrapping_add(1);
            }
        } else if (flags & 2) != 0 {
            {
                let place = (data::missionStats + slot * 80) + field::MissionStats_alertFlags;
                self.put_i8(place, ((self.i8(place) as i32) | 1) as i8);
            };
        } else {
            {
                let place = (data::missionStats + slot * 80) + field::MissionStats_alertFlags;
                self.put_i8(place, ((self.i8(place) as i32) | 2) as i8);
            };
        }
    }
    pub(crate) fn recordDetection(&self, mut slot: i32) {
        let mut i: i32 = 0;
        if slot < 0 {
            slot = 0;
        }
        if (self.i8(data::currentStage + field::MissionStage_gameMode) as i32) == 2 {
            i = 0;
            'cycle1: while i < 2 {
                {
                    let place = (data::missionStats + i * 80) + field::MissionStats_detections;
                    self.put_i16(place, self.i16(place).wrapping_add(1));
                };
                self.put_i8(
                    (data::missionStats + i * 80) + field::MissionStats_undetected,
                    0,
                );
                self.put_i8(
                    (data::missionStats + i * 80) + field::MissionStats_untouched,
                    0,
                );
                i = i.wrapping_add(1);
            }
        } else {
            {
                let place = (data::missionStats + slot * 80) + field::MissionStats_detections;
                self.put_i16(place, self.i16(place).wrapping_add(1));
            };
            self.put_i8(
                (data::missionStats + slot * 80) + field::MissionStats_undetected,
                0,
            );
            self.put_i8(
                (data::missionStats + slot * 80) + field::MissionStats_untouched,
                0,
            );
        }
    }
    pub(crate) fn beginAlert(&self, mut slot: i32) {
        if slot < 0 {
            slot = 0;
        }
        if (self.i8((data::missionStats + slot * 80) + field::MissionStats_alertFlags) as i32) == 1
        {
            if self.i8((data::missionStats + slot * 80) + field::MissionStats_inAlert) != 0 {
                self.endAlert(slot);
            }
            return;
        }
        if (self.i8((data::missionStats + slot * 80) + field::MissionStats_inAlert) as i32) == 0 {
            self.put_i32(
                (data::missionStats + slot * 80) + field::MissionStats_alertStart,
                self.i32(data::missionTime),
            );
            self.put_i8(
                (data::missionStats + slot * 80) + field::MissionStats_inAlert,
                1,
            );
        }
        self.put_i8(
            (data::missionStats + slot * 80) + field::MissionStats_undetected,
            0,
        );
        self.put_i8(
            (data::missionStats + slot * 80) + field::MissionStats_untouched,
            0,
        );
    }
    pub(crate) fn endAlert(&self, mut slot: i32) {
        let mut excess: i32 = 0;
        if slot < 0 {
            slot = 0;
        }
        self.put_i8(
            (data::missionStats + slot * 80) + field::MissionStats_alertFlags,
            0,
        );
        if self.i8((data::missionStats + slot * 80) + field::MissionStats_inAlert) != 0 {
            {
                let place = (data::missionStats + slot * 80) + field::MissionStats_alertTime;
                self.put_i32(
                    place,
                    self.i32(place)
                        + (self.i32(data::missionTime)
                            - self.i32(
                                (data::missionStats + slot * 80) + field::MissionStats_alertStart,
                            )),
                );
            };
            self.put_i8(
                (data::missionStats + slot * 80) + field::MissionStats_inAlert,
                0,
            );
            excess =
                self.i32((data::missionStats + slot * 80) + field::MissionStats_alertTime) - 150;
            if excess < 0 {
                excess = 0;
            }
            self.put_i16(
                (data::missionStats + slot * 80) + field::MissionStats_alertPenalty,
                (excess / 10) as i16,
            );
        }
    }
    pub(crate) fn finishMissionStats(&self) {
        let mut i: i32 = 0;
        'cycle1: while i < 2 {
            self.put_i32(
                (data::missionStats + i * 80) + field::MissionStats_elapsed,
                self.i32(data::missionTime),
            );
            self.endAlert(i);
            i = i.wrapping_add(1);
        }
    }
}
