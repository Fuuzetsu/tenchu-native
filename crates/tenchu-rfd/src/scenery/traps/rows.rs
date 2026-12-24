use super::*;

pub(super) fn angles(d: Vec4) -> Vec4 {
    Vec4::new(
        d.y.atan2((d.x * d.x + d.z * d.z).sqrt()),
        (-d.x).atan2(-d.z),
        0.,
        0.,
    )
}
impl<S: ReadAt> Traps<'_, '_, S> {
    fn mount(&mut self, base: u32, slot: u32, n: u32) -> Result<()> {
        let t = self.task;
        let dir = self.table(base + n);
        let rotation = angles(self.point(dir)?);
        for i in 0..n {
            let b = body(t, slot + i);
            let m = t + 32 + (slot + i) * SIZE;
            let at = self.table(base + i);
            let position = self.point(at)?;
            self.put(b + ORIGIN, at)?;
            self.put(b + DIR, dir)?;
            self.put(b + MODEL, m)?;
            self.props.put(m + 128, rotation)?;
            if base == 0 || base == 11 {
                self.props.put(m + POSITION, position)?;
            }
            self.put(b + TRAVEL, 0f32)?;
            self.put(b + STEP, [0i16; 2])?;
            self.put(b + INDEX, i as i16)?;
            self.props.put(b + POS, position)?;
            self.props.put(b + ROT, rotation)?;
            self.put(b + RANGE, self.get::<f32>(dir + 16 + i * 4)?)?;
            let floor = if base == 0 {
                self.put(b + TRAIL, t + TRAILS + i * trail::SIZE)?;
                self.put(b + END, self.table(i + 6))?;
                self.table(10)
            } else {
                self.put(b + END, 0u32)?;
                dir + 32
            };
            self.put(b + FLOOR, self.get::<f32>(floor + i * 4)?)?;
            Contacts::init_body(self.props.ram, b, 15., -20., 10032)?;
        }
        Ok(())
    }
    fn ready(&self, slot: u32, n: u32) -> Result<bool> {
        for i in slot..slot + n {
            if self.get::<u16>(body(self.task, i) + FLAGS)? & RESET == 0 {
                return Ok(false);
            }
        }
        Ok(true)
    }
    pub(super) fn launched(&mut self) -> Result<()> {
        let t = self.task;
        match self.get::<i16>(t + PHASE)? {
            0 => {
                self.mount(0, 0, 4)?;
                self.put(t + PHASE, 1u16)?;
            }
            1 if self.signals & 0x400 != 0 => {
                self.put(t + NEXT, 0u16)?;
                self.put(t + TIMER, 0u16)?;
                self.put(t + PHASE, 2u16)?;
            }
            2 if self.down(t + TIMER)? <= 0 => {
                let next = self.get::<u16>(t + NEXT)?;
                let b = body(t, u32::from(next));
                self.flags(b, 0, LAUNCH)?;
                self.put(t + TIMER, 6u16)?;
                self.emit(3, b, 0xca0)?;
                self.put(t + NEXT, next + 1)?;
                if next + 1 >= 4 {
                    self.put(t + PHASE, 3u16)?;
                }
            }
            3 if self.ready(0, 4)? => {
                self.put(t + TIMER, 120i16)?;
                self.put(t + PHASE, 4u16)?;
            }
            4 if self.down(t + TIMER)? < 0 => self.put(t + PHASE, 1u16)?,
            _ => {}
        }
        for i in 0..4 {
            self.fire(body(t, i))?;
        }
        Ok(())
    }
    pub(super) fn row(&mut self, base: u32, row: u32) -> Result<()> {
        let slot = row * 4;
        let state = self.task + PHASE + row * 2;
        let timer = self.task + TIMER + row * 2;
        let n = if base == 55 { 3 } else { 4 };
        let delay = row as i16 * 20;
        let fire = if delay == 0 { 2 } else { 3 };
        let mut phase = self.get::<i16>(state)?;
        if phase == 0 {
            self.mount(base, slot, n)?;
            phase = 1;
        }
        match phase {
            1 => {
                if self
                    .visitor(|p| match base {
                        11 => inside(p, [2400., -950., -1120.], [2600., -600., -920.]),
                        55 => inside(p, [1000., -400., -1900.], [1250., 0., -1750.]),
                        _ => side(p),
                    })?
                    .is_some()
                {
                    self.put(timer, delay)?;
                    phase += 1;
                }
            }
            2 if delay != 0 => {
                if self.down(timer)? < 0 {
                    phase += 1;
                }
            }
            x if x == fire => {
                for i in slot..slot + n {
                    self.flags(body(self.task, i), 0, LAUNCH)?;
                }
                self.emit(3, body(self.task, slot + 1), 0xca0)?;
                phase += 1;
            }
            x if x == fire + 1 => {
                if self.ready(slot, n)? {
                    self.put(
                        timer,
                        if matches!(base, 11 | 55) {
                            120
                        } else {
                            40 - delay
                        },
                    )?;
                    phase += 1;
                }
            }
            x if x == fire + 2 && self.down(timer)? < 0 => phase = 1,
            _ => {}
        }
        self.put(state, phase)?;
        for i in slot..slot + n {
            self.extend(body(self.task, i))?;
        }
        Ok(())
    }
}
