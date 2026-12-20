use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn wrath_step(&mut self, task: u32, advance: bool) -> Result<()> {
        self.with_frame(80, |this, frame_base| {
            let scene = frame_base;
            this.init_wrath_frame(scene)?;
            this.put(scene + 60, this.ram.read::<f32>(data::VIEWPORTS + 8)?)?;
            this.put(scene + 64, this.ram.read::<f32>(data::VIEWPORTS + 172)?)?;
            this.put(scene + 68, this.ram.read::<i32>(data::EFFECT_VIEW_INDEX)?)?;
            let flags: u32 = ((u32::from(advance))
                | (if (this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) != 0 {
                    2
                } else {
                    0
                }))
                | (if (this.ram.read::<i16>(data::CURRENT_STAGE)? as i32) == 1 {
                    4
                } else {
                    0
                });
            let result: u32 =
                this.request(op::StepWrath, [task, scene, flags, data::WRATH_CALLBACKS])?;
            if result == 1 {
                this.destroy_task(task)?;
            }
            if result == 2 {
                this.put(
                    data::EFFECT_VIEW_INDEX,
                    this.ram.read::<u32>(scene + 4)? as i32,
                )?;
            }
            Ok(())
        })
    }

    pub(super) fn init_wrath_frame(&mut self, object_ptr: u32) -> Result<()> {
        self.init_effect_frame(object_ptr)?;
        Ok(())
    }

    pub(super) fn wrath_callbacks(&mut self) -> Result<u32> {
        Ok(data::WRATH_CALLBACKS)
    }

    pub(super) fn setup_wrath(&mut self) -> Result<()> {
        self.put(
            data::WRATH_CALLBACKS,
            [call::WRATH_TICK, call::WRATH_DRAW, call::EMPTY_TASK],
        )?;
        Ok(())
    }
}
