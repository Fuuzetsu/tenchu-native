use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn drawResultValues(&self, screen: i32) {
        let locals = self.locals(816);
        let ranks = locals.at(0);
        let boxes = locals.at(320);
        let mut label: i32 = 0;
        self.memset(ranks, 0, 320);
        self.put_f32(ranks + 0, 0.0f32);
        self.put_f32(ranks + 4, 96.0f32);
        self.put_f32(ranks + 8, 96.0f32);
        self.put_f32(ranks + 12, 32.0f32);
        self.put_f32(ranks + 16, 0.0f32);
        self.put_f32(ranks + 20, 128.0f32);
        self.put_f32(ranks + 24, 96.0f32);
        self.put_f32(ranks + 28, 32.0f32);
        self.put_f32(ranks + 32, 0.0f32);
        self.put_f32(ranks + 36, 160.0f32);
        self.put_f32(ranks + 40, 96.0f32);
        self.put_f32(ranks + 44, 32.0f32);
        self.put_f32(ranks + 48, 0.0f32);
        self.put_f32(ranks + 52, 192.0f32);
        self.put_f32(ranks + 56, 96.0f32);
        self.put_f32(ranks + 60, 32.0f32);
        self.put_f32(ranks + 64, 0.0f32);
        self.put_f32(ranks + 68, 224.0f32);
        self.put_f32(ranks + 72, 96.0f32);
        self.put_f32(ranks + 76, 32.0f32);
        self.put_f32(ranks + 80, 96.0f32);
        self.put_f32(ranks + 84, 96.0f32);
        self.put_f32(ranks + 88, 96.0f32);
        self.put_f32(ranks + 92, 32.0f32);
        self.put_f32(ranks + 96, 96.0f32);
        self.put_f32(ranks + 100, 128.0f32);
        self.put_f32(ranks + 104, 96.0f32);
        self.put_f32(ranks + 108, 32.0f32);
        self.put_f32(ranks + 112, 96.0f32);
        self.put_f32(ranks + 116, 160.0f32);
        self.put_f32(ranks + 120, 96.0f32);
        self.put_f32(ranks + 124, 32.0f32);
        self.put_f32(ranks + 128, 96.0f32);
        self.put_f32(ranks + 132, 192.0f32);
        self.put_f32(ranks + 136, 96.0f32);
        self.put_f32(ranks + 140, 32.0f32);
        self.put_f32(ranks + 144, 96.0f32);
        self.put_f32(ranks + 148, 224.0f32);
        self.put_f32(ranks + 152, 96.0f32);
        self.put_f32(ranks + 156, 32.0f32);
        self.put_f32(ranks + 160, 192.0f32);
        self.put_f32(ranks + 164, 96.0f32);
        self.put_f32(ranks + 168, 96.0f32);
        self.put_f32(ranks + 172, 32.0f32);
        self.put_f32(ranks + 176, 192.0f32);
        self.put_f32(ranks + 180, 128.0f32);
        self.put_f32(ranks + 184, 96.0f32);
        self.put_f32(ranks + 188, 32.0f32);
        self.put_f32(ranks + 192, 192.0f32);
        self.put_f32(ranks + 196, 160.0f32);
        self.put_f32(ranks + 200, 96.0f32);
        self.put_f32(ranks + 204, 32.0f32);
        self.put_f32(ranks + 208, 192.0f32);
        self.put_f32(ranks + 212, 192.0f32);
        self.put_f32(ranks + 216, 96.0f32);
        self.put_f32(ranks + 220, 32.0f32);
        self.put_f32(ranks + 224, 192.0f32);
        self.put_f32(ranks + 228, 224.0f32);
        self.put_f32(ranks + 232, 96.0f32);
        self.put_f32(ranks + 236, 32.0f32);
        self.put_f32(ranks + 240, 0.0f32);
        self.put_f32(ranks + 244, 96.0f32);
        self.put_f32(ranks + 248, 96.0f32);
        self.put_f32(ranks + 252, 32.0f32);
        self.put_f32(ranks + 256, 0.0f32);
        self.put_f32(ranks + 260, 128.0f32);
        self.put_f32(ranks + 264, 96.0f32);
        self.put_f32(ranks + 268, 32.0f32);
        self.put_f32(ranks + 272, 0.0f32);
        self.put_f32(ranks + 276, 160.0f32);
        self.put_f32(ranks + 280, 96.0f32);
        self.put_f32(ranks + 284, 32.0f32);
        self.put_f32(ranks + 288, 0.0f32);
        self.put_f32(ranks + 292, 192.0f32);
        self.put_f32(ranks + 296, 96.0f32);
        self.put_f32(ranks + 300, 32.0f32);
        self.put_f32(ranks + 304, 0.0f32);
        self.put_f32(ranks + 308, 224.0f32);
        self.put_f32(ranks + 312, 96.0f32);
        self.put_f32(ranks + 316, 32.0f32);
        self.memset(boxes, 0, 496);
        self.put_i32(boxes + 0, 304);
        self.put_i32(boxes + 4, 48);
        self.put_i32(boxes + 8, 16);
        self.put_i32(boxes + 12, 24);
        self.put_i32(boxes + 16, 312);
        self.put_i32(boxes + 20, 48);
        self.put_i32(boxes + 24, 16);
        self.put_i32(boxes + 28, 24);
        self.put_i32(boxes + 32, 320);
        self.put_i32(boxes + 36, 48);
        self.put_i32(boxes + 40, 16);
        self.put_i32(boxes + 44, 24);
        self.put_i32(boxes + 48, 304);
        self.put_i32(boxes + 52, 72);
        self.put_i32(boxes + 56, 16);
        self.put_i32(boxes + 60, 24);
        self.put_i32(boxes + 64, 312);
        self.put_i32(boxes + 68, 72);
        self.put_i32(boxes + 72, 16);
        self.put_i32(boxes + 76, 24);
        self.put_i32(boxes + 80, 320);
        self.put_i32(boxes + 84, 72);
        self.put_i32(boxes + 88, 16);
        self.put_i32(boxes + 92, 24);
        self.put_i32(boxes + 96, 296);
        self.put_i32(boxes + 100, 96);
        self.put_i32(boxes + 104, 16);
        self.put_i32(boxes + 108, 24);
        self.put_i32(boxes + 112, 304);
        self.put_i32(boxes + 116, 96);
        self.put_i32(boxes + 120, 16);
        self.put_i32(boxes + 124, 24);
        self.put_i32(boxes + 128, 312);
        self.put_i32(boxes + 132, 96);
        self.put_i32(boxes + 136, 16);
        self.put_i32(boxes + 140, 24);
        self.put_i32(boxes + 144, 320);
        self.put_i32(boxes + 148, 96);
        self.put_i32(boxes + 152, 16);
        self.put_i32(boxes + 156, 24);
        self.put_i32(boxes + 160, 296);
        self.put_i32(boxes + 164, 120);
        self.put_i32(boxes + 168, 16);
        self.put_i32(boxes + 172, 24);
        self.put_i32(boxes + 176, 304);
        self.put_i32(boxes + 180, 120);
        self.put_i32(boxes + 184, 16);
        self.put_i32(boxes + 188, 24);
        self.put_i32(boxes + 192, 312);
        self.put_i32(boxes + 196, 120);
        self.put_i32(boxes + 200, 16);
        self.put_i32(boxes + 204, 24);
        self.put_i32(boxes + 208, 320);
        self.put_i32(boxes + 212, 120);
        self.put_i32(boxes + 216, 16);
        self.put_i32(boxes + 220, 24);
        self.put_i32(boxes + 224, 296);
        self.put_i32(boxes + 228, 144);
        self.put_i32(boxes + 232, 16);
        self.put_i32(boxes + 236, 24);
        self.put_i32(boxes + 240, 304);
        self.put_i32(boxes + 244, 144);
        self.put_i32(boxes + 248, 16);
        self.put_i32(boxes + 252, 24);
        self.put_i32(boxes + 256, 312);
        self.put_i32(boxes + 260, 144);
        self.put_i32(boxes + 264, 16);
        self.put_i32(boxes + 268, 24);
        self.put_i32(boxes + 272, 320);
        self.put_i32(boxes + 276, 144);
        self.put_i32(boxes + 280, 16);
        self.put_i32(boxes + 284, 24);
        self.put_i32(boxes + 288, 296);
        self.put_i32(boxes + 292, 176);
        self.put_i32(boxes + 296, 16);
        self.put_i32(boxes + 300, 24);
        self.put_i32(boxes + 304, 304);
        self.put_i32(boxes + 308, 176);
        self.put_i32(boxes + 312, 16);
        self.put_i32(boxes + 316, 24);
        self.put_i32(boxes + 320, 312);
        self.put_i32(boxes + 324, 176);
        self.put_i32(boxes + 328, 16);
        self.put_i32(boxes + 332, 24);
        self.put_i32(boxes + 336, 320);
        self.put_i32(boxes + 340, 176);
        self.put_i32(boxes + 344, 16);
        self.put_i32(boxes + 348, 24);
        self.put_i32(boxes + 352, 264);
        self.put_i32(boxes + 356, 200);
        self.put_i32(boxes + 360, 16);
        self.put_i32(boxes + 364, 24);
        self.put_i32(boxes + 368, 272);
        self.put_i32(boxes + 372, 200);
        self.put_i32(boxes + 376, 16);
        self.put_i32(boxes + 380, 24);
        self.put_i32(boxes + 384, 284);
        self.put_i32(boxes + 388, 200);
        self.put_i32(boxes + 392, 16);
        self.put_i32(boxes + 396, 24);
        self.put_i32(boxes + 400, 296);
        self.put_i32(boxes + 404, 200);
        self.put_i32(boxes + 408, 16);
        self.put_i32(boxes + 412, 24);
        self.put_i32(boxes + 416, 304);
        self.put_i32(boxes + 420, 200);
        self.put_i32(boxes + 424, 16);
        self.put_i32(boxes + 428, 24);
        self.put_i32(boxes + 432, 312);
        self.put_i32(boxes + 436, 200);
        self.put_i32(boxes + 440, 16);
        self.put_i32(boxes + 444, 24);
        self.put_i32(boxes + 448, 320);
        self.put_i32(boxes + 452, 200);
        self.put_i32(boxes + 456, 16);
        self.put_i32(boxes + 460, 24);
        self.put_i32(boxes + 464, 336);
        self.put_i32(boxes + 468, 144);
        self.put_i32(boxes + 472, 112);
        self.put_i32(boxes + 476, 96);
        self.put_i32(boxes + 480, 352);
        self.put_i32(boxes + 484, 184);
        self.put_i32(boxes + 488, 96);
        self.put_i32(boxes + 492, 32);
        self.bindTexture(263);
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        if self.i32((screen + field::Results_visible) + 0) != 0 {
            self.drawResultNumber(
                (self.i16(
                    self.i32(screen + field::Results_score) + field::MissionScore_stealthPoints,
                ) as i32)
                    + (self.i16(
                        self.i32(screen + field::Results_score)
                            + field::MissionScore_approachPoints,
                    ) as i32),
                boxes + 0,
                3,
                0,
            );
        }
        if self.i32((screen + field::Results_visible) + 4) != 0 {
            self.drawResultNumber(
                self.i16(self.i32(screen + field::Results_score) + field::MissionScore_normalPoints)
                    as i32,
                boxes + 48,
                3,
                0,
            );
        }
        if self.i32((screen + field::Results_visible) + 8) != 0 {
            self.drawResultNumber(
                self.i16(
                    self.i32(screen + field::Results_score) + field::MissionScore_detectionPoints,
                ) as i32,
                boxes + 96,
                4,
                1,
            );
        }
        if self.i32((screen + field::Results_visible) + 12) != 0 {
            self.drawResultNumber(
                self.i16(
                    self.i32(screen + field::Results_score) + field::MissionScore_civilianPoints,
                ) as i32,
                boxes + 160,
                4,
                1,
            );
        }
        if self.i32((screen + field::Results_visible) + 16) != 0 {
            self.drawResultNumber(
                self.i16(self.i32(screen + field::Results_score) + field::MissionScore_adjustments)
                    as i32,
                boxes + 224,
                4,
                1,
            );
        }
        if self.i32((screen + field::Results_visible) + 20) != 0 {
            self.drawResultNumber(
                self.i16(self.i32(screen + field::Results_score) + field::MissionScore_total)
                    as i32,
                boxes + 288,
                4,
                1,
            );
        }
        self.drawResultNumber(
            self.i16(
                (self.i32(screen + field::Results_score) + field::MissionScore_elapsed)
                    + field::ResultTime_minutes,
            ) as i32,
            boxes + 352,
            2,
            0,
        );
        self.drawSprite(
            self.i32((boxes + (22 + 2) * 16) + field::ResultRect_x) as i16,
            self.i32((boxes + (22 + 2) * 16) + field::ResultRect_y) as i16,
            0,
            self.i32((boxes + (22 + 2) * 16) + field::ResultRect_width) as i16,
            self.i32((boxes + (22 + 2) * 16) + field::ResultRect_height) as i16,
            464,
            88,
            16,
            24,
            0xffffffff,
        );
        self.drawResultNumber(
            (self.i16(
                (self.i32(screen + field::Results_score) + field::MissionScore_elapsed)
                    + field::ResultTime_seconds,
            ) as i32)
                / 10,
            boxes + (22 + 3) * 16,
            1,
            0,
        );
        self.drawResultNumber(
            (self.i16(
                (self.i32(screen + field::Results_score) + field::MissionScore_elapsed)
                    + field::ResultTime_seconds,
            ) as i32)
                % 10,
            boxes + (22 + 4) * 16,
            1,
            0,
        );
        self.drawSprite(
            self.i32((boxes + (22 + 5) * 16) + field::ResultRect_x) as i16,
            self.i32((boxes + (22 + 5) * 16) + field::ResultRect_y) as i16,
            0,
            self.i32((boxes + (22 + 5) * 16) + field::ResultRect_width) as i16,
            self.i32((boxes + (22 + 5) * 16) + field::ResultRect_height) as i16,
            480,
            88,
            16,
            24,
            0xffffffff,
        );
        self.drawResultNumber(
            self.i16(
                (self.i32(screen + field::Results_score) + field::MissionScore_elapsed)
                    + field::ResultTime_tenths,
            ) as i32,
            boxes + (22 + 6) * 16,
            1,
            0,
        );
        if self.i32((screen + field::Results_visible) + 24) != 0 {
            self.drawSprite(
                self.i32((boxes + 464) + field::ResultRect_x) as i16,
                self.i32((boxes + 464) + field::ResultRect_y) as i16,
                0,
                self.i32((boxes + 464) + field::ResultRect_width) as i16,
                self.i32((boxes + 464) + field::ResultRect_height) as i16,
                128,
                0,
                112,
                96,
                0xffffffff,
            );
            label = self.i32(screen + field::Results_rank)
                + (self.i32(screen + field::Results_variant) * 5);
            self.drawSprite(
                self.i32((boxes + 480) + field::ResultRect_x) as i16,
                self.i32((boxes + 480) + field::ResultRect_y) as i16,
                0,
                self.i32((boxes + 480) + field::ResultRect_width) as i16,
                self.i32((boxes + 480) + field::ResultRect_height) as i16,
                self.f32((ranks + label * 16) + field::ResultUV_u) as u16,
                self.f32((ranks + label * 16) + field::ResultUV_v) as u16,
                self.f32((ranks + label * 16) + field::ResultUV_width) as u16,
                self.f32((ranks + label * 16) + field::ResultUV_height) as u16,
                0xffffffff,
            );
        }
    }
    pub(crate) fn drawDetailHeader(&self, detail: i32) {
        let locals = self.locals(560);
        let ranks = locals.at(0);
        let boxes = locals.at(320);
        let mut i: i32 = 0;
        let mut label: i32 = 0;
        self.memset(ranks, 0, 320);
        self.put_f32(ranks + 0, 0.0f32);
        self.put_f32(ranks + 4, 96.0f32);
        self.put_f32(ranks + 8, 96.0f32);
        self.put_f32(ranks + 12, 32.0f32);
        self.put_f32(ranks + 16, 0.0f32);
        self.put_f32(ranks + 20, 128.0f32);
        self.put_f32(ranks + 24, 96.0f32);
        self.put_f32(ranks + 28, 32.0f32);
        self.put_f32(ranks + 32, 0.0f32);
        self.put_f32(ranks + 36, 160.0f32);
        self.put_f32(ranks + 40, 96.0f32);
        self.put_f32(ranks + 44, 32.0f32);
        self.put_f32(ranks + 48, 0.0f32);
        self.put_f32(ranks + 52, 192.0f32);
        self.put_f32(ranks + 56, 96.0f32);
        self.put_f32(ranks + 60, 32.0f32);
        self.put_f32(ranks + 64, 0.0f32);
        self.put_f32(ranks + 68, 224.0f32);
        self.put_f32(ranks + 72, 96.0f32);
        self.put_f32(ranks + 76, 32.0f32);
        self.put_f32(ranks + 80, 96.0f32);
        self.put_f32(ranks + 84, 96.0f32);
        self.put_f32(ranks + 88, 96.0f32);
        self.put_f32(ranks + 92, 32.0f32);
        self.put_f32(ranks + 96, 96.0f32);
        self.put_f32(ranks + 100, 128.0f32);
        self.put_f32(ranks + 104, 96.0f32);
        self.put_f32(ranks + 108, 32.0f32);
        self.put_f32(ranks + 112, 96.0f32);
        self.put_f32(ranks + 116, 160.0f32);
        self.put_f32(ranks + 120, 96.0f32);
        self.put_f32(ranks + 124, 32.0f32);
        self.put_f32(ranks + 128, 96.0f32);
        self.put_f32(ranks + 132, 192.0f32);
        self.put_f32(ranks + 136, 96.0f32);
        self.put_f32(ranks + 140, 32.0f32);
        self.put_f32(ranks + 144, 96.0f32);
        self.put_f32(ranks + 148, 224.0f32);
        self.put_f32(ranks + 152, 96.0f32);
        self.put_f32(ranks + 156, 32.0f32);
        self.put_f32(ranks + 160, 192.0f32);
        self.put_f32(ranks + 164, 96.0f32);
        self.put_f32(ranks + 168, 96.0f32);
        self.put_f32(ranks + 172, 32.0f32);
        self.put_f32(ranks + 176, 192.0f32);
        self.put_f32(ranks + 180, 128.0f32);
        self.put_f32(ranks + 184, 96.0f32);
        self.put_f32(ranks + 188, 32.0f32);
        self.put_f32(ranks + 192, 192.0f32);
        self.put_f32(ranks + 196, 160.0f32);
        self.put_f32(ranks + 200, 96.0f32);
        self.put_f32(ranks + 204, 32.0f32);
        self.put_f32(ranks + 208, 192.0f32);
        self.put_f32(ranks + 212, 192.0f32);
        self.put_f32(ranks + 216, 96.0f32);
        self.put_f32(ranks + 220, 32.0f32);
        self.put_f32(ranks + 224, 192.0f32);
        self.put_f32(ranks + 228, 224.0f32);
        self.put_f32(ranks + 232, 96.0f32);
        self.put_f32(ranks + 236, 32.0f32);
        self.put_f32(ranks + 240, 0.0f32);
        self.put_f32(ranks + 244, 96.0f32);
        self.put_f32(ranks + 248, 96.0f32);
        self.put_f32(ranks + 252, 32.0f32);
        self.put_f32(ranks + 256, 0.0f32);
        self.put_f32(ranks + 260, 128.0f32);
        self.put_f32(ranks + 264, 96.0f32);
        self.put_f32(ranks + 268, 32.0f32);
        self.put_f32(ranks + 272, 0.0f32);
        self.put_f32(ranks + 276, 160.0f32);
        self.put_f32(ranks + 280, 96.0f32);
        self.put_f32(ranks + 284, 32.0f32);
        self.put_f32(ranks + 288, 0.0f32);
        self.put_f32(ranks + 292, 192.0f32);
        self.put_f32(ranks + 296, 96.0f32);
        self.put_f32(ranks + 300, 32.0f32);
        self.put_f32(ranks + 304, 0.0f32);
        self.put_f32(ranks + 308, 224.0f32);
        self.put_f32(ranks + 312, 96.0f32);
        self.put_f32(ranks + 316, 32.0f32);
        self.memset(boxes, 0, 240);
        self.put_i32(boxes + 0, 144);
        self.put_i32(boxes + 4, 176);
        self.put_i32(boxes + 8, 80);
        self.put_i32(boxes + 12, 24);
        self.put_i32(boxes + 16, 144);
        self.put_i32(boxes + 20, 200);
        self.put_i32(boxes + 24, 80);
        self.put_i32(boxes + 28, 24);
        self.put_i32(boxes + 32, 296);
        self.put_i32(boxes + 36, 176);
        self.put_i32(boxes + 40, 16);
        self.put_i32(boxes + 44, 24);
        self.put_i32(boxes + 48, 304);
        self.put_i32(boxes + 52, 176);
        self.put_i32(boxes + 56, 16);
        self.put_i32(boxes + 60, 24);
        self.put_i32(boxes + 64, 312);
        self.put_i32(boxes + 68, 176);
        self.put_i32(boxes + 72, 16);
        self.put_i32(boxes + 76, 24);
        self.put_i32(boxes + 80, 320);
        self.put_i32(boxes + 84, 176);
        self.put_i32(boxes + 88, 16);
        self.put_i32(boxes + 92, 24);
        self.put_i32(boxes + 96, 264);
        self.put_i32(boxes + 100, 200);
        self.put_i32(boxes + 104, 16);
        self.put_i32(boxes + 108, 24);
        self.put_i32(boxes + 112, 272);
        self.put_i32(boxes + 116, 200);
        self.put_i32(boxes + 120, 16);
        self.put_i32(boxes + 124, 24);
        self.put_i32(boxes + 128, 284);
        self.put_i32(boxes + 132, 200);
        self.put_i32(boxes + 136, 16);
        self.put_i32(boxes + 140, 24);
        self.put_i32(boxes + 144, 296);
        self.put_i32(boxes + 148, 200);
        self.put_i32(boxes + 152, 16);
        self.put_i32(boxes + 156, 24);
        self.put_i32(boxes + 160, 304);
        self.put_i32(boxes + 164, 200);
        self.put_i32(boxes + 168, 16);
        self.put_i32(boxes + 172, 24);
        self.put_i32(boxes + 176, 312);
        self.put_i32(boxes + 180, 200);
        self.put_i32(boxes + 184, 16);
        self.put_i32(boxes + 188, 24);
        self.put_i32(boxes + 192, 320);
        self.put_i32(boxes + 196, 200);
        self.put_i32(boxes + 200, 16);
        self.put_i32(boxes + 204, 24);
        self.put_i32(boxes + 208, 336);
        self.put_i32(boxes + 212, 144);
        self.put_i32(boxes + 216, 112);
        self.put_i32(boxes + 220, 96);
        self.put_i32(boxes + 224, 352);
        self.put_i32(boxes + 228, 184);
        self.put_i32(boxes + 232, 96);
        self.put_i32(boxes + 236, 32);
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        if self.i32(detail + field::ScoreDetail_step) == 400 {
            i = 0;
            'cycle1: while i < 15 {
                {
                    let place = (boxes + i * 16) + field::ResultRect_y;
                    self.put_i32(place, ((self.i32(place) as f32) + -168.0f32) as i32);
                };
                i = i.wrapping_add(1);
            }
            self.bindTexture(263);
            self.drawSprite(
                self.i32((boxes + 0) + field::ResultRect_x) as i16,
                self.i32((boxes + 0) + field::ResultRect_y) as i16,
                0,
                self.i32((boxes + 0) + field::ResultRect_width) as i16,
                self.i32((boxes + 0) + field::ResultRect_height) as i16,
                352,
                208,
                80,
                24,
                0xffffffff,
            );
            self.drawSprite(
                self.i32((boxes + 16) + field::ResultRect_x) as i16,
                self.i32((boxes + 16) + field::ResultRect_y) as i16,
                0,
                self.i32((boxes + 16) + field::ResultRect_width) as i16,
                self.i32((boxes + 16) + field::ResultRect_height) as i16,
                352,
                232,
                80,
                24,
                0xffffffff,
            );
            self.drawResultNumber(
                self.i16(self.i32(detail + field::ScoreDetail_score) + field::MissionScore_total)
                    as i32,
                boxes + 32,
                4,
                1,
            );
            self.drawResultNumber(
                self.i16(
                    (self.i32(detail + field::ScoreDetail_score) + field::MissionScore_elapsed)
                        + field::ResultTime_minutes,
                ) as i32,
                boxes + 96,
                2,
                0,
            );
            self.drawSprite(
                self.i32((boxes + (6 + 2) * 16) + field::ResultRect_x) as i16,
                self.i32((boxes + (6 + 2) * 16) + field::ResultRect_y) as i16,
                0,
                self.i32((boxes + (6 + 2) * 16) + field::ResultRect_width) as i16,
                self.i32((boxes + (6 + 2) * 16) + field::ResultRect_height) as i16,
                464,
                88,
                16,
                24,
                0xffffffff,
            );
            self.drawResultNumber(
                (self.i16(
                    (self.i32(detail + field::ScoreDetail_score) + field::MissionScore_elapsed)
                        + field::ResultTime_seconds,
                ) as i32)
                    / 10,
                boxes + (6 + 3) * 16,
                1,
                0,
            );
            self.drawResultNumber(
                (self.i16(
                    (self.i32(detail + field::ScoreDetail_score) + field::MissionScore_elapsed)
                        + field::ResultTime_seconds,
                ) as i32)
                    % 10,
                boxes + (6 + 4) * 16,
                1,
                0,
            );
            self.drawSprite(
                self.i32((boxes + (6 + 5) * 16) + field::ResultRect_x) as i16,
                self.i32((boxes + (6 + 5) * 16) + field::ResultRect_y) as i16,
                0,
                self.i32((boxes + (6 + 5) * 16) + field::ResultRect_width) as i16,
                self.i32((boxes + (6 + 5) * 16) + field::ResultRect_height) as i16,
                480,
                88,
                16,
                24,
                0xffffffff,
            );
            self.drawResultNumber(
                self.i16(
                    (self.i32(detail + field::ScoreDetail_score) + field::MissionScore_elapsed)
                        + field::ResultTime_tenths,
                ) as i32,
                boxes + (6 + 6) * 16,
                1,
                0,
            );
            self.drawSprite(
                self.i32((boxes + 208) + field::ResultRect_x) as i16,
                self.i32((boxes + 208) + field::ResultRect_y) as i16,
                0,
                self.i32((boxes + 208) + field::ResultRect_width) as i16,
                self.i32((boxes + 208) + field::ResultRect_height) as i16,
                128,
                0,
                112,
                96,
                0xffffffff,
            );
            label = self.i32(detail + field::ScoreDetail_rank)
                + (self.i32(detail + field::ScoreDetail_variant) * 5);
            self.drawSprite(
                self.i32((boxes + 224) + field::ResultRect_x) as i16,
                self.i32((boxes + 224) + field::ResultRect_y) as i16,
                0,
                self.i32((boxes + 224) + field::ResultRect_width) as i16,
                self.i32((boxes + 224) + field::ResultRect_height) as i16,
                self.f32((ranks + label * 16) + field::ResultUV_u) as u16,
                self.f32((ranks + label * 16) + field::ResultUV_v) as u16,
                self.f32((ranks + label * 16) + field::ResultUV_width) as u16,
                self.f32((ranks + label * 16) + field::ResultUV_height) as u16,
                0xffffffff,
            );
        } else {
            if self.i32(detail + field::ScoreDetail_sliding) == 1 {
                self.put_f32(
                    detail + field::ScoreDetail_offset,
                    if (self.f32(detail + field::ScoreDetail_offset)
                        + self.f32(detail + field::ScoreDetail_speed))
                        < -168.0f32
                    {
                        -168.0f32
                    } else if (self.f32(detail + field::ScoreDetail_offset)
                        + self.f32(detail + field::ScoreDetail_speed))
                        > 0.0f32
                    {
                        0.0f32
                    } else {
                        self.f32(detail + field::ScoreDetail_offset)
                            + self.f32(detail + field::ScoreDetail_speed)
                    },
                );
            }
            i = 0;
            'cycle2: while i < 15 {
                {
                    let place = (boxes + i * 16) + field::ResultRect_y;
                    self.put_i32(
                        place,
                        ((self.i32(place) as f32) + self.f32(detail + field::ScoreDetail_offset))
                            as i32,
                    );
                };
                i = i.wrapping_add(1);
            }
            self.bindTexture(263);
            self.drawSprite(
                self.i32((boxes + 0) + field::ResultRect_x) as i16,
                self.i32((boxes + 0) + field::ResultRect_y) as i16,
                0,
                self.i32((boxes + 0) + field::ResultRect_width) as i16,
                self.i32((boxes + 0) + field::ResultRect_height) as i16,
                352,
                208,
                80,
                24,
                0xffffffff,
            );
            self.drawSprite(
                self.i32((boxes + 16) + field::ResultRect_x) as i16,
                self.i32((boxes + 16) + field::ResultRect_y) as i16,
                0,
                self.i32((boxes + 16) + field::ResultRect_width) as i16,
                self.i32((boxes + 16) + field::ResultRect_height) as i16,
                352,
                232,
                80,
                24,
                0xffffffff,
            );
            self.drawResultNumber(
                self.i16(self.i32(detail + field::ScoreDetail_score) + field::MissionScore_total)
                    as i32,
                boxes + 32,
                4,
                1,
            );
            self.drawResultNumber(
                self.i16(
                    (self.i32(detail + field::ScoreDetail_score) + field::MissionScore_elapsed)
                        + field::ResultTime_minutes,
                ) as i32,
                boxes + 96,
                2,
                0,
            );
            self.drawSprite(
                self.i32((boxes + (6 + 2) * 16) + field::ResultRect_x) as i16,
                self.i32((boxes + (6 + 2) * 16) + field::ResultRect_y) as i16,
                0,
                self.i32((boxes + (6 + 2) * 16) + field::ResultRect_width) as i16,
                self.i32((boxes + (6 + 2) * 16) + field::ResultRect_height) as i16,
                464,
                88,
                16,
                24,
                0xffffffff,
            );
            self.drawResultNumber(
                (self.i16(
                    (self.i32(detail + field::ScoreDetail_score) + field::MissionScore_elapsed)
                        + field::ResultTime_seconds,
                ) as i32)
                    / 10,
                boxes + (6 + 3) * 16,
                1,
                0,
            );
            self.drawResultNumber(
                (self.i16(
                    (self.i32(detail + field::ScoreDetail_score) + field::MissionScore_elapsed)
                        + field::ResultTime_seconds,
                ) as i32)
                    % 10,
                boxes + (6 + 4) * 16,
                1,
                0,
            );
            self.drawSprite(
                self.i32((boxes + (6 + 5) * 16) + field::ResultRect_x) as i16,
                self.i32((boxes + (6 + 5) * 16) + field::ResultRect_y) as i16,
                0,
                self.i32((boxes + (6 + 5) * 16) + field::ResultRect_width) as i16,
                self.i32((boxes + (6 + 5) * 16) + field::ResultRect_height) as i16,
                480,
                88,
                16,
                24,
                0xffffffff,
            );
            self.drawResultNumber(
                self.i16(
                    (self.i32(detail + field::ScoreDetail_score) + field::MissionScore_elapsed)
                        + field::ResultTime_tenths,
                ) as i32,
                boxes + (6 + 6) * 16,
                1,
                0,
            );
            self.drawSprite(
                self.i32((boxes + 208) + field::ResultRect_x) as i16,
                self.i32((boxes + 208) + field::ResultRect_y) as i16,
                0,
                self.i32((boxes + 208) + field::ResultRect_width) as i16,
                self.i32((boxes + 208) + field::ResultRect_height) as i16,
                128,
                0,
                112,
                96,
                0xffffffff,
            );
            label = self.i32(detail + field::ScoreDetail_rank)
                + (self.i32(detail + field::ScoreDetail_variant) * 5);
            self.drawSprite(
                self.i32((boxes + 224) + field::ResultRect_x) as i16,
                self.i32((boxes + 224) + field::ResultRect_y) as i16,
                0,
                self.i32((boxes + 224) + field::ResultRect_width) as i16,
                self.i32((boxes + 224) + field::ResultRect_height) as i16,
                self.f32((ranks + label * 16) + field::ResultUV_u) as u16,
                self.f32((ranks + label * 16) + field::ResultUV_v) as u16,
                self.f32((ranks + label * 16) + field::ResultUV_width) as u16,
                self.f32((ranks + label * 16) + field::ResultUV_height) as u16,
                0xffffffff,
            );
        }
    }
    pub(crate) fn drawDetailValues(&self, detail: i32) {
        let locals = self.locals(1184);
        let boxes = locals.at(0);
        let rows = locals.at(560);
        let mut row: i32 = 0;
        let labels = locals.at(1040);
        self.memset(boxes, 0, 560);
        self.put_i32(boxes + 0, 144);
        self.put_i32(boxes + 4, 112);
        self.put_i32(boxes + 8, 16);
        self.put_i32(boxes + 12, 24);
        self.put_i32(boxes + 16, 152);
        self.put_i32(boxes + 20, 112);
        self.put_i32(boxes + 24, 16);
        self.put_i32(boxes + 28, 24);
        self.put_i32(boxes + 32, 144);
        self.put_i32(boxes + 36, 136);
        self.put_i32(boxes + 40, 16);
        self.put_i32(boxes + 44, 24);
        self.put_i32(boxes + 48, 152);
        self.put_i32(boxes + 52, 136);
        self.put_i32(boxes + 56, 16);
        self.put_i32(boxes + 60, 24);
        self.put_i32(boxes + 64, 144);
        self.put_i32(boxes + 68, 160);
        self.put_i32(boxes + 72, 16);
        self.put_i32(boxes + 76, 24);
        self.put_i32(boxes + 80, 152);
        self.put_i32(boxes + 84, 160);
        self.put_i32(boxes + 88, 16);
        self.put_i32(boxes + 92, 24);
        self.put_i32(boxes + 96, 120);
        self.put_i32(boxes + 100, 184);
        self.put_i32(boxes + 104, 16);
        self.put_i32(boxes + 108, 24);
        self.put_i32(boxes + 112, 128);
        self.put_i32(boxes + 116, 184);
        self.put_i32(boxes + 120, 16);
        self.put_i32(boxes + 124, 24);
        self.put_i32(boxes + 128, 120);
        self.put_i32(boxes + 132, 216);
        self.put_i32(boxes + 136, 16);
        self.put_i32(boxes + 140, 24);
        self.put_i32(boxes + 144, 128);
        self.put_i32(boxes + 148, 216);
        self.put_i32(boxes + 152, 16);
        self.put_i32(boxes + 156, 24);
        self.put_i32(boxes + 160, 144);
        self.put_i32(boxes + 164, 216);
        self.put_i32(boxes + 168, 16);
        self.put_i32(boxes + 172, 24);
        self.put_i32(boxes + 176, 152);
        self.put_i32(boxes + 180, 216);
        self.put_i32(boxes + 184, 16);
        self.put_i32(boxes + 188, 24);
        self.put_i32(boxes + 192, 216);
        self.put_i32(boxes + 196, 112);
        self.put_i32(boxes + 200, 16);
        self.put_i32(boxes + 204, 24);
        self.put_i32(boxes + 208, 224);
        self.put_i32(boxes + 212, 112);
        self.put_i32(boxes + 216, 16);
        self.put_i32(boxes + 220, 24);
        self.put_i32(boxes + 224, 232);
        self.put_i32(boxes + 228, 112);
        self.put_i32(boxes + 232, 16);
        self.put_i32(boxes + 236, 24);
        self.put_i32(boxes + 240, 216);
        self.put_i32(boxes + 244, 136);
        self.put_i32(boxes + 248, 16);
        self.put_i32(boxes + 252, 24);
        self.put_i32(boxes + 256, 224);
        self.put_i32(boxes + 260, 136);
        self.put_i32(boxes + 264, 16);
        self.put_i32(boxes + 268, 24);
        self.put_i32(boxes + 272, 232);
        self.put_i32(boxes + 276, 136);
        self.put_i32(boxes + 280, 16);
        self.put_i32(boxes + 284, 24);
        self.put_i32(boxes + 288, 216);
        self.put_i32(boxes + 292, 160);
        self.put_i32(boxes + 296, 16);
        self.put_i32(boxes + 300, 24);
        self.put_i32(boxes + 304, 224);
        self.put_i32(boxes + 308, 160);
        self.put_i32(boxes + 312, 16);
        self.put_i32(boxes + 316, 24);
        self.put_i32(boxes + 320, 232);
        self.put_i32(boxes + 324, 160);
        self.put_i32(boxes + 328, 16);
        self.put_i32(boxes + 332, 24);
        self.put_i32(boxes + 336, 208);
        self.put_i32(boxes + 340, 184);
        self.put_i32(boxes + 344, 16);
        self.put_i32(boxes + 348, 24);
        self.put_i32(boxes + 352, 216);
        self.put_i32(boxes + 356, 184);
        self.put_i32(boxes + 360, 16);
        self.put_i32(boxes + 364, 24);
        self.put_i32(boxes + 368, 224);
        self.put_i32(boxes + 372, 184);
        self.put_i32(boxes + 376, 16);
        self.put_i32(boxes + 380, 24);
        self.put_i32(boxes + 384, 232);
        self.put_i32(boxes + 388, 184);
        self.put_i32(boxes + 392, 16);
        self.put_i32(boxes + 396, 24);
        self.put_i32(boxes + 400, 208);
        self.put_i32(boxes + 404, 216);
        self.put_i32(boxes + 408, 16);
        self.put_i32(boxes + 412, 24);
        self.put_i32(boxes + 416, 216);
        self.put_i32(boxes + 420, 216);
        self.put_i32(boxes + 424, 16);
        self.put_i32(boxes + 428, 24);
        self.put_i32(boxes + 432, 224);
        self.put_i32(boxes + 436, 216);
        self.put_i32(boxes + 440, 16);
        self.put_i32(boxes + 444, 24);
        self.put_i32(boxes + 448, 232);
        self.put_i32(boxes + 452, 216);
        self.put_i32(boxes + 456, 16);
        self.put_i32(boxes + 460, 24);
        self.put_i32(boxes + 464, 400);
        self.put_i32(boxes + 468, 216);
        self.put_i32(boxes + 472, 16);
        self.put_i32(boxes + 476, 24);
        self.put_i32(boxes + 480, 408);
        self.put_i32(boxes + 484, 216);
        self.put_i32(boxes + 488, 16);
        self.put_i32(boxes + 492, 24);
        self.put_i32(boxes + 496, 416);
        self.put_i32(boxes + 500, 216);
        self.put_i32(boxes + 504, 16);
        self.put_i32(boxes + 508, 24);
        self.put_i32(boxes + 512, 424);
        self.put_i32(boxes + 516, 216);
        self.put_i32(boxes + 520, 16);
        self.put_i32(boxes + 524, 24);
        self.put_i32(boxes + 528, 144);
        self.put_i32(boxes + 532, 184);
        self.put_i32(boxes + 536, 16);
        self.put_i32(boxes + 540, 24);
        self.put_i32(boxes + 544, 152);
        self.put_i32(boxes + 548, 184);
        self.put_i32(boxes + 552, 16);
        self.put_i32(boxes + 556, 24);
        self.memset(rows, 0, 480);
        self.put_i32(rows + 0, 296);
        self.put_i32(rows + 4, 64);
        self.put_i32(rows + 8, 128);
        self.put_i32(rows + 12, 24);
        self.put_i32(rows + 16, 400);
        self.put_i32(rows + 20, 64);
        self.put_i32(rows + 24, 16);
        self.put_i32(rows + 28, 24);
        self.put_i32(rows + 32, 408);
        self.put_i32(rows + 36, 64);
        self.put_i32(rows + 40, 16);
        self.put_i32(rows + 44, 24);
        self.put_i32(rows + 48, 416);
        self.put_i32(rows + 52, 64);
        self.put_i32(rows + 56, 16);
        self.put_i32(rows + 60, 24);
        self.put_i32(rows + 64, 424);
        self.put_i32(rows + 68, 64);
        self.put_i32(rows + 72, 16);
        self.put_i32(rows + 76, 24);
        self.put_i32(rows + 80, 296);
        self.put_i32(rows + 84, 88);
        self.put_i32(rows + 88, 128);
        self.put_i32(rows + 92, 24);
        self.put_i32(rows + 96, 400);
        self.put_i32(rows + 100, 88);
        self.put_i32(rows + 104, 16);
        self.put_i32(rows + 108, 24);
        self.put_i32(rows + 112, 408);
        self.put_i32(rows + 116, 88);
        self.put_i32(rows + 120, 16);
        self.put_i32(rows + 124, 24);
        self.put_i32(rows + 128, 416);
        self.put_i32(rows + 132, 88);
        self.put_i32(rows + 136, 16);
        self.put_i32(rows + 140, 24);
        self.put_i32(rows + 144, 424);
        self.put_i32(rows + 148, 88);
        self.put_i32(rows + 152, 16);
        self.put_i32(rows + 156, 24);
        self.put_i32(rows + 160, 296);
        self.put_i32(rows + 164, 112);
        self.put_i32(rows + 168, 128);
        self.put_i32(rows + 172, 24);
        self.put_i32(rows + 176, 400);
        self.put_i32(rows + 180, 112);
        self.put_i32(rows + 184, 16);
        self.put_i32(rows + 188, 24);
        self.put_i32(rows + 192, 408);
        self.put_i32(rows + 196, 112);
        self.put_i32(rows + 200, 16);
        self.put_i32(rows + 204, 24);
        self.put_i32(rows + 208, 416);
        self.put_i32(rows + 212, 112);
        self.put_i32(rows + 216, 16);
        self.put_i32(rows + 220, 24);
        self.put_i32(rows + 224, 424);
        self.put_i32(rows + 228, 112);
        self.put_i32(rows + 232, 16);
        self.put_i32(rows + 236, 24);
        self.put_i32(rows + 240, 296);
        self.put_i32(rows + 244, 136);
        self.put_i32(rows + 248, 128);
        self.put_i32(rows + 252, 24);
        self.put_i32(rows + 256, 400);
        self.put_i32(rows + 260, 136);
        self.put_i32(rows + 264, 16);
        self.put_i32(rows + 268, 24);
        self.put_i32(rows + 272, 408);
        self.put_i32(rows + 276, 136);
        self.put_i32(rows + 280, 16);
        self.put_i32(rows + 284, 24);
        self.put_i32(rows + 288, 416);
        self.put_i32(rows + 292, 136);
        self.put_i32(rows + 296, 16);
        self.put_i32(rows + 300, 24);
        self.put_i32(rows + 304, 424);
        self.put_i32(rows + 308, 136);
        self.put_i32(rows + 312, 16);
        self.put_i32(rows + 316, 24);
        self.put_i32(rows + 320, 296);
        self.put_i32(rows + 324, 160);
        self.put_i32(rows + 328, 128);
        self.put_i32(rows + 332, 24);
        self.put_i32(rows + 336, 400);
        self.put_i32(rows + 340, 160);
        self.put_i32(rows + 344, 16);
        self.put_i32(rows + 348, 24);
        self.put_i32(rows + 352, 408);
        self.put_i32(rows + 356, 160);
        self.put_i32(rows + 360, 16);
        self.put_i32(rows + 364, 24);
        self.put_i32(rows + 368, 416);
        self.put_i32(rows + 372, 160);
        self.put_i32(rows + 376, 16);
        self.put_i32(rows + 380, 24);
        self.put_i32(rows + 384, 424);
        self.put_i32(rows + 388, 160);
        self.put_i32(rows + 392, 16);
        self.put_i32(rows + 396, 24);
        self.put_i32(rows + 400, 296);
        self.put_i32(rows + 404, 184);
        self.put_i32(rows + 408, 128);
        self.put_i32(rows + 412, 24);
        self.put_i32(rows + 416, 400);
        self.put_i32(rows + 420, 184);
        self.put_i32(rows + 424, 16);
        self.put_i32(rows + 428, 24);
        self.put_i32(rows + 432, 408);
        self.put_i32(rows + 436, 184);
        self.put_i32(rows + 440, 16);
        self.put_i32(rows + 444, 24);
        self.put_i32(rows + 448, 416);
        self.put_i32(rows + 452, 184);
        self.put_i32(rows + 456, 16);
        self.put_i32(rows + 460, 24);
        self.put_i32(rows + 464, 424);
        self.put_i32(rows + 468, 184);
        self.put_i32(rows + 472, 16);
        self.put_i32(rows + 476, 24);
        row = 0;
        self.memset(labels, 0, 144);
        self.put_f32(labels + 0, 0.0f32);
        self.put_f32(labels + 4, 0.0f32);
        self.put_f32(labels + 8, 128.0f32);
        self.put_f32(labels + 12, 24.0f32);
        self.put_f32(labels + 16, 0.0f32);
        self.put_f32(labels + 20, 24.0f32);
        self.put_f32(labels + 24, 128.0f32);
        self.put_f32(labels + 28, 24.0f32);
        self.put_f32(labels + 32, 0.0f32);
        self.put_f32(labels + 36, 48.0f32);
        self.put_f32(labels + 40, 128.0f32);
        self.put_f32(labels + 44, 24.0f32);
        self.put_f32(labels + 48, 0.0f32);
        self.put_f32(labels + 52, 72.0f32);
        self.put_f32(labels + 56, 128.0f32);
        self.put_f32(labels + 60, 24.0f32);
        self.put_f32(labels + 64, 0.0f32);
        self.put_f32(labels + 68, 96.0f32);
        self.put_f32(labels + 72, 128.0f32);
        self.put_f32(labels + 76, 24.0f32);
        self.put_f32(labels + 80, 128.0f32);
        self.put_f32(labels + 84, 0.0f32);
        self.put_f32(labels + 88, 128.0f32);
        self.put_f32(labels + 92, 24.0f32);
        self.put_f32(labels + 96, 128.0f32);
        self.put_f32(labels + 100, 24.0f32);
        self.put_f32(labels + 104, 128.0f32);
        self.put_f32(labels + 108, 24.0f32);
        self.put_f32(labels + 112, 128.0f32);
        self.put_f32(labels + 116, 48.0f32);
        self.put_f32(labels + 120, 128.0f32);
        self.put_f32(labels + 124, 24.0f32);
        self.put_f32(labels + 128, 128.0f32);
        self.put_f32(labels + 132, 72.0f32);
        self.put_f32(labels + 136, 128.0f32);
        self.put_f32(labels + 140, 24.0f32);
        self.bindTexture(263);
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.drawResultNumber(
            self.i16(self.i32(detail + field::ScoreDetail_score) + field::MissionScore_stealthKills)
                as i32,
            boxes + 0,
            2,
            0,
        );
        self.drawResultNumber(
            self.i16(
                self.i32(detail + field::ScoreDetail_score) + field::MissionScore_stealthPoints,
            ) as i32,
            boxes + 192,
            3,
            0,
        );
        self.drawResultNumber(
            self.i16(
                self.i32(detail + field::ScoreDetail_score) + field::MissionScore_approachPoints,
            ) as i32,
            boxes + 240,
            3,
            0,
        );
        self.drawResultNumber(
            self.i16(self.i32(detail + field::ScoreDetail_score) + field::MissionScore_normalKills)
                as i32,
            boxes + 64,
            2,
            0,
        );
        self.drawResultNumber(
            self.i16(self.i32(detail + field::ScoreDetail_score) + field::MissionScore_normalPoints)
                as i32,
            boxes + 288,
            3,
            0,
        );
        self.drawResultNumber(
            self.i16(
                self.i32(detail + field::ScoreDetail_score) + field::MissionScore_civilianPoints,
            ) as i32,
            boxes + 336,
            4,
            1,
        );
        self.drawResultNumber(
            self.i16(self.i32(detail + field::ScoreDetail_score) + field::MissionScore_deadEnemies)
                as i32,
            boxes + 128,
            2,
            0,
        );
        self.drawResultNumber(
            self.i16(self.i32(detail + field::ScoreDetail_score) + field::MissionScore_enemies)
                as i32,
            boxes + 160,
            2,
            0,
        );
        self.drawResultNumber(
            (((self.i16(
                self.i32(detail + field::ScoreDetail_score) + field::MissionScore_stealthPoints,
            ) as i32)
                + (self.i16(
                    self.i32(detail + field::ScoreDetail_score)
                        + field::MissionScore_approachPoints,
                ) as i32))
                + (self.i16(
                    self.i32(detail + field::ScoreDetail_score) + field::MissionScore_normalPoints,
                ) as i32))
                + (self.i16(
                    self.i32(detail + field::ScoreDetail_score)
                        + field::MissionScore_civilianPoints,
                ) as i32),
            boxes + 400,
            4,
            1,
        );
        if (self.i16(self.i32(detail + field::ScoreDetail_score) + field::MissionScore_retries)
            as i32)
            > 0
        {
            self.bindTexture(264);
            self.drawSprite(
                self.i32((rows + (row * 5) * 16) + field::ResultRect_x) as i16,
                self.i32((rows + (row * 5) * 16) + field::ResultRect_y) as i16,
                0,
                self.i32((rows + (row * 5) * 16) + field::ResultRect_width) as i16,
                self.i32((rows + (row * 5) * 16) + field::ResultRect_height) as i16,
                self.f32((labels + 128) + field::ResultUV_u) as u16,
                self.f32((labels + 128) + field::ResultUV_v) as u16,
                self.f32((labels + 128) + field::ResultUV_width) as u16,
                self.f32((labels + 128) + field::ResultUV_height) as u16,
                0xffffffff,
            );
            self.bindTexture(263);
            self.drawResultNumber(
                self.i16(
                    self.i32(detail + field::ScoreDetail_score) + field::MissionScore_retryPoints,
                ) as i32,
                rows + ((row * 5) + 1) * 16,
                4,
                1,
            );
            row = row.wrapping_add(1);
        }
        if (self.i16(self.i32(detail + field::ScoreDetail_score) + field::MissionScore_alertPenalty)
            as i32)
            > 0
        {
            self.bindTexture(264);
            self.drawSprite(
                self.i32((rows + (row * 5) * 16) + field::ResultRect_x) as i16,
                self.i32((rows + (row * 5) * 16) + field::ResultRect_y) as i16,
                0,
                self.i32((rows + (row * 5) * 16) + field::ResultRect_width) as i16,
                self.i32((rows + (row * 5) * 16) + field::ResultRect_height) as i16,
                self.f32((labels + 112) + field::ResultUV_u) as u16,
                self.f32((labels + 112) + field::ResultUV_v) as u16,
                self.f32((labels + 112) + field::ResultUV_width) as u16,
                self.f32((labels + 112) + field::ResultUV_height) as u16,
                0xffffffff,
            );
            self.bindTexture(263);
            self.drawResultNumber(
                self.i16(
                    self.i32(detail + field::ScoreDetail_score) + field::MissionScore_alertPoints,
                ) as i32,
                rows + ((row * 5) + 1) * 16,
                4,
                1,
            );
            row = row.wrapping_add(1);
        }
        if (self.i16(self.i32(detail + field::ScoreDetail_score) + field::MissionScore_undetected)
            as i32)
            > 0
        {
            self.bindTexture(264);
            self.drawSprite(
                self.i32((rows + (row * 5) * 16) + field::ResultRect_x) as i16,
                self.i32((rows + (row * 5) * 16) + field::ResultRect_y) as i16,
                0,
                self.i32((rows + (row * 5) * 16) + field::ResultRect_width) as i16,
                self.i32((rows + (row * 5) * 16) + field::ResultRect_height) as i16,
                self.f32((labels + 0) + field::ResultUV_u) as u16,
                self.f32((labels + 0) + field::ResultUV_v) as u16,
                self.f32((labels + 0) + field::ResultUV_width) as u16,
                self.f32((labels + 0) + field::ResultUV_height) as u16,
                0xffffffff,
            );
            self.bindTexture(263);
            self.drawResultNumber(
                self.i16(
                    self.i32(detail + field::ScoreDetail_score) + field::MissionScore_undetected,
                ) as i32,
                rows + ((row * 5) + 1) * 16,
                4,
                1,
            );
            row = row.wrapping_add(1);
        }
        if (self.i16(self.i32(detail + field::ScoreDetail_score) + field::MissionScore_noItems)
            as i32)
            > 0
        {
            self.bindTexture(264);
            self.drawSprite(
                self.i32((rows + (row * 5) * 16) + field::ResultRect_x) as i16,
                self.i32((rows + (row * 5) * 16) + field::ResultRect_y) as i16,
                0,
                self.i32((rows + (row * 5) * 16) + field::ResultRect_width) as i16,
                self.i32((rows + (row * 5) * 16) + field::ResultRect_height) as i16,
                self.f32((labels + 16) + field::ResultUV_u) as u16,
                self.f32((labels + 16) + field::ResultUV_v) as u16,
                self.f32((labels + 16) + field::ResultUV_width) as u16,
                self.f32((labels + 16) + field::ResultUV_height) as u16,
                0xffffffff,
            );
            self.bindTexture(263);
            self.drawResultNumber(
                self.i16(self.i32(detail + field::ScoreDetail_score) + field::MissionScore_noItems)
                    as i32,
                rows + ((row * 5) + 1) * 16,
                4,
                1,
            );
            row = row.wrapping_add(1);
        }
        if (self.i16(self.i32(detail + field::ScoreDetail_score) + field::MissionScore_undamaged)
            as i32)
            > 0
        {
            self.bindTexture(264);
            self.drawSprite(
                self.i32((rows + (row * 5) * 16) + field::ResultRect_x) as i16,
                self.i32((rows + (row * 5) * 16) + field::ResultRect_y) as i16,
                0,
                self.i32((rows + (row * 5) * 16) + field::ResultRect_width) as i16,
                self.i32((rows + (row * 5) * 16) + field::ResultRect_height) as i16,
                self.f32((labels + 32) + field::ResultUV_u) as u16,
                self.f32((labels + 32) + field::ResultUV_v) as u16,
                self.f32((labels + 32) + field::ResultUV_width) as u16,
                self.f32((labels + 32) + field::ResultUV_height) as u16,
                0xffffffff,
            );
            self.bindTexture(263);
            self.drawResultNumber(
                self.i16(
                    self.i32(detail + field::ScoreDetail_score) + field::MissionScore_undamaged,
                ) as i32,
                rows + ((row * 5) + 1) * 16,
                4,
                1,
            );
            row = row.wrapping_add(1);
        }
        if (self.i16(self.i32(detail + field::ScoreDetail_score) + field::MissionScore_untouched)
            as i32)
            > 0
        {
            self.bindTexture(264);
            self.drawSprite(
                self.i32((rows + (row * 5) * 16) + field::ResultRect_x) as i16,
                self.i32((rows + (row * 5) * 16) + field::ResultRect_y) as i16,
                0,
                self.i32((rows + (row * 5) * 16) + field::ResultRect_width) as i16,
                self.i32((rows + (row * 5) * 16) + field::ResultRect_height) as i16,
                self.f32((labels + 80) + field::ResultUV_u) as u16,
                self.f32((labels + 80) + field::ResultUV_v) as u16,
                self.f32((labels + 80) + field::ResultUV_width) as u16,
                self.f32((labels + 80) + field::ResultUV_height) as u16,
                0xffffffff,
            );
            self.bindTexture(263);
            self.drawResultNumber(
                self.i16(
                    self.i32(detail + field::ScoreDetail_score) + field::MissionScore_untouched,
                ) as i32,
                rows + ((row * 5) + 1) * 16,
                4,
                1,
            );
            row = row.wrapping_add(1);
        }
        if (self.i16(self.i32(detail + field::ScoreDetail_score) + field::MissionScore_allStealth)
            as i32)
            > 0
        {
            self.bindTexture(264);
            self.drawSprite(
                self.i32((rows + (row * 5) * 16) + field::ResultRect_x) as i16,
                self.i32((rows + (row * 5) * 16) + field::ResultRect_y) as i16,
                0,
                self.i32((rows + (row * 5) * 16) + field::ResultRect_width) as i16,
                self.i32((rows + (row * 5) * 16) + field::ResultRect_height) as i16,
                self.f32((labels + 48) + field::ResultUV_u) as u16,
                self.f32((labels + 48) + field::ResultUV_v) as u16,
                self.f32((labels + 48) + field::ResultUV_width) as u16,
                self.f32((labels + 48) + field::ResultUV_height) as u16,
                0xffffffff,
            );
            self.bindTexture(263);
            self.drawResultNumber(
                self.i16(
                    self.i32(detail + field::ScoreDetail_score) + field::MissionScore_allStealth,
                ) as i32,
                rows + ((row * 5) + 1) * 16,
                4,
                1,
            );
            row = row.wrapping_add(1);
        }
        if (self.i16(self.i32(detail + field::ScoreDetail_score) + field::MissionScore_allNormal)
            as i32)
            > 0
        {
            self.bindTexture(264);
            self.drawSprite(
                self.i32((rows + (row * 5) * 16) + field::ResultRect_x) as i16,
                self.i32((rows + (row * 5) * 16) + field::ResultRect_y) as i16,
                0,
                self.i32((rows + (row * 5) * 16) + field::ResultRect_width) as i16,
                self.i32((rows + (row * 5) * 16) + field::ResultRect_height) as i16,
                self.f32((labels + 64) + field::ResultUV_u) as u16,
                self.f32((labels + 64) + field::ResultUV_v) as u16,
                self.f32((labels + 64) + field::ResultUV_width) as u16,
                self.f32((labels + 64) + field::ResultUV_height) as u16,
                0xffffffff,
            );
            self.bindTexture(263);
            self.drawResultNumber(
                self.i16(
                    self.i32(detail + field::ScoreDetail_score) + field::MissionScore_allNormal,
                ) as i32,
                rows + ((row * 5) + 1) * 16,
                4,
                1,
            );
            row = row.wrapping_add(1);
        }
        if (self.i16(self.i32(detail + field::ScoreDetail_score) + field::MissionScore_markedKills)
            as i32)
            > 0
        {
            self.bindTexture(264);
            self.drawSprite(
                self.i32((rows + (row * 5) * 16) + field::ResultRect_x) as i16,
                self.i32((rows + (row * 5) * 16) + field::ResultRect_y) as i16,
                0,
                self.i32((rows + (row * 5) * 16) + field::ResultRect_width) as i16,
                self.i32((rows + (row * 5) * 16) + field::ResultRect_height) as i16,
                self.f32((labels + 96) + field::ResultUV_u) as u16,
                self.f32((labels + 96) + field::ResultUV_v) as u16,
                self.f32((labels + 96) + field::ResultUV_width) as u16,
                self.f32((labels + 96) + field::ResultUV_height) as u16,
                0xffffffff,
            );
            self.bindTexture(263);
            self.drawResultNumber(
                self.i16(
                    self.i32(detail + field::ScoreDetail_score) + field::MissionScore_markedKills,
                ) as i32,
                rows + ((row * 5) + 1) * 16,
                4,
                1,
            );
            row = row.wrapping_add(1);
        }
        self.bindTexture(263);
        self.drawResultNumber(
            self.i16(self.i32(detail + field::ScoreDetail_score) + field::MissionScore_adjustments)
                as i32,
            boxes + 464,
            4,
            1,
        );
    }
    pub(crate) fn drawRewardItems(&self, panel: i32) {
        let locals = self.locals(1392);
        let boxes = locals.at(0);
        let counts = locals.at(192);
        let icons = locals.at(336);
        let names = locals.at(688);
        let descriptions = locals.at(1040);
        let mut i: i32 = 0;
        let mut region: i32 = 0;
        let mut region2: i32 = 0;
        let mut region3: i32 = 0;
        let mut region4: i32 = 0;
        self.memset(boxes, 0, 192);
        self.put_i32(boxes + 0, 32);
        self.put_i32(boxes + 4, 76);
        self.put_i32(boxes + 8, 32);
        self.put_i32(boxes + 12, 32);
        self.put_i32(boxes + 16, 80);
        self.put_i32(boxes + 20, 76);
        self.put_i32(boxes + 24, 32);
        self.put_i32(boxes + 28, 32);
        self.put_i32(boxes + 32, 128);
        self.put_i32(boxes + 36, 76);
        self.put_i32(boxes + 40, 32);
        self.put_i32(boxes + 44, 32);
        self.put_i32(boxes + 48, 176);
        self.put_i32(boxes + 52, 76);
        self.put_i32(boxes + 56, 32);
        self.put_i32(boxes + 60, 32);
        self.put_i32(boxes + 64, 224);
        self.put_i32(boxes + 68, 76);
        self.put_i32(boxes + 72, 32);
        self.put_i32(boxes + 76, 32);
        self.put_i32(boxes + 80, 272);
        self.put_i32(boxes + 84, 76);
        self.put_i32(boxes + 88, 32);
        self.put_i32(boxes + 92, 32);
        self.put_i32(boxes + 96, 320);
        self.put_i32(boxes + 100, 76);
        self.put_i32(boxes + 104, 32);
        self.put_i32(boxes + 108, 32);
        self.put_i32(boxes + 112, 368);
        self.put_i32(boxes + 116, 76);
        self.put_i32(boxes + 120, 32);
        self.put_i32(boxes + 124, 32);
        self.put_i32(boxes + 128, 416);
        self.put_i32(boxes + 132, 76);
        self.put_i32(boxes + 136, 32);
        self.put_i32(boxes + 140, 32);
        self.put_i32(boxes + 144, 96);
        self.put_i32(boxes + 148, 150);
        self.put_i32(boxes + 152, 48);
        self.put_i32(boxes + 156, 48);
        self.put_i32(boxes + 160, 144);
        self.put_i32(boxes + 164, 146);
        self.put_i32(boxes + 168, 84);
        self.put_i32(boxes + 172, 32);
        self.put_i32(boxes + 176, 144);
        self.put_i32(boxes + 180, 166);
        self.put_i32(boxes + 184, 256);
        self.put_i32(boxes + 188, 32);
        self.memset(counts, 0, 144);
        self.put_i32(counts + 0, 56);
        self.put_i32(counts + 4, 84);
        self.put_i32(counts + 8, 16);
        self.put_i32(counts + 12, 24);
        self.put_i32(counts + 16, 104);
        self.put_i32(counts + 20, 84);
        self.put_i32(counts + 24, 16);
        self.put_i32(counts + 28, 24);
        self.put_i32(counts + 32, 152);
        self.put_i32(counts + 36, 84);
        self.put_i32(counts + 40, 16);
        self.put_i32(counts + 44, 24);
        self.put_i32(counts + 48, 200);
        self.put_i32(counts + 52, 84);
        self.put_i32(counts + 56, 16);
        self.put_i32(counts + 60, 24);
        self.put_i32(counts + 64, 248);
        self.put_i32(counts + 68, 84);
        self.put_i32(counts + 72, 16);
        self.put_i32(counts + 76, 24);
        self.put_i32(counts + 80, 296);
        self.put_i32(counts + 84, 84);
        self.put_i32(counts + 88, 16);
        self.put_i32(counts + 92, 24);
        self.put_i32(counts + 96, 344);
        self.put_i32(counts + 100, 84);
        self.put_i32(counts + 104, 16);
        self.put_i32(counts + 108, 24);
        self.put_i32(counts + 112, 392);
        self.put_i32(counts + 116, 84);
        self.put_i32(counts + 120, 16);
        self.put_i32(counts + 124, 24);
        self.put_i32(counts + 128, 440);
        self.put_i32(counts + 132, 84);
        self.put_i32(counts + 136, 16);
        self.put_i32(counts + 140, 24);
        self.memset(icons, 0, 352);
        self.put_f32(icons + 0, 0.0f32);
        self.put_f32(icons + 4, 0.0f32);
        self.put_f32(icons + 8, 32.0f32);
        self.put_f32(icons + 12, 32.0f32);
        self.put_f32(icons + 16, 32.0f32);
        self.put_f32(icons + 20, 0.0f32);
        self.put_f32(icons + 24, 32.0f32);
        self.put_f32(icons + 28, 32.0f32);
        self.put_f32(icons + 32, 64.0f32);
        self.put_f32(icons + 36, 0.0f32);
        self.put_f32(icons + 40, 32.0f32);
        self.put_f32(icons + 44, 32.0f32);
        self.put_f32(icons + 48, 96.0f32);
        self.put_f32(icons + 52, 0.0f32);
        self.put_f32(icons + 56, 32.0f32);
        self.put_f32(icons + 60, 32.0f32);
        self.put_f32(icons + 64, 128.0f32);
        self.put_f32(icons + 68, 0.0f32);
        self.put_f32(icons + 72, 32.0f32);
        self.put_f32(icons + 76, 32.0f32);
        self.put_f32(icons + 80, 160.0f32);
        self.put_f32(icons + 84, 0.0f32);
        self.put_f32(icons + 88, 32.0f32);
        self.put_f32(icons + 92, 32.0f32);
        self.put_f32(icons + 96, 192.0f32);
        self.put_f32(icons + 100, 0.0f32);
        self.put_f32(icons + 104, 32.0f32);
        self.put_f32(icons + 108, 32.0f32);
        self.put_f32(icons + 112, 224.0f32);
        self.put_f32(icons + 116, 0.0f32);
        self.put_f32(icons + 120, 32.0f32);
        self.put_f32(icons + 124, 32.0f32);
        self.put_f32(icons + 128, 0.0f32);
        self.put_f32(icons + 132, 32.0f32);
        self.put_f32(icons + 136, 32.0f32);
        self.put_f32(icons + 140, 32.0f32);
        self.put_f32(icons + 144, 32.0f32);
        self.put_f32(icons + 148, 32.0f32);
        self.put_f32(icons + 152, 32.0f32);
        self.put_f32(icons + 156, 32.0f32);
        self.put_f32(icons + 160, 64.0f32);
        self.put_f32(icons + 164, 32.0f32);
        self.put_f32(icons + 168, 32.0f32);
        self.put_f32(icons + 172, 32.0f32);
        self.put_f32(icons + 176, 96.0f32);
        self.put_f32(icons + 180, 32.0f32);
        self.put_f32(icons + 184, 32.0f32);
        self.put_f32(icons + 188, 32.0f32);
        self.put_f32(icons + 192, 128.0f32);
        self.put_f32(icons + 196, 32.0f32);
        self.put_f32(icons + 200, 32.0f32);
        self.put_f32(icons + 204, 32.0f32);
        self.put_f32(icons + 208, 160.0f32);
        self.put_f32(icons + 212, 32.0f32);
        self.put_f32(icons + 216, 32.0f32);
        self.put_f32(icons + 220, 32.0f32);
        self.put_f32(icons + 224, 192.0f32);
        self.put_f32(icons + 228, 32.0f32);
        self.put_f32(icons + 232, 32.0f32);
        self.put_f32(icons + 236, 32.0f32);
        self.put_f32(icons + 240, 224.0f32);
        self.put_f32(icons + 244, 32.0f32);
        self.put_f32(icons + 248, 32.0f32);
        self.put_f32(icons + 252, 32.0f32);
        self.put_f32(icons + 256, 0.0f32);
        self.put_f32(icons + 260, 64.0f32);
        self.put_f32(icons + 264, 32.0f32);
        self.put_f32(icons + 268, 32.0f32);
        self.put_f32(icons + 272, 32.0f32);
        self.put_f32(icons + 276, 64.0f32);
        self.put_f32(icons + 280, 32.0f32);
        self.put_f32(icons + 284, 32.0f32);
        self.put_f32(icons + 288, 64.0f32);
        self.put_f32(icons + 292, 64.0f32);
        self.put_f32(icons + 296, 32.0f32);
        self.put_f32(icons + 300, 32.0f32);
        self.put_f32(icons + 304, 96.0f32);
        self.put_f32(icons + 308, 64.0f32);
        self.put_f32(icons + 312, 32.0f32);
        self.put_f32(icons + 316, 32.0f32);
        self.put_f32(icons + 320, 128.0f32);
        self.put_f32(icons + 324, 64.0f32);
        self.put_f32(icons + 328, 32.0f32);
        self.put_f32(icons + 332, 32.0f32);
        self.put_f32(icons + 336, 160.0f32);
        self.put_f32(icons + 340, 64.0f32);
        self.put_f32(icons + 344, 32.0f32);
        self.put_f32(icons + 348, 32.0f32);
        self.memset(names, 0, 352);
        self.put_f32(names + 0, 0.0f32);
        self.put_f32(names + 4, 0.0f32);
        self.put_f32(names + 8, 84.0f32);
        self.put_f32(names + 12, 32.0f32);
        self.put_f32(names + 16, 0.0f32);
        self.put_f32(names + 20, 32.0f32);
        self.put_f32(names + 24, 84.0f32);
        self.put_f32(names + 28, 32.0f32);
        self.put_f32(names + 32, 0.0f32);
        self.put_f32(names + 36, 64.0f32);
        self.put_f32(names + 40, 84.0f32);
        self.put_f32(names + 44, 32.0f32);
        self.put_f32(names + 48, 0.0f32);
        self.put_f32(names + 52, 96.0f32);
        self.put_f32(names + 56, 84.0f32);
        self.put_f32(names + 60, 32.0f32);
        self.put_f32(names + 64, 0.0f32);
        self.put_f32(names + 68, 128.0f32);
        self.put_f32(names + 72, 84.0f32);
        self.put_f32(names + 76, 32.0f32);
        self.put_f32(names + 80, 0.0f32);
        self.put_f32(names + 84, 160.0f32);
        self.put_f32(names + 88, 84.0f32);
        self.put_f32(names + 92, 32.0f32);
        self.put_f32(names + 96, 0.0f32);
        self.put_f32(names + 100, 192.0f32);
        self.put_f32(names + 104, 84.0f32);
        self.put_f32(names + 108, 32.0f32);
        self.put_f32(names + 112, 0.0f32);
        self.put_f32(names + 116, 224.0f32);
        self.put_f32(names + 120, 84.0f32);
        self.put_f32(names + 124, 32.0f32);
        self.put_f32(names + 128, 84.0f32);
        self.put_f32(names + 132, 0.0f32);
        self.put_f32(names + 136, 84.0f32);
        self.put_f32(names + 140, 32.0f32);
        self.put_f32(names + 144, 84.0f32);
        self.put_f32(names + 148, 32.0f32);
        self.put_f32(names + 152, 84.0f32);
        self.put_f32(names + 156, 32.0f32);
        self.put_f32(names + 160, 84.0f32);
        self.put_f32(names + 164, 64.0f32);
        self.put_f32(names + 168, 84.0f32);
        self.put_f32(names + 172, 32.0f32);
        self.put_f32(names + 176, 84.0f32);
        self.put_f32(names + 180, 96.0f32);
        self.put_f32(names + 184, 84.0f32);
        self.put_f32(names + 188, 32.0f32);
        self.put_f32(names + 192, 84.0f32);
        self.put_f32(names + 196, 128.0f32);
        self.put_f32(names + 200, 84.0f32);
        self.put_f32(names + 204, 32.0f32);
        self.put_f32(names + 208, 84.0f32);
        self.put_f32(names + 212, 160.0f32);
        self.put_f32(names + 216, 84.0f32);
        self.put_f32(names + 220, 32.0f32);
        self.put_f32(names + 224, 84.0f32);
        self.put_f32(names + 228, 192.0f32);
        self.put_f32(names + 232, 84.0f32);
        self.put_f32(names + 236, 32.0f32);
        self.put_f32(names + 240, 84.0f32);
        self.put_f32(names + 244, 224.0f32);
        self.put_f32(names + 248, 84.0f32);
        self.put_f32(names + 252, 32.0f32);
        self.put_f32(names + 256, 168.0f32);
        self.put_f32(names + 260, 0.0f32);
        self.put_f32(names + 264, 84.0f32);
        self.put_f32(names + 268, 32.0f32);
        self.put_f32(names + 272, 168.0f32);
        self.put_f32(names + 276, 32.0f32);
        self.put_f32(names + 280, 84.0f32);
        self.put_f32(names + 284, 32.0f32);
        self.put_f32(names + 288, 168.0f32);
        self.put_f32(names + 292, 64.0f32);
        self.put_f32(names + 296, 84.0f32);
        self.put_f32(names + 300, 32.0f32);
        self.put_f32(names + 304, 168.0f32);
        self.put_f32(names + 308, 96.0f32);
        self.put_f32(names + 312, 84.0f32);
        self.put_f32(names + 316, 32.0f32);
        self.put_f32(names + 320, 168.0f32);
        self.put_f32(names + 324, 128.0f32);
        self.put_f32(names + 328, 84.0f32);
        self.put_f32(names + 332, 32.0f32);
        self.put_f32(names + 336, 168.0f32);
        self.put_f32(names + 340, 160.0f32);
        self.put_f32(names + 344, 84.0f32);
        self.put_f32(names + 348, 32.0f32);
        self.memset(descriptions, 0, 352);
        self.put_f32(descriptions + 0, 0.0f32);
        self.put_f32(descriptions + 4, 0.0f32);
        self.put_f32(descriptions + 8, 256.0f32);
        self.put_f32(descriptions + 12, 32.0f32);
        self.put_f32(descriptions + 16, 0.0f32);
        self.put_f32(descriptions + 20, 32.0f32);
        self.put_f32(descriptions + 24, 256.0f32);
        self.put_f32(descriptions + 28, 32.0f32);
        self.put_f32(descriptions + 32, 0.0f32);
        self.put_f32(descriptions + 36, 64.0f32);
        self.put_f32(descriptions + 40, 256.0f32);
        self.put_f32(descriptions + 44, 32.0f32);
        self.put_f32(descriptions + 48, 0.0f32);
        self.put_f32(descriptions + 52, 96.0f32);
        self.put_f32(descriptions + 56, 256.0f32);
        self.put_f32(descriptions + 60, 32.0f32);
        self.put_f32(descriptions + 64, 0.0f32);
        self.put_f32(descriptions + 68, 128.0f32);
        self.put_f32(descriptions + 72, 256.0f32);
        self.put_f32(descriptions + 76, 32.0f32);
        self.put_f32(descriptions + 80, 0.0f32);
        self.put_f32(descriptions + 84, 160.0f32);
        self.put_f32(descriptions + 88, 256.0f32);
        self.put_f32(descriptions + 92, 32.0f32);
        self.put_f32(descriptions + 96, 0.0f32);
        self.put_f32(descriptions + 100, 192.0f32);
        self.put_f32(descriptions + 104, 256.0f32);
        self.put_f32(descriptions + 108, 32.0f32);
        self.put_f32(descriptions + 112, 0.0f32);
        self.put_f32(descriptions + 116, 224.0f32);
        self.put_f32(descriptions + 120, 256.0f32);
        self.put_f32(descriptions + 124, 32.0f32);
        self.put_f32(descriptions + 128, 0.0f32);
        self.put_f32(descriptions + 132, 256.0f32);
        self.put_f32(descriptions + 136, 256.0f32);
        self.put_f32(descriptions + 140, 32.0f32);
        self.put_f32(descriptions + 144, 0.0f32);
        self.put_f32(descriptions + 148, 288.0f32);
        self.put_f32(descriptions + 152, 256.0f32);
        self.put_f32(descriptions + 156, 32.0f32);
        self.put_f32(descriptions + 160, 0.0f32);
        self.put_f32(descriptions + 164, 320.0f32);
        self.put_f32(descriptions + 168, 256.0f32);
        self.put_f32(descriptions + 172, 32.0f32);
        self.put_f32(descriptions + 176, 0.0f32);
        self.put_f32(descriptions + 180, 352.0f32);
        self.put_f32(descriptions + 184, 256.0f32);
        self.put_f32(descriptions + 188, 32.0f32);
        self.put_f32(descriptions + 192, 0.0f32);
        self.put_f32(descriptions + 196, 384.0f32);
        self.put_f32(descriptions + 200, 256.0f32);
        self.put_f32(descriptions + 204, 32.0f32);
        self.put_f32(descriptions + 208, 0.0f32);
        self.put_f32(descriptions + 212, 416.0f32);
        self.put_f32(descriptions + 216, 256.0f32);
        self.put_f32(descriptions + 220, 32.0f32);
        self.put_f32(descriptions + 224, 0.0f32);
        self.put_f32(descriptions + 228, 448.0f32);
        self.put_f32(descriptions + 232, 256.0f32);
        self.put_f32(descriptions + 236, 32.0f32);
        self.put_f32(descriptions + 240, 0.0f32);
        self.put_f32(descriptions + 244, 480.0f32);
        self.put_f32(descriptions + 248, 256.0f32);
        self.put_f32(descriptions + 252, 32.0f32);
        self.put_f32(descriptions + 256, 256.0f32);
        self.put_f32(descriptions + 260, 0.0f32);
        self.put_f32(descriptions + 264, 256.0f32);
        self.put_f32(descriptions + 268, 32.0f32);
        self.put_f32(descriptions + 272, 256.0f32);
        self.put_f32(descriptions + 276, 32.0f32);
        self.put_f32(descriptions + 280, 256.0f32);
        self.put_f32(descriptions + 284, 32.0f32);
        self.put_f32(descriptions + 288, 256.0f32);
        self.put_f32(descriptions + 292, 64.0f32);
        self.put_f32(descriptions + 296, 256.0f32);
        self.put_f32(descriptions + 300, 32.0f32);
        self.put_f32(descriptions + 304, 256.0f32);
        self.put_f32(descriptions + 308, 96.0f32);
        self.put_f32(descriptions + 312, 256.0f32);
        self.put_f32(descriptions + 316, 32.0f32);
        self.put_f32(descriptions + 320, 256.0f32);
        self.put_f32(descriptions + 324, 128.0f32);
        self.put_f32(descriptions + 328, 256.0f32);
        self.put_f32(descriptions + 332, 32.0f32);
        self.put_f32(descriptions + 336, 256.0f32);
        self.put_f32(descriptions + 340, 160.0f32);
        self.put_f32(descriptions + 344, 256.0f32);
        self.put_f32(descriptions + 348, 32.0f32);
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        i = 0;
        'cycle1: while i < self.i32(panel + field::RewardPanel_count) {
            self.bindTexture(275);
            region = icons
                + self.i32(
                    ((panel + field::RewardPanel_rewards) + i * 12) + field::ResultReward_icon,
                ) * 16;
            self.drawSprite(
                self.i32((boxes + i * 16) + field::ResultRect_x) as i16,
                self.i32((boxes + i * 16) + field::ResultRect_y) as i16,
                0,
                self.i32((boxes + i * 16) + field::ResultRect_width) as i16,
                self.i32((boxes + i * 16) + field::ResultRect_height) as i16,
                self.f32(region + field::ResultUV_u) as u16,
                self.f32(region + field::ResultUV_v) as u16,
                self.f32(region + field::ResultUV_width) as u16,
                self.f32(region + field::ResultUV_height) as u16,
                0xffffffff,
            );
            self.bindTexture(263);
            self.drawResultNumber(
                self.i32(
                    ((panel + field::RewardPanel_rewards) + i * 12) + field::ResultReward_count,
                ),
                counts + i * 16,
                1,
                0,
            );
            i = i.wrapping_add(1);
        }
        if self.i32(panel + field::RewardPanel_showSpecial) == 1 {
            self.bindTexture(275);
            region2 = icons
                + self.i32(((panel + field::RewardPanel_rewards) + 96) + field::ResultReward_icon)
                    * 16;
            self.drawSprite(
                self.i32((boxes + 144) + field::ResultRect_x) as i16,
                self.i32((boxes + 144) + field::ResultRect_y) as i16,
                0,
                self.i32((boxes + 144) + field::ResultRect_width) as i16,
                self.i32((boxes + 144) + field::ResultRect_height) as i16,
                self.f32(region2 + field::ResultUV_u) as u16,
                self.f32(region2 + field::ResultUV_v) as u16,
                self.f32(region2 + field::ResultUV_width) as u16,
                self.f32(region2 + field::ResultUV_height) as u16,
                0xffffffff,
            );
            self.bindTexture(273);
            region3 = names
                + self.i32(((panel + field::RewardPanel_rewards) + 96) + field::ResultReward_icon)
                    * 16;
            self.drawSprite(
                self.i32((boxes + 160) + field::ResultRect_x) as i16,
                self.i32((boxes + 160) + field::ResultRect_y) as i16,
                0,
                self.i32((boxes + 160) + field::ResultRect_width) as i16,
                self.i32((boxes + 160) + field::ResultRect_height) as i16,
                self.f32(region3 + field::ResultUV_u) as u16,
                self.f32(region3 + field::ResultUV_v) as u16,
                self.f32(region3 + field::ResultUV_width) as u16,
                self.f32(region3 + field::ResultUV_height) as u16,
                0xffffffff,
            );
            self.bindTexture(274);
            region4 = descriptions
                + self.i32(((panel + field::RewardPanel_rewards) + 96) + field::ResultReward_icon)
                    * 16;
            self.drawSprite(
                self.i32((boxes + 176) + field::ResultRect_x) as i16,
                self.i32((boxes + 176) + field::ResultRect_y) as i16,
                0,
                self.i32((boxes + 176) + field::ResultRect_width) as i16,
                self.i32((boxes + 176) + field::ResultRect_height) as i16,
                self.f32(region4 + field::ResultUV_u) as u16,
                self.f32(region4 + field::ResultUV_v) as u16,
                self.f32(region4 + field::ResultUV_width) as u16,
                self.f32(region4 + field::ResultUV_height) as u16,
                0xffffffff,
            );
        }
    }
}
