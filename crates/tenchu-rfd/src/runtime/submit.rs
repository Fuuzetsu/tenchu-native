use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn init_frame_list(&mut self, object_ptr: u32) -> Result<()> {
        self.put(object_ptr, data::DRAW_HEAD)?;
        self.put(object_ptr + 4, data::DRAW_TAIL)?;
        self.put(object_ptr + 8, data::LAYER_MARKERS)?;
        self.put(object_ptr + 12, data::LAYER_ENDS)?;
        self.put(object_ptr + 16, data::LAYER_VECTORS)?;
        self.put(object_ptr + 20, data::MODEL_DRAW_REQUESTS)?;
        self.put(object_ptr + 24, data::SKIPPED_MODELS)?;
        self.put(object_ptr + 28, data::LAST_MODEL_ID)?;
        Ok(())
    }

    pub(super) fn init_draw_world(&mut self, object_ptr: u32) -> Result<()> {
        self.init_frame_list(object_ptr)?;
        self.put(object_ptr + 32, data::MODEL_RESOURCES)?;
        self.put(object_ptr + 36, data::PROJECTION)?;
        self.put(object_ptr + 40, data::BOUNDS_TRANSFORM)?;
        self.put(object_ptr + 44, self.ram.read::<u32>(data::RENDER_FRAME)?)?;
        self.put(
            object_ptr + 48,
            self.ram.read::<i16>(data::SCREEN_FADE_ALPHA)? as i32,
        )?;
        self.put(
            object_ptr + 52,
            self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
        )?;
        self.put(object_ptr + 56, self.ram.read::<u32>(data::DISPLAY_FLAGS)?)?;
        self.put(
            object_ptr + 60,
            self.ram.read::<u32>(data::STAGE_SIGNALS)? & 1,
        )?;
        Ok(())
    }

    pub(super) fn submit_submit(&mut self, model: u32, mode: i32, actor: bool) -> Result<i32> {
        self.with_frame(64, |this, frame_base| {
            let world = frame_base;
            this.init_draw_world(world)?;
            let key: u32 =
                this.request(op::DrawModel, [world, model, mode as u32, u32::from(actor)])?;
            if key == 0x80000000 {
                this.set_actor_appearance(model, this.ram.read::<u16>(model + 216)? as i32)?;
                this.put(model + 76, this.ram.read::<u32>(model + 76)? | 4096)?;
                return Ok(-1);
            }
            Ok(key as i32)
        })
    }

    pub(super) fn init_model_draw_list(&mut self) -> Result<()> {
        self.with_frame(32, |this, frame_base| {
            let list = frame_base;
            this.init_frame_list(list)?;
            this.request(op::InitModelList, [list, 0, 0, 0])?;
            Ok(())
        })
    }

    pub(super) fn submit_model_node(&mut self, node: u32, mode: i32) -> Result<i32> {
        self.with_frame(32, |this, frame_base| {
            let list = frame_base;
            this.init_frame_list(list)?;
            Ok((this.request(op::SubmitModelNode, [list, node, mode as u32, 0])?) as i32)
        })
    }

    pub(super) fn save_model_projection(&mut self) -> Result<()> {
        self.request(
            op::SaveModelProjection,
            [
                data::PRIMARY_VIEW + 112,
                data::SECONDARY_VIEW + 112,
                self.ram.read::<u32>(data::GAME_FLAGS)? & 0x80000000,
                0,
            ],
        )?;
        self.put(data::ACTIVE_VIEW, data::PRIMARY_VIEW)?;
        Ok(())
    }

    pub(super) fn update_model_bounds(&mut self, model: u32) -> Result<()> {
        self.request(op::ModelBounds, [model, data::BOUNDS_TRANSFORM, 0, 0])?;
        Ok(())
    }

    pub(super) fn draw_actor_model(&mut self, model: u32, mode: i32) -> Result<i32> {
        self.submit_submit(model, mode, true)
    }

    pub(super) fn draw_model(&mut self, model: u32, mode: i32) -> Result<i32> {
        self.submit_submit(model, mode, false)
    }

    pub(super) fn create_stealth_needle(&mut self, actor: u32, joint: i16) -> Result<u32> {
        self.request(
            op::StartNeedle,
            [actor, joint as u32, call::UPDATE_STEALTH_NEEDLE, 0],
        )
    }

    pub(super) fn update_stealth_needle(&mut self, task: u32) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let needle: u32 = task;
            let world = frame_base;
            this.init_draw_world(world)?;
            let mut resume: u32 = 0;
            loop {
                resume = this.request(op::StepNeedle, [task, world, resume, 0])?;
                match resume {
                    0 => {
                        return Ok(());
                    }
                    1 => {
                        this.init_legacy_item(needle + 32, 0, 0, 6, 0)?;
                    }
                    2 => {
                        this.release_legacy_model(needle + 32)?;
                    }
                    _ => {
                        return Err(this.failure(text::INVALID_STEALTH_NEEDLE, resume));
                    }
                }
            }
        })
    }

    pub(super) fn bind_models(&mut self) -> Result<()> {
        self.with_frame(144, |this, frame_base| {
            let data = frame_base;
            this.init_draw_world(data)?;
            this.init_motion_scene(data + 64, 0, 0)?;
            this.put(
                data + 108,
                [
                    data::RENDER_FRAME,
                    data::SCREEN_FADE_ALPHA,
                    data::DISPLAY_FLAGS,
                    data::GRAPHICS_DEVICE,
                    data::LEGACY_FILES,
                    data::ACTIVE_CLOTH,
                ],
            )?;
            this.request(op::BindModels, [data, 0, 0, 0])?;
            Ok(())
        })
    }
}
