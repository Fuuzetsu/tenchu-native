use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn startWind(&self, preset: i32) {
        let mut wind: i32 = 0;
        let mut settings: i32 = 0;
        let mut i: i32 = 0;
        let mut index: i32 = 18;
        if preset <= 17 {
            index = preset;
        }
        settings = data::windPresets + index * 20;
        if self.i32(data::windTask) != 0 {
            self.endTask(self.i32(data::windTask) + field::Wind_task);
        }
        wind = self.createTask(
            data::updateWind,
            0,
            368,
            0,
            17,
            data::windName,
            data::cleanupWind,
            data::cleanupWind,
            0,
        );
        self.put_i32(data::windTask, wind);
        self.zeroVector(data::windVelocity);
        self.zeroVector(wind + field::Wind_delta);
        self.put_f32(wind + field::Wind_speed, 0.0f32);
        self.put_f32(wind + field::Wind_change, 0.0f32);
        self.configureWind(
            self.i32(settings + field::WindPreset_mode),
            self.i16(settings + field::WindPreset_duration) as i32,
            self.i16(settings + field::WindPreset_variation) as i32,
            self.f32(settings + field::WindPreset_horizontal),
            self.f32(settings + field::WindPreset_vertical),
            self.f32(settings + field::WindPreset_yaw),
        );
        self.put_i16(wind + field::Wind_step, 0);
        i = 0;
        'cycle1: while i < 8 {
            self.defaultVector(((wind + field::Wind_blasts) + i * 32) + field::Blast_position);
            self.put_f32(
                ((wind + field::Wind_blasts) + i * 32) + field::Blast_radius,
                0.0f32,
            );
            self.put_f32(
                ((wind + field::Wind_blasts) + i * 32) + field::Blast_growth,
                0.0f32,
            );
            self.put_f32(
                ((wind + field::Wind_blasts) + i * 32) + field::Blast_strength,
                0.0f32,
            );
            self.put_u32(
                ((wind + field::Wind_blasts) + i * 32) + field::Blast_flags,
                0,
            );
            i = i.wrapping_add(1);
        }
        self.zeroVector(data::windVelocity);
        self.srand(1);
    }
    pub(crate) fn cleanupWind(&self, task: i32) -> i32 {
        self.stopWind();
        1
    }
    pub(crate) fn stopWind(&self) {
        if self.i32(data::windTask) != 0 {
            self.endTask(self.i32(data::windTask) + field::Wind_task);
        }
        self.put_i32(data::windTask, 0);
    }
    pub(crate) fn configureWind(
        &self,
        mode: i32,
        duration: i32,
        variation: i32,
        horizontal: f32,
        vertical: f32,
        yaw: f32,
    ) -> i32 {
        let wind: i32 = self.i32(data::windTask);
        if wind != 0 {
            self.put_i16(wind + field::Wind_mode, mode as i16);
            self.put_i16(wind + field::Wind_duration, (duration * 60) as i16);
            self.put_i16(wind + field::Wind_variation, (variation * 60) as i16);
            self.put_f32(
                wind + field::Wind_horizontal,
                (1.0f32 / 60.0f32) * horizontal,
            );
            self.put_f32(wind + field::Wind_vertical, (1.0f32 / 60.0f32) * vertical);
            self.put_f32(wind + field::Wind_yaw, yaw);
            self.put_f32(wind + field::Wind_speed, 0.0f32);
            return 1;
        }
        0
    }
    pub(crate) fn addBlastSource(&self, position: i32, strength: f32, radius: f32, growth: f32) {
        let mut blast: i32 = 0;
        let mut i: i32 = 0;
        if self.i32(data::windTask) != 0 {
            blast = self.i32(data::windTask) + field::Wind_blasts;
            i = 0;
            'cycle1: while i < 8 {
                if !((self.u32(blast + field::Blast_flags) & 1) != 0) {
                    self.storeVector(blast + field::Blast_position, position);
                    self.put_f32(blast + field::Blast_strength, strength);
                    self.put_f32(blast + field::Blast_radius, radius);
                    self.put_f32(blast + field::Blast_growth, growth);
                    {
                        let place = blast + field::Blast_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    break 'cycle1;
                }
                {
                    let prior_value = blast;
                    blast = prior_value.wrapping_add(32);
                };
                i = i.wrapping_add(1);
            }
        }
    }
    pub(crate) fn sampleWind(&self, out: i32, position: i32) {
        let locals = self.locals(16);
        let mut blast: i32 = 0;
        let mut i: i32 = 0;
        let mut distance: f32 = 0.0f32;
        let offset = locals.at(0);
        self.storeVector(out, data::windVelocity);
        blast = if self.i32(data::windTask) == 0 {
            0
        } else {
            self.i32(data::windTask) + field::Wind_blasts
        };
        if blast != 0 {
            i = 0;
            'cycle1: while i < 8 {
                if (self.u32(blast + field::Blast_flags) & 1) != 0 {
                    distance = self.squareRoot(
                        self.distanceSquaredXYZ(blast + field::Blast_position, position),
                    );
                    if distance < self.f32(blast + field::Blast_radius) {
                        self.subtractXYZ(offset, position, blast + field::Blast_position);
                        self.normalizeInPlace(offset);
                        self.scaleVectorXYZ(
                            offset,
                            50.0f32 * self.f32(blast + field::Blast_strength),
                        );
                        self.addXYZ(out, out, offset);
                    }
                }
                {
                    let prior_value = blast;
                    blast = prior_value.wrapping_add(32);
                };
                i = i.wrapping_add(1);
            }
        }
    }
    pub(crate) fn randomWindFraction(&self) -> f32 {
        (1.0f32 / 2147483648.0f32) * (self.rand() as f32)
    }
    pub(crate) fn setWindDirection(&self, wind: i32) {
        self.put_f32(
            data::windVelocity + field::Vec4_x,
            self.f32(wind + field::Wind_speed) * -self.f32(wind + field::Wind_yaw).sin(),
        );
        self.put_f32(
            data::windVelocity + field::Vec4_z,
            self.f32(wind + field::Wind_speed) * -self.f32(wind + field::Wind_yaw).cos(),
        );
    }
    pub(crate) fn updateWind(&self, task: i32) {
        let mut i: i32 = 0;
        let mut blast: i32 = 0;
        let wind: i32 = task;
        if (self.i16(wind + field::Wind_mode) as i32) == 4 {
            return;
        }
        match self.i16(wind + field::Wind_step) as i32 {
            0 => {
                let mut choice2 = self.i16(wind + field::Wind_mode) as i32;
                'cases2: loop {
                    match choice2 {
                        0 => {
                            self.put_f32(
                                wind + field::Wind_yaw,
                                3.1415927410125732f32 * (2.0f32 * self.randomWindFraction()),
                            );
                            self.put_f32(
                                wind + field::Wind_speed,
                                0.10000000149011612f32
                                    * (self.f32(wind + field::Wind_horizontal)
                                        * self.randomWindFraction()),
                            );
                            self.put_f32(
                                (wind + field::Wind_delta) + field::Vec4_x,
                                self.f32(wind + field::Wind_speed)
                                    * -self.f32(wind + field::Wind_yaw).sin(),
                            );
                            self.put_f32(
                                (wind + field::Wind_delta) + field::Vec4_z,
                                self.f32(wind + field::Wind_speed)
                                    * -self.f32(wind + field::Wind_yaw).cos(),
                            );
                            self.put_i16(
                                wind + field::Wind_timer,
                                (((self.i16(wind + field::Wind_duration) as i32) as f32)
                                    + (((self.i16(wind + field::Wind_variation) as i32) as f32)
                                        * self.randomWindFraction()))
                                    as i16,
                            );
                            self.put_f32(
                                (wind + field::Wind_delta) + field::Vec4_y,
                                0.10000000149011612f32
                                    * (self.f32(wind + field::Wind_vertical)
                                        * (self.randomWindFraction() - 0.5f32)),
                            );
                            break 'cases2;
                        }
                        1 => {
                            self.put_f32(
                                wind + field::Wind_change,
                                0.20000000298023224f32
                                    * (self.f32(wind + field::Wind_horizontal)
                                        * (self.randomWindFraction() - 0.5f32)),
                            );
                            self.put_f32(
                                (wind + field::Wind_delta) + field::Vec4_y,
                                0.10000000149011612f32
                                    * (self.f32(wind + field::Wind_vertical)
                                        * (self.randomWindFraction() - 0.5f32)),
                            );
                            self.put_i16(
                                wind + field::Wind_timer,
                                (((self.i16(wind + field::Wind_duration) as i32) as f32)
                                    + (((self.i16(wind + field::Wind_variation) as i32) as f32)
                                        * self.randomWindFraction()))
                                    as i16,
                            );
                            break 'cases2;
                        }
                        2 => {
                            self.put_i16(
                                wind + field::Wind_timer,
                                self.i16(wind + field::Wind_duration),
                            );
                            self.put_f32(wind + field::Wind_change, 1.0f32);
                            choice2 = 3;
                            continue 'cases2;
                        }
                        3 => {
                            self.zeroVector(wind + field::Wind_delta);
                            self.zeroVector(data::windVelocity);
                            return;
                        }
                        _ => {}
                    }
                    break;
                }
                self.put_i16(
                    wind + field::Wind_step,
                    self.i16(wind + field::Wind_step).wrapping_add(1),
                );
            }
            1 => {
                match self.i16(wind + field::Wind_mode) as i32 {
                    0 => {
                        {
                            let place = data::windVelocity + field::Vec4_x;
                            self.put_f32(
                                place,
                                self.f32(place)
                                    + self.f32((wind + field::Wind_delta) + field::Vec4_x),
                            );
                        };
                        {
                            let place = data::windVelocity + field::Vec4_z;
                            self.put_f32(
                                place,
                                self.f32(place)
                                    + self.f32((wind + field::Wind_delta) + field::Vec4_z),
                            );
                        };
                        if (self.f32(data::windVelocity + field::Vec4_x) > 0.0f32)
                            && (self.f32(data::windVelocity + field::Vec4_x)
                                > self.f32(wind + field::Wind_horizontal))
                        {
                            self.put_f32(
                                data::windVelocity + field::Vec4_x,
                                self.f32(wind + field::Wind_horizontal),
                            );
                        }
                        if (self.f32(data::windVelocity + field::Vec4_x) < 0.0f32)
                            && (self.f32(data::windVelocity + field::Vec4_x)
                                < -self.f32(wind + field::Wind_horizontal))
                        {
                            self.put_f32(
                                data::windVelocity + field::Vec4_x,
                                -self.f32(wind + field::Wind_horizontal),
                            );
                        }
                        if (self.f32(data::windVelocity + field::Vec4_z) > 0.0f32)
                            && (self.f32(data::windVelocity + field::Vec4_z)
                                > self.f32(wind + field::Wind_horizontal))
                        {
                            self.put_f32(
                                data::windVelocity + field::Vec4_z,
                                self.f32(wind + field::Wind_horizontal),
                            );
                        }
                        if (self.f32(data::windVelocity + field::Vec4_z) < 0.0f32)
                            && (self.f32(data::windVelocity + field::Vec4_z)
                                < -self.f32(wind + field::Wind_horizontal))
                        {
                            self.put_f32(
                                data::windVelocity + field::Vec4_z,
                                -self.f32(wind + field::Wind_horizontal),
                            );
                        }
                    }
                    1 => {
                        {
                            let place = wind + field::Wind_speed;
                            self.put_f32(
                                place,
                                self.f32(place) + self.f32(wind + field::Wind_change),
                            );
                        };
                        if self.f32(wind + field::Wind_speed)
                            > self.f32(wind + field::Wind_horizontal)
                        {
                            self.put_f32(
                                wind + field::Wind_speed,
                                self.f32(wind + field::Wind_horizontal),
                            );
                        }
                        if self.f32(wind + field::Wind_speed) < 0.0f32 {
                            self.put_f32(wind + field::Wind_speed, 0.0f32);
                        }
                        self.setWindDirection(wind);
                    }
                    2 => {
                        self.put_f32(
                            wind + field::Wind_speed,
                            self.f32(wind + field::Wind_change)
                                * (self.f32(wind + field::Wind_horizontal)
                                    * (0.699999988079071f32
                                        + (0.30000001192092896f32 * self.randomWindFraction()))),
                        );
                        self.setWindDirection(wind);
                    }
                    3 => {
                        self.put_i16(wind + field::Wind_step, 0);
                        return;
                    }
                    _ => {}
                }
                {
                    let place = data::windVelocity + field::Vec4_y;
                    self.put_f32(
                        place,
                        self.f32(place) + self.f32((wind + field::Wind_delta) + field::Vec4_y),
                    );
                };
                if (self.f32(data::windVelocity + field::Vec4_y) > 0.0f32)
                    && (self.f32(data::windVelocity + field::Vec4_y)
                        > self.f32(wind + field::Wind_vertical))
                {
                    self.put_f32(
                        data::windVelocity + field::Vec4_y,
                        self.f32(wind + field::Wind_vertical),
                    );
                }
                if self.f32(data::windVelocity + field::Vec4_y) < 0.0f32 {
                    self.put_f32(data::windVelocity + field::Vec4_y, 0.0f32);
                }
                if (self.i16(wind + field::Wind_timer) as i32) != -1 {
                    if self.i16(wind + field::Wind_timer) != 0 {
                        self.put_i16(
                            wind + field::Wind_timer,
                            self.i16(wind + field::Wind_timer).wrapping_sub(1),
                        );
                    } else {
                        match self.i16(wind + field::Wind_mode) as i32 {
                            0 | 1 => {
                                self.put_i16(wind + field::Wind_step, 0);
                            }
                            2 => {
                                {
                                    let place = wind + field::Wind_change;
                                    self.put_f32(place, self.f32(place) * 0.8899999856948853f32);
                                };
                                if self.f32(wind + field::Wind_change) <= 9.999999747378752e-05f32 {
                                    self.put_i16(wind + field::Wind_mode, 3);
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
            _ => {}
        }
        blast = wind + field::Wind_blasts;
        i = 0;
        'cycle5: while i < 8 {
            if (self.u32(blast + field::Blast_flags) & 1) != 0 {
                {
                    let place = blast + field::Blast_radius;
                    self.put_f32(
                        place,
                        self.f32(place) + self.f32(blast + field::Blast_growth),
                    );
                };
                {
                    let place = blast + field::Blast_strength;
                    self.put_f32(place, self.f32(place) * 0.8999999761581421f32);
                };
                if self.f32(blast + field::Blast_strength) <= 0.10000000149011612f32 {
                    {
                        let place = blast + field::Blast_flags;
                        self.put_u32(place, self.u32(place) & ((!1) as u32));
                    };
                }
            }
            {
                let prior_value = blast;
                blast = prior_value.wrapping_add(32);
            };
            i = i.wrapping_add(1);
        }
    }
}
