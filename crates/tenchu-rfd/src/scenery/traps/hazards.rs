use super::*;
use std::f32::consts::PI;

impl<S: ReadAt> Traps<'_, '_, S> {
    pub(super) fn launcher(&mut self, from: u32, to: u32, code: u16, trigger: u8) -> Result<()> {
        let item = code != 10018;
        let t = self.schedule(
            *b"Cano",
            192,
            if item { ITEM } else { CANNON },
            self.frame.callbacks[0],
        )?;
        if t != 0 {
            let origin = self.point(self.table(from))?;
            let target = self.point(self.table(to))?;
            self.props.put(t + POS, origin)?;
            self.props.put(t + 160, target)?;
            self.put(t + 132, 13009i16)?;
            self.put(t + 176, [0u16, 0, code])?;
            self.put(t + 183, [u8::from(item), trigger])?;
            let delta = target - origin;
            let yaw = wrap(wrap(delta.x.atan2(delta.z)) + self.props.host.rng.unit() * 0.05235988);
            self.put(t + ROT, [0., yaw, 0., 0.])?;
        }
        Ok(())
    }
    pub(super) fn cannon(&mut self, item: bool) -> Result<()> {
        let t = self.task;
        if self.props.s.end != 0 {
            self.put(t + 176, 100u16)?;
        }
        let mut phase = self.get::<u16>(t + 176)?;
        if phase == 0 {
            if item {
                if self.down(t + 178)? > 0 {
                    return Ok(());
                }
                phase = 1;
            } else {
                let ready = match self.get::<u8>(t + 184)? {
                    1 => self.signals & 0x8000 != 0,
                    2 => self.signals & 0x10000 != 0,
                    3 => self.visitor(side)?.is_some() && self.down(t + 178)? < 0,
                    _ => self.down(t + 178)? < 0,
                };
                if ready {
                    self.put(t + 176, 1u16)?;
                }
                return Ok(());
            }
        }
        match phase {
            1 => {
                let next = if self.get::<u8>(t + 183)? == 1 {
                    if item { 99u16 } else { 100 }
                } else {
                    0
                };
                if item {
                    self.emit(10, t, self.get::<u16>(t + 180)?.into())?;
                } else {
                    self.emit(9, t, 25)?;
                }
                self.put(t + 178, 120i16)?;
                self.put(t + 176, next)
            }
            2 if !item && self.down(t + 178)? < 0 => self.put(t + 176, 3u16),
            99 if item => {
                let item = self.get::<u32>(t + 188)?;
                if item != 0 && self.get::<u32>(item + 160)? & 0x4018 == 0 {
                    return Ok(());
                }
                Tasks::destroy(self.props.ram, t)
            }
            100 => Tasks::destroy(self.props.ram, t),
            _ => Ok(()),
        }
    }
    pub(super) fn volley(&mut self) -> Result<()> {
        let t = self.task;
        let phase = self.get::<u16>(t + PHASE)?;
        if phase == 0 {
            self.put(t + TIMER, 30i16)?;
            self.put(t + PHASE, 1i16)?;
        } else if self.down(t + TIMER)? < 0 {
            if phase == 5 {
                return self.put(t + PHASE, 0i16);
            }
            let (slot, item, timer) = [
                (41, 10011, 30i16),
                (44, 10011, 90),
                (42, 10009, 90),
                (43, 10009, 360),
            ][usize::from(phase - 1)];
            self.launcher(slot, 45, item, 0)?;
            self.put(t + TIMER, timer)?;
            self.put(t + PHASE, phase + 1)?;
        }
        Ok(())
    }
    pub(super) fn gas(&mut self) -> Result<()> {
        let t = self.task;
        let hz = if self.props.s.pal != 0 { 50i16 } else { 60 };
        if self.props.s.end != 0 {
            self.put(t + 160, 100u16)?;
        }
        match self.get::<u16>(t + 160)? {
            0 => {
                Contacts::init_body(self.props.ram, t, 100., -200., 13005)?;
                self.put(t + 136, [0u8, 2])?;
                self.put(t + 148, 0x8f0020u32)?;
                self.put(t + 134, 1u16)?;
                self.put(t + 76, 1f32)?;
                self.put(t + 160, 1i16)?;
            }
            1 if self.signals & 0x4000 != 0 => {
                self.emit(1, t, 0)?;
                self.put(t + 164, 1u8)?;
                self.serial(t)?;
                self.put(t + 160, 2i16)?;
            }
            p @ (2 | 3) => {
                if p == 2 {
                    self.emit(3, t, 9)?;
                    self.emit(4, t + POS, 0)?;
                }
                self.serial(t)?;
                // The smoke release falls through to the first timer decrement.
                self.put(t + 162, hz * 5 - 1)?;
                self.put(t + 160, 4i16)?;
            }
            4 if self.down(t + 162)? < 0 => {
                self.emit(2, t, 0)?;
                self.put(t + 164, 0u8)?;
                self.put(t + 162, hz * 2)?;
                self.put(t + 160, 5i16)?;
            }
            5 if self.down(t + 162)? < 0 => self.put(t + 160, 1i16)?,
            100 => {
                if self.get::<u8>(t + 164)? != 0 {
                    self.emit(2, t, 0)?;
                }
                Tasks::destroy(self.props.ram, t)?;
            }
            _ => {}
        }
        Ok(())
    }
    fn remove_magma(&mut self, t: u32) -> Result<()> {
        if self.get::<u8>(t + 180)? != 0 {
            self.emit(2, t, 0)?;
            self.put(t + 180, 0u8)?;
        }
        Ok(())
    }
    pub(super) fn magma(&mut self) -> Result<()> {
        let t = self.task;
        if self.props.s.end != 0 {
            self.remove_magma(t)?;
            return Tasks::destroy(self.props.ram, t);
        }
        if self.props.s.player == 0 {
            return Ok(());
        }
        let bounds = self.get::<u32>(t + 164)?;
        let low = self.get(bounds)?;
        let high = self.get(bounds + 16)?;
        if self.visitor(|p| inside(p, low, high))?.is_none() {
            return self.remove_magma(t);
        }
        match self.get::<u16>(t + 172)? {
            0 => {
                Contacts::init_body(self.props.ram, t, 150., 150., 13006)?;
                self.put(t + 136, [0u8, 3])?;
                self.put(t + 148, 0xc00000u32)?;
                self.put(t + 134, 1u16)?;
                self.put(t + 76, 10f32)?;
                self.put(t + 172, 1i16)?;
            }
            p @ (1 | 2) => {
                if p == 1 && self.get::<u8>(t + 180)? == 0 {
                    self.emit(1, t, 0)?;
                    self.put(t + 180, 1u8)?;
                }
                self.put(t + 137, 3u8)?;
                self.serial(t)?;
                let i = self.get::<u16>(t + 178)? + 1;
                let i = if i >= self.get::<u16>(t + 176)? { 0 } else { i };
                self.put(t + 178, i)?;
                let path = self.get::<u32>(t + 160)? + u32::from(i) * 32;
                let mut p = self.point(path)?;
                let end = self.point(path + 16)?;
                let delta = end - p;
                let r = self.get::<f32>(t + 64)?;
                let length = (delta.x * delta.x + delta.z * delta.z).sqrt();
                let step = normalize(delta.truncate()) * (r * 2.);
                self.props.put(t + 96, step.extend(delta.w))?;
                self.props.put(t + 112, end)?;
                p.y -= r;
                self.props.put(t + POS, p)?;
                self.put(t + 168, length / (r * 2.))?;
                self.put(t + 172, 3i16)?;
            }
            3 => {
                self.props
                    .put(t + POS, self.point(t + POS)? + self.point(t + 96)?)?;
                let n = self.get::<f32>(t + 168)? - 1.;
                self.put(t + 168, n)?;
                if n < 0. {
                    self.remove_magma(t)?;
                    self.put(t + 137, 0u8)?;
                    self.put(t + 174, 60i16)?;
                    self.put(t + 172, 4i16)?;
                }
            }
            4 if self.down(t + 174)? < 0 => self.put(t + 172, 1i16)?,
            _ => {}
        }
        Ok(())
    }
    pub(super) fn blasts(&mut self, resume: u32) -> Result<u32> {
        let t = self.task;
        if self.get::<u16>(t + PHASE)? == 0 {
            for i in 0..4 {
                let b = body(t, i);
                let site = self.point(self.table(46 + i))?;
                self.props.put(b + POS, site.with_w(1.))?;
                self.props.put(b + ROT, Vec4::ZERO)?;
                self.put(b + 64, site.w)?;
                self.put(b + MODEL, t + 32 + i * SIZE)?;
                self.put(b + STEP, 0u16)?;
            }
            self.put(t + PHASE, 1u16)?;
        }
        // A detonation resumes on the same mine for the burst count.
        // Subsequent explosions resume on the next mine after consuming RNG.
        let start = if resume >= 8 {
            resume - 8
        } else {
            resume.saturating_sub(1)
        };
        for i in start..4 {
            let b = body(t, i);
            let phase = self.get::<u16>(b + STEP)?;
            let radius = self.get::<f32>(b + 64)?;
            match phase {
                0 => {
                    Contacts::init_body(self.props.ram, b, radius, -20., 13002)?;
                    self.put(b + 136, [0u8, 2])?;
                    self.put(b + 154, 0u16)?;
                    self.put(b + 90, 400i16)?;
                    self.put(b + 148, 0xc00003u32)?;
                    self.put(b + 76, 50f32)?;
                    self.put(b + COUNT, 0i16)?;
                    self.put(b + STEP, 1u16)?;
                }
                1..=3 => {
                    if phase == 1 {
                        self.register(b)?;
                    }
                    if phase <= 2 {
                        self.serial(b)?;
                        self.put(b + STEP, 3u16)?;
                    }
                    if self.get::<u16>(b + FLAGS)? & DETONATED != 0 {
                        if resume != i + 1 {
                            self.emit(8, b, b + POS)?;
                            return Ok(i + 1);
                        }
                        self.flags(b, DETONATED, 0)?;
                        let n = self.props.host.rng.below(3) + 1;
                        self.put(b + 190, n as i16)?;
                        self.put(b + STEP, 4u16)?;
                    }
                }
                4 | 5 => {
                    if phase == 4 {
                        let timer = self.props.host.rng.below(30) + 10;
                        self.put(b + COUNT, timer as i16)?;
                        self.put(b + STEP, 5u16)?;
                    }
                    if self.down(b + COUNT)? < 0 {
                        let spread = self.props.host.rng.unit() * radius;
                        let angle = self.props.host.rng.unit() * 2. * PI - PI;
                        let mut p = self.point(b + POS)?;
                        p.x += angle.sin() * spread;
                        p.z += angle.cos() * spread;
                        let at = self.get::<u32>(b + MODEL)? + POSITION;
                        self.props.put(at, p)?;
                        self.emit(8, b, at)?;
                        let n = self.down(b + 190)?;
                        self.put(b + STEP, if n > 0 { 4u16 } else { 6 })?;
                        return Ok(i + 9);
                    }
                }
                6 if self.down(b + COUNT)? < 0 => self.put(b + STEP, 2u16)?,
                _ => {}
            }
        }
        Ok(0)
    }
}
