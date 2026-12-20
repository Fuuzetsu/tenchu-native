use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn attach(&mut self, ops: u32, item: u32, flags: u32, scale: f32) -> Result<u32> {
        self.with_frame(16, |this, frame_base| {
            this.put(frame_base, scale)?;
            this.request(ops, [item, flags, frame_base, 0])
        })
    }

    pub(super) fn create_smoke_ball(&mut self, owner: u32, position: u32) -> Result<()> {
        self.request(
            op::StartSmokeBall,
            [
                owner,
                position,
                self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                0,
            ],
        )?;
        Ok(())
    }

    pub(super) fn create_ground_dust(&mut self, position: u32) -> Result<()> {
        self.request(
            op::StartDust,
            [
                position,
                self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                0,
                0,
            ],
        )?;
        Ok(())
    }

    pub(super) fn spawn_material_effect(&mut self, actor: u32, position: u32) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let point = frame_base;

            this.request(op::MaterialEffect, [actor, position, point, 0])?;
            Ok(())
        })
    }

    pub(super) fn create_ground_dust2(&mut self, position: u32) -> Result<()> {
        self.request(
            op::StartDust,
            [
                position,
                self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                1 | (if (self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000) != 0 {
                    2
                } else {
                    0
                }),
                0,
            ],
        )?;
        Ok(())
    }

    pub(super) fn create_colored_dust(&mut self, position: u32, color: u32) -> Result<u32> {
        self.request(op::StartTintedDust, [position, color, 0, 0])
    }

    pub(super) fn create_attachment_dust(
        &mut self,
        item: u32,
        flags: u32,
        scale: f32,
    ) -> Result<u32> {
        self.attach(op::StartBladeDust, item, flags, scale)
    }

    pub(super) fn create_attachment_spray(
        &mut self,
        item: u32,
        flags: u32,
        scale: f32,
    ) -> Result<u32> {
        self.attach(op::StartBladeSpray, item, flags, scale)
    }

    pub(super) fn contact(&mut self, actor: u32, value: u32, kind: u32) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let point = frame_base;

            this.request(op::FootContact, [actor, value, kind, point])?;
            Ok(())
        })
    }

    pub(super) fn step_joint_effect(&mut self, actor: u32, joint: u16) -> Result<()> {
        self.contact(actor, joint as u32, 1)?;
        Ok(())
    }

    pub(super) fn dusty_joint_effect(&mut self, actor: u32, joint: u16) -> Result<()> {
        self.contact(actor, joint as u32, 2)?;
        Ok(())
    }

    pub(super) fn ripple_joint_effect(&mut self, actor: u32, joint: u16) -> Result<()> {
        self.contact(actor, joint as u32, 3)?;
        Ok(())
    }

    pub(super) fn splash_actor_effect(&mut self, actor: u32, spread: u16) -> Result<()> {
        self.contact(actor, spread as u32, 4)?;
        Ok(())
    }

    pub(super) fn create_hit_spark(&mut self, point: u32) -> Result<u32> {
        self.request(op::FootSpark, [point, 0, 0, 0])
    }
}
