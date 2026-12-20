use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn begin_attack(
        &mut self,
        actor: u32,
        damage: f32,
        flags: u32,
        mask: u32,
        impact: i16,
    ) -> Result<()> {
        self.with_frame(32, |this, frame_base| {
            let info = frame_base;
            this.put(info, mask)?;
            this.put(info + 4, damage)?;
            this.put(info + 8, flags)?;
            this.put(info + 12, impact)?;
            let value1 = this.in_stage9_final_phase(actor)? as i16;
            this.put(info + 14, value1)?;
            this.put(info + 16, this.ram.read::<u32>(data::INPUT_CODES)?)?;
            this.put(
                info + 20,
                [
                    this.ram.read::<u16>(data::MISSION_STATS + 18)?,
                    this.ram.read::<u16>(data::MISSION_STATS + 46)?,
                ],
            )?;
            this.request(op::BeginAttack, [actor, info, 0, 0])?;
            Ok(())
        })
    }

    pub(super) fn set_attachment_visibility(
        &mut self,
        model: u32,
        visible: i32,
        alternate: i32,
    ) -> Result<()> {
        self.request(
            op::AttachmentVisibility,
            [model, visible as u32, alternate as u32, 0],
        )?;
        Ok(())
    }

    pub(super) fn request_model_effect(&mut self, model: u32, enable: i32) -> Result<()> {
        self.request(op::ModelEffect, [model, enable as u32, 0, 0])?;
        Ok(())
    }
}
