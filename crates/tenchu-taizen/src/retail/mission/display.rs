use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn resetMissionDisplay(&self, display: i32) {
        let mut i: i32 = 0;
        self.put_u8(display + field::MissionDisplay_phase, 0);
        i = 0;
        'cycle1: while i < 19 {
            self.put_f32((display + field::MissionDisplay_angles) + i * 4, 0.0f32);
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn drawMissionDisplay(&self, display: i32) {
        let type_: i8 = self.i8(data::currentStage + field::MissionStage_missionType);
        if self.i8(data::currentStage + field::MissionStage_timedMission) != 0 {
            self.drawMissionTime(display);
        }
        match type_ as i32 {
            2 => {
                self.drawEnemyCount(display);
            }
            6 => {
                self.drawCollectionCount(display);
            }
            5 | 12 => {
                self.drawDeliveryCount(display);
            }
            _ => {}
        }
    }
    pub(crate) fn startMissionClock(&self) {
        self.put_i32(data::clockRunning, 1);
    }
    pub(crate) fn stopMissionClock(&self) {
        self.put_i32(data::clockRunning, 0);
    }
    pub(crate) fn drawStaticMissionDisplay(&self, display: i32) {
        let type_: i8 = self.i8(data::currentStage + field::MissionStage_missionType);
        if self.i8(data::currentStage + field::MissionStage_timedMission) != 0 {
            self.drawStaticMissionTime(display);
        }
        match type_ as i32 {
            2 => {
                self.drawStaticEnemyCount(display);
            }
            6 => {
                self.drawStaticCollectionCount(display);
            }
            5 | 12 => {
                self.drawStaticDeliveryCount(display);
            }
            _ => {}
        }
    }
    pub(crate) fn drawCollectionCount(&self, display: i32) {
        let mut i: u32 = 0;
        let mode: i8 = self.i8(data::currentStage + field::MissionStage_gameMode);
        let mut count: i32 = 0;
        let mut alpha: u8 = 255;
        if (mode as i32) == 2 {
            i = 0;
            'cycle1: while i < self.u32(data::playerCount) {
                count = count
                    + self.i32((data::mission + field::MissionState_eventCounts) + (i as i32) * 4);
                i = i.wrapping_add(1);
            }
        } else {
            count = self.i32(
                (data::mission + field::MissionState_eventCounts)
                    + self.i32(data::localPlayerSlot) * 4,
            )
        }
        self.bindTexture(11);
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        if count < (self.u8(display + field::MissionDisplay_previousCount) as i32) {
            self.put_u8(display + field::MissionDisplay_phase, 90);
        }
        if (self.u8(display + field::MissionDisplay_phase) as i32) > 0 {
            alpha = (if (255.0f32
                * self.angleCos(self.f32((display + field::MissionDisplay_angles) + 0)))
                < 0.0f32
            {
                -(255.0f32 * self.angleCos(self.f32((display + field::MissionDisplay_angles) + 0)))
            } else {
                255.0f32 * self.angleCos(self.f32((display + field::MissionDisplay_angles) + 0))
            }) as u8;
            self.put_f32(
                (display + field::MissionDisplay_angles) + 0,
                self.wrapAngle(
                    (3.1415927410125732f32 / 15.0f32)
                        + self.f32((display + field::MissionDisplay_angles) + 0),
                ),
            );
            self.put_u8(
                display + field::MissionDisplay_phase,
                self.u8(display + field::MissionDisplay_phase)
                    .wrapping_sub(1),
            );
            if (self.u8(display + field::MissionDisplay_phase) as i32) == 0 {
                alpha = 255;
            }
        }
        self.drawSprite(
            456,
            213,
            0,
            9,
            12,
            ((count * 9) + 132) as u16,
            0,
            9,
            12,
            0xffffffff,
        );
        self.drawSprite(
            440,
            202,
            0,
            24,
            24,
            192,
            204,
            24,
            24,
            (alpha as u32).wrapping_shl(24) | 0xffffff,
        );
        self.put_u8(display + field::MissionDisplay_previousCount, count as u8);
    }
    pub(crate) fn drawStaticCollectionCount(&self, display: i32) {
        let mut alpha: u8 = 0;
        let mut i: u32 = 0;
        let mode: i8 = self.i8(data::currentStage + field::MissionStage_gameMode);
        let mut count: i32 = 0;
        if (mode as i32) == 2 {
            i = 0;
            'cycle1: while i < self.u32(data::playerCount) {
                count = count
                    + self.i32((data::mission + field::MissionState_eventCounts) + (i as i32) * 4);
                i = i.wrapping_add(1);
            }
        } else {
            count = self.i32(
                (data::mission + field::MissionState_eventCounts)
                    + self.i32(data::localPlayerSlot) * 4,
            )
        }
        alpha = (if (255.0f32
            * self.angleCos(self.f32((display + field::MissionDisplay_angles) + 0)))
            < 0.0f32
        {
            -(255.0f32 * self.angleCos(self.f32((display + field::MissionDisplay_angles) + 0)))
        } else {
            255.0f32 * self.angleCos(self.f32((display + field::MissionDisplay_angles) + 0))
        }) as u8;
        self.bindTexture(11);
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.drawSprite(
            456,
            213,
            0,
            9,
            12,
            ((count * 9) + 132) as u16,
            0,
            9,
            12,
            0xffffffff,
        );
        self.drawSprite(440, 202, 0, 24, 24, 192, 204, 24, 24, 0xffffffff);
    }
    pub(crate) fn drawDeliveryCount(&self, display: i32) {
        let locals = self.locals(32);
        let mut mode: i8 = 0;
        let mut count: i32 = 0;
        let mut alpha: u8 = 0;
        let icons = locals.at(0);
        let mut icon: i32 = 0;
        let mut i: u32 = 0;
        mode = self.i8(data::currentStage + field::MissionStage_gameMode);
        count = 0;
        alpha = 255;
        self.memset(icons, 0, 32);
        self.put_f32(icons + 0, 216.0f32);
        self.put_f32(icons + 4, 204.0f32);
        self.put_f32(icons + 8, 24.0f32);
        self.put_f32(icons + 12, 24.0f32);
        self.put_f32(icons + 16, 168.0f32);
        self.put_f32(icons + 20, 204.0f32);
        self.put_f32(icons + 24, 24.0f32);
        self.put_f32(icons + 28, 24.0f32);
        icon = if self.i32(data::mission + field::MissionState_event) == 0x2777 {
            icons + 0
        } else {
            icons + 16
        };
        if (mode as i32) == 2 {
            i = 0;
            'cycle1: while i < self.u32(data::playerCount) {
                count = count
                    + self.i32((data::mission + field::MissionState_eventCounts) + (i as i32) * 4);
                i = i.wrapping_add(1);
            }
        } else {
            count = self.i32(
                (data::mission + field::MissionState_eventCounts)
                    + self.i32(data::localPlayerSlot) * 4,
            )
        }
        self.bindTexture(11);
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        if count < (self.u8(display + field::MissionDisplay_previousCount) as i32) {
            self.put_u8(display + field::MissionDisplay_phase, 96);
        }
        if count > (self.u8(display + field::MissionDisplay_previousCount) as i32) {
            self.put_u8(display + field::MissionDisplay_phase, 0);
            alpha = 255;
        }
        if (self.u8(display + field::MissionDisplay_phase) as i32) > 0 {
            alpha = (if (255.0f32
                * self.angleCos(self.f32((display + field::MissionDisplay_angles) + 0)))
                < 0.0f32
            {
                -(255.0f32 * self.angleCos(self.f32((display + field::MissionDisplay_angles) + 0)))
            } else {
                255.0f32 * self.angleCos(self.f32((display + field::MissionDisplay_angles) + 0))
            }) as u8;
            self.put_f32(
                (display + field::MissionDisplay_angles) + 0,
                self.wrapAngle(
                    (3.1415927410125732f32 / 15.0f32)
                        + self.f32((display + field::MissionDisplay_angles) + 0),
                ),
            );
            self.put_u8(
                display + field::MissionDisplay_phase,
                self.u8(display + field::MissionDisplay_phase)
                    .wrapping_sub(1),
            );
            if (self.u8(display + field::MissionDisplay_phase) as i32) == 0 {
                alpha = 255;
            }
        }
        if (count > 0) || ((self.u8(display + field::MissionDisplay_phase) as i32) > 0) {
            self.drawSprite(
                440,
                202,
                0,
                24,
                24,
                self.f32(icon + 0) as u16,
                self.f32(icon + 4) as u16,
                self.f32(icon + 8) as u16,
                self.f32(icon + 12) as u16,
                (alpha as u32).wrapping_shl(24) | 0xffffff,
            );
        }
        self.put_u8(display + field::MissionDisplay_previousCount, count as u8);
    }
    pub(crate) fn drawStaticDeliveryCount(&self, display: i32) {
        let locals = self.locals(32);
        let mut mode: i8 = 0;
        let mut count: i32 = 0;
        let mut alpha: u8 = 0;
        let icons = locals.at(0);
        let mut icon: i32 = 0;
        let mut i: u32 = 0;
        mode = self.i8(data::currentStage + field::MissionStage_gameMode);
        count = 0;
        self.memset(icons, 0, 32);
        self.put_f32(icons + 0, 216.0f32);
        self.put_f32(icons + 4, 204.0f32);
        self.put_f32(icons + 8, 24.0f32);
        self.put_f32(icons + 12, 24.0f32);
        self.put_f32(icons + 16, 168.0f32);
        self.put_f32(icons + 20, 204.0f32);
        self.put_f32(icons + 24, 24.0f32);
        self.put_f32(icons + 28, 24.0f32);
        icon = if self.i32(data::mission + field::MissionState_event) == 0x2777 {
            icons + 0
        } else {
            icons + 16
        };
        if (mode as i32) == 2 {
            i = 0;
            'cycle1: while i < self.u32(data::playerCount) {
                count = count
                    + self.i32((data::mission + field::MissionState_eventCounts) + (i as i32) * 4);
                i = i.wrapping_add(1);
            }
        } else {
            count = self.i32(
                (data::mission + field::MissionState_eventCounts)
                    + self.i32(data::localPlayerSlot) * 4,
            )
        }
        alpha = (if (255.0f32
            * self.angleCos(self.f32((display + field::MissionDisplay_angles) + 0)))
            < 0.0f32
        {
            -(255.0f32 * self.angleCos(self.f32((display + field::MissionDisplay_angles) + 0)))
        } else {
            255.0f32 * self.angleCos(self.f32((display + field::MissionDisplay_angles) + 0))
        }) as u8;
        self.bindTexture(11);
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        if (count > 0) || ((self.u8(display + field::MissionDisplay_phase) as i32) > 0) {
            self.drawSprite(
                440,
                202,
                0,
                24,
                24,
                self.f32(icon + 0) as u16,
                self.f32(icon + 4) as u16,
                self.f32(icon + 8) as u16,
                self.f32(icon + 12) as u16,
                0xffffffff,
            );
        }
    }
    pub(crate) fn drawEnemyCount(&self, display: i32) {
        let locals = self.locals(32);
        let mut i: i32 = 0;
        let mut total: i32 = 0;
        let mut defeated: i32 = 0;
        let mut mode: i8 = 0;
        let alpha = locals.at(0);
        let mut actor: i32 = 0;
        total = 0;
        defeated = 0;
        mode = self.i8(data::currentStage + field::MissionStage_gameMode);
        i = 0;
        'cycle1: while i < (self.i16(data::roster + field::ActorRoster_count) as i32) {
            if (!(self.i32((data::roster + field::ActorRoster_actors) + i * 4) != 0)
                || ((self.i16(
                    self.i32((data::roster + field::ActorRoster_actors) + i * 4) + field::Actor_id,
                ) as i32)
                    < 1000))
                || ((self.i16(
                    self.i32((data::roster + field::ActorRoster_actors) + i * 4) + field::Actor_id,
                ) as i32)
                    > 9600)
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            total = total.wrapping_add(1);
            if self.f32(
                self.i32((data::roster + field::ActorRoster_actors) + i * 4) + field::Actor_health,
            ) < 1.0f32
            {
                defeated = defeated.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        if (mode as i32) == 1 {
            i = 0;
            'cycle2: while (i as u32) < self.u32(data::playerCount) {
                actor = self.i32(data::players + i * 4);
                if (actor != 0)
                    && ((self.i16(actor + field::Actor_slot) as i32)
                        != self.i32(data::localPlayerSlot))
                {
                    if self.actorHealthState(actor) != 1 {
                        defeated = defeated.wrapping_add(1);
                    }
                    total = total.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
        }
        i = 0;
        'cycle3: while i < defeated {
            self.put_u8(
                alpha + ((total - i) - 1) * 1,
                (if (255.0f32
                    * self.angleCos(
                        self.f32((display + field::MissionDisplay_angles) + ((total - i) - 1) * 4),
                    ))
                    < 0.0f32
                {
                    -(255.0f32
                        * self.angleCos(
                            self.f32(
                                (display + field::MissionDisplay_angles) + ((total - i) - 1) * 4,
                            ),
                        ))
                } else {
                    255.0f32
                        * self.angleCos(
                            self.f32(
                                (display + field::MissionDisplay_angles) + ((total - i) - 1) * 4,
                            ),
                        )
                }) as u8,
            );
            if (self.u8(alpha + ((total - i) - 1) * 1) as i32) > 0 {
                self.put_f32(
                    (display + field::MissionDisplay_angles) + ((total - i) - 1) * 4,
                    self.wrapAngle(
                        (3.1415927410125732f32 / 30.0f32)
                            + self.f32(
                                (display + field::MissionDisplay_angles) + ((total - i) - 1) * 4,
                            ),
                    ),
                );
            }
            i = i.wrapping_add(1);
        }
        'cycle4: while i < total {
            self.put_u8(alpha + ((total - i) - 1) * 1, 255);
            i = i.wrapping_add(1);
        }
        self.put_u8(
            display + field::MissionDisplay_phase,
            self.u8(display + field::MissionDisplay_phase)
                .wrapping_add(1),
        );
        self.put_u8(
            display + field::MissionDisplay_phase,
            ((self.u8(display + field::MissionDisplay_phase) as i32) % 4) as u8,
        );
        self.bindTexture(5);
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        i = 0;
        'cycle5: while i < total {
            self.drawSprite(
                (128 + (i * 8)) as i16,
                236,
                0,
                16,
                32,
                192,
                0,
                16,
                32,
                (self.u8(alpha + i) as u32).wrapping_shl(24) | 0xffffff,
            );
            self.drawSprite(
                (128 + (i * 8)) as i16,
                224,
                0,
                16,
                16,
                (208 + (((self.u8(display + field::MissionDisplay_phase) as i32) % 2) * 16)) as u16,
                (((self.u8(display + field::MissionDisplay_phase) as u32) / 2) as u32)
                    .wrapping_mul(16) as u16,
                16,
                16,
                (self.u8(alpha + i) as u32).wrapping_shl(24) | 0xffffff,
            );
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn drawStaticEnemyCount(&self, display: i32) {
        let locals = self.locals(32);
        let mut i: i32 = 0;
        let mut total: i32 = 0;
        let mut defeated: i32 = 0;
        let mut mode: i8 = 0;
        let alpha = locals.at(0);
        let mut actor: i32 = 0;
        total = 0;
        defeated = 0;
        mode = self.i8(data::currentStage + field::MissionStage_gameMode);
        i = 0;
        'cycle1: while i < (self.i16(data::roster + field::ActorRoster_count) as i32) {
            if (!(self.i32((data::roster + field::ActorRoster_actors) + i * 4) != 0)
                || ((self.i16(
                    self.i32((data::roster + field::ActorRoster_actors) + i * 4) + field::Actor_id,
                ) as i32)
                    < 1000))
                || ((self.i16(
                    self.i32((data::roster + field::ActorRoster_actors) + i * 4) + field::Actor_id,
                ) as i32)
                    > 9600)
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            total = total.wrapping_add(1);
            if self.f32(
                self.i32((data::roster + field::ActorRoster_actors) + i * 4) + field::Actor_health,
            ) < 1.0f32
            {
                defeated = defeated.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        if (mode as i32) == 1 {
            i = 0;
            'cycle2: while (i as u32) < self.u32(data::playerCount) {
                actor = self.i32(data::players + i * 4);
                if (actor != 0)
                    && ((self.i16(actor + field::Actor_slot) as i32)
                        != self.i32(data::localPlayerSlot))
                {
                    if self.actorHealthState(actor) != 1 {
                        defeated = defeated.wrapping_add(1);
                    }
                    total = total.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
        }
        i = 0;
        'cycle3: while i < defeated {
            self.put_u8(
                alpha + ((total - i) - 1) * 1,
                (if (255.0f32
                    * self.angleCos(
                        self.f32((display + field::MissionDisplay_angles) + ((total - i) - 1) * 4),
                    ))
                    < 0.0f32
                {
                    -(255.0f32
                        * self.angleCos(
                            self.f32(
                                (display + field::MissionDisplay_angles) + ((total - i) - 1) * 4,
                            ),
                        ))
                } else {
                    255.0f32
                        * self.angleCos(
                            self.f32(
                                (display + field::MissionDisplay_angles) + ((total - i) - 1) * 4,
                            ),
                        )
                }) as u8,
            );
            i = i.wrapping_add(1);
        }
        'cycle4: while i < total {
            self.put_u8(alpha + ((total - i) - 1) * 1, 255);
            i = i.wrapping_add(1);
        }
        self.bindTexture(5);
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        i = 0;
        'cycle5: while i < total {
            self.drawSprite(
                (128 + (i * 8)) as i16,
                236,
                0,
                16,
                32,
                192,
                0,
                16,
                32,
                (self.u8(alpha + i) as u32).wrapping_shl(24) | 0xffffff,
            );
            self.drawSprite(
                (128 + (i * 8)) as i16,
                224,
                0,
                16,
                16,
                (208 + (((self.u8(display + field::MissionDisplay_phase) as i32) % 2) * 16)) as u16,
                (((self.u8(display + field::MissionDisplay_phase) as u32) / 2) as u32)
                    .wrapping_mul(16) as u16,
                16,
                16,
                (self.u8(alpha + i) as u32).wrapping_shl(24) | 0xffffff,
            );
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn drawMissionTime(&self, clock: i32) {
        let mut time: i32 = 0;
        let mut minutes: i32 = 0;
        let mut seconds: i32 = 0;
        let display: i32 = clock;
        let limit: i32 = self.i32(data::currentStage + field::MissionStage_timeLimit);
        let mut alpha: u8 = 255;
        if (self.u32(data::missionRules) & 4) != 0 {
            if self.i32(data::clockRunning) != 0 {
                self.put_i32(
                    clock + field::MissionDisplay_frame,
                    self.u32(data::gameFrame) as i32,
                );
            }
            time = limit - self.i32(display + field::MissionDisplay_frame);
            if time < 0 {
                time = 0;
            }
            time = time / 30;
        } else {
            time = (limit / 3) - self.i32(data::missionTime);
            if time < 0 {
                time = 0;
            }
            time = time / 10;
        }
        minutes = time / 60;
        seconds = time % 60;
        if time <= 30 {
            alpha = (if (255.0f32
                * self.angleCos(self.f32((display + field::MissionDisplay_angles) + 0)))
                < 0.0f32
            {
                -(255.0f32 * self.angleCos(self.f32((display + field::MissionDisplay_angles) + 0)))
            } else {
                255.0f32 * self.angleCos(self.f32((display + field::MissionDisplay_angles) + 0))
            }) as u8;
            self.put_f32(
                (display + field::MissionDisplay_angles) + 0,
                self.wrapAngle(
                    (3.1415927410125732f32 / 15.0f32)
                        + self.f32((display + field::MissionDisplay_angles) + 0),
                ),
            );
        }
        self.bindTexture(11);
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.drawSprite(
            385,
            204,
            0,
            11,
            24,
            ((minutes / 10) * 11) as u16,
            228,
            11,
            24,
            (alpha as u32).wrapping_shl(24) | 0xffffff,
        );
        self.drawSprite(
            396,
            204,
            0,
            11,
            24,
            ((minutes % 10) * 11) as u16,
            228,
            11,
            24,
            (alpha as u32).wrapping_shl(24) | 0xffffff,
        );
        self.drawSprite(
            407,
            204,
            0,
            11,
            24,
            (10 * 11) as u16,
            228,
            11,
            24,
            (alpha as u32).wrapping_shl(24) | 0xffffff,
        );
        self.drawSprite(
            418,
            204,
            0,
            11,
            24,
            ((seconds / 10) * 11) as u16,
            228,
            11,
            24,
            (alpha as u32).wrapping_shl(24) | 0xffffff,
        );
        self.drawSprite(
            429,
            204,
            0,
            11,
            24,
            ((seconds % 10) * 11) as u16,
            228,
            11,
            24,
            (alpha as u32).wrapping_shl(24) | 0xffffff,
        );
    }
    pub(crate) fn drawStaticMissionTime(&self, clock: i32) {
        let mut time: i32 = 0;
        let mut minutes: i32 = 0;
        let mut seconds: i32 = 0;
        let mut alpha: u8 = 0;
        let display: i32 = clock;
        let limit: i32 = self.i32(data::currentStage + field::MissionStage_timeLimit);
        if (self.u32(data::missionRules) & 4) != 0 {
            if self.i32(data::clockRunning) != 0 {
                self.put_i32(
                    clock + field::MissionDisplay_frame,
                    self.u32(data::gameFrame) as i32,
                );
            }
            time = limit - self.i32(display + field::MissionDisplay_frame);
            if time < 0 {
                time = 0;
            }
            time = time / 30;
        } else {
            time = (limit / 3) - self.i32(data::missionTime);
            if time < 0 {
                time = 0;
            }
            time = time / 10;
        }
        minutes = time / 60;
        seconds = time % 60;
        alpha = (if (255.0f32
            * self.angleCos(self.f32((display + field::MissionDisplay_angles) + 0)))
            < 0.0f32
        {
            -(255.0f32 * self.angleCos(self.f32((display + field::MissionDisplay_angles) + 0)))
        } else {
            255.0f32 * self.angleCos(self.f32((display + field::MissionDisplay_angles) + 0))
        }) as u8;
        self.bindTexture(11);
        self.setDepthMode(0, 0);
        self.setBlendMode(1);
        self.drawSprite(
            385,
            204,
            0,
            11,
            24,
            ((minutes / 10) * 11) as u16,
            228,
            11,
            24,
            (alpha as u32).wrapping_shl(24) | 0xffffff,
        );
        self.drawSprite(
            396,
            204,
            0,
            11,
            24,
            ((minutes % 10) * 11) as u16,
            228,
            11,
            24,
            (alpha as u32).wrapping_shl(24) | 0xffffff,
        );
        self.drawSprite(
            407,
            204,
            0,
            11,
            24,
            (10 * 11) as u16,
            228,
            11,
            24,
            (alpha as u32).wrapping_shl(24) | 0xffffff,
        );
        self.drawSprite(
            418,
            204,
            0,
            11,
            24,
            ((seconds / 10) * 11) as u16,
            228,
            11,
            24,
            (alpha as u32).wrapping_shl(24) | 0xffffff,
        );
        self.drawSprite(
            429,
            204,
            0,
            11,
            24,
            ((seconds % 10) * 11) as u16,
            228,
            11,
            24,
            (alpha as u32).wrapping_shl(24) | 0xffffff,
        );
    }
}
