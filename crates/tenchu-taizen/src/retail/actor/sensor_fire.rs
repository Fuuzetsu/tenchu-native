use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn startSensorFire(&self, sensor: i32) {
        let mut i: i32 = 0;
        let fire: i32 = self.createTask(
            data::updateSensorFire,
            0x61aa,
            1572,
            1,
            17,
            data::sensorFireName,
            data::cleanupSensorFire,
            data::cleanupSensorFire,
            0,
        );
        if fire != 0 {
            self.put_i16(fire + field::SensorFire_remaining, 30);
            self.put_i16(fire + field::SensorFire_fading, 0);
            self.put_u16(fire + field::SensorFire_bit, 2);
            self.put_i32(
                fire + field::SensorFire_state,
                sensor + field::SensorTask_state,
            );
            self.put_i32(
                fire + field::SensorFire_children,
                self.i32(sensor + field::SensorTask_children),
            );
            self.put_i16(fire + field::SensorFire_started, 0);
            i = 0;
            'cycle1: while i < 40 {
                self.put_f32((fire + field::SensorFire_angle) + i * 4, 0.0f32);
                self.put_f32((fire + field::SensorFire_spin) + i * 4, 0.0f32);
                self.put_i16((fire + field::SensorFire_launched) + i * 2, 0);
                self.put_i16((fire + field::SensorFire_step) + i * 2, 0);
                i = i.wrapping_add(1);
            }
            {
                let place = self.i32(fire + field::SensorFire_children);
                self.put_u16(
                    place,
                    ((self.u16(place) as i32) | (self.u16(fire + field::SensorFire_bit) as i32))
                        as u16,
                );
            };
        }
    }
    pub(crate) fn cleanupSensorFire(&self, task: i32) -> i32 {
        let fire: i32 = task;
        self.stopSensorFire(task);
        ((self.i16(fire + field::SensorFire_stopped) as i32) != 0) as i32
    }
    pub(crate) fn stopSensorFire(&self, task: i32) {
        let fire: i32 = task;
        if !(self.i16(fire + field::SensorFire_stopped) != 0) {
            {
                let place = self.i32(fire + field::SensorFire_children);
                self.put_u16(
                    place,
                    ((self.u16(place) as i32)
                        & (((!(self.u16(fire + field::SensorFire_bit) as i32)) as u16) as i32))
                        as u16,
                );
            };
            self.endTask(task);
            self.put_i16(
                fire + field::SensorFire_stopped,
                self.i16(fire + field::SensorFire_stopped).wrapping_add(1),
            );
        }
    }
    pub(crate) fn sparkRandom(&self, min: f32, max: f32) -> f32 {
        let r: f32 = (1.0f32 / 2147483648.0f32) * (self.rand() as f32);
        min + (r * (max - min))
    }
    pub(crate) fn updateSensorFire(&self, task: i32) {
        let mut i: i32 = 0;
        let fire: i32 = task;
        if ((self.u32(data::stageExitFlags) & 1) != 0)
            || !(self.i16(fire + field::SensorFire_remaining) != 0)
        {
            self.put_i32(
                (fire + field::SensorFire_task) + field::Task_update,
                data::stopSensorFire,
            );
            self.put_i32((fire + field::SensorFire_task) + field::Task_alternate, 0);
            return;
        }
        if !(self.i16(fire + field::SensorFire_started) != 0) {
            self.put_i32(
                (fire + field::SensorFire_task) + field::Task_alternate,
                data::drawSensorFire,
            );
            self.put_i16(
                fire + field::SensorFire_started,
                self.i16(fire + field::SensorFire_started).wrapping_add(1),
            );
        }
        i = 0;
        'cycle1: while i < 40 {
            match self.i16((fire + field::SensorFire_step) + i * 2) as i32 {
                0 => {
                    self.put_f32(
                        (fire + field::SensorFire_vx) + i * 4,
                        4.0f32 * (-0.5f32 + self.sparkRandom(0.0f32, 1.0f32)),
                    );
                    self.put_f32(
                        (fire + field::SensorFire_vy) + i * 4,
                        5.0f32 * (-0.699999988079071f32 + self.sparkRandom(0.0f32, 1.0f32)),
                    );
                    match self.u16(data::sensorMode) as i32 {
                        0 | 7 => {
                            if (self.u32(self.i32(fire + field::SensorFire_state)) & 4) != 0 {
                                {
                                    let place = (fire + field::SensorFire_vx) + i * 4;
                                    self.put_f32(place, self.f32(place) * 0.550000011920929f32);
                                };
                                {
                                    let place = (fire + field::SensorFire_vy) + i * 4;
                                    self.put_f32(place, self.f32(place) * 0.550000011920929f32);
                                };
                            }
                        }
                        _ => {}
                    }
                    if !(self.i16((fire + field::SensorFire_launched) + i * 2) != 0) {
                        {
                            let place = (fire + field::SensorFire_vx) + i * 4;
                            self.put_f32(place, self.f32(place) * 1.5f32);
                        };
                        {
                            let place = (fire + field::SensorFire_vy) + i * 4;
                            self.put_f32(place, self.f32(place) * 1.5f32);
                        };
                    }
                    self.put_f32(
                        (fire + field::SensorFire_x) + i * 4,
                        6.0f32 * self.f32((fire + field::SensorFire_vx) + i * 4),
                    );
                    self.put_f32(
                        (fire + field::SensorFire_y) + i * 4,
                        7.0f32 * self.f32((fire + field::SensorFire_vy) + i * 4),
                    );
                    {
                        let place = (fire + field::SensorFire_y) + i * 4;
                        self.put_f32(place, self.f32(place) + 5.0f32);
                    };
                    self.put_f32(
                        (fire + field::SensorFire_angle) + i * 4,
                        3.1415927410125732f32 * (-0.5f32 + self.sparkRandom(0.0f32, 1.0f32)),
                    );
                    self.put_f32(
                        (fire + field::SensorFire_spin) + i * 4,
                        0.30000001192092896f32 * (-0.5f32 + self.sparkRandom(0.0f32, 1.0f32)),
                    );
                    self.put_i16(
                        (fire + field::SensorFire_life) + i * 2,
                        self.sparkRandom(0.0f32, 30.0f32) as i16,
                    );
                    self.put_f32((fire + field::SensorFire_size) + i * 4, 36.0f32);
                    self.put_u8(
                        (fire + field::SensorFire_alpha) + i,
                        ((self.i16((fire + field::SensorFire_life) + i * 2) as i32) * 8) as u8,
                    );
                    self.put_i16(
                        (fire + field::SensorFire_frame) + i * 2,
                        self.sparkRandom(0.0f32, 4.0f32) as i16,
                    );
                    self.put_i16((fire + field::SensorFire_launched) + i * 2, 1);
                    {
                        let place = (fire + field::SensorFire_step) + i * 2;
                        self.put_i16(place, self.i16(place).wrapping_add(1));
                    };
                }
                1 => {
                    {
                        let place = (fire + field::SensorFire_vx) + i * 4;
                        self.put_f32(place, self.f32(place) * 0.949999988079071f32);
                    };
                    {
                        let place = (fire + field::SensorFire_vy) + i * 4;
                        self.put_f32(place, self.f32(place) * 0.949999988079071f32);
                    };
                    {
                        let place = (fire + field::SensorFire_vy) + i * 4;
                        self.put_f32(place, self.f32(place) - 0.10000000149011612f32);
                    };
                    {
                        let place = (fire + field::SensorFire_x) + i * 4;
                        self.put_f32(
                            place,
                            self.f32(place) + self.f32((fire + field::SensorFire_vx) + i * 4),
                        );
                    };
                    {
                        let place = (fire + field::SensorFire_y) + i * 4;
                        self.put_f32(
                            place,
                            self.f32(place) + self.f32((fire + field::SensorFire_vy) + i * 4),
                        );
                    };
                    self.put_f32(
                        (fire + field::SensorFire_angle) + i * 4,
                        self.wrapAngle(
                            self.f32((fire + field::SensorFire_angle) + i * 4)
                                + self.f32((fire + field::SensorFire_spin) + i * 4),
                        ),
                    );
                    if self.i16((fire + field::SensorFire_life) + i * 2) != 0 {
                        {
                            let place = (fire + field::SensorFire_life) + i * 2;
                            self.put_i16(place, self.i16(place).wrapping_sub(1));
                        };
                    } else {
                        match self.u16(data::sensorMode) as i32 {
                            0 | 7 => {
                                if (self.u32(self.i32(fire + field::SensorFire_state)) & 20) != 0 {
                                    self.put_i16((fire + field::SensorFire_step) + i * 2, 0);
                                }
                            }
                            _ => {
                                if (self.u32(self.i32(fire + field::SensorFire_state)) & 16) != 0 {
                                    self.put_i16((fire + field::SensorFire_step) + i * 2, 0);
                                }
                            }
                        }
                    }
                    {
                        let place = (fire + field::SensorFire_size) + i * 4;
                        self.put_f32(place, self.f32(place) - 1.0f32);
                    };
                    if (self.u8((fire + field::SensorFire_alpha) + i) as i32) > 7 {
                        {
                            let place = (fire + field::SensorFire_alpha) + i;
                            self.put_u8(place, ((self.u8(place) as i32) - 8) as u8);
                        };
                    }
                    if ((self.i16((fire + field::SensorFire_life) + i * 2) as i32) % 6) == 0 {
                        {
                            let place = (fire + field::SensorFire_frame) + i * 2;
                            self.put_i16(place, self.i16(place).wrapping_add(1));
                        };
                    }
                    if (self.i16((fire + field::SensorFire_frame) + i * 2) as i32) > 3 {
                        self.put_i16((fire + field::SensorFire_frame) + i * 2, 0);
                    }
                }
                _ => {}
            }
            i = i.wrapping_add(1);
        }
        if !((self.u32(self.i32(fire + field::SensorFire_state)) & 20) != 0) {
            self.put_i16(fire + field::SensorFire_fading, 1);
        }
        if (self.i16(fire + field::SensorFire_fading) != 0)
            && (self.i16(fire + field::SensorFire_remaining) != 0)
        {
            self.put_i16(
                fire + field::SensorFire_remaining,
                self.i16(fire + field::SensorFire_remaining).wrapping_sub(1),
            );
        }
        self.drawSensorFire(task);
    }
    pub(crate) fn drawSensorFire(&self, task: i32) {
        let fire: i32 = task;
        let stats: i32 = self.currentHudStats();
        if !(stats != 0) {
            return;
        }
        if !(self.playerHudVisible() != 0) {
            return;
        }
        self.setDepthMode(0, 0);
        self.bindTexture(5);
        self.setBlendMode(2);
        self.drawSensorSparks(fire);
    }
    pub(crate) fn drawSensorSparks(&self, fire: i32) {
        let mut i: i32 = 0;
        let mut dx: i32 = 0;
        let mut dy: i32 = 0;
        let mut x0: i16 = 0;
        let mut y0: i16 = 0;
        let mut x1: i16 = 0;
        let mut x2: i16 = 0;
        let mut x3: i16 = 0;
        let mut u: u16 = 0;
        let mut v: u16 = 0;
        let mut right: u16 = 0;
        let mut bottom: u16 = 0;
        let mut y1: i16 = 0;
        let mut y2: i16 = 0;
        let mut y3: i16 = 0;
        let mut color: u32 = 0;
        let mut dst: i32 = self.spriteVertices();
        let centerX: i32 = 25;
        let centerY: i32 = 244;
        match self.u16(data::sensorMode) as i32 {
            0 | 7 => v = 160,
            _ => v = 96,
        }
        bottom = ((v as i32) + 31) as u16;
        i = 0;
        'cycle2: while i < 40 {
            if self.i16((fire + field::SensorFire_step) + i * 2) != 0 {
                x0 = {
                    x1 = {
                        x2 = {
                            x3 = ((centerX as f32) + self.f32((fire + field::SensorFire_x) + i * 4))
                                as i16;
                            x3
                        };
                        x2
                    };
                    x1
                };
                y0 = {
                    y1 = {
                        y2 = {
                            y3 = ((centerY as f32) + self.f32((fire + field::SensorFire_y) + i * 4))
                                as i16;
                            y3
                        };
                        y2
                    };
                    y1
                };
                dx = ((0.800000011920929f32 * self.f32((fire + field::SensorFire_size) + i * 4))
                    * self.f32((fire + field::SensorFire_angle) + i * 4).cos())
                    as i32;
                dy = (self.f32((fire + field::SensorFire_size) + i * 4)
                    * self.f32((fire + field::SensorFire_angle) + i * 4).sin())
                    as i32;
                x0 = ((x0 as i32) - ((dx as i16) as i32)) as i16;
                y0 = ((y0 as i32) - ((dy as i16) as i32)) as i16;
                x1 = ((x1 as i32) + ((dy as i16) as i32)) as i16;
                y1 = ((y1 as i32) - ((dx as i16) as i32)) as i16;
                x2 = ((x2 as i32) - ((dy as i16) as i32)) as i16;
                y2 = ((y2 as i32) + ((dx as i16) as i32)) as i16;
                x3 = ((x3 as i32) + ((dx as i16) as i32)) as i16;
                y3 = ((y3 as i32) + ((dy as i16) as i32)) as i16;
                u = ((self.i16((fire + field::SensorFire_frame) + i * 2) as i32) * 32) as u16;
                right = ((u as i32) + 31) as u16;
                match self.u16(data::sensorMode) as i32 {
                    0 | 7 => {
                        if (self.u32(self.i32(fire + field::SensorFire_state)) & 16) != 0 {
                            color = ((self.u8((fire + field::SensorFire_alpha) + i) as i32)
                                .wrapping_shl(24)
                                | 0xa58e4) as u32;
                        } else {
                            color = ((self.u8((fire + field::SensorFire_alpha) + i) as i32)
                                .wrapping_shl(24)
                                | 0x763228) as u32
                        }
                    }
                    _ => {
                        color = ((self.u8((fire + field::SensorFire_alpha) + i) as i32)
                            .wrapping_shl(24)
                            | 0x808080) as u32;
                    }
                }
                self.setSpriteVertex(
                    {
                        let prior_value = dst;
                        dst = prior_value.wrapping_add(16);
                        prior_value
                    },
                    u,
                    v,
                    color,
                    x0,
                    y0,
                    0,
                );
                self.setSpriteVertex(
                    {
                        let prior_value = dst;
                        dst = prior_value.wrapping_add(16);
                        prior_value
                    },
                    right,
                    v,
                    color,
                    x1,
                    y1,
                    0,
                );
                self.setSpriteVertex(
                    {
                        let prior_value = dst;
                        dst = prior_value.wrapping_add(16);
                        prior_value
                    },
                    u,
                    bottom,
                    color,
                    x2,
                    y2,
                    0,
                );
                self.setSpriteVertex(
                    {
                        let prior_value = dst;
                        dst = prior_value.wrapping_add(16);
                        prior_value
                    },
                    right,
                    bottom,
                    color,
                    x3,
                    y3,
                    0,
                );
                self.drawSpriteQuad();
            }
            i = i.wrapping_add(1);
        }
    }
}
