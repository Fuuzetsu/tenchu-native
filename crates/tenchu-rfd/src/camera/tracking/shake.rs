use super::*;

fn center(player: u8, flags: u32) -> [f32; 2] {
    let x = if flags & 0x0400_0000 == 0 || player > 2 {
        2048.
    } else if player == 0 {
        1888.
    } else {
        2208.
    };
    [x, 2048.]
}

impl Control {
    pub(super) fn reset_shake(&mut self, ram: &mut Memory<'_>, flags: u32) -> Result<()> {
        self.shake_type = -1;
        self.shake_index = -1;
        self.shake_counter = 0;
        self.shake_frame = 1;
        self.shake_phase = 0;
        ram.write(self.viewport + 12, bytes_of(&center(self.player, flags)))
    }

    fn preset(&self, cameras: &Cameras) -> Result<[u8; 8]> {
        let bank = match self.shake_type {
            0 | 1 => 0,
            2 | 3 => 5,
            4 => 10,
            _ => return Err("Invalid camera shake".into()),
        };
        cameras
            .shakes
            .get((bank + i32::from(self.shake_index)) as usize)
            .copied()
            .ok_or_else(|| "Invalid camera shake profile".into())
    }

    pub(super) fn start_shake(
        &mut self,
        ram: &Memory<'_>,
        cameras: &Cameras,
        index: i8,
        kind: i8,
        source: u32,
    ) -> Result<()> {
        let mut strength = 1.;
        if source != 0 && kind != 4 {
            let gap = xyz(ram.read(self.camera)?).distance(xyz(ram.read(source)?)) - 1000.;
            if gap >= 0. {
                let profile = Self {
                    shake_index: index,
                    shake_type: kind,
                    ..*self
                }
                .preset(cameras)?;
                let range = f32::from_le_bytes(profile[4..].try_into().unwrap());
                if range != 0. {
                    let cutoff = range - 1000.;
                    if gap > cutoff {
                        return Ok(());
                    }
                    strength = 1. - (1. / cutoff) * gap;
                }
            }
        }
        self.shake_scale = strength;
        self.shake_type = kind;
        self.shake_index = index;
        self.shake_counter = 0;
        self.shake_frame = 1;
        self.shake_phase = 0;
        self.shake_amount = 0.;
        Ok(())
    }

    pub(super) fn shake(
        &mut self,
        ram: &mut Memory<'_>,
        cameras: &Cameras,
        flags: u32,
    ) -> Result<()> {
        if self.shake_type == -1 {
            return Ok(());
        }
        let mut offset = center(self.player, flags);
        let [a, b, c, d, rise, decay, increase, decrease] = self.preset(cameras)?;
        match self.shake_type {
            0 | 1 if self.shake_frame <= i16::from(a) => {
                // Two ticks below center, three above. The division precedes scaling.
                let level = f32::from(i16::from(a) / self.shake_frame) * self.shake_scale;
                offset[usize::from(self.shake_type == 0)] += if self.shake_counter < 2 {
                    -level
                } else {
                    level
                };
                self.shake_counter += 1;
                if self.shake_counter > 4 {
                    self.shake_counter = 0;
                    self.shake_phase += 1;
                    if self.shake_phase >= b {
                        self.shake_phase = 0;
                        self.shake_frame += 1;
                    }
                }
            }
            2 | 3 if self.shake_frame <= i16::from(b) + i16::from(c) => {
                let rate = f32::from(d) * 0.01;
                if self.shake_frame < i16::from(b) {
                    self.shake_amount += (f32::from(a) - self.shake_amount) * rate;
                } else {
                    self.shake_amount -= rate * self.shake_amount;
                }
                let delta = self.shake_scale * self.shake_amount;
                offset[1] += if self.shake_type == 2 { delta } else { -delta };
                self.shake_frame += 1;
            }
            4 if self.shake_frame <= i16::from(rise) + i16::from(decay) => {
                if self.shake_frame <= i16::from(rise) {
                    let amplitude = f32::from_le_bytes([a, b, c, d]);
                    self.shake_amount += if increase == 0 {
                        amplitude / f32::from(rise)
                    } else {
                        (amplitude - self.shake_amount) * (f32::from(increase) * 0.01)
                    };
                } else {
                    self.shake_amount -= (f32::from(decrease) * 0.01) * self.shake_amount;
                }
                let focal = ram.read::<f32>(self.camera + 80)? + self.shake_amount;
                ram.write(self.camera + 80, bytes_of(&focal))?;
                self.shake_frame += 1;
            }
            _ => self.shake_type = -1,
        }
        ram.write(self.viewport + 12, bytes_of(&offset))
    }
}
#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires a user-supplied Xbox disc"]
    fn camera_shake_decay_divides_before_distance_attenuation() -> Result<()> {
        let cameras = crate::tests::files_from_disc()?.cameras;
        let mut ram = Memory(&mut [0; 2048]);
        let mut c = Control {
            viewport: 200,
            player: 1,
            camera: 600,
            ..Control::zeroed()
        };
        let split = 0x0400_0000;
        c.reset_shake(&mut ram, split)?;
        ram.write(100, bytes_of(&[1500f32, 0., 0., 1.]))?;
        c.start_shake(&ram, &cameras, 1, 1, 100)?;
        for step in 0..16 {
            c.shake(&mut ram, &cameras, split)?;
            let delta = match step {
                0 | 1 | 5 | 6 | 10 | 11 => -1.5,
                15 => -0.5,
                _ => 1.5,
            };
            assert_eq!(ram.read::<[f32; 2]>(212)?, [2208. + delta, 2048.]);
        }
        // A distant new source cannot displace the shake already playing.
        ram.write(100, bytes_of(&[2001f32, 0., 0., 1.]))?;
        c.start_shake(&ram, &cameras, 0, 0, 100)?;
        c.shake(&mut ram, &cameras, split)?;
        assert_eq!(ram.read::<[f32; 2]>(212)?, [2207.5, 2048.]);
        Ok(())
    }
}
