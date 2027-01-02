use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn drawResultSummary(&self, screen: i32) {
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.drawSpriteList(data::resultArt, 0, 10, 0);
        if self.i32((screen + field::Results_visible) + 28) != 0 {
            if ((self.u32(data::missionRules) & 1) != 0)
                || ((self.u32(data::missionRules) & 2) != 0)
            {
                self.drawSpriteList(data::resultButtons, 0, 9, 0);
            } else if (self.u32(data::missionRules) & 16) != 0 {
                self.drawSpriteList(data::customResultButtons, 0, 7, 0);
            }
        }
        self.drawResultValues(screen);
    }
    pub(crate) fn drawScoreDetail(&self, detail: i32) {
        let count: i32 = (1248 / 48) as i32;
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.drawSpriteList(data::detailArt, 0, 2, 0);
        if self.i32(detail + field::ScoreDetail_showStats) == 1 {
            if ((self.u32(data::missionRules) & 1) != 0)
                || ((self.u32(data::missionRules) & 2) != 0)
            {
                if self.i32(detail + field::ScoreDetail_showHints) == 1 {
                    self.drawSpriteList(data::detailArt, 2, 10, 0);
                }
                self.drawSpriteList(data::detailArt, 10, count, 0);
            } else if (self.u32(data::missionRules) & 16) != 0 {
                if self.i32(detail + field::ScoreDetail_showHints) == 1 {
                    self.drawSpriteList(data::detailArt, 2, 4, 0);
                    self.drawSpriteList(data::detailArt, 5, 8, 0);
                    self.drawSpriteList(data::detailArt, 9, 10, 0);
                }
                self.drawSpriteList(data::detailArt, 10, count, 0);
            }
            self.drawDetailValues(detail);
        }
        self.drawDetailHeader(detail);
    }
    pub(crate) fn drawResultHelp(&self, help: i32) {
        let count: i32 = (240 / 48) as i32;
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.drawSpriteList(data::resultHelpArt, 0, count, 0);
        self.bindTexture(276);
        self.drawSprite(
            32,
            42,
            0,
            448,
            200,
            0,
            self.f32(help + field::ResultHelp_scroll) as u16,
            448,
            200,
            0xffffffff,
        );
    }
    pub(crate) fn drawRewardPanel(&self, panel: i32) {
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.drawSpriteList(data::rewardArt, 0, 12, 0);
        if self.i32(panel + field::RewardPanel_canContinue) == 1 {
            self.bindTexture(263);
            self.drawSprite(24, 240, 0, 32, 32, 0, 0, 32, 32, 0xffffffff);
            self.drawSprite(56, 248, 0, 64, 16, 288, 112, 64, 16, 0xffffffff);
        }
        if self.i32(panel + field::RewardPanel_showSpecial) == 1 {
            self.drawSpriteList(data::rewardArt, 12, 15, 0);
        }
        self.drawRewardItems(panel);
    }
    pub(crate) fn drawResultExit(&self, screen: i32) {
        let count: i32 = (528 / 48) as i32;
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.drawSpriteList(data::resultExitArt, 0, count, 0);
    }
}
