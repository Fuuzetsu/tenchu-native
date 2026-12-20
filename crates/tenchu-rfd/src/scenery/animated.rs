use super::*;

impl<S: ReadAt> Props<'_, '_, S> {
    pub(super) fn submit(&mut self, model: u32, mode: u32, actor: bool) -> Result<()> {
        self.submit_visible(model, mode, actor).map(|_| ())
    }
    pub(super) fn submit_visible(&mut self, model: u32, mode: u32, actor: bool) -> Result<bool> {
        let key = self.host.request(
            self.ram,
            op::DrawModel,
            [self.s.world, model, mode, u32::from(actor)],
        )?;
        if key == 0x80000000 {
            let id = self.ram.read::<u16>(model + 216)?;
            self.host.request(
                self.ram,
                op::ChangeAppearance,
                [model, u32::from(id), self.s.figure, 0],
            )?;
            let flags = self.ram.read::<u32>(model + 76)? | 0x1000;
            self.ram.write(model + 76, bytes_of(&flags))?;
        }
        Ok(!matches!(key, 0x80000000 | u32::MAX))
    }
    pub(super) fn draw_actor(&mut self, t: u32, tick: bool) -> Result<()> {
        let model = t + 40;
        if tick {
            self.host
                .request(self.ram, op::AdvanceModel, [model, self.s.motion, 0, 0])?;
        }
        self.submit(model, 2, true)
    }
    pub(super) fn bird(&mut self, t: u32, mut clock: u16) -> Result<()> {
        if clock == 0 {
            clock = (self.host.rng.below(40) + 40) as u16;
            let goal = self.host.rng.unit() * 0.34906587;
            self.ram.write(t + 36, bytes_of(&goal))?;
        }
        let goal = self.ram.read::<f32>(t + 36)?;
        let mut angle = self.ram.read::<f32>(t + 40)?;
        let diff = goal - angle;
        const STEP: f32 = 0.0034906587;
        if diff > STEP {
            angle += STEP
        } else if diff < -STEP {
            angle -= STEP
        } else {
            angle = goal;
            clock -= 1;
        }
        self.ram.write(t + 40, bytes_of(&angle))?;
        self.phase(t + 32, clock)?;
        let addr = t + PROP + ROTATION_Y;
        let yaw = crate::math::wrap(self.ram.read::<f32>(addr)? + angle);
        self.ram.write(addr, bytes_of(&yaw))?;
        self.draw(t + PROP)
    }
}
