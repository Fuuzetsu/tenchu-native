use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn updateSensor(&self, task: i32) {
        let sensor: i32 = task;
        let stats: i32 = self.currentHudStats();
        if (self.u32(data::stageExitFlags) & 1) != 0 {
            self.put_i32(task + field::Task_update, data::stopSensor);
            self.put_i32(task + field::Task_alternate, 0);
            return;
        }
        if !(stats != 0) {
            return;
        }
        if (self.f32(stats + field::PlayerHealth_nearestDistance) >= 1400.0f32)
            && (self.u32(sensor + field::SensorTask_state) <= 2)
        {
            self.put_u32(sensor + field::SensorTask_state, 1);
        } else {
            self.put_f32(
                sensor + field::SensorTask_proximity,
                1.0f32 - (self.f32(stats + field::PlayerHealth_nearestDistance) / 1400.0f32),
            );
            self.put_u32(
                sensor + field::SensorTask_state,
                self.i32(stats + field::PlayerHealth_detectionState) as u32,
            );
        }
        if (self.i32(stats + field::PlayerHealth_detectionState) & 16) != 0 {
            self.beginAlert(self.i32(data::playerHud + field::PlayerHud_slot));
        } else if !((self.i32(stats + field::PlayerHealth_detectionState) & 16) != 0)
            && ((self.u32(sensor + field::SensorTask_display) & 16) != 0)
        {
            self.endAlert(self.i32(data::playerHud + field::PlayerHud_slot));
        }
        if self.u32(sensor + field::SensorTask_state)
            != self.u32(sensor + field::SensorTask_display)
        {
            if !((self.u32(sensor + field::SensorTask_display) & 20) != 0)
                && ((self.u32(sensor + field::SensorTask_state) & 20) != 0)
            {
                self.startSensorFire(sensor);
            }
            self.put_u32(
                sensor + field::SensorTask_display,
                self.u32(sensor + field::SensorTask_state),
            );
            self.put_i16(sensor + field::SensorTask_step, 0);
        }
        if !(self.playerHudVisible() != 0) {
            return;
        }
        if (self.u32(sensor + field::SensorTask_display) & 1) != 0 {
            self.drawSensorNumbers(sensor);
            return;
        }
        match self.i16(sensor + field::SensorTask_step) as i32 {
            0 => {
                match self.u32(sensor + field::SensorTask_display) {
                    2 => {
                        self.put_f32(
                            sensor + field::SensorTask_glow,
                            self.put_f32(
                                sensor + field::SensorTask_size,
                                48.0f32
                                    * (if 0.20000000298023224f32
                                        > self.f32(sensor + field::SensorTask_proximity)
                                    {
                                        0.20000000298023224f32
                                    } else {
                                        self.f32(sensor + field::SensorTask_proximity)
                                    }),
                            ),
                        );
                        self.put_u32(sensor + field::SensorTask_color, 0x80ff80);
                        self.put_i16(sensor + field::SensorTask_timer, 25);
                        self.put_u8(
                            sensor + field::SensorTask_alpha,
                            ((self.i16(sensor + field::SensorTask_timer) as i32) * 8) as u8,
                        );
                    }
                    4 => {
                        self.put_f32(sensor + field::SensorTask_size, 48.0f32);
                        self.put_f32(
                            sensor + field::SensorTask_glow,
                            1.899999976158142f32 * self.f32(sensor + field::SensorTask_size),
                        );
                        self.put_u32(sensor + field::SensorTask_color, 0xff80ff);
                        self.put_i16(sensor + field::SensorTask_timer, 12);
                        self.put_u8(
                            sensor + field::SensorTask_alpha,
                            ((self.i16(sensor + field::SensorTask_timer) as i32) * 4) as u8,
                        );
                    }
                    8 => {
                        self.put_f32(
                            sensor + field::SensorTask_size,
                            48.0f32 * 1.2999999523162842f32,
                        );
                        self.put_f32(
                            sensor + field::SensorTask_glow,
                            self.f32(sensor + field::SensorTask_size),
                        );
                        self.put_u32(sensor + field::SensorTask_color, 0xffff);
                        self.put_i16(sensor + field::SensorTask_timer, 12);
                        self.put_u8(
                            sensor + field::SensorTask_alpha,
                            ((self.i16(sensor + field::SensorTask_timer) as i32) * 16) as u8,
                        );
                    }
                    _ => {
                        self.put_f32(
                            sensor + field::SensorTask_size,
                            48.0f32 * 1.2999999523162842f32,
                        );
                        self.put_f32(
                            sensor + field::SensorTask_glow,
                            2.0f32 * self.f32(sensor + field::SensorTask_size),
                        );
                        self.put_i16(sensor + field::SensorTask_timer, 8);
                        self.put_u8(sensor + field::SensorTask_alpha, 255);
                    }
                }
                self.put_i16(
                    sensor + field::SensorTask_step,
                    self.i16(sensor + field::SensorTask_step).wrapping_add(1),
                );
            }
            1 => {
                match self.u32(sensor + field::SensorTask_display) {
                    2 => {
                        {
                            let place = sensor + field::SensorTask_glow;
                            self.put_f32(place, self.f32(place) + 0.699999988079071f32);
                        };
                        self.put_u8(
                            sensor + field::SensorTask_alpha,
                            ((self.i16(sensor + field::SensorTask_timer) as i32) * 8) as u8,
                        );
                    }
                    4 => {
                        self.put_u8(
                            sensor + field::SensorTask_alpha,
                            ((self.i16(sensor + field::SensorTask_timer) as i32) * 16) as u8,
                        );
                    }
                    8 => {
                        {
                            let place = sensor + field::SensorTask_glow;
                            self.put_f32(place, self.f32(place) + 1.2000000476837158f32);
                        };
                        self.put_u8(
                            sensor + field::SensorTask_alpha,
                            ((self.i16(sensor + field::SensorTask_timer) as i32) * 16) as u8,
                        );
                    }
                    _ => {
                        if (self.i16(sensor + field::SensorTask_timer) as i32) > 4 {
                            {
                                let place = sensor + field::SensorTask_glow;
                                self.put_f32(place, self.f32(place) - 5.400000095367432f32);
                            };
                        } else if (self.i16(sensor + field::SensorTask_timer) as i32) >= 3 {
                            {
                                let place = sensor + field::SensorTask_glow;
                                self.put_f32(place, self.f32(place) + 0.5f32);
                            };
                        } else {
                            {
                                let place = sensor + field::SensorTask_glow;
                                self.put_f32(place, self.f32(place) - 0.5f32);
                            };
                        }
                        if (self.i16(sensor + field::SensorTask_timer) as i32) > 3 {
                            self.put_u8(sensor + field::SensorTask_alpha, 255);
                        } else {
                            self.put_u8(
                                sensor + field::SensorTask_alpha,
                                ((self.i16(sensor + field::SensorTask_timer) as i32) * 80) as u8,
                            );
                        }
                    }
                }
                if self.i16(sensor + field::SensorTask_timer) != 0 {
                    self.put_i16(
                        sensor + field::SensorTask_timer,
                        self.i16(sensor + field::SensorTask_timer).wrapping_sub(1),
                    );
                } else if !((self.u32(sensor + field::SensorTask_display) & 20) != 0) {
                    self.put_i16(sensor + field::SensorTask_step, 0);
                }
            }
            _ => {}
        }
        self.drawSensor(task);
    }
    pub(crate) fn drawSensor(&self, task: i32) {
        let sensor: i32 = task;
        if !(self.currentHudStats() != 0) {
            return;
        }
        if !(self.playerHudVisible() != 0) {
            return;
        }
        if self.i16(sensor + field::SensorTask_step) != 0 {
            self.setDepthMode(0, 0);
            self.bindTexture(11);
            self.setBlendMode(1);
            self.drawSensorIcon(sensor);
        }
        self.drawSensorNumbers(sensor);
    }
    pub(crate) fn drawSensorNumbers(&self, sensor: i32) {
        let stats: i32 = self.currentHudStats();
        if !(stats != 0) {
            return;
        }
        self.setDepthMode(0, 0);
        self.bindTexture(11);
        self.setBlendMode(1);
        if !((self.u32(data::gameFlags) & 0x80000000) != 0) {
            if self.f32(stats + field::PlayerHealth_health) > 0.0f32 {
                self.put_i32(sensor + field::SensorTask_healthAlpha, 240);
            } else if self.i32(sensor + field::SensorTask_healthAlpha) > 0 {
                {
                    let place = sensor + field::SensorTask_healthAlpha;
                    self.put_i32(place, self.i32(place) - 16);
                };
            }
            if (self.u32(sensor + field::SensorTask_state) & 2) != 0 {
                self.put_i32(sensor + field::SensorTask_proximityAlpha, 224);
            } else if self.i32(sensor + field::SensorTask_proximityAlpha) > 0 {
                {
                    let place = sensor + field::SensorTask_proximityAlpha;
                    self.put_i32(place, self.i32(place) - 32);
                };
            }
        }
        if self.i32(sensor + field::SensorTask_healthAlpha) > 0 {
            self.drawHudNumber(
                100,
                249,
                self.f32(stats + field::PlayerHealth_health) as i32,
                (self
                    .i32(sensor + field::SensorTask_healthAlpha)
                    .wrapping_shl(24)
                    | 0xffffff) as u32,
                0,
            );
        }
        if self.i32(sensor + field::SensorTask_proximityAlpha) > 0 {
            self.drawHudNumber(
                28,
                248,
                (if 1.0f32 > (100.0f32 * self.f32(sensor + field::SensorTask_proximity)) {
                    1.0f32
                } else {
                    100.0f32 * self.f32(sensor + field::SensorTask_proximity)
                }) as i32,
                (self
                    .i32(sensor + field::SensorTask_proximityAlpha)
                    .wrapping_shl(24)
                    | 0xffffff) as u32,
                1,
            );
        }
    }
    pub(crate) fn drawSensorIcon(&self, sensor: i32) {
        let mut u: u16 = 0;
        let mut color: u32 = 0;
        let mut draw: i32 = 1;
        match self.u32(sensor + field::SensorTask_display) {
            4 => match self.u16(data::sensorMode) as i32 {
                0 | 7 => draw = 0,
                _ => {}
            },
            8 => {}
            _ => draw = 0,
        }
        if draw != 0 {
            color = ((self.u8(sensor + field::SensorTask_alpha) as i32).wrapping_shl(24) | 0x101010)
                as u32;
            self.drawSprite(0, 220, 0, 48, 48, 144, 108, 48, 48, color);
        }
        draw = 1;
        match self.u32(sensor + field::SensorTask_display) {
            4 => match self.u16(data::sensorMode) as i32 {
                0 | 7 => draw = 0,
                _ => u = 36,
            },
            2 => u = 72,
            8 => u = 0,
            _ => draw = 0,
        }
        if draw != 0 {
            color = 0xff404040;
            self.drawCenteredSprite(
                25,
                244,
                0,
                self.f32(sensor + field::SensorTask_size) as i16,
                self.f32(sensor + field::SensorTask_size) as i16,
                u,
                48,
                36,
                36,
                color,
            );
            color = ((self.u8(sensor + field::SensorTask_alpha) as i32).wrapping_shl(24) as u32)
                | self.u32(sensor + field::SensorTask_color);
            self.drawCenteredSprite(
                25,
                244,
                0,
                self.f32(sensor + field::SensorTask_size) as i16,
                self.f32(sensor + field::SensorTask_size) as i16,
                u,
                48,
                36,
                36,
                color,
            );
        }
        draw = 1;
        match self.u32(sensor + field::SensorTask_display) {
            2 => u = 0,
            4 => u = 36,
            8 => u = 72,
            16 => u = 108,
            _ => draw = 0,
        }
        if draw != 0 {
            self.drawCenteredSprite(
                25,
                244,
                0,
                (0.75f32 * self.f32(sensor + field::SensorTask_size)) as i16,
                self.f32(sensor + field::SensorTask_size) as i16,
                u,
                108,
                36,
                48,
                0xff000000,
            );
        }
        self.setBlendMode(2);
        draw = 1;
        match self.u32(sensor + field::SensorTask_display) {
            4 => match self.u16(data::sensorMode) as i32 {
                0 | 7 => draw = 0,
                _ => u = 144,
            },
            2 => u = 180,
            8 => u = 108,
            _ => draw = 0,
        }
        if draw != 0 {
            self.drawCenteredSprite(
                25,
                244,
                0,
                (2.0f32 * self.f32(sensor + field::SensorTask_glow)) as i16,
                (2.0f32 * self.f32(sensor + field::SensorTask_glow)) as i16,
                u,
                48,
                36,
                36,
                if self.u32(sensor + field::SensorTask_display) == 2 {
                    ((self.u8(sensor + field::SensorTask_alpha) as u32).wrapping_shr(1) as u32)
                        .wrapping_shl(24)
                        | self.u32(sensor + field::SensorTask_color)
                } else {
                    ((self.u8(sensor + field::SensorTask_alpha) as i32).wrapping_shl(24) as u32)
                        | self.u32(sensor + field::SensorTask_color)
                },
            );
        }
    }
}
