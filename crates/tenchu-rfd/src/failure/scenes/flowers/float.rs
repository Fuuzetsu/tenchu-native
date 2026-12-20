use super::*;
use crate::terrain::normalize;
use glam::Vec3;

impl Flower {
    fn drift(&mut self) {
        let change = self.turn / self.speed;
        self.phase += change;
        if self.phase < 0. {
            self.phase += 360.;
        }
        if self.phase > 360. {
            self.phase -= 360.;
        }
        let angle = wrap(self.phase * RAD);
        self.position[0] += angle.cos() / self.speed;
        self.position[2] += angle.sin() / self.speed;
    }
    fn land(&mut self, rng: &mut Random) {
        self.position[1] = -20.;
        self.angle = self.rotation[1] * DEG;
        self.spin = rng.unit() - 0.5;
        self.speed = rng.unit() * 3. + 3.;
        for i in [0, 2] {
            let mut landing = wrap(self.rotation[i]) * DEG;
            if landing < 0. {
                landing += 360.;
            }
            self.target[i] = if landing < 90. {
                0.
            } else if landing > 270. {
                360.
            } else {
                180.
            };
            self.tilt[i] = self.target[i] - landing;
        }
        self.timer = 25;
        self.step = 1;
    }
    fn slide(&mut self, rng: &mut Random) {
        match self.step {
            11 => {
                self.timer = rng.below(500) + 300;
                self.step += 1;
            }
            30 => {
                self.timer = rng.below(500) + 20;
                self.spin *= 0.65;
                self.step += 1;
            }
            40 => {
                self.phase = rng.unit() * 360.;
                self.turn = rng.unit() - 0.5;
                self.spin *= 1.16;
                self.step += 1;
            }
            50 => {
                self.turn = rng.unit() - 0.5;
                self.speed *= 2.121_307_8;
                self.step += 1;
            }
            _ => {}
        }
        match self.step {
            1 => {
                self.timer -= 1;
                if self.timer < 0 {
                    self.step = 10;
                }
                for i in [0, 2] {
                    self.tilt[i] /= 1.105_2;
                    self.rotation[i] = wrap((self.target[i] + self.tilt[i]) * RAD);
                }
            }
            10 => {
                self.phase = rng.unit() * 360.;
                self.turn = rng.unit() - 0.5;
                self.speed = rng.unit() * 3. + 3.;
                self.step = 11;
            }
            12 => {
                self.timer -= 1;
                if self.timer < 0 {
                    self.step = 20;
                }
                self.drift();
            }
            20 => {
                self.speed *= 1.007_92;
                if self.speed > 20. {
                    self.step = 30;
                }
                self.drift();
            }
            31 => {
                self.timer -= 1;
                if self.timer < 0 {
                    self.step = 40;
                }
            }
            41 => {
                self.speed *= 0.987_300_8;
                if self.speed < 6. {
                    self.step = 11;
                }
                self.drift();
            }
            51 => {
                self.speed *= 1.210_205_3;
                if self.speed > 20. {
                    self.step = 60;
                }
                self.drift();
            }
            61 => {
                self.speed *= 0.968_730_1;
                if self.speed < 6. {
                    self.contact = 0;
                    self.step = 11;
                }
                self.drift();
            }
            _ => {}
        }
    }
}

impl<S: ReadAt> Tick<'_, '_, S> {
    fn other(&self, scene: u32, slot: u32) -> Result<Flower> {
        let addr = self.ram.read::<u32>(scene + 72 + 4 * slot)?;
        self.ram.read(addr + 32)
    }

    fn collide(&mut self, f: &mut Flower) -> Result<()> {
        let other = self.other(f.scene, f.contact)?;
        let between = normalize(Vec3::from_slice(&f.position) - Vec3::from_slice(&other.position));
        // This contact test feeds the heading in degrees directly to sin and cos.
        let axis = normalize(Vec3::new(f.phase.cos(), 0., f.phase.sin()));
        if between.dot(axis) < 0. {
            // Both deflection angles are discarded before the next drift.
            self.host.rng.unit();
            if f.index < f.contact - 1 {
                let middle = std::array::from_fn(|i| {
                    (other.position[i] - f.position[i]) / 2. + f.position[i]
                });
                self.splash(f.scene, 2, 0, middle)?;
            }
        }
        f.speed *= 0.851_739_2;
        f.phase = self.host.rng.unit() * 360.;
        f.turn = self.host.rng.unit() - 0.5;
        f.step = 61;
        Ok(())
    }

    pub(super) fn float(&mut self, f: &mut Flower) -> Result<()> {
        f.start = f.position;
        if f.step == 0 {
            f.land(&mut self.host.rng);
            for (preset, delay) in [
                (0, 0),
                (1, 20),
                (1, 39),
                (2, 57),
                (2, 74),
                (3, 90),
                (3, 105),
            ] {
                self.splash(f.scene, preset, delay, f.position)?;
            }
        }
        if f.step == 60 {
            self.collide(f)?;
        }
        f.slide(&mut self.host.rng);
        if f.step != 1 && f.contact == 0 {
            for i in 0..5 {
                if i == f.index {
                    continue;
                }
                let other = self.other(f.scene, i + 1)?;
                if (other.position[0] - f.position[0]).abs() < 25.
                    && (other.position[2] - f.position[2]).abs() < 25.
                {
                    f.contact = i + 1;
                    f.position = f.start;
                    f.step = 50;
                    break;
                }
            }
        }
        f.angle += f.spin;
        f.rotation[1] = wrap(f.angle * RAD);
        Ok(())
    }
}
