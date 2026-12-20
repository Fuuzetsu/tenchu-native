use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn create_guard_cancel(
        &mut self,
        attachment: u32,
        model: u32,
        joint: i16,
        _arg3: i32,
    ) -> Result<u32> {
        self.with_frame(80, |this, frame_base| {
            let context = frame_base;
            this.put(
                context,
                [call::UPDATE_GUARD_CANCEL, call::DRAW_GUARD_CANCEL],
            )?;
            this.init_effect_frame(context + 8)?;
            this.request(op::GuardCancel, [attachment, model, joint as u32, context])
        })
    }

    pub(super) fn create_magic_guard(
        &mut self,
        model: u32,
        position: u32,
        radius: f32,
    ) -> Result<u32> {
        self.with_frame(16, |this, frame_base| {
            this.put(frame_base, radius)?;
            this.request(
                op::MagicGuard,
                [model, position, frame_base, data::GUARD_EFFECTS_CALLBACKS],
            )
        })
    }

    pub(super) fn guard_effects_step(
        &mut self,
        data: u32,
        magic: bool,
        update: bool,
    ) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let frame = frame_base;
            this.init_effect_frame(frame)?;
            let mode: u32 = ((i32::from(magic))
                | (if update {
                    2 | (if (this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) != 0 {
                        4
                    } else {
                        0
                    })
                } else {
                    0
                })) as u32;
            if this.request(op::StepGuardEffect, [data, frame, mode, 0])? != 0 {
                this.put(
                    data::EFFECT_VIEW_INDEX,
                    this.ram.read::<u32>(frame + 4)? as i32,
                )?;
            }
            Ok(())
        })
    }

    pub(super) fn setup_guard_effects(&mut self) -> Result<()> {
        self.put(
            data::GUARD_EFFECTS_CALLBACKS,
            [call::UPDATE_MAGIC_GUARD, call::DRAW_MAGIC_GUARD],
        )?;
        Ok(())
    }
}
