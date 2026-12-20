use super::*;
use crate::math::wrap;
use std::f32::consts::PI;

fn lowered(event: i32, mission: u32) -> bool {
    event == 1 && mission & 1 == 0 || mission & 2 != 0
}

impl<S: ReadAt> Props<'_, '_, S> {
    pub(super) fn body3(&mut self, t: u32, state: u16) -> Result<()> {
        if self.s.event == 0 || !self.visible(t + GROUP)? {
            return Ok(());
        }
        if state == 0 {
            if crate::blood::Blood::mode(self.s.region) == 1 {
                let [x, y, z, _] = self.host.files.regions.scenery.body3;
                let point = self.s.effects;
                self.put(point, Vec4::new(x, y - 5., z, 1.))?;
                self.put(point + 16, Vec4::new(0., -1., 0., 0.))?;
                self.host.blood.add(self.ram, [point, point + 16, 0, 3])?;
            }
            self.phase(t + 32, 1)?;
        }
        self.draw_actor(t, true)
    }

    pub(super) fn platform(&mut self, task: u32) -> Result<()> {
        let f = self.s;
        let down = usize::from(f.layout == 1 || lowered(f.event, f.mission));
        let pos = self.host.files.regions.scenery.kiku;
        for (index, start) in [(0, 0), (1, 4), (2, 6)] {
            let model = task + GROUP + index * SIZE;
            self.ram
                .write(model + POSITION + 4, bytes_of(&pos[start + down][1]))?;
            if index != 0 {
                self.ram.write(model + ROTATION_Y, bytes_of(&0f32))?;
            }
        }
        let count = self.ram.read::<u16>(task + 38)?;
        self.phase(task + 34, 0)?;
        for i in 0..count {
            self.draw(task + GROUP + u32::from(i) * SIZE)?;
            self.phase(task + 34, i + 1)?;
        }
        Ok(())
    }

    pub(super) fn kiku(&mut self, task: u32) -> Result<()> {
        let i = 2 + usize::from(lowered(self.s.event, self.s.mission));
        let y = self.host.files.regions.scenery.kiku[i][1];
        self.ram.write(task + GROUP + POSITION + 4, bytes_of(&y))?;
        self.draw_actor(task, true)
    }

    pub(super) fn hanging(&mut self, task: u32, phase: u16) -> Result<()> {
        match self.s.stage {
            3 if self.s.mask & self.ram.read::<u32>(task + 44)? == 0 => return Ok(()),
            6 if self.s.mask & 0x20000 == 0 => return Ok(()),
            _ => {}
        }
        let [mut swing, mut second] = if phase == 0 {
            let rng = &mut self.host.rng;
            let angles = [rng.unit() * 2. * PI, rng.unit() * 2. * PI];
            self.phase(task + 32, 1)?;
            angles
        } else {
            self.ram.read::<[f32; 2]>(task + 36)?
        };
        if phase < 2 {
            swing = wrap(swing + 0.008726646);
            second = wrap(second + 0.017453292);
            self.ram.write(task + 36, bytes_of(&[swing, second]))?;
        }
        let limit = if self.ram.read::<u16>(task + 34)? == 0 {
            45.
        } else {
            180.
        };
        if self.s.stage == 6 {
            let pitch = second.cos() * 4. * 0.017453292;
            self.ram
                .write(task + PROP + ROTATION_Y - 4, bytes_of(&pitch))?;
        }
        let yaw = swing.abs().sin() * limit * 0.017453292;
        self.ram.write(task + PROP + ROTATION_Y, bytes_of(&yaw))?;
        self.draw(task + PROP)
    }
}
