use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn initialize_lighting(&mut self) -> Result<()> {
        self.request(op::RaisedAreas, [data::STAGE3_RAISED_AREAS, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn clear_view_boxes(&mut self) -> Result<()> {
        self.request(op::ClearViews, [0, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn build_view_boxes(&mut self, distance: f32, count: i32) -> Result<i32> {
        self.with_frame(64, |this, frame_base| {
            let frames = frame_base;
            this.copy(frames, this.ram.read::<u32>(data::PRIMARY_CAMERA)?, 16)?;
            this.copy(
                frames + 16,
                this.ram.read::<u32>(data::PRIMARY_CAMERA)? + 64,
                16,
            )?;
            this.zero_memory(frames + 32, 32)?;
            let split: bool = (this.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000) != 0;
            if split {
                this.copy(
                    frames + 32,
                    this.ram.read::<u32>(data::SECONDARY_CAMERA)?,
                    16,
                )?;
                this.copy(
                    frames + 48,
                    this.ram.read::<u32>(data::SECONDARY_CAMERA)? + 64,
                    16,
                )?;
            }
            Ok((this.request(
                op::BuildViews,
                [frames, u32::from(split), distance.to_bits(), count as u32],
            )?) as i32)
        })
    }

    pub(super) fn reset_lights(&mut self) -> Result<()> {
        self.request(op::ResetLights, [0, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn load_stage_lighting(&mut self, stage: i32) -> Result<()> {
        self.request(op::LoadLighting, [stage as u32, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn clear_dynamic_lights(&mut self) -> Result<()> {
        self.request(op::ClearDynamic, [0, 0, 0, 0])?;
        Ok(())
    }
}
