use super::*;
use tenchu_assets::darkness::hud::FlowerKey;

impl Flower {
    pub(super) fn spread(&mut self, rng: &mut Random, release: bool) {
        if self.step == 0 {
            self.orbit_speed = ((f64::from(rng.unit()) * 0.2 + f64::from(0.67f32))
                * (f64::from(PI) / 180.)) as f32;
            self.span = 120.;
            self.step = 1;
        }
        if self.step == 1 && release {
            self.drift = [
                -(rng.unit() * 0.5 * RAD),
                rng.unit() * 0.4 * RAD,
                rng.unit() * 0.4 * RAD,
            ];
            self.step = 2;
        }
        if self.step == 2 {
            let angle = (self.phase * RAD).sin() * 90.;
            self.radius = (angle * RAD).sin() * self.span;
            self.phase += 1.666_666_6;
            if self.phase >= 90. {
                self.step = 1000;
            }
            self.angle = wrap(self.angle - self.orbit_speed);
            for i in 0..3 {
                self.rotation[i] = wrap(self.rotation[i] + self.drift[i]);
            }
        } else if self.step == 1000 {
            self.switch(if self.index == 0 { SPIRAL } else { PATH });
        }
        self.place();
        self.tumble(rng);
    }

    pub(super) fn follow(&mut self, path: &[FlowerKey], rng: &mut Random) -> Result<()> {
        if self.step == 0 {
            self.path_angle = self.angle * DEG;
            self.angle = 0.;
            self.key = 1;
            self.step = 1;
        }
        if self.step == 1 {
            let key = path
                .get(self.key as usize)
                .ok_or("RFD flower path ended before reaching the water")?;
            self.start = self.position;
            let angle = (self.path_angle + key.angle) * RAD;
            let end = [
                angle.cos() * key.radius,
                key.height,
                angle.sin() * key.radius,
            ];
            self.delta = std::array::from_fn(|i| end[i] - self.start[i]);
            self.duration = key.frames;
            self.timer = 0;
            self.key += 1;
            self.step = 2;
        }
        self.timer += 1;
        for i in 0..3 {
            self.position[i] =
                self.delta[i] * self.timer as f32 / self.duration as f32 + self.start[i];
        }
        if self.timer >= self.duration {
            self.step = 1;
        }
        if self.position[1] > -20. {
            for angle in &mut self.rotation[..3] {
                *angle /= 2.;
            }
            self.switch(FLOAT);
        }
        self.tumble(rng);
        Ok(())
    }

    pub(super) fn spiral(&mut self) -> bool {
        match self.step {
            0 | 10 => {
                if self.step == 10 {
                    self.radius = 0. - self.radius;
                    self.angle = wrap(self.angle + PI);
                }
                self.offset = self.radius * if self.step == 0 { 0.54 } else { 0.62 };
                self.span = self.radius + self.offset;
                self.phase = 0.;
                self.start = self.position;
                self.step += 1;
            }
            5 => {
                self.span = (self.radius - self.old_radius).abs() * 2.;
                self.phase = 0.;
                self.step = 6;
            }
            20 => {
                self.radius = 0. - self.radius;
                self.offset = self.radius / 40.;
                self.angle = wrap(self.angle + PI);
                self.speed = (-560. - self.position[1]).abs() / 40.;
                self.start = self.position;
                self.step = 21;
            }
            _ => {}
        }
        match self.step {
            1 | 11 => {
                let first = self.step == 1;
                self.phase += 1.42;
                if self.phase >= if first { 82. } else { 90. } {
                    self.step = if first { 5 } else { 20 };
                }
                let z = (self.phase * RAD).sin();
                self.old_radius = self.radius;
                self.radius = (1. - z * z) * self.span - self.offset;
                self.position[1] = z * if first { 205. } else { 117.142_86 } + self.start[1];
                self.angle = wrap(
                    self.angle
                        + if first {
                            0.005_585_053_5
                        } else {
                            0.009_075_712
                        },
                );
            }
            6 => {
                self.phase += 6.;
                if self.phase >= 90. {
                    self.step = 10;
                }
                self.radius -= (self.phase * RAD).cos() * self.span;
                self.position[1] += 0.021;
            }
            21 => {
                self.radius -= self.offset;
                if self.radius <= 0. {
                    self.step = 30;
                }
                self.position[1] += self.speed;
                self.angle = wrap(self.angle + 0.013_124_876);
            }
            30 => {
                self.rotation = [0., self.rotation[1], 0., 1.];
                self.position[1] = -560.;
                self.switch(DESCEND);
            }
            _ => {}
        }
        self.place();
        self.action == DESCEND
    }

    pub(super) fn descend(&mut self, rng: &mut Random) {
        match self.step {
            0 => {
                self.phase = 90.;
                self.span = 55.;
                self.angle = wrap(self.angle + PI);
                self.speed *= 1.1;
                self.step = 1;
            }
            10 => {
                self.speed *= 1.1;
                self.step = 11;
            }
            20 => {
                self.phase = 0.;
                self.span = self.radius - 15.;
                self.step = 21;
            }
            30 => {
                self.phase = 0.;
                self.offset = self.radius;
                self.span = 20.;
                self.step = 31;
            }
            _ => {}
        }
        let step = self.step;
        if step != 40 {
            self.phase += match step {
                1 => 2.12,
                11 => -2.12,
                21 => 1.6,
                _ => 2.1,
            };
            let angle = wrap(self.phase * RAD);
            self.radius = match step {
                1 | 11 => angle.cos() * self.span,
                21 => angle.cos() * self.span + 15.,
                _ => angle.sin() * self.span + self.offset,
            };
            self.position[1] += self.speed;
            self.angle = wrap(self.angle + if step == 1 { 0.020_943_953 } else { -RAD });
            match step {
                1 if self.phase >= 195. => self.step = 10,
                11 if self.phase <= 160. => self.step = 20,
                21 if self.phase > 99. => self.step = 30,
                31 if self.position[1] >= -20. => self.switch(FLOAT),
                31 if self.phase > 160. => self.step = 40,
                _ => {}
            }
        }
        self.place();
        self.tumble(rng);
    }
}
