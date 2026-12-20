use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn start_fire_breath_manager(&mut self) -> Result<()> {
        let value1 = self.request(
            op::BreathManager,
            [call::UPDATE_FIRE_BREATHS, call::DRAW_FIRE_BREATHS, 0, 0],
        )?;
        self.put(data::FIRE_BREATHS, value1)?;
        Ok(())
    }

    pub(super) fn update_fire_breaths(&mut self, data: u32) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            if (this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) != 0 {
                this.put(data::FIRE_BREATHS, 0u32)?;
                this.request(op::BreathFrame, [data, 0, 0, 0])?;
            } else {
                let frame = frame_base;
                this.init_effect_frame(frame)?;
                this.request(op::BreathFrame, [data, frame, 1, 0])?;
            }
            Ok(())
        })
    }

    pub(super) fn draw_fire_breaths(&mut self, data: u32) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let frame = frame_base;
            this.init_effect_frame(frame)?;
            this.request(op::BreathFrame, [data, frame, 0, 0])?;
            Ok(())
        })
    }
}
