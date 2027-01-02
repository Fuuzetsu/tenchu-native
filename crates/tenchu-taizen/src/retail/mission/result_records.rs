use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn updateMissionRecord(&self, results: i32, index: i32, byTime: i32) -> i32 {
        let locals = self.locals(192);
        let mut screen: i32 = 0;
        let previous = locals.at(0);
        let mut i: i32 = 0;
        let mut row: i32 = 0;
        let mut frames: i32 = 0;
        screen = results;
        row = -1;
        if !(byTime != 0) {
            self.memcpy(
                previous,
                ((data::profileData + field::SaveProfile_records) + index * 360)
                    + field::MissionRecords_scores,
                180,
            );
            i = 0;
            'cycle1: while i < 5 {
                if self.i32(
                    ((((data::profileData + field::SaveProfile_records) + index * 360)
                        + field::MissionRecords_scores)
                        + i * 36)
                        + field::MissionRecord_value,
                ) < (self
                    .i16(self.i32(screen + field::Results_score) + field::MissionScore_total)
                    as i32)
                {
                    row = i;
                    self.put_i32(
                        ((((data::profileData + field::SaveProfile_records) + index * 360)
                            + field::MissionRecords_scores)
                            + i * 36)
                            + field::MissionRecord_value,
                        self.i16(
                            self.i32(screen + field::Results_score) + field::MissionScore_total,
                        ) as i32,
                    );
                    self.put_i32(
                        ((((data::profileData + field::SaveProfile_records) + index * 360)
                            + field::MissionRecords_scores)
                            + i * 36)
                            + field::MissionRecord_rank,
                        self.i32(screen + field::Results_rank),
                    );
                    self.put_i8(
                        ((((data::profileData + field::SaveProfile_records) + index * 360)
                            + field::MissionRecords_scores)
                            + i * 36)
                            + field::MissionRecord_difficulty,
                        self.i16(data::difficulty) as i8,
                    );
                    self.put_i8(
                        ((((data::profileData + field::SaveProfile_records) + index * 360)
                            + field::MissionRecords_scores)
                            + i * 36)
                            + field::MissionRecord_character,
                        self.getPlayerCharacter(self.i32(data::localPlayerSlot)) as i8,
                    );
                    self.memcpy(
                        ((((data::profileData + field::SaveProfile_records) + index * 360)
                            + field::MissionRecords_scores)
                            + i * 36)
                            + field::MissionRecord_name,
                        data::profileData + field::SaveProfile_name,
                        24,
                    );
                    self.put_u16(
                        ((((data::profileData + field::SaveProfile_records) + index * 360)
                            + field::MissionRecords_scores)
                            + i * 36)
                            + field::MissionRecord_nameLength,
                        self.u16(data::profileData + field::SaveProfile_nameLength),
                    );
                    break 'cycle1;
                }
                i = i.wrapping_add(1);
            }
            if row != -1 {
                self.memcpy(
                    (((data::profileData + field::SaveProfile_records) + index * 360)
                        + field::MissionRecords_scores)
                        + (row + 1) * 36,
                    previous + row * 36,
                    (((5 - 1) - row) as u32).wrapping_mul(36),
                );
            }
        } else {
            frames = ((((self.i16(
                (self.i32(screen + field::Results_score) + field::MissionScore_elapsed)
                    + field::ResultTime_seconds,
            ) as i32)
                + ((self.i16(
                    (self.i32(screen + field::Results_score) + field::MissionScore_elapsed)
                        + field::ResultTime_minutes,
                ) as i32)
                    * 60))
                * 10)
                + (self.i16(
                    (self.i32(screen + field::Results_score) + field::MissionScore_elapsed)
                        + field::ResultTime_tenths,
                ) as i32))
                * 3;
            self.memcpy(
                previous,
                ((data::profileData + field::SaveProfile_records) + index * 360)
                    + field::MissionRecords_times,
                180,
            );
            i = 0;
            'cycle2: while i < 5 {
                if self.i32(
                    ((((data::profileData + field::SaveProfile_records) + index * 360)
                        + field::MissionRecords_times)
                        + i * 36)
                        + field::MissionRecord_value,
                ) > frames
                {
                    row = i;
                    self.put_i32(
                        ((((data::profileData + field::SaveProfile_records) + index * 360)
                            + field::MissionRecords_times)
                            + i * 36)
                            + field::MissionRecord_value,
                        frames,
                    );
                    self.put_i32(
                        ((((data::profileData + field::SaveProfile_records) + index * 360)
                            + field::MissionRecords_times)
                            + i * 36)
                            + field::MissionRecord_rank,
                        self.i32(screen + field::Results_rank),
                    );
                    self.put_i8(
                        ((((data::profileData + field::SaveProfile_records) + index * 360)
                            + field::MissionRecords_times)
                            + i * 36)
                            + field::MissionRecord_difficulty,
                        self.i16(data::difficulty) as i8,
                    );
                    self.put_i8(
                        ((((data::profileData + field::SaveProfile_records) + index * 360)
                            + field::MissionRecords_times)
                            + i * 36)
                            + field::MissionRecord_character,
                        self.getPlayerCharacter(self.i32(data::localPlayerSlot)) as i8,
                    );
                    self.memcpy(
                        ((((data::profileData + field::SaveProfile_records) + index * 360)
                            + field::MissionRecords_times)
                            + i * 36)
                            + field::MissionRecord_name,
                        data::profileData + field::SaveProfile_name,
                        24,
                    );
                    self.put_u16(
                        ((((data::profileData + field::SaveProfile_records) + index * 360)
                            + field::MissionRecords_times)
                            + i * 36)
                            + field::MissionRecord_nameLength,
                        self.u16(data::profileData + field::SaveProfile_nameLength),
                    );
                    break 'cycle2;
                }
                i = i.wrapping_add(1);
            }
            if row != -1 {
                self.memcpy(
                    (((data::profileData + field::SaveProfile_records) + index * 360)
                        + field::MissionRecords_times)
                        + (row + 1) * 36,
                    previous + row * 36,
                    (((5 - 1) - row) as u32).wrapping_mul(36),
                );
            }
        }
        row
    }
}
