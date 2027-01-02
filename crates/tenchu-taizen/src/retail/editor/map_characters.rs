use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn setupMission19Characters(&self) {
        let mut i: i32 = 0;
        self.put_i32(
            data::specialCharacters + 4,
            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
        );
        self.put_i32(data::characterSources + 4, 0);
        self.put_i32(data::specialCharacters + 8, 143);
        self.put_i32(data::characterSources + 8, -1);
        self.put_i32(data::specialCharacters + 12, 144);
        self.put_i32(data::characterSources + 12, -1);
        self.put_i32(data::specialCharacters + 16, 145);
        self.put_i32(data::characterSources + 16, -1);
        i = 5;
        'cycle1: while i < 10 {
            self.put_i32(
                data::specialCharacters + i * 4,
                self.u8((data::currentStage + field::MissionStage_characters) + (i - 4) * 1) as i32,
            );
            self.put_i32(data::characterSources + i * 4, i - 4);
            i = i.wrapping_add(1);
        }
        self.put_i8(
            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
            10,
        );
    }
    pub(crate) fn setupTrioCharacters(&self) {
        let mut i: i32 = 0;
        self.put_i32(data::specialCharacters + 4, 143);
        self.put_i32(data::characterSources + 4, -1);
        self.put_i32(data::specialCharacters + 8, 144);
        self.put_i32(data::characterSources + 8, -1);
        self.put_i32(data::specialCharacters + 12, 145);
        self.put_i32(data::characterSources + 12, -1);
        self.put_i32(
            data::specialCharacters + 16,
            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
        );
        self.put_i32(data::characterSources + 16, 0);
        i = 5;
        'cycle1: while i < 10 {
            self.put_i32(
                data::specialCharacters + i * 4,
                self.u8((data::currentStage + field::MissionStage_characters) + (i - 4) * 1) as i32,
            );
            self.put_i32(data::characterSources + i * 4, i - 4);
            i = i.wrapping_add(1);
        }
        self.put_i8(
            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
            10,
        );
    }
    pub(crate) fn setupNetworkTrio(&self) {
        let mut i: i32 = 0;
        self.put_i32(data::specialCharacters + 8, 143);
        self.put_i32(data::characterSources + 8, -1);
        self.put_i32(data::specialCharacters + 12, 144);
        self.put_i32(data::characterSources + 12, -1);
        self.put_i32(data::specialCharacters + 16, 145);
        self.put_i32(data::characterSources + 16, -1);
        self.put_i32(
            data::specialCharacters + 20,
            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
        );
        self.put_i32(data::characterSources + 20, 0);
        i = 6;
        'cycle1: while i < 9 {
            self.put_i32(
                data::specialCharacters + i * 4,
                self.u8((data::currentStage + field::MissionStage_characters) + (i - 5) * 1) as i32,
            );
            self.put_i32(data::characterSources + i * 4, i - 5);
            i = i.wrapping_add(1);
        }
        self.put_i8(
            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
            9,
        );
    }
    pub(crate) fn setupMapCharacters(&self) {
        let mut character: i32 = 0;
        let mut i: i32 = 0;
        let mut i2: i32 = 0;
        let mut i3: i32 = 0;
        let mut i4: i32 = 0;
        let mut i5: i32 = 0;
        let mut i6: i32 = 0;
        let mut i7: i32 = 0;
        let mut i8: i32 = 0;
        let mut i9: i32 = 0;
        let mut i10: i32 = 0;
        let mut i11: i32 = 0;
        let mut i12: i32 = 0;
        let mut i13: i32 = 0;
        let mut i14: i32 = 0;
        let mut i15: i32 = 0;
        let mut i16: i32 = 0;
        let mut i17: i32 = 0;
        let mut i18: i32 = 0;
        let mut i19: i32 = 0;
        let mut i20: i32 = 0;
        let mut i21: i32 = 0;
        let mut i22: i32 = 0;
        let mut i23: i32 = 0;
        let mut i24: i32 = 0;
        let mut i25: i32 = 0;
        let mut i26: i32 = 0;
        let mut i27: i32 = 0;
        let mut i28: i32 = 0;
        let mut i29: i32 = 0;
        let mut i30: i32 = 0;
        let mut i31: i32 = 0;
        let mut i32: i32 = 0;
        let mut i33: i32 = 0;
        let mut i34: i32 = 0;
        let mut i35: i32 = 0;
        let mut i36: i32 = 0;
        let mut i37: i32 = 0;
        let mut i38: i32 = 0;
        let mut i39: i32 = 0;
        let mut i40: i32 = 0;
        let mut i41: i32 = 0;
        let mut i42: i32 = 0;
        let mut i43: i32 = 0;
        let mut i44: i32 = 0;
        let mut i45: i32 = 0;
        let mut i46: i32 = 0;
        let mut i47: i32 = 0;
        let mut i48: i32 = 0;
        let mut i49: i32 = 0;
        let mut i50: i32 = 0;
        let mut i51: i32 = 0;
        let mut i52: i32 = 0;
        let mut i53: i32 = 0;
        let mut i54: i32 = 0;
        let mut i55: i32 = 0;
        let mut i56: i32 = 0;
        self.put_i32(
            data::placementCount,
            if self.i8(data::currentStage + field::MissionStage_gameMode) != 0 {
                10
            } else {
                20
            },
        );
        self.put_i32(data::itemPlacementCount, 30);
        self.put_i32(
            data::mapObjectLimit,
            self.i32(
                data::mapObjectLimits
                    + (self.i8(data::currentStage + field::MissionStage_mapMode) as i32) * 4,
            ),
        );
        character = if (self.i8(data::currentStage + field::MissionStage_character) as i32) == 0 {
            0
        } else {
            self.i8(data::currentStage + field::MissionStage_character) as i32
        };
        self.put_i32(data::specialCharacters, character - 1);
        self.put_i32(data::characterSources, -1);
        if (self.i8(data::currentStage + field::MissionStage_gameMode) != 0)
            || ((self.i8(data::currentStage + field::MissionStage_storyMission) as i32) > 39)
        {
            self.put_i32(data::specialCharacters + 4, character - 1);
            self.put_i32(data::characterSources + 4, -1);
        }
        if (self.i8(data::currentStage + field::MissionStage_storyMission) as i32) < 0 {
            if self.i8(data::currentStage + field::MissionStage_gameMode) != 0 {
                match self.i8(data::currentStage + field::MissionStage_missionType) as i32 {
                    0 => {
                        self.put_i32(data::specialCharacters + 8, 43);
                        self.put_i32(data::characterSources + 8, -1);
                        self.put_i32(
                            data::specialCharacters + 12,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i32(data::characterSources + 12, 0);
                        i = 4;
                        'cycle2: while i < 7 {
                            self.put_i32(
                                data::specialCharacters + i * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i - 3) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i * 4, i - 3);
                            i = i.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                    }
                    1 => {
                        self.put_i32(
                            data::specialCharacters + 8,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i32(data::characterSources + 8, 0);
                        i2 = 3;
                        'cycle3: while i2 < 6 {
                            self.put_i32(
                                data::specialCharacters + i2 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i2 - 2) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i2 * 4, i2 - 2);
                            i2 = i2.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            6,
                        );
                    }
                    2 => {
                        self.put_i32(
                            data::specialCharacters + 8,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i32(data::characterSources + 8, 0);
                        i3 = 3;
                        'cycle4: while i3 < 6 {
                            self.put_i32(
                                data::specialCharacters + i3 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i3 - 2) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i3 * 4, i3 - 2);
                            i3 = i3.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            6,
                        );
                    }
                    6 => {
                        self.setupNetworkTrio();
                    }
                    _ => {
                        i4 = 1;
                        'cycle5: while i4 < 7 {
                            self.put_i32(
                                data::specialCharacters + i4 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i4 - 1) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i4 * 4, i4 - 1);
                            i4 = i4.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                    }
                }
            } else {
                let mut choice6 =
                    self.i8(data::currentStage + field::MissionStage_missionType) as i32;
                'cases6: loop {
                    match choice6 {
                        0 => {
                            self.put_i32(data::specialCharacters + 4, 43);
                            self.put_i32(data::characterSources + 4, -1);
                            self.put_i32(
                                data::specialCharacters + 8,
                                self.u8((data::currentStage + 100) + field::MissionStage_target)
                                    as i32,
                            );
                            self.put_i32(data::characterSources + 8, 0);
                            i5 = 3;
                            'cycle7: while i5 < 8 {
                                self.put_i32(
                                    data::specialCharacters + i5 * 4,
                                    self.u8((data::currentStage + field::MissionStage_characters)
                                        + (i5 - 2) * 1) as i32,
                                );
                                self.put_i32(data::characterSources + i5 * 4, i5 - 2);
                                i5 = i5.wrapping_add(1);
                            }
                            self.put_i8(
                                (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                                8,
                            );
                            break 'cases6;
                        }
                        3 => {
                            self.put_i32(data::specialCharacters + 4, 42);
                            self.put_i32(data::characterSources + 4, -1);
                            self.put_i32(data::specialCharacters + 8, 36);
                            self.put_i32(data::characterSources + 8, -1);
                            self.put_i32(
                                data::specialCharacters + 12,
                                self.u8((data::currentStage + 100) + field::MissionStage_target)
                                    as i32,
                            );
                            self.put_i32(data::characterSources + 12, 0);
                            i6 = 4;
                            'cycle8: while i6 < 9 {
                                self.put_i32(
                                    data::specialCharacters + i6 * 4,
                                    self.u8((data::currentStage + field::MissionStage_characters)
                                        + (i6 - 3) * 1) as i32,
                                );
                                self.put_i32(data::characterSources + i6 * 4, i6 - 3);
                                i6 = i6.wrapping_add(1);
                            }
                            self.put_i8(
                                (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                                9,
                            );
                            break 'cases6;
                        }
                        4 => {
                            self.put_i32(data::specialCharacters + 4, 37);
                            self.put_i32(data::characterSources + 4, -1);
                            self.put_i32(
                                data::specialCharacters + 8,
                                self.u8((data::currentStage + 100) + field::MissionStage_target)
                                    as i32,
                            );
                            self.put_i32(data::characterSources + 8, 0);
                            i7 = 3;
                            'cycle9: while i7 < 8 {
                                self.put_i32(
                                    data::specialCharacters + i7 * 4,
                                    self.u8((data::currentStage + field::MissionStage_characters)
                                        + (i7 - 2) * 1) as i32,
                                );
                                self.put_i32(data::characterSources + i7 * 4, i7 - 2);
                                i7 = i7.wrapping_add(1);
                            }
                            self.put_i32(data::specialCharacters + i7 * 4, 40);
                            self.put_i32(data::characterSources + i7 * 4, -1);
                            self.put_i8(
                                (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                                8,
                            );
                            break 'cases6;
                            choice6 = 5;
                            continue 'cases6;
                        }
                        5 => {
                            self.put_i32(data::specialCharacters + 4, 141);
                            self.put_i32(data::characterSources + 4, -1);
                            self.put_i32(data::specialCharacters + 8, 41);
                            self.put_i32(data::characterSources + 8, -1);
                            self.put_i32(
                                data::specialCharacters + 12,
                                self.u8((data::currentStage + 100) + field::MissionStage_target)
                                    as i32,
                            );
                            self.put_i32(data::characterSources + 12, 0);
                            i8 = 4;
                            'cycle10: while i8 < 9 {
                                self.put_i32(
                                    data::specialCharacters + i8 * 4,
                                    self.u8((data::currentStage + field::MissionStage_characters)
                                        + (i8 - 3) * 1) as i32,
                                );
                                self.put_i32(data::characterSources + i8 * 4, i8 - 3);
                                i8 = i8.wrapping_add(1);
                            }
                            self.put_i8(
                                (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                                9,
                            );
                            break 'cases6;
                        }
                        6 => {
                            self.setupTrioCharacters();
                            break 'cases6;
                        }
                        7 => {
                            self.put_i32(data::specialCharacters + 4, 45);
                            self.put_i32(data::characterSources + 4, -1);
                            self.put_i32(
                                data::specialCharacters + 8,
                                self.u8((data::currentStage + 100) + field::MissionStage_target)
                                    as i32,
                            );
                            self.put_i32(data::characterSources + 8, 0);
                            i9 = 3;
                            'cycle11: while i9 < 8 {
                                self.put_i32(
                                    data::specialCharacters + i9 * 4,
                                    self.u8((data::currentStage + field::MissionStage_characters)
                                        + (i9 - 2) * 1) as i32,
                                );
                                self.put_i32(data::characterSources + i9 * 4, i9 - 2);
                                i9 = i9.wrapping_add(1);
                            }
                            self.put_i8(
                                (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                                8,
                            );
                            break 'cases6;
                        }
                        _ => {
                            i10 = 1;
                            'cycle12: while i10 < 7 {
                                self.put_i32(
                                    data::specialCharacters + i10 * 4,
                                    self.u8((data::currentStage + field::MissionStage_characters)
                                        + (i10 - 1) * 1) as i32,
                                );
                                self.put_i32(data::characterSources + i10 * 4, i10 - 1);
                                i10 = i10.wrapping_add(1);
                            }
                            self.put_i8(
                                (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                                7,
                            );
                            break 'cases6;
                        }
                    }
                    break;
                }
            }
        } else {
            let mut choice13 =
                self.i8(data::currentStage + field::MissionStage_storyMission) as i32;
            'cases13: loop {
                match choice13 {
                    0 => {
                        self.put_i32(data::specialCharacters + 4, 56);
                        self.put_i32(data::characterSources + 4, 0);
                        i11 = 2;
                        'cycle14: while i11 < 7 {
                            self.put_i32(
                                data::specialCharacters + i11 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i11 - 1) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i11 * 4, i11 - 1);
                            i11 = i11.wrapping_add(1);
                        }
                        self.put_i32(
                            data::specialCharacters + 28,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                    }
                    1 => {
                        self.put_i32(data::specialCharacters + 4, 56);
                        self.put_i32(data::characterSources + 4, 0);
                        i12 = 2;
                        'cycle15: while i12 < 7 {
                            self.put_i32(
                                data::specialCharacters + i12 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i12 - 1) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i12 * 4, i12 - 1);
                            i12 = i12.wrapping_add(1);
                        }
                        self.put_i32(
                            data::specialCharacters + 28,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                    }
                    2 => {
                        self.put_i32(data::specialCharacters + 4, 55);
                        self.put_i32(data::characterSources + 4, -1);
                        i13 = 2;
                        'cycle16: while i13 < 7 {
                            self.put_i32(
                                data::specialCharacters + i13 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i13 - 1) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i13 * 4, i13 - 1);
                            i13 = i13.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                    }
                    3 => {
                        i14 = 1;
                        'cycle17: while i14 < 7 {
                            self.put_i32(
                                data::specialCharacters + i14 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i14 - 1) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i14 * 4, i14 - 1);
                            i14 = i14.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                    }
                    4 => {
                        i15 = 1;
                        'cycle18: while i15 < 7 {
                            self.put_i32(
                                data::specialCharacters + i15 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i15 - 1) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i15 * 4, i15 - 1);
                            i15 = i15.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                    }
                    5 => {
                        self.put_i32(data::specialCharacters + 4, 56);
                        self.put_i32(data::characterSources + 4, 0);
                        i16 = 2;
                        'cycle19: while i16 < 7 {
                            self.put_i32(
                                data::specialCharacters + i16 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i16 - 1) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i16 * 4, i16 - 1);
                            i16 = i16.wrapping_add(1);
                        }
                        self.put_i32(
                            data::specialCharacters + 28,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                    }
                    6 => {
                        self.put_i32(data::specialCharacters + 4, 56);
                        self.put_i32(data::characterSources + 4, 0);
                        i17 = 2;
                        'cycle20: while i17 < 7 {
                            self.put_i32(
                                data::specialCharacters + i17 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i17 - 1) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i17 * 4, i17 - 1);
                            i17 = i17.wrapping_add(1);
                        }
                        self.put_i32(
                            data::specialCharacters + 28,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                    }
                    7 => {
                        self.put_i32(data::specialCharacters + 4, 56);
                        self.put_i32(data::characterSources + 4, 0);
                        i18 = 2;
                        'cycle21: while i18 < 7 {
                            self.put_i32(
                                data::specialCharacters + i18 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i18 - 1) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i18 * 4, i18 - 1);
                            i18 = i18.wrapping_add(1);
                        }
                        self.put_i32(
                            data::specialCharacters + 28,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                    }
                    8 => {
                        self.put_i32(data::specialCharacters + 4, 56);
                        self.put_i32(data::characterSources + 4, 0);
                        i19 = 2;
                        'cycle22: while i19 < 7 {
                            self.put_i32(
                                data::specialCharacters + i19 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i19 - 1) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i19 * 4, i19 - 1);
                            i19 = i19.wrapping_add(1);
                        }
                        self.put_i32(
                            data::specialCharacters + 28,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                    }
                    9 => {
                        self.put_i32(data::specialCharacters + 4, 54);
                        self.put_i32(data::characterSources + 4, -1);
                        self.put_i32(
                            data::specialCharacters + 8,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i32(data::characterSources + 8, 0);
                        i20 = 3;
                        'cycle23: while i20 < 8 {
                            self.put_i32(
                                data::specialCharacters + i20 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i20 - 2) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i20 * 4, i20 - 2);
                            i20 = i20.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            8,
                        );
                        break 'cases13;
                    }
                    10 => {
                        self.put_i32(data::specialCharacters + 4, 52);
                        self.put_i32(data::characterSources + 4, -1);
                        self.put_i32(data::specialCharacters + 8, 55);
                        self.put_i32(data::characterSources + 8, -1);
                        self.put_i32(
                            data::specialCharacters + 12,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i32(data::characterSources + 12, 0);
                        i21 = 4;
                        'cycle24: while i21 < 9 {
                            self.put_i32(
                                data::specialCharacters + i21 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i21 - 3) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i21 * 4, i21 - 3);
                            i21 = i21.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            9,
                        );
                        break 'cases13;
                    }
                    11 => {
                        self.put_i32(data::specialCharacters + 4, 56);
                        self.put_i32(data::characterSources + 4, 0);
                        i22 = 2;
                        'cycle25: while i22 < 7 {
                            self.put_i32(
                                data::specialCharacters + i22 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i22 - 1) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i22 * 4, i22 - 1);
                            i22 = i22.wrapping_add(1);
                        }
                        self.put_i32(
                            data::specialCharacters + 28,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                    }
                    12 => {
                        i23 = 1;
                        'cycle26: while i23 < 7 {
                            self.put_i32(
                                data::specialCharacters + i23 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i23 - 1) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i23 * 4, i23 - 1);
                            i23 = i23.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                    }
                    13 => {
                        self.put_i32(data::specialCharacters + 4, 106);
                        self.put_i32(data::characterSources + 4, 0);
                        i24 = 2;
                        'cycle27: while i24 < 7 {
                            self.put_i32(
                                data::specialCharacters + i24 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i24 - 1) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i24 * 4, i24 - 1);
                            i24 = i24.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                    }
                    14 => {
                        self.put_i32(data::specialCharacters + 4, 56);
                        self.put_i32(data::characterSources + 4, 0);
                        i25 = 2;
                        'cycle28: while i25 < 7 {
                            self.put_i32(
                                data::specialCharacters + i25 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i25 - 1) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i25 * 4, i25 - 1);
                            i25 = i25.wrapping_add(1);
                        }
                        self.put_i32(
                            data::specialCharacters + 28,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                    }
                    15 => {
                        self.put_i32(data::specialCharacters + 4, 56);
                        self.put_i32(data::characterSources + 4, 0);
                        i26 = 2;
                        'cycle29: while i26 < 7 {
                            self.put_i32(
                                data::specialCharacters + i26 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i26 - 1) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i26 * 4, i26 - 1);
                            i26 = i26.wrapping_add(1);
                        }
                        self.put_i32(
                            data::specialCharacters + 28,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                    }
                    16 => {
                        self.put_i32(data::specialCharacters + 4, 46);
                        self.put_i32(data::characterSources + 4, -1);
                        self.put_i32(
                            data::specialCharacters + 8,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i32(data::characterSources + 8, 0);
                        i27 = 3;
                        'cycle30: while i27 < 8 {
                            self.put_i32(
                                data::specialCharacters + i27 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i27 - 2) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i27 * 4, i27 - 2);
                            i27 = i27.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            8,
                        );
                        break 'cases13;
                    }
                    17 => {
                        self.put_i32(data::specialCharacters + 4, 55);
                        self.put_i32(data::characterSources + 4, -1);
                        i28 = 2;
                        'cycle31: while i28 < 7 {
                            self.put_i32(
                                data::specialCharacters + i28 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i28 - 1) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i28 * 4, i28 - 1);
                            i28 = i28.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                    }
                    18 => {
                        self.put_i32(data::specialCharacters + 4, 53);
                        self.put_i32(data::characterSources + 4, -1);
                        self.put_i32(data::specialCharacters + 8, 55);
                        self.put_i32(data::characterSources + 8, -1);
                        self.put_i32(
                            data::specialCharacters + 12,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i32(data::characterSources + 12, 0);
                        i29 = 4;
                        'cycle32: while i29 < 9 {
                            self.put_i32(
                                data::specialCharacters + i29 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i29 - 3) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i29 * 4, i29 - 3);
                            i29 = i29.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            9,
                        );
                        break 'cases13;
                    }
                    19 => {
                        self.setupMission19Characters();
                        break 'cases13;
                    }
                    20 => {
                        i30 = 1;
                        'cycle33: while i30 < 7 {
                            self.put_i32(
                                data::specialCharacters + i30 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i30 - 1) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i30 * 4, i30 - 1);
                            i30 = i30.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                    }
                    21 => {
                        self.put_i32(
                            data::specialCharacters + 4,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i32(data::characterSources + 4, 0);
                        self.put_i32(data::specialCharacters + 8, 55);
                        self.put_i32(data::characterSources + 8, -1);
                        i31 = 3;
                        'cycle34: while i31 < 8 {
                            self.put_i32(
                                data::specialCharacters + i31 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i31 - 2) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i31 * 4, i31 - 2);
                            i31 = i31.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            8,
                        );
                        break 'cases13;
                    }
                    22 => {
                        self.put_i32(data::specialCharacters + 4, 55);
                        self.put_i32(data::characterSources + 4, -1);
                        i32 = 2;
                        'cycle35: while i32 < 7 {
                            self.put_i32(
                                data::specialCharacters + i32 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i32 - 1) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i32 * 4, i32 - 1);
                            i32 = i32.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                    }
                    23 => {
                        self.put_i32(data::specialCharacters + 4, 50);
                        self.put_i32(data::characterSources + 4, -1);
                        i33 = 2;
                        'cycle36: while i33 < 7 {
                            self.put_i32(
                                data::specialCharacters + i33 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i33 - 1) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i33 * 4, i33 - 1);
                            i33 = i33.wrapping_add(1);
                        }
                        self.put_i32(data::specialCharacters + i33 * 4, 56);
                        self.put_i32(data::characterSources + i33 * 4, 0);
                        self.put_i32(
                            data::specialCharacters + (i33 + 1) * 4,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i32(data::characterSources + (i33 + 1) * 4, 0);
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                        choice13 = 24;
                        continue 'cases13;
                    }
                    24 => {
                        i34 = 1;
                        'cycle37: while i34 < 7 {
                            self.put_i32(
                                data::specialCharacters + i34 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i34 - 1) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i34 * 4, i34 - 1);
                            i34 = i34.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                    }
                    25 => {
                        self.put_i32(data::specialCharacters + 4, 45);
                        self.put_i32(data::characterSources + 4, -1);
                        self.put_i32(data::specialCharacters + 8, 124);
                        self.put_i32(data::characterSources + 8, 0);
                        i35 = 3;
                        'cycle38: while i35 < 8 {
                            self.put_i32(
                                data::specialCharacters + i35 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i35 - 2) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i35 * 4, i35 - 2);
                            i35 = i35.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            8,
                        );
                        break 'cases13;
                    }
                    26 => {
                        i36 = 1;
                        'cycle39: while i36 < 7 {
                            self.put_i32(
                                data::specialCharacters + i36 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i36 - 1) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i36 * 4, i36 - 1);
                            i36 = i36.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                    }
                    27 => {
                        self.setupTrioCharacters();
                        break 'cases13;
                    }
                    28 => {
                        self.put_i32(data::specialCharacters + 4, 56);
                        self.put_i32(data::characterSources + 4, 0);
                        i37 = 2;
                        'cycle40: while i37 < 7 {
                            self.put_i32(
                                data::specialCharacters + i37 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i37 - 1) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i37 * 4, i37 - 1);
                            i37 = i37.wrapping_add(1);
                        }
                        self.put_i32(
                            data::specialCharacters + 28,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                    }
                    29 => {
                        i38 = 1;
                        'cycle41: while i38 < 7 {
                            self.put_i32(
                                data::specialCharacters + i38 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i38 - 1) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i38 * 4, i38 - 1);
                            i38 = i38.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                    }
                    30 => {
                        self.put_i32(data::specialCharacters + 4, 56);
                        self.put_i32(data::characterSources + 4, 0);
                        i39 = 2;
                        'cycle42: while i39 < 7 {
                            self.put_i32(
                                data::specialCharacters + i39 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i39 - 1) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i39 * 4, i39 - 1);
                            i39 = i39.wrapping_add(1);
                        }
                        self.put_i32(
                            data::specialCharacters + 28,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                    }
                    31 => {
                        self.put_i32(data::specialCharacters + 4, 56);
                        self.put_i32(data::characterSources + 4, 0);
                        i40 = 2;
                        'cycle43: while i40 < 7 {
                            self.put_i32(
                                data::specialCharacters + i40 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i40 - 1) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i40 * 4, i40 - 1);
                            i40 = i40.wrapping_add(1);
                        }
                        self.put_i32(
                            data::specialCharacters + 28,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                    }
                    32 => {
                        self.put_i32(data::specialCharacters + 4, 55);
                        self.put_i32(data::characterSources + 4, -1);
                        i41 = 2;
                        'cycle44: while i41 < 7 {
                            self.put_i32(
                                data::specialCharacters + i41 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i41 - 1) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i41 * 4, i41 - 1);
                            i41 = i41.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                    }
                    33 => {
                        self.put_i32(data::specialCharacters + 4, 51);
                        self.put_i32(data::characterSources + 4, -1);
                        self.put_i32(
                            data::specialCharacters + 8,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i32(data::characterSources + 8, 0);
                        i42 = 3;
                        'cycle45: while i42 < 8 {
                            self.put_i32(
                                data::specialCharacters + i42 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i42 - 2) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i42 * 4, i42 - 2);
                            i42 = i42.wrapping_add(1);
                        }
                        self.put_i32(data::specialCharacters + i42 * 4, 55);
                        self.put_i32(data::characterSources + i42 * 4, -1);
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            8,
                        );
                        break 'cases13;
                        choice13 = 34;
                        continue 'cases13;
                    }
                    34 => {
                        self.put_i32(data::specialCharacters + 4, 55);
                        self.put_i32(data::characterSources + 4, -1);
                        i43 = 2;
                        'cycle46: while i43 < 7 {
                            self.put_i32(
                                data::specialCharacters + i43 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i43 - 1) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i43 * 4, i43 - 1);
                            i43 = i43.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                    }
                    35 => {
                        self.put_i32(data::specialCharacters + 4, 39);
                        self.put_i32(data::characterSources + 4, -1);
                        self.put_i32(
                            data::specialCharacters + 8,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i32(data::characterSources + 8, 0);
                        i44 = 3;
                        'cycle47: while i44 < 8 {
                            self.put_i32(
                                data::specialCharacters + i44 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i44 - 2) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i44 * 4, i44 - 2);
                            i44 = i44.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            8,
                        );
                        break 'cases13;
                    }
                    36 => {
                        self.put_i32(data::specialCharacters + 4, 38);
                        self.put_i32(data::characterSources + 4, -1);
                        self.put_i32(data::specialCharacters + 8, 55);
                        self.put_i32(data::characterSources + 8, -1);
                        self.put_i32(
                            data::specialCharacters + 12,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i32(data::characterSources + 12, 0);
                        i45 = 4;
                        'cycle48: while i45 < 9 {
                            self.put_i32(
                                data::specialCharacters + i45 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i45 - 3) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i45 * 4, i45 - 3);
                            i45 = i45.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            9,
                        );
                        break 'cases13;
                    }
                    37 => {
                        self.put_i32(data::specialCharacters + 4, 49);
                        self.put_i32(data::characterSources + 4, -1);
                        self.put_i32(data::specialCharacters + 8, 55);
                        self.put_i32(data::characterSources + 8, -1);
                        self.put_i32(
                            data::specialCharacters + 12,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i32(data::characterSources + 12, 0);
                        i46 = 4;
                        'cycle49: while i46 < 9 {
                            self.put_i32(
                                data::specialCharacters + i46 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i46 - 3) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i46 * 4, i46 - 3);
                            i46 = i46.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            9,
                        );
                        break 'cases13;
                    }
                    38 => {
                        self.put_i32(data::specialCharacters + 4, 142);
                        self.put_i32(data::characterSources + 4, -1);
                        self.put_i32(data::specialCharacters + 8, 55);
                        self.put_i32(data::characterSources + 8, -1);
                        self.put_i32(
                            data::specialCharacters + 12,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i32(data::characterSources + 12, 0);
                        i47 = 4;
                        'cycle50: while i47 < 9 {
                            self.put_i32(
                                data::specialCharacters + i47 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i47 - 3) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i47 * 4, i47 - 3);
                            i47 = i47.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            8,
                        );
                        break 'cases13;
                    }
                    39 => {
                        i48 = 1;
                        'cycle51: while i48 < 7 {
                            self.put_i32(
                                data::specialCharacters + i48 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i48 - 1) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i48 * 4, i48 - 1);
                            i48 = i48.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                    }
                    40 => {
                        self.put_i32(data::specialCharacters + 8, 43);
                        self.put_i32(data::characterSources + 8, -1);
                        self.put_i32(
                            data::specialCharacters + 12,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i32(data::characterSources + 12, 0);
                        i49 = 4;
                        'cycle52: while i49 < 7 {
                            self.put_i32(
                                data::specialCharacters + i49 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i49 - 3) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i49 * 4, i49 - 3);
                            i49 = i49.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                    }
                    41 => {
                        self.put_i32(
                            data::specialCharacters + 8,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i32(data::characterSources + 8, 0);
                        i50 = 3;
                        'cycle53: while i50 < 6 {
                            self.put_i32(
                                data::specialCharacters + i50 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i50 - 2) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i50 * 4, i50 - 2);
                            i50 = i50.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            6,
                        );
                        break 'cases13;
                    }
                    42 => {
                        self.put_i32(
                            data::specialCharacters + 8,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i32(data::characterSources + 8, 0);
                        i51 = 3;
                        'cycle54: while i51 < 6 {
                            self.put_i32(
                                data::specialCharacters + i51 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i51 - 2) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i51 * 4, i51 - 2);
                            i51 = i51.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            6,
                        );
                        break 'cases13;
                    }
                    43 => {
                        self.setupNetworkTrio();
                        break 'cases13;
                    }
                    44 => {
                        self.put_i32(data::specialCharacters + 8, 43);
                        self.put_i32(data::characterSources + 8, -1);
                        self.put_i32(
                            data::specialCharacters + 12,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i32(data::characterSources + 12, 0);
                        i52 = 4;
                        'cycle55: while i52 < 7 {
                            self.put_i32(
                                data::specialCharacters + i52 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i52 - 3) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i52 * 4, i52 - 3);
                            i52 = i52.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                    }
                    45 => {
                        self.put_i32(
                            data::specialCharacters + 8,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i32(data::characterSources + 8, 0);
                        i53 = 3;
                        'cycle56: while i53 < 6 {
                            self.put_i32(
                                data::specialCharacters + i53 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i53 - 2) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i53 * 4, i53 - 2);
                            i53 = i53.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            6,
                        );
                        break 'cases13;
                    }
                    46 => {
                        self.put_i32(
                            data::specialCharacters + 8,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i32(data::characterSources + 8, 0);
                        i54 = 3;
                        'cycle57: while i54 < 6 {
                            self.put_i32(
                                data::specialCharacters + i54 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i54 - 2) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i54 * 4, i54 - 2);
                            i54 = i54.wrapping_add(1);
                        }
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            6,
                        );
                        break 'cases13;
                    }
                    47 => {
                        self.setupNetworkTrio();
                        break 'cases13;
                    }
                    48 => {
                        self.put_i32(data::specialCharacters + 4, 56);
                        self.put_i32(data::characterSources + 4, 0);
                        i55 = 2;
                        'cycle58: while i55 < 7 {
                            self.put_i32(
                                data::specialCharacters + i55 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i55 - 1) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i55 * 4, i55 - 1);
                            i55 = i55.wrapping_add(1);
                        }
                        self.put_i32(
                            data::specialCharacters + 28,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                    }
                    49 => {
                        self.put_i32(data::specialCharacters + 4, 56);
                        self.put_i32(data::characterSources + 4, 0);
                        i56 = 2;
                        'cycle59: while i56 < 7 {
                            self.put_i32(
                                data::specialCharacters + i56 * 4,
                                self.u8((data::currentStage + field::MissionStage_characters)
                                    + (i56 - 1) * 1) as i32,
                            );
                            self.put_i32(data::characterSources + i56 * 4, i56 - 1);
                            i56 = i56.wrapping_add(1);
                        }
                        self.put_i32(
                            data::specialCharacters + 28,
                            self.u8((data::currentStage + 100) + field::MissionStage_target) as i32,
                        );
                        self.put_i8(
                            (self.i32(data::mapData) + 278200) + field::MapData_characterCount,
                            7,
                        );
                        break 'cases13;
                    }
                    _ => {}
                }
                break;
            }
        }
    }
}
