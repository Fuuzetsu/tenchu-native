use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn drawNetworkResults(&self, results: i32) {
        let locals = self.locals(480);
        let banners = locals.at(0);
        let boxes = locals.at(80);
        let mut screen: i32 = 0;
        let mut mode: i8 = 0;
        let mut banner: i32 = 0;
        let mut wins: i32 = 0;
        let mut losses: i32 = 0;
        let mut draws: i32 = 0;
        let mut attempts: i32 = 0;
        let mut clears: i32 = 0;
        let mut failures: i32 = 0;
        let mut winRate: i32 = 0;
        let mut winFraction: i32 = 0;
        let mut clearRate: i32 = 0;
        let mut clearFraction: i32 = 0;
        self.memset(banners, 0, 80);
        self.put_f32(banners + 0, 0.0f32);
        self.put_f32(banners + 4, 96.0f32);
        self.put_f32(banners + 8, 128.0f32);
        self.put_f32(banners + 12, 48.0f32);
        self.put_f32(banners + 16, 0.0f32);
        self.put_f32(banners + 20, 144.0f32);
        self.put_f32(banners + 24, 128.0f32);
        self.put_f32(banners + 28, 48.0f32);
        self.put_f32(banners + 32, 0.0f32);
        self.put_f32(banners + 36, 192.0f32);
        self.put_f32(banners + 40, 128.0f32);
        self.put_f32(banners + 44, 48.0f32);
        self.put_f32(banners + 48, 0.0f32);
        self.put_f32(banners + 52, 0.0f32);
        self.put_f32(banners + 56, 128.0f32);
        self.put_f32(banners + 60, 48.0f32);
        self.put_f32(banners + 64, 0.0f32);
        self.put_f32(banners + 68, 48.0f32);
        self.put_f32(banners + 72, 128.0f32);
        self.put_f32(banners + 76, 48.0f32);
        self.memset(boxes, 0, 400);
        self.put_i32(boxes + 0, 244);
        self.put_i32(boxes + 4, 96);
        self.put_i32(boxes + 8, 16);
        self.put_i32(boxes + 12, 24);
        self.put_i32(boxes + 16, 256);
        self.put_i32(boxes + 20, 96);
        self.put_i32(boxes + 24, 16);
        self.put_i32(boxes + 28, 24);
        self.put_i32(boxes + 32, 268);
        self.put_i32(boxes + 36, 96);
        self.put_i32(boxes + 40, 16);
        self.put_i32(boxes + 44, 24);
        self.put_i32(boxes + 48, 244);
        self.put_i32(boxes + 52, 128);
        self.put_i32(boxes + 56, 16);
        self.put_i32(boxes + 60, 24);
        self.put_i32(boxes + 64, 256);
        self.put_i32(boxes + 68, 128);
        self.put_i32(boxes + 72, 16);
        self.put_i32(boxes + 76, 24);
        self.put_i32(boxes + 80, 268);
        self.put_i32(boxes + 84, 128);
        self.put_i32(boxes + 88, 16);
        self.put_i32(boxes + 92, 24);
        self.put_i32(boxes + 96, 244);
        self.put_i32(boxes + 100, 160);
        self.put_i32(boxes + 104, 16);
        self.put_i32(boxes + 108, 24);
        self.put_i32(boxes + 112, 256);
        self.put_i32(boxes + 116, 160);
        self.put_i32(boxes + 120, 16);
        self.put_i32(boxes + 124, 24);
        self.put_i32(boxes + 128, 268);
        self.put_i32(boxes + 132, 160);
        self.put_i32(boxes + 136, 16);
        self.put_i32(boxes + 140, 24);
        self.put_i32(boxes + 144, 228);
        self.put_i32(boxes + 148, 200);
        self.put_i32(boxes + 152, 16);
        self.put_i32(boxes + 156, 24);
        self.put_i32(boxes + 160, 240);
        self.put_i32(boxes + 164, 200);
        self.put_i32(boxes + 168, 16);
        self.put_i32(boxes + 172, 24);
        self.put_i32(boxes + 176, 252);
        self.put_i32(boxes + 180, 200);
        self.put_i32(boxes + 184, 16);
        self.put_i32(boxes + 188, 24);
        self.put_i32(boxes + 192, 258);
        self.put_i32(boxes + 196, 200);
        self.put_i32(boxes + 200, 16);
        self.put_i32(boxes + 204, 24);
        self.put_i32(boxes + 208, 268);
        self.put_i32(boxes + 212, 200);
        self.put_i32(boxes + 216, 16);
        self.put_i32(boxes + 220, 24);
        self.put_i32(boxes + 224, 244);
        self.put_i32(boxes + 228, 104);
        self.put_i32(boxes + 232, 16);
        self.put_i32(boxes + 236, 24);
        self.put_i32(boxes + 240, 256);
        self.put_i32(boxes + 244, 104);
        self.put_i32(boxes + 248, 16);
        self.put_i32(boxes + 252, 24);
        self.put_i32(boxes + 256, 268);
        self.put_i32(boxes + 260, 104);
        self.put_i32(boxes + 264, 16);
        self.put_i32(boxes + 268, 24);
        self.put_i32(boxes + 272, 244);
        self.put_i32(boxes + 276, 144);
        self.put_i32(boxes + 280, 16);
        self.put_i32(boxes + 284, 24);
        self.put_i32(boxes + 288, 256);
        self.put_i32(boxes + 292, 144);
        self.put_i32(boxes + 296, 16);
        self.put_i32(boxes + 300, 24);
        self.put_i32(boxes + 304, 268);
        self.put_i32(boxes + 308, 144);
        self.put_i32(boxes + 312, 16);
        self.put_i32(boxes + 316, 24);
        self.put_i32(boxes + 320, 228);
        self.put_i32(boxes + 324, 192);
        self.put_i32(boxes + 328, 16);
        self.put_i32(boxes + 332, 24);
        self.put_i32(boxes + 336, 240);
        self.put_i32(boxes + 340, 192);
        self.put_i32(boxes + 344, 16);
        self.put_i32(boxes + 348, 24);
        self.put_i32(boxes + 352, 252);
        self.put_i32(boxes + 356, 192);
        self.put_i32(boxes + 360, 16);
        self.put_i32(boxes + 364, 24);
        self.put_i32(boxes + 368, 258);
        self.put_i32(boxes + 372, 192);
        self.put_i32(boxes + 376, 16);
        self.put_i32(boxes + 380, 24);
        self.put_i32(boxes + 384, 268);
        self.put_i32(boxes + 388, 192);
        self.put_i32(boxes + 392, 16);
        self.put_i32(boxes + 396, 24);
        screen = results;
        mode = self.i8(data::currentStage + field::MissionStage_gameMode);
        banner = (self.i32(
            (data::mission + field::MissionState_results) + self.i32(data::localPlayerSlot) * 4,
        ) - 1)
            + ((((mode as i32) == 2) as i32) * 3);
        wins = self.i32(data::profileData + field::SaveProfile_versusWins);
        losses = self.i32(data::profileData + field::SaveProfile_versusLosses);
        draws = (self.i32(data::profileData + field::SaveProfile_versusMatches)
            - self.i32(data::profileData + field::SaveProfile_versusWins))
            - self.i32(data::profileData + field::SaveProfile_versusLosses);
        attempts = self.i32(data::profileData + field::SaveProfile_coopAttempts);
        clears = self.i32(data::profileData + field::SaveProfile_coopClears);
        failures = self.i32(data::profileData + field::SaveProfile_coopAttempts)
            - self.i32(data::profileData + field::SaveProfile_coopClears);
        if (mode as i32) == 1 {
            if (self.i32(data::profileData + field::SaveProfile_versusMatches) - draws) > 0 {
                winRate = (wins * 100)
                    / (self.i32(data::profileData + field::SaveProfile_versusMatches) - draws);
                winFraction = ((wins * 1000)
                    / (self.i32(data::profileData + field::SaveProfile_versusMatches) - draws))
                    % 10;
            } else {
                winRate = 0;
                winFraction = 0;
            }
        } else if attempts > 0 {
            clearRate = (clears * 100) / attempts;
            clearFraction = ((clears * 1000) / attempts) % 10;
        } else {
            clearRate = 0;
            clearFraction = 0;
        }
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        if (mode as i32) == 1 {
            self.drawSpriteList(data::versusResults, 0, 1, 0);
        } else {
            self.drawSpriteList(data::coopResults, 0, 1, 0);
        }
        self.bindTexture(278);
        if (mode as i32) == 1 {
            self.drawNetworkNumber(wins, boxes + 0, 3);
            self.drawNetworkNumber(losses, boxes + 48, 3);
            self.drawNetworkNumber(draws, boxes + 96, 3);
            self.drawNetworkNumber(winRate, boxes + 144, 3);
            self.drawSprite(258, 200, 0, 16, 24, 160, 96, 16, 24, 0xffffffff);
            self.drawNetworkNumber(winFraction, boxes + 208, 1);
        } else {
            self.drawNetworkNumber(clears, boxes + 224, 3);
            self.drawNetworkNumber(failures, boxes + 272, 3);
            self.drawNetworkNumber(clearRate, boxes + 320, 3);
            self.drawSprite(258, 192, 0, 16, 24, 160, 96, 16, 24, 0xffffffff);
            self.drawNetworkNumber(clearFraction, boxes + 384, 1);
        }
        self.bindTexture(279);
        self.drawSprite(
            24,
            8,
            0,
            128,
            48,
            self.f32((banners + banner * 16) + 0) as u16,
            self.f32((banners + banner * 16) + 4) as u16,
            self.f32((banners + banner * 16) + 8) as u16,
            self.f32((banners + banner * 16) + 12) as u16,
            0xffffffff,
        );
        self.bindTexture(278);
        self.put_f32(
            screen + field::NetworkResults_cursor,
            if (self.f32(screen + field::NetworkResults_cursor) + 0.25f32) < 0.0f32 {
                4.0f32
            } else if (self.f32(screen + field::NetworkResults_cursor) + 0.25f32) > 4.0f32 {
                0.0f32
            } else {
                self.f32(screen + field::NetworkResults_cursor) + 0.25f32
            },
        );
        self.drawSprite(
            360,
            (160 + (self.i32(screen + field::NetworkResults_selection) * 32)) as i16,
            0,
            80,
            24,
            128,
            72,
            80,
            24,
            0xffffffff,
        );
        self.drawSprite(
            432,
            (136 + (self.i32(screen + field::NetworkResults_selection) * 32)) as i16,
            0,
            32,
            48,
            32,
            32,
            32,
            48,
            0xffffffff,
        );
        self.drawResultName(
            80.0f32,
            64.0f32,
            (data::lobby + field::NetworkLobby_profile) + field::PeerProfile_name,
            self.u16((data::lobby + field::NetworkLobby_profile) + field::PeerProfile_nameLength),
            1,
            0,
        );
        self.drawSprite(
            384,
            (144.0f32 - self.f32(screen + field::NetworkResults_cursor)) as i16,
            0,
            32,
            16,
            0,
            32,
            32,
            16,
            0xffffffff,
        );
        self.drawSprite(
            384,
            (216.0f32 + self.f32(screen + field::NetworkResults_cursor)) as i16,
            0,
            32,
            16,
            0,
            48,
            32,
            16,
            0xffffffff,
        );
        if (mode as i32) == 1 {
            self.drawSpriteList(data::versusResults, 1, 11, 0);
        } else {
            self.drawSpriteList(data::coopResults, 1, 11, 0);
        }
        self.bindTexture(278);
        self.setBlendMode(1);
        if self.networkExitMode() != 0 {
            self.drawSprite(360, 160, 0, 80, 24, 128, 0, 80, 24, 0x80ffffff);
        } else {
            self.drawSprite(360, 160, 0, 80, 24, 128, 0, 80, 24, 0xffffffff);
        }
    }
    pub(crate) fn updateNetworkResultEffect(&self, screen: i32, state: i32) {}
    pub(crate) fn drawResultName(
        &self,
        x: f32,
        y: f32,
        name: i32,
        length: u16,
        shadow: i32,
        invert: i32,
    ) {
        if shadow != 0 {
            if !(invert != 0) {
                self.setFontColor(255, 8, 8, 8);
            } else {
                self.setFontColor(255, 255, 255, 255);
            }
            self.drawText(x + 1.0f32, y + 1.0f32, name, length as i32, 0, 0);
        }
        if !(invert != 0) {
            self.setFontColor(255, 255, 255, 255);
        } else {
            self.setFontColor(255, 8, 8, 8);
        }
        self.drawText(x, y, name, length as i32, 0, 0);
        self.resetFont();
    }
}
