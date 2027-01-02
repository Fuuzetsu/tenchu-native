use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn drawRankingScore(&self, x: i32, y: i32, mut score: i32, mut color: u32) {
        let locals = self.locals(16);
        let digits = locals.at(0);
        self.memset(digits, 0, 12);
        self.put_i32(digits + 0, 0);
        self.setDepthMode(0, 0);
        self.bindTexture(173);
        self.setBlendMode(1);
        if score < 0 {
            color = 0xff1818ff;
            self.drawSprite((x - 16) as i16, y as i16, 0, 24, 32, 0, 128, 24, 32, color);
        }
        score = if score < 0 { -score } else { score };
        self.put_i32(digits + 0, score / 100);
        score = score % 100;
        self.put_i32(digits + 4, score / 10);
        self.put_i32(digits + 8, score % 10);
        if self.i32(digits + 0) != 0 {
            self.drawSprite(
                x as i16,
                y as i16,
                0,
                24,
                32,
                (self.i32(digits + 0) * 24) as u16,
                160,
                24,
                32,
                color,
            );
            self.drawSprite(
                (x + 12) as i16,
                y as i16,
                0,
                24,
                32,
                (self.i32(digits + 4) * 24) as u16,
                160,
                24,
                32,
                color,
            );
            self.drawSprite(
                (x + 24) as i16,
                y as i16,
                0,
                24,
                32,
                (self.i32(digits + 8) * 24) as u16,
                160,
                24,
                32,
                color,
            );
        } else if self.i32(digits + 4) != 0 {
            self.drawSprite(
                (x + 12) as i16,
                y as i16,
                0,
                24,
                32,
                (self.i32(digits + 4) * 24) as u16,
                160,
                24,
                32,
                color,
            );
            self.drawSprite(
                (x + 24) as i16,
                y as i16,
                0,
                24,
                32,
                (self.i32(digits + 8) * 24) as u16,
                160,
                24,
                32,
                color,
            );
        } else {
            self.drawSprite(
                (x + 24) as i16,
                y as i16,
                0,
                24,
                32,
                (self.i32(digits + 8) * 24) as u16,
                160,
                24,
                32,
                color,
            );
        }
    }
    pub(crate) fn drawRankingTime(&self, x: i32, y: i32, mut frames: i32) {
        let locals = self.locals(32);
        let digits = locals.at(0);
        self.memset(digits, 0, 24);
        self.put_i32(digits + 0, 9);
        self.put_i32(digits + 4, 9);
        self.put_i32(digits + 8, 9);
        self.put_i32(digits + 12, 9);
        self.put_i32(digits + 16, 9);
        self.put_i32(digits + 20, 9);
        if frames < 0x1a5e0 {
            self.put_i32(digits + 0, frames / 0x4650);
            frames = frames % 0x4650;
            self.put_i32(digits + 4, frames / 1800);
            frames = frames % 1800;
            self.put_i32(digits + 8, frames / 300);
            frames = frames % 300;
            self.put_i32(digits + 12, frames / 30);
            frames = frames % 30;
            self.put_i32(digits + 16, frames / 3);
        }
        self.setDepthMode(0, 0);
        self.bindTexture(173);
        self.setBlendMode(1);
        self.drawSprite(
            x as i16,
            y as i16,
            0,
            16,
            24,
            (self.i32(digits + 0) * 24) as u16,
            160,
            24,
            32,
            0xffffffff,
        );
        self.drawSprite(
            (x + 8) as i16,
            y as i16,
            0,
            16,
            24,
            (self.i32(digits + 4) * 24) as u16,
            160,
            24,
            32,
            0xffffffff,
        );
        self.drawSprite(
            (x + 16) as i16,
            y as i16,
            0,
            16,
            24,
            24,
            128,
            24,
            32,
            0xffffffff,
        );
        self.drawSprite(
            (x + 24) as i16,
            y as i16,
            0,
            16,
            24,
            (self.i32(digits + 8) * 24) as u16,
            160,
            24,
            32,
            0xffffffff,
        );
        self.drawSprite(
            (x + 32) as i16,
            y as i16,
            0,
            16,
            24,
            (self.i32(digits + 12) * 24) as u16,
            160,
            24,
            32,
            0xffffffff,
        );
        self.drawSprite(
            (x + 40) as i16,
            y as i16,
            0,
            12,
            24,
            240,
            160,
            16,
            32,
            0xffffffff,
        );
        self.drawSprite(
            (x + 48) as i16,
            y as i16,
            0,
            16,
            24,
            (self.i32(digits + 16) * 24) as u16,
            160,
            24,
            32,
            0xffffffff,
        );
    }
    pub(crate) fn drawRanking(&self, ranking: i32) {
        let locals = self.locals(48);
        let mut profile: i32 = 0;
        let mut record: i32 = 0;
        let mut tileX: i32 = 0;
        let mut i: i32 = 0;
        let mut tileY: i32 = 0;
        let mut cursorX: i32 = 0;
        let mut cursorY: i32 = 0;
        let selected = locals.at(0);
        let arrows = locals.at(16);
        let cursor = locals.at(32);
        profile = data::profileData;
        self.memset(selected, 0, 12);
        self.put_i32(selected + 0, 8);
        self.put_i32(selected + 4, 136);
        self.put_i32(selected + 8, 232);
        self.memset(arrows, 0, 12);
        self.put_i32(arrows + 0, 48);
        self.put_i32(arrows + 4, 160);
        self.put_i32(arrows + 8, 256);
        self.memset(cursor, 0, 12);
        self.put_i32(cursor + 0, 116);
        self.put_i32(cursor + 4, 204);
        self.put_i32(cursor + 8, 292);
        self.put_f32(
            data::rankingArrow,
            if (0.25f32 + self.f32(data::rankingArrow)) < 0.0f32 {
                4.0f32
            } else if (0.25f32 + self.f32(data::rankingArrow)) > 4.0f32 {
                0.0f32
            } else {
                0.25f32 + self.f32(data::rankingArrow)
            },
        );
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.bindTexture(176);
        self.drawSprite(0, 0, 0, 480, 256, 0, 0, 480, 256, 0xffffffff);
        self.drawRectangle(0, 256, 0, 480, 272, 0xff000000);
        self.bindTexture(177);
        if !(self.i32(ranking + field::Ranking_byTime) != 0)
            && (self.u16(
                ((((profile + field::SaveProfile_records)
                    + self.i32(ranking + field::Ranking_mission) * 360)
                    + field::MissionRecords_scores)
                    + 0)
                    + field::MissionRecord_nameLength,
            ) != 0)
        {
            self.drawSprite(112, 16, 0, 256, 256, 0, 0, 256, 256, 0xffc0c0c0);
        } else if self.u16(
            ((((profile + field::SaveProfile_records)
                + self.i32(ranking + field::Ranking_mission) * 360)
                + field::MissionRecords_times)
                + 0)
                + field::MissionRecord_nameLength,
        ) != 0
        {
            self.drawSprite(112, 16, 0, 256, 256, 0, 0, 256, 256, 0xffc0c0c0);
        }
        self.bindTexture(173);
        self.drawSprite(112, 240, 0, 32, 32, 64, 32, 32, 32, 0xffffffff);
        self.drawSprite(128, 240, 0, 32, 32, 96, 32, 32, 32, 0xffffffff);
        self.drawSprite(288, 240, 0, 32, 32, 32, 0, 32, 32, 0xffffffff);
        self.drawSprite(160, 248, 0, 64, 16, 128, 48, 64, 16, 0xffffffff);
        self.drawSprite(320, 248, 0, 64, 16, 128, 16, 64, 16, 0xffffffff);
        self.bindTexture(173);
        self.drawSprite(
            self.i32(selected + self.i32(ranking + field::Ranking_column) * 4) as i16,
            0,
            0,
            96,
            56,
            160,
            72,
            96,
            56,
            0xffffffff,
        );
        self.drawSprite(
            0,
            8,
            0,
            128,
            48,
            (128 * self.i32(ranking + field::Ranking_byTime)) as u16,
            192,
            128,
            48,
            0xffffffff,
        );
        tileX = self.i32(ranking + field::Ranking_story) / 3;
        tileY = self.i32(ranking + field::Ranking_story) % 3;
        self.drawSprite(
            136,
            16,
            0,
            80,
            32,
            (352 + (80 * tileX)) as u16,
            (160 + (32 * tileY)) as u16,
            80,
            32,
            0xffffffff,
        );
        tileX = self.i32(ranking + field::Ranking_stage) / 4;
        tileY = self.i32(ranking + field::Ranking_stage) % 4;
        self.bindTexture(174);
        self.drawSprite(
            240,
            16,
            0,
            64,
            32,
            (320 + (64 * tileX)) as u16,
            (384 + (32 * tileY)) as u16,
            64,
            32,
            0xffffffff,
        );
        self.bindTexture(174);
        match self.i32(ranking + field::Ranking_story) {
            0 => {
                self.drawSprite(
                    304,
                    16,
                    0,
                    160,
                    32,
                    0,
                    (0 + (self.i32(ranking + field::Ranking_stage) * 32)) as u16,
                    160,
                    32,
                    0xffffffff,
                );
            }
            1 => {
                self.drawSprite(
                    304,
                    16,
                    0,
                    160,
                    32,
                    0,
                    (256 + (self.i32(ranking + field::Ranking_stage) * 32)) as u16,
                    160,
                    32,
                    0xffffffff,
                );
            }
            2 => {
                self.drawSprite(
                    304,
                    16,
                    0,
                    160,
                    32,
                    160,
                    (0 + (self.i32(ranking + field::Ranking_stage) * 32)) as u16,
                    160,
                    32,
                    0xffffffff,
                );
            }
            3 => {
                self.drawSprite(
                    304,
                    16,
                    0,
                    160,
                    32,
                    160,
                    (256 + (self.i32(ranking + field::Ranking_stage) * 32)) as u16,
                    160,
                    32,
                    0xffffffff,
                );
            }
            4 => {
                self.drawSprite(
                    304,
                    16,
                    0,
                    160,
                    32,
                    320,
                    (0 + (self.i32(ranking + field::Ranking_stage) * 32)) as u16,
                    160,
                    32,
                    0xffffffff,
                );
            }
            5 => {
                self.drawSprite(
                    304,
                    16,
                    0,
                    160,
                    32,
                    320,
                    (256 + (self.i32(ranking + field::Ranking_stage) * 32)) as u16,
                    160,
                    32,
                    0xffffffff,
                );
            }
            _ => {}
        }
        self.bindTexture(173);
        self.drawSprite(
            368,
            48,
            0,
            96,
            32,
            256,
            (160 + (32 * self.i32(ranking + field::Ranking_page))) as u16,
            96,
            32,
            0xffffffff,
        );
        self.bindTexture(173);
        self.drawSprite(
            self.i32(arrows + self.i32(ranking + field::Ranking_column) * 4) as i16,
            (-self.f32(data::rankingArrow)) as i16,
            0,
            32,
            16,
            64,
            0,
            32,
            16,
            0xffffffff,
        );
        self.drawSprite(
            self.i32(arrows + self.i32(ranking + field::Ranking_column) * 4) as i16,
            (48.0f32 + self.f32(data::rankingArrow)) as i16,
            0,
            32,
            16,
            64,
            16,
            32,
            16,
            0xffffffff,
        );
        cursorY = 0;
        cursorX = self.i32(cursor + self.i32(ranking + field::Ranking_column) * 4);
        cursorX =
            cursorX + self.i32(data::cursorShiftX + self.i32(ranking + field::Ranking_flash) * 4);
        cursorY =
            cursorY + self.i32(data::cursorShiftY + self.i32(ranking + field::Ranking_flash) * 4);
        self.bindTexture(173);
        self.drawSprite(
            cursorX as i16,
            cursorY as i16,
            0,
            32,
            48,
            64,
            64,
            32,
            48,
            0xffffffff,
        );
        if self.i32(ranking + field::Ranking_flash) != 0 {
            self.put_i32(
                ranking + field::Ranking_flash,
                self.i32(ranking + field::Ranking_flash).wrapping_sub(1),
            );
        }
        if self.i32(ranking + field::Ranking_browse) == 1 {
            match self.i32(ranking + field::Ranking_column) {
                0 => {
                    self.drawSprite(
                        (128.0f32 + self.f32(data::rankingArrow)) as i16,
                        16,
                        0,
                        16,
                        32,
                        112,
                        0,
                        16,
                        32,
                        0xffffffff,
                    );
                }
                1 => {
                    self.drawSprite(
                        (216.0f32 + self.f32(data::rankingArrow)) as i16,
                        16,
                        0,
                        16,
                        32,
                        112,
                        0,
                        16,
                        32,
                        0xffffffff,
                    );
                    self.drawSprite(
                        (120.0f32 - self.f32(data::rankingArrow)) as i16,
                        16,
                        0,
                        16,
                        32,
                        96,
                        0,
                        16,
                        32,
                        0xffffffff,
                    );
                }
                2 => {
                    self.drawSprite(
                        (216.0f32 - self.f32(data::rankingArrow)) as i16,
                        16,
                        0,
                        16,
                        32,
                        96,
                        0,
                        16,
                        32,
                        0xffffffff,
                    );
                }
                _ => {}
            }
        }
        self.bindTexture(173);
        i = 0;
        'cycle3: while i < 5 {
            self.drawSprite(
                56,
                (80 + (32 * i)) as i16,
                0,
                64,
                32,
                256,
                (32 * i) as u16,
                64,
                32,
                0xffffffff,
            );
            i = i.wrapping_add(1);
        }
        self.bindTexture(173);
        if !(self.i32(ranking + field::Ranking_byTime) != 0)
            && (self.i32(ranking + field::Ranking_scoreRow) != -1)
        {
            self.drawSprite(
                112,
                (80 + (32 * self.i32(ranking + field::Ranking_scoreRow))) as i16,
                0,
                208,
                32,
                48,
                128,
                208,
                32,
                0xffffffff,
            );
        } else if (self.i32(ranking + field::Ranking_byTime) == 1)
            && (self.i32(ranking + field::Ranking_timeRow) != -1)
        {
            self.drawSprite(
                112,
                (80 + (32 * self.i32(ranking + field::Ranking_timeRow))) as i16,
                0,
                208,
                32,
                48,
                128,
                208,
                32,
                0xffffffff,
            );
        }
        i = 0;
        'cycle4: while i < 5 {
            if !(self.i32(ranking + field::Ranking_byTime) != 0) {
                record = (((profile + field::SaveProfile_records)
                    + self.i32(ranking + field::Ranking_mission) * 360)
                    + field::MissionRecords_scores)
                    + i * 36;
                if !(self.u16(record + field::MissionRecord_nameLength) != 0) {
                    break 'cycle4;
                }
                self.drawRankingScore(
                    340,
                    80 + (32 * i),
                    self.i32(record + field::MissionRecord_value),
                    0xffffffff,
                );
            } else {
                record = (((profile + field::SaveProfile_records)
                    + self.i32(ranking + field::Ranking_mission) * 360)
                    + field::MissionRecords_times)
                    + i * 36;
                if !(self.u16(record + field::MissionRecord_nameLength) != 0) {
                    break 'cycle4;
                }
                self.drawRankingTime(
                    320,
                    84 + (32 * i),
                    self.i32(record + field::MissionRecord_value),
                );
            }
            self.setFontSize(16, 16);
            self.setFontColor(255, 0, 0, 0);
            self.drawText(
                122.0f32,
                (90 + (32 * i)) as f32,
                record + field::MissionRecord_name,
                self.u16(record + field::MissionRecord_nameLength) as i32,
                0,
                0,
            );
            self.setFontColor(255, 255, 255, 255);
            self.drawText(
                120.0f32,
                (88 + (32 * i)) as f32,
                record + field::MissionRecord_name,
                self.u16(record + field::MissionRecord_nameLength) as i32,
                0,
                0,
            );
            self.resetFont();
            match self.i32(ranking + field::Ranking_page) {
                0 => {
                    tileY = self
                        .profileVariant(self.i8(record + field::MissionRecord_character) as i32)
                        - 2;
                    if tileY == 3 {
                        tileY = 0;
                    }
                    self.bindTexture(173);
                    self.drawSprite(
                        384,
                        (84 + (32 * i)) as i16,
                        0,
                        64,
                        24,
                        (320 + (64 * tileY)) as u16,
                        (24 * self.i32(record + field::MissionRecord_rank)) as u16,
                        64,
                        24,
                        0xffffffff,
                    );
                }
                1 => {
                    tileX = (self.i8(record + field::MissionRecord_character) as i32) / 10;
                    tileY = (self.i8(record + field::MissionRecord_character) as i32) % 10;
                    self.bindTexture(175);
                    self.drawSprite(
                        384,
                        (84 + (32 * i)) as i16,
                        0,
                        64,
                        24,
                        (64 * tileX) as u16,
                        (24 * tileY) as u16,
                        64,
                        24,
                        0xffffffff,
                    );
                }
                2 => {
                    self.bindTexture(173);
                    self.drawSprite(
                        384,
                        (84 + (32 * i)) as i16,
                        0,
                        64,
                        24,
                        192,
                        (24 * (self.i8(record + field::MissionRecord_difficulty) as i32)) as u16,
                        64,
                        24,
                        0xffffffff,
                    );
                }
                _ => {}
            }
            i = i.wrapping_add(1);
        }
    }
}
