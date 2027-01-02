use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn initProfile(&self) {
        let mut name: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        self.memset(data::profileData, 0, 0x4fb8);
        self.put_i32(data::profileData + field::SaveProfile_visitedOptions, 0);
        self.put_i8((data::profileData + field::SaveProfile_options) + 0, 0);
        self.put_i8((data::profileData + field::SaveProfile_options) + 1, 1);
        self.put_i8((data::profileData + field::SaveProfile_options) + 2, 2);
        self.put_i8((data::profileData + field::SaveProfile_options) + 3, 3);
        self.put_i8((data::profileData + field::SaveProfile_options) + 4, 4);
        self.put_i8((data::profileData + field::SaveProfile_options) + 5, 5);
        self.put_i8((data::profileData + field::SaveProfile_options) + 6, 0);
        self.put_i8((data::profileData + field::SaveProfile_options) + 7, 0);
        self.put_i8(data::profileData + field::SaveProfile_difficulty, 1);
        self.put_i8(data::profileData + field::SaveProfile_mode, 1);
        self.put_i8(data::profileData + field::SaveProfile_bloodEffects, 1);
        self.put_i32(data::profileData + field::SaveProfile_musicVolume, 16);
        self.put_i32(data::profileData + field::SaveProfile_soundVolume, 16);
        self.setMusicVolume(
            (self.i32(data::profileData + field::SaveProfile_musicVolume) * 5) as u8,
        );
        self.setSoundLevel(
            (self.i32(data::profileData + field::SaveProfile_soundVolume) * 5) as u8,
        );
        name = (self.sceKernelGetSystemTimeLow() & 3) as i32;
        self.memcpy(
            data::profileData + field::SaveProfile_name,
            data::defaultNames + name * 4,
            ((self.u16(data::defaultNameLengths + name * 2) as i32) * 2) as u32,
        );
        self.put_u16(
            data::profileData + field::SaveProfile_nameLength,
            self.u16(data::defaultNameLengths + name * 2),
        );
        self.localized_name(name);
        self.put_i8(data::profileData + field::SaveProfile_autoSave, 0);
        self.put_i32(data::profileData + field::SaveProfile_reserved34, 0);
        self.put_i8((data::profileData + field::SaveProfile_progress) + 0, 0);
        self.put_i8((data::profileData + field::SaveProfile_progress) + 1, 0);
        self.put_i8((data::profileData + field::SaveProfile_progress) + 2, 0);
        self.put_i8((data::profileData + field::SaveProfile_progress) + 3, 0);
        self.put_i8((data::profileData + field::SaveProfile_progress) + 4, 0);
        self.put_i8(data::profileData + field::SaveProfile_storyStarted, 0);
        self.put_i8(data::profileData + field::SaveProfile_rosterLimit, 13);
        i = 4;
        'cycle1: while i < 33 {
            self.put_i8((data::profileData + field::SaveProfile_locked) + i, 1);
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle2: while i < 50 {
            j = 0;
            'cycle3: while j < 5 {
                self.put_i32(
                    ((((data::profileData + field::SaveProfile_records) + i * 360)
                        + field::MissionRecords_scores)
                        + j * 36)
                        + field::MissionRecord_value,
                    -1000,
                );
                self.put_i32(
                    ((((data::profileData + field::SaveProfile_records) + i * 360)
                        + field::MissionRecords_scores)
                        + j * 36)
                        + field::MissionRecord_rank,
                    5,
                );
                j = j.wrapping_add(1);
            }
            j = 0;
            'cycle4: while j < 5 {
                self.put_i32(
                    ((((data::profileData + field::SaveProfile_records) + i * 360)
                        + field::MissionRecords_times)
                        + j * 36)
                        + field::MissionRecord_value,
                    0x1a5df,
                );
                self.put_i32(
                    ((((data::profileData + field::SaveProfile_records) + i * 360)
                        + field::MissionRecords_times)
                        + j * 36)
                        + field::MissionRecord_rank,
                    5,
                );
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        self.initCharacterStock();
        self.put_i32(data::profileData + field::SaveProfile_versusMatches, 0);
        self.put_i32(data::profileData + field::SaveProfile_versusWins, 0);
        self.put_i32(data::profileData + field::SaveProfile_versusLosses, 0);
        self.put_i32(data::profileData + field::SaveProfile_coopAttempts, 0);
        self.put_i32(data::profileData + field::SaveProfile_coopClears, 0);
        self.put_i8((data::profileData + field::SaveProfile_movies) + 0, 1);
    }
    pub(crate) fn initCharacterStock(&self) {
        let mut j: i32 = 0;
        let mut variant: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < 33 {
            variant = self.profileVariant(i) - 2;
            if variant == 0 {
                self.put_i8(
                    (((data::profileData + field::SaveProfile_stock) + i * 68)
                        + field::CharacterStock_count)
                        + 0,
                    3,
                );
                self.put_i8(
                    (((data::profileData + field::SaveProfile_stock) + i * 68)
                        + field::CharacterStock_count)
                        + 1,
                    5,
                );
                self.put_i8(
                    (((data::profileData + field::SaveProfile_stock) + i * 68)
                        + field::CharacterStock_count)
                        + 2,
                    5,
                );
                self.put_i8(
                    (((data::profileData + field::SaveProfile_stock) + i * 68)
                        + field::CharacterStock_count)
                        + 4,
                    2,
                );
            } else if variant == 1 {
                self.put_i8(
                    (((data::profileData + field::SaveProfile_stock) + i * 68)
                        + field::CharacterStock_count)
                        + 0,
                    3,
                );
                self.put_i8(
                    (((data::profileData + field::SaveProfile_stock) + i * 68)
                        + field::CharacterStock_count)
                        + 1,
                    2,
                );
                self.put_i8(
                    (((data::profileData + field::SaveProfile_stock) + i * 68)
                        + field::CharacterStock_count)
                        + 2,
                    5,
                );
                self.put_i8(
                    (((data::profileData + field::SaveProfile_stock) + i * 68)
                        + field::CharacterStock_count)
                        + 4,
                    5,
                );
            } else if variant == 2 {
                self.put_i8(
                    (((data::profileData + field::SaveProfile_stock) + i * 68)
                        + field::CharacterStock_count)
                        + 0,
                    3,
                );
                self.put_i8(
                    (((data::profileData + field::SaveProfile_stock) + i * 68)
                        + field::CharacterStock_count)
                        + 2,
                    5,
                );
                self.put_i8(
                    (((data::profileData + field::SaveProfile_stock) + i * 68)
                        + field::CharacterStock_count)
                        + 3,
                    2,
                );
                self.put_i8(
                    (((data::profileData + field::SaveProfile_stock) + i * 68)
                        + field::CharacterStock_count)
                        + 4,
                    5,
                );
            } else if variant == 3 {
                self.put_i8(
                    (((data::profileData + field::SaveProfile_stock) + i * 68)
                        + field::CharacterStock_count)
                        + 0,
                    10,
                );
                self.put_i8(
                    (((data::profileData + field::SaveProfile_stock) + i * 68)
                        + field::CharacterStock_count)
                        + 3,
                    5,
                );
            }
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle2: while i < 33 {
            j = 0;
            'cycle3: while j < 22 {
                if (self.i8((((data::profileData + field::SaveProfile_stock) + i * 68)
                    + field::CharacterStock_count)
                    + j) as i32)
                    == 0
                {
                    self.put_i8(
                        (((data::profileData + field::SaveProfile_stock) + i * 68)
                            + field::CharacterStock_locked)
                            + j,
                        1,
                    );
                }
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn unlockCharacter(&self, id: i32) {
        if (self.i8((data::profileData + field::SaveProfile_locked) + id) as i32) == 1 {
            self.put_i8(
                (data::profileData + field::SaveProfile_newlyUnlocked) + id,
                1,
            );
        }
        self.put_i8((data::profileData + field::SaveProfile_locked) + id, 0);
    }
    pub(crate) fn recordStoryClear(&self) {
        let stage: i32 = data::currentStage;
        if !((self.u32(data::missionRules) & 1) != 0) {
            return;
        }
        self.put_i8(data::profileData + field::SaveProfile_storyStarted, 1);
        match self.i8(stage + field::MissionStage_storyMission) as i32 {
            0 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 0) as i32)
                    <= (1 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 0, 1);
                }
            }
            1 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 0) as i32)
                    <= (2 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 0, 2);
                }
            }
            2 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 0) as i32)
                    <= (3 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 0, 3);
                }
            }
            3 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 0) as i32)
                    <= (4 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 0, 4);
                }
            }
            4 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 0) as i32)
                    <= (5 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 0, 5);
                }
            }
            5 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 0) as i32)
                    <= (6 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 0, 6);
                }
            }
            6 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 0) as i32)
                    <= (7 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 0, 7);
                }
            }
            7 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 0) as i32)
                    <= (8 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 0, 8);
                }
            }
            8 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 1) as i32)
                    <= (1 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 1, 1);
                }
            }
            9 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 1) as i32)
                    <= (2 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 1, 2);
                }
            }
            10 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 1) as i32)
                    <= (3 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 1, 3);
                }
            }
            11 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 1) as i32)
                    <= (4 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 1, 4);
                }
            }
            12 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 1) as i32)
                    <= (5 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 1, 5);
                }
            }
            13 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 1) as i32)
                    <= (6 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 1, 6);
                }
            }
            14 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 1) as i32)
                    <= (7 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 1, 7);
                }
            }
            15 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 1) as i32)
                    <= (8 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 1, 8);
                }
            }
            16 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 2) as i32)
                    <= (1 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 2, 1);
                }
            }
            17 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 2) as i32)
                    <= (2 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 2, 2);
                }
            }
            18 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 2) as i32)
                    <= (3 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 2, 3);
                }
            }
            19 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 2) as i32)
                    <= (4 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 2, 4);
                }
            }
            20 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 2) as i32)
                    <= (5 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 2, 5);
                }
            }
            21 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 2) as i32)
                    <= (6 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 2, 6);
                }
            }
            22 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 2) as i32)
                    <= (7 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 2, 7);
                }
            }
            23 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 2) as i32)
                    <= (8 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 2, 8);
                }
            }
            24 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 3) as i32)
                    <= (1 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 3, 1);
                }
            }
            25 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 3) as i32)
                    <= (2 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 3, 2);
                }
            }
            26 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 3) as i32)
                    <= (3 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 3, 3);
                }
            }
            27 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 3) as i32)
                    <= (4 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 3, 4);
                }
            }
            28 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 3) as i32)
                    <= (5 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 3, 5);
                }
            }
            29 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 3) as i32)
                    <= (6 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 3, 6);
                }
            }
            30 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 3) as i32)
                    <= (7 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 3, 7);
                }
            }
            31 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 3) as i32)
                    <= (8 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 3, 8);
                }
            }
            32 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 4) as i32)
                    <= (1 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 4, 1);
                }
            }
            33 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 4) as i32)
                    <= (2 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 4, 2);
                }
            }
            34 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 4) as i32)
                    <= (3 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 4, 3);
                }
            }
            35 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 4) as i32)
                    <= (4 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 4, 4);
                }
            }
            36 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 4) as i32)
                    <= (5 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 4, 5);
                }
            }
            37 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 4) as i32)
                    <= (6 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 4, 6);
                }
            }
            38 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 4) as i32)
                    <= (7 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 4, 7);
                }
            }
            39 => {
                if (self.i8((data::profileData + field::SaveProfile_progress) + 4) as i32)
                    <= (8 - 1)
                {
                    self.put_i8((data::profileData + field::SaveProfile_progress) + 4, 8);
                }
            }
            _ => {}
        }
        match self.i8(stage + field::MissionStage_storyMission) as i32 {
            3 => {
                self.unlockCharacter(11);
            }
            6 => {
                self.unlockCharacter(6);
            }
            10 => {
                self.unlockCharacter(12);
            }
            11 => {
                self.unlockCharacter(14);
            }
            23 => {
                self.unlockCharacter(4);
            }
            28 => {
                self.unlockCharacter(7);
            }
            31 => {
                self.unlockCharacter(10);
            }
            _ => {}
        }
        if !(self.i8((data::profileData + field::SaveProfile_locked) + 6) != 0)
            && !(self.i8((data::profileData + field::SaveProfile_locked) + 7) != 0)
        {
            self.unlockCharacter(8);
            self.unlockCharacter(9);
        }
        if ((((self.i8((data::profileData + field::SaveProfile_progress) + 0) as i32) == 8)
            && ((self.i8((data::profileData + field::SaveProfile_progress) + 1) as i32) == 8))
            && ((self.i8((data::profileData + field::SaveProfile_progress) + 2) as i32) == 8))
            && ((self.i8((data::profileData + field::SaveProfile_progress) + 3) as i32) == 8)
        {
            self.unlockCharacter(5);
            self.unlockCharacter(15);
            self.unlockCharacter(16);
            self.unlockCharacter(17);
            self.unlockCharacter(18);
            self.unlockCharacter(19);
            self.unlockCharacter(20);
            self.unlockCharacter(21);
            self.unlockCharacter(22);
            self.unlockCharacter(23);
            self.unlockCharacter(24);
            self.unlockCharacter(25);
            self.unlockCharacter(26);
            self.put_i8(data::profileData + field::SaveProfile_rosterLimit, 25);
        }
        if (self.i8((data::profileData + field::SaveProfile_progress) + 4) as i32) == 8 {
            self.unlockCharacter(29);
            self.unlockCharacter(30);
            self.put_i8(data::profileData + field::SaveProfile_storyComplete, 1);
            self.put_i8(data::profileData + field::SaveProfile_rosterLimit, 32);
        }
        if (self.i8(stage + field::MissionStage_storyMission) as i32) == 48 {
            self.unlockCharacter(13);
            self.unlockCharacter(27);
            self.unlockCharacter(28);
            self.put_i8((data::profileData + field::SaveProfile_bonusClear) + 0, 1);
        }
        if (self.i8(stage + field::MissionStage_storyMission) as i32) == 49 {
            self.unlockCharacter(31);
            self.unlockCharacter(32);
            self.put_i8((data::profileData + field::SaveProfile_bonusClear) + 1, 1);
        }
        match self.i8(stage + field::MissionStage_storyMission) as i32 {
            0 => {
                self.put_i8((data::profileData + field::SaveProfile_movies) + 1, 1);
            }
            7 => {
                self.put_i8((data::profileData + field::SaveProfile_movies) + 2, 1);
            }
            8 => {
                self.put_i8((data::profileData + field::SaveProfile_movies) + 3, 1);
            }
            15 => {
                self.put_i8((data::profileData + field::SaveProfile_movies) + 4, 1);
            }
            16 => {
                self.put_i8((data::profileData + field::SaveProfile_movies) + 5, 1);
            }
            23 => {
                self.put_i8((data::profileData + field::SaveProfile_movies) + 6, 1);
            }
            24 => {
                self.put_i8((data::profileData + field::SaveProfile_movies) + 7, 1);
            }
            31 => {
                self.put_i8((data::profileData + field::SaveProfile_movies) + 8, 1);
            }
            32 => {
                self.put_i8((data::profileData + field::SaveProfile_movies) + 9, 1);
            }
            39 => {
                self.put_i8((data::profileData + field::SaveProfile_movies) + 10, 1);
                self.put_i8((data::profileData + field::SaveProfile_movies) + 11, 1);
            }
            _ => {}
        }
    }
}
