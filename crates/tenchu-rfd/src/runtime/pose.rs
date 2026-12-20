use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn init_motion_scene(
        &mut self,
        object_ptr: u32,
        model: u32,
        count: i32,
    ) -> Result<()> {
        self.put(object_ptr, self.ram.read::<u16>(data::GAME_MODE)? as u32)?;
        let value1 = self.device_address()?;
        self.put(object_ptr + 4, value1)?;
        self.put(object_ptr + 8, data::MODEL_VIEW_TRANSFORM)?;
        self.put(object_ptr + 12, self.ram.read::<u32>(data::GAME_FLAGS)?)?;
        let value2 = if model != 0 {
            self.request(
                op::ActiveModel,
                [self.ram.read::<u32>(model + 384)?, 0, 0, 0],
            )?
        } else {
            0
        };
        self.put(object_ptr + 16, value2)?;
        self.put(object_ptr + 20, self.ram.read::<u32>(data::DISPLAY_FLAGS)?)?;
        self.put(
            object_ptr + 24,
            self.ram.read::<u32>(data::SPRITE_BUFFER)? + 1632 + 24,
        )?;
        self.put(object_ptr + 28, data::MODEL_RESOURCES)?;
        self.put(object_ptr + 32, data::MODEL_FILES)?;
        self.put(object_ptr + 36, data::BOUNDS_TRANSFORM)?;
        self.put(object_ptr + 40, count)?;
        Ok(())
    }

    pub(super) fn pose_run(
        &mut self,
        service: u32,
        model: u32,
        bank: u32,
        clip: u32,
        frames: i32,
    ) -> Result<u32> {
        self.with_frame(48, |this, frame_base| {
            let scene = frame_base;
            this.init_motion_scene(scene, model, frames)?;
            let result: u32 = this.request(service, [model, scene, bank, clip])?;
            let mut dust: u32 = result & (!1);
            while dust != 0 {
                this.create_ground_dust2(
                    this.ram.read::<u32>(model + 40)?
                        + ((dust.trailing_zeros() as i32) as u32) * 208
                        + 16,
                )?;
                dust = dust & (dust.wrapping_sub(1));
            }
            Ok(result & 1)
        })
    }

    pub(super) fn measure_local_anchor(&mut self, actor: u32) -> Result<()> {
        self.pose_run(op::MeasureAnchor, actor + 160, 0, 0, 0)?;
        Ok(())
    }

    pub(super) fn advance_model_animation(&mut self, model: u32) -> Result<i32> {
        Ok(self.pose_run(op::AdvanceModel, model, 0, 0, 0)? as i32)
    }

    pub(super) fn init_model_animation(&mut self, model: u32, bank: i32, clip: i32) -> Result<()> {
        self.pose_run(op::InitMotion, model, bank as u32, clip as u32, 0)?;
        Ok(())
    }

    pub(super) fn init_motion_at_offset(
        &mut self,
        model: u32,
        bank: u32,
        offset: u32,
    ) -> Result<()> {
        self.pose_run(op::OffsetMotion, model, bank, offset, 0)?;
        Ok(())
    }

    pub(super) fn init_base_motion(&mut self, model: u32, offset: u32) -> Result<()> {
        self.pose_run(op::BaseMotion, model, 0, offset, 0)?;
        Ok(())
    }

    pub(super) fn set_joint_matrices(&mut self, model: u32) -> Result<()> {
        self.request(op::ResetJoints, [model, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn joint_position(&mut self, out: u32, model: u32, joint: i32) -> Result<()> {
        self.request(op::JointPosition, [out, model, joint as u32, 0])?;
        Ok(())
    }

    pub(super) fn fit_animation_pose(&mut self, saved: u32, model: u32, id: i32) -> Result<f32> {
        self.request(
            op::FitPose,
            [saved, model, id as u32, data::MODEL_RESOURCES],
        )?;
        Ok(0.)
    }

    pub(super) fn play(
        &mut self,
        actor: u32,
        animation: i32,
        frames: i32,
        service: u32,
    ) -> Result<()> {
        self.pose_run(service, actor + 160, animation as u32, 0, frames)?;
        Ok(())
    }

    pub(super) fn play_actor_animation(
        &mut self,
        actor: u32,
        animation: i32,
        frames: i32,
    ) -> Result<()> {
        self.play(actor, animation, frames, op::PlayActor)?;
        Ok(())
    }

    pub(super) fn play_shared_animation(
        &mut self,
        actor: u32,
        animation: i32,
        frames: i32,
    ) -> Result<()> {
        self.play(actor, animation, frames, op::PlayShared)?;
        Ok(())
    }

    pub(super) fn update_actor_animation(&mut self, actor: u32) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let next = frame_base;
            this.put(next, [0, 0, !0])?;
            let model: u32 = actor + 160;
            if this.pose_run(op::ActorPlayback, model, next, 0, 0)? != 0 {
                this.init_model_animation(
                    model,
                    this.ram.read::<u32>(next)? as i32,
                    this.ram.read::<u32>(next + 4)? as i32,
                )?;
            }
            if this.ram.read::<u32>(next + 8)? != (!0) {
                this.fit_animation_pose(
                    this.ram.read::<u32>(data::SPRITE_BUFFER)?,
                    model,
                    this.ram.read::<u32>(next + 8)? as i32,
                )?;
            }
            Ok(())
        })
    }

    pub(super) fn reset_model_resources(&mut self) -> Result<()> {
        self.request(op::ModelSlots, [data::MODEL_RESOURCES, 0, 0, 0])?;
        Ok(())
    }
}
