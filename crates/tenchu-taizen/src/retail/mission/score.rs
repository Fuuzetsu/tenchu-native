use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn getMissionRank(&self, slot: i32, calculate: i32) -> i32 {
        let mut rank: i32 = 0;
        let mut total: i32 = 0;
        if calculate != 0 {
            self.calculateMissionScore(slot);
        }
        total = self.i16((data::missionScores + slot * 80) + field::MissionScore_total) as i32;
        if total > 299 {
            rank = 0;
        } else if total > 199 {
            rank = 1;
        } else if total > 99 {
            rank = 2;
        } else if total >= 1 {
            rank = 3;
        } else {
            rank = 4
        }
        rank
    }
    pub(crate) fn calculateMissionScore(&self, slot: i32) {
        let mut time: i32 =
            self.i32((data::missionStats + slot * 80) + field::MissionStats_elapsed);
        self.put_i16(
            ((data::missionScores + slot * 80) + field::MissionScore_elapsed)
                + field::ResultTime_minutes,
            ((time / 10) / 60) as i16,
        );
        if (self.i16(
            ((data::missionScores + slot * 80) + field::MissionScore_elapsed)
                + field::ResultTime_minutes,
        ) as i32)
            > 59
        {
            self.put_i16(
                ((data::missionScores + slot * 80) + field::MissionScore_elapsed)
                    + field::ResultTime_minutes,
                59,
            );
            self.put_i16(
                ((data::missionScores + slot * 80) + field::MissionScore_elapsed)
                    + field::ResultTime_seconds,
                59,
            );
            self.put_i16(
                ((data::missionScores + slot * 80) + field::MissionScore_elapsed)
                    + field::ResultTime_tenths,
                9,
            );
        } else {
            self.put_i16(
                ((data::missionScores + slot * 80) + field::MissionScore_elapsed)
                    + field::ResultTime_seconds,
                ((time / 10) % 60) as i16,
            );
            self.put_i16(
                ((data::missionScores + slot * 80) + field::MissionScore_elapsed)
                    + field::ResultTime_tenths,
                (time % 10) as i16,
            );
        }
        self.put_i16(
            (data::missionScores + slot * 80) + field::MissionScore_stealthKills,
            self.i16((data::missionStats + slot * 80) + field::MissionStats_stealthKills),
        );
        self.put_i16(
            (data::missionScores + slot * 80) + field::MissionScore_extraKills,
            ((self
                .i16(((data::missionStats + slot * 80) + field::MissionStats_killsByApproach) + 20)
                as i32)
                + (self.i16(
                    ((data::missionStats + slot * 80) + field::MissionStats_killsByApproach) + 22,
                ) as i32)) as i16,
        );
        self.put_i16(
            (data::missionScores + slot * 80) + field::MissionScore_stealthPoints,
            (((self.i16((data::missionStats + slot * 80) + field::MissionStats_stealthKills)
                as i32)
                * 20)
                + (((self.i16((data::missionScores + slot * 80) + field::MissionScore_extraKills)
                    as i32)
                    * 20) as i32)
                    .wrapping_shr(1)) as i16,
        );
        self.put_i16(
            (data::missionScores + slot * 80) + field::MissionScore_normalKills,
            self.i16((data::missionStats + slot * 80) + field::MissionStats_normalKills),
        );
        self.put_i16(
            (data::missionScores + slot * 80) + field::MissionScore_normalPoints,
            ((self.i16((data::missionStats + slot * 80) + field::MissionStats_normalKills) as i32)
                * 5) as i16,
        );
        self.put_i16(
            (data::missionScores + slot * 80) + field::MissionScore_detections,
            self.i16((data::missionStats + slot * 80) + field::MissionStats_detections),
        );
        self.put_i16(
            (data::missionScores + slot * 80) + field::MissionScore_detectionPoints,
            ((self.i16((data::missionStats + slot * 80) + field::MissionStats_detections) as i32)
                * -25) as i16,
        );
        if (self.i16((data::missionScores + slot * 80) + field::MissionScore_detectionPoints)
            as i32)
            < -300
        {
            self.put_i16(
                (data::missionScores + slot * 80) + field::MissionScore_detectionPoints,
                -300,
            );
        }
        self.put_i16(
            (data::missionScores + slot * 80) + field::MissionScore_civilianKills,
            self.i16((data::missionStats + slot * 80) + field::MissionStats_civilianKills),
        );
        self.put_i16(
            (data::missionScores + slot * 80) + field::MissionScore_civilianPoints,
            ((self.i16((data::missionStats + slot * 80) + field::MissionStats_civilianKills)
                as i32)
                * -50) as i16,
        );
        self.put_i16(
            (data::missionScores + slot * 80) + field::MissionScore_enemies,
            self.i16((data::missionStats + slot * 80) + field::MissionStats_enemies),
        );
        self.put_i16(
            (data::missionScores + slot * 80) + field::MissionScore_deadEnemies,
            (((self.i16((data::missionScores + slot * 80) + field::MissionScore_stealthKills)
                as i32)
                + (self.i16((data::missionScores + slot * 80) + field::MissionScore_normalKills)
                    as i32))
                + (self.i16((data::missionStats + slot * 80) + field::MissionStats_otherEnemyDeaths)
                    as i32)) as i16,
        );
        self.put_i16(
            (data::missionScores + slot * 80) + field::MissionScore_civilians,
            self.i16((data::missionStats + slot * 80) + field::MissionStats_civilians),
        );
        self.put_i16(
            (data::missionScores + slot * 80) + field::MissionScore_deadCivilians,
            ((self.i16((data::missionScores + slot * 80) + field::MissionScore_civilianKills)
                as i32)
                + (self
                    .i16((data::missionStats + slot * 80) + field::MissionStats_otherCivilianDeaths)
                    as i32)) as i16,
        );
        time = self.i32((data::missionStats + slot * 80) + field::MissionStats_alertTime);
        self.put_i16(
            ((data::missionScores + slot * 80) + field::MissionScore_alert)
                + field::ResultTime_minutes,
            ((time / 10) / 60) as i16,
        );
        if (self.i16(
            ((data::missionScores + slot * 80) + field::MissionScore_alert)
                + field::ResultTime_minutes,
        ) as i32)
            > 59
        {
            self.put_i16(
                ((data::missionScores + slot * 80) + field::MissionScore_alert)
                    + field::ResultTime_minutes,
                59,
            );
            self.put_i16(
                ((data::missionScores + slot * 80) + field::MissionScore_alert)
                    + field::ResultTime_seconds,
                59,
            );
            self.put_i16(
                ((data::missionScores + slot * 80) + field::MissionScore_alert)
                    + field::ResultTime_tenths,
                9,
            );
        } else {
            self.put_i16(
                ((data::missionScores + slot * 80) + field::MissionScore_alert)
                    + field::ResultTime_seconds,
                ((time / 10) % 60) as i16,
            );
            self.put_i16(
                ((data::missionScores + slot * 80) + field::MissionScore_alert)
                    + field::ResultTime_tenths,
                (time % 10) as i16,
            );
        }
        self.put_i16(
            (data::missionScores + slot * 80) + field::MissionScore_approachPoints,
            ((((((((self
                .i16(((data::missionStats + slot * 80) + field::MissionStats_killsByApproach) + 16)
                as i32)
                + (self.i16(
                    ((data::missionStats + slot * 80) + field::MissionStats_killsByApproach) + 12,
                ) as i32))
                * 3)
                + ((((((((self.i16(
                    ((data::missionStats + slot * 80) + field::MissionStats_killsByApproach) + 22,
                ) as i32)
                    + (self.i16(
                        ((data::missionStats + slot * 80) + field::MissionStats_killsByApproach)
                            + 20,
                    ) as i32))
                    - -(self.i16(
                        ((data::missionStats + slot * 80) + field::MissionStats_killsByApproach)
                            + 10,
                    ) as i32))
                    - -(self.i16(
                        ((data::missionStats + slot * 80) + field::MissionStats_killsByApproach)
                            + 8,
                    ) as i32))
                    - -(self.i16(
                        ((data::missionStats + slot * 80) + field::MissionStats_killsByApproach)
                            + 6,
                    ) as i32))
                    - -(self.i16(
                        ((data::missionStats + slot * 80) + field::MissionStats_killsByApproach)
                            + 4,
                    ) as i32))
                    - -(self.i16(
                        ((data::missionStats + slot * 80) + field::MissionStats_killsByApproach)
                            + 2,
                    ) as i32))
                    * 5))
                - -((self.i16(
                    ((data::missionStats + slot * 80) + field::MissionStats_killsByApproach) + 0,
                ) as i32)
                    * 7))
                - -((self.i16(
                    ((data::missionStats + slot * 80) + field::MissionStats_killsByApproach) + 14,
                ) as i32)
                    * 2))
                - -((self.i16(
                    ((data::missionStats + slot * 80) + field::MissionStats_killsByApproach) + 18,
                ) as i32)
                    * 2))
                - -(self.i16((data::missionStats + slot * 80) + field::MissionStats_bonusPoints)
                    as i32)) as i16,
        );
        self.put_i16(
            (data::missionScores + slot * 80) + field::MissionScore_retries,
            self.i16((data::missionStats + slot * 80) + field::MissionStats_retries),
        );
        self.put_i16(
            (data::missionScores + slot * 80) + field::MissionScore_retryPoints,
            ((self.i16((data::missionStats + slot * 80) + field::MissionStats_retries) as i32)
                * -200) as i16,
        );
        if (self.i16((data::missionScores + slot * 80) + field::MissionScore_retryPoints) as i32)
            < -999
        {
            self.put_i16(
                (data::missionScores + slot * 80) + field::MissionScore_retryPoints,
                -999,
            );
        }
        self.put_i16(
            (data::missionScores + slot * 80) + field::MissionScore_alertPenalty,
            self.i16((data::missionStats + slot * 80) + field::MissionStats_alertPenalty),
        );
        if (self.i16((data::missionScores + slot * 80) + field::MissionScore_alertPenalty) as i32)
            > 999
        {
            self.put_i16(
                (data::missionScores + slot * 80) + field::MissionScore_alertPenalty,
                999,
            );
        }
        self.put_i16(
            (data::missionScores + slot * 80) + field::MissionScore_alertPoints,
            ((self.i16((data::missionStats + slot * 80) + field::MissionStats_alertPenalty) as i32)
                * -2) as i16,
        );
        if (self.i16((data::missionScores + slot * 80) + field::MissionScore_alertPoints) as i32)
            < -999
        {
            self.put_i16(
                (data::missionScores + slot * 80) + field::MissionScore_alertPoints,
                -999,
            );
        }
        self.put_i16(
            (data::missionScores + slot * 80) + field::MissionScore_undetected,
            (if self.i8((data::missionStats + slot * 80) + field::MissionStats_undetected) != 0 {
                200
            } else {
                0
            }) as i16,
        );
        self.put_i16(
            (data::missionScores + slot * 80) + field::MissionScore_undamaged,
            (if self.i8((data::missionStats + slot * 80) + field::MissionStats_undamaged) != 0 {
                50
            } else {
                0
            }) as i16,
        );
        self.put_i16(
            (data::missionScores + slot * 80) + field::MissionScore_untouched,
            (if self.i8((data::missionStats + slot * 80) + field::MissionStats_untouched) != 0 {
                200
            } else {
                0
            }) as i16,
        );
        self.put_i16(
            (data::missionScores + slot * 80) + field::MissionScore_noItems,
            (if self.i8((data::missionStats + slot * 80) + field::MissionStats_noItems) != 0 {
                100
            } else {
                0
            }) as i16,
        );
        self.put_i16(
            (data::missionScores + slot * 80) + field::MissionScore_allStealth,
            (if self.i8((data::missionStats + slot * 80) + field::MissionStats_allStealth) != 0 {
                100
            } else {
                0
            }) as i16,
        );
        self.put_i16(
            (data::missionScores + slot * 80) + field::MissionScore_allNormal,
            (if self.i8((data::missionStats + slot * 80) + field::MissionStats_allNormal) != 0 {
                650
            } else {
                0
            }) as i16,
        );
        self.put_i16(
            (data::missionScores + slot * 80) + field::MissionScore_specialBonus,
            (if self.i8((data::missionStats + slot * 80) + field::MissionStats_specialBonus) != 0 {
                400
            } else {
                0
            }) as i16,
        );
        self.put_i16(
            (data::missionScores + slot * 80) + field::MissionScore_markedKills,
            (if self.i8((data::missionStats + slot * 80) + field::MissionStats_markedKills) != 0 {
                50
            } else {
                0
            }) as i16,
        );
        self.put_i16(
            (data::missionScores + slot * 80) + field::MissionScore_extraPoints,
            self.i16((data::missionStats + slot * 80) + field::MissionStats_extraPoints),
        );
        if (self.i16((data::missionScores + slot * 80) + field::MissionScore_extraPoints) as i32)
            > 999
        {
            self.put_i16(
                (data::missionScores + slot * 80) + field::MissionScore_extraPoints,
                999,
            );
        }
        if (self.i16((data::missionScores + slot * 80) + field::MissionScore_extraPoints) as i32)
            < -999
        {
            self.put_i16(
                (data::missionScores + slot * 80) + field::MissionScore_extraPoints,
                -999,
            );
        }
        self.put_i16(
            (data::missionScores + slot * 80) + field::MissionScore_adjustments,
            (((((((((((self.i16((data::missionScores + slot * 80) + field::MissionScore_retryPoints)
                as i32)
                + (self.i16((data::missionScores + slot * 80) + field::MissionScore_alertPoints)
                    as i32))
                + (self.i16((data::missionScores + slot * 80) + field::MissionScore_undetected)
                    as i32))
                + (self.i16((data::missionScores + slot * 80) + field::MissionScore_undamaged)
                    as i32))
                + (self.i16((data::missionScores + slot * 80) + field::MissionScore_untouched)
                    as i32))
                + (self.i16((data::missionScores + slot * 80) + field::MissionScore_noItems)
                    as i32))
                + (self.i16((data::missionScores + slot * 80) + field::MissionScore_allStealth)
                    as i32))
                + (self.i16((data::missionScores + slot * 80) + field::MissionScore_allNormal)
                    as i32))
                + (self.i16((data::missionScores + slot * 80) + field::MissionScore_specialBonus)
                    as i32))
                + (self.i16((data::missionScores + slot * 80) + field::MissionScore_markedKills)
                    as i32))
                + (self.i16((data::missionScores + slot * 80) + field::MissionScore_extraPoints)
                    as i32)) as i16,
        );
        if (self.i16((data::missionScores + slot * 80) + field::MissionScore_adjustments) as i32)
            > 999
        {
            self.put_i16(
                (data::missionScores + slot * 80) + field::MissionScore_adjustments,
                999,
            );
        }
        if (self.i16((data::missionScores + slot * 80) + field::MissionScore_adjustments) as i32)
            < -999
        {
            self.put_i16(
                (data::missionScores + slot * 80) + field::MissionScore_adjustments,
                -999,
            );
        }
        self.put_i16(
            (data::missionScores + slot * 80) + field::MissionScore_total,
            ((((((self.i16((data::missionScores + slot * 80) + field::MissionScore_stealthPoints)
                as i32)
                + (self.i16((data::missionScores + slot * 80) + field::MissionScore_approachPoints)
                    as i32))
                + (self.i16((data::missionScores + slot * 80) + field::MissionScore_normalPoints)
                    as i32))
                + (self.i16((data::missionScores + slot * 80) + field::MissionScore_detectionPoints)
                    as i32))
                + (self.i16((data::missionScores + slot * 80) + field::MissionScore_civilianPoints)
                    as i32))
                + (self.i16((data::missionScores + slot * 80) + field::MissionScore_adjustments)
                    as i32)) as i16,
        );
        if (self.i16((data::missionScores + slot * 80) + field::MissionScore_total) as i32) > 999 {
            self.put_i16(
                (data::missionScores + slot * 80) + field::MissionScore_total,
                999,
            );
        }
        if (self.i16((data::missionScores + slot * 80) + field::MissionScore_total) as i32) < -999 {
            self.put_i16(
                (data::missionScores + slot * 80) + field::MissionScore_total,
                -999,
            );
        }
    }
}
