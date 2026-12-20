use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn hazard(&mut self, action: u32, task: u32) -> Result<u32> {
        self.with_frame(320, |this, frame_base| {
            let motion = frame_base;
            this.init_motion_scene(motion, 0, 0)?;
            let draw = frame_base + 48;
            this.init_draw_world(draw)?;
            let s = frame_base + 112;
            this.init_scenery_frame(s)?;
            this.put(s + 8, motion)?;
            this.put(s + 12, draw)?;
            let frame = frame_base + 280;
            this.init_stage_hazards_frame(frame)?;
            this.request(op::StageHazards, [s, frame, task, action])
        })
    }

    pub(super) fn init_stage_hazards_frame(&mut self, object_ptr: u32) -> Result<()> {
        self.put(
            object_ptr,
            [
                call::UPDATE_HOT_SPRING,
                call::UPDATE_WALL_HAZARD,
                call::UPDATE_FIXED_HAZARD,
                call::RELEASE_HAZARD,
                call::CEILING,
                call::ANIMATE,
                call::RETIRE,
            ],
        )?;
        self.put(object_ptr + 28, data::PLAYER_STATUS)?;
        self.put(object_ptr + 32, data::HEALTH_BEFORE_CHANGE)?;
        self.put(object_ptr + 36, data::HEALTH_AFTER_CHANGE)?;
        Ok(())
    }

    pub(super) fn ceiling(&mut self, task: u32) -> Result<()> {
        let result: u32 = self.hazard(6, task)?;
        let model: u32 = task + 48;
        if (result & 1) != 0 {
            self.start_camera_event(0, 11, task + 38, data::STAGE7_CAMERA_EYE, 0)?;
        }
        if (result & 2) != 0 {
            self.play_effect(1012, 0)?;
        }
        if (result & 4) != 0 {
            self.play_effect(3234, 0)?;
        }
        if (result & 8) != 0 {
            self.shake_camera(-1, 0, 0, model + 112)?;
        }
        if (result & 16) != 0 {
            self.shake_camera(-1, 1, 0, model + 112)?;
        }
        if (result & 32) != 0 {
            self.shake_camera(-1, 2, 0, model + 112)?;
        }
        if (result & 64) != 0 {
            self.play_effect(3230, 0)?;
        }
        if (result & 128) != 0 {
            self.play_effect(3234, 0)?;
        }
        if (result & 256) != 0 {
            self.play_effect(3235, 0)?;
        }
        if (result & 512) != 0 {
            self.end_camera_event(0)?;
        }
        if (result & 1024) != 0 {
            self.hazard(7, task)?;
        }
        Ok(())
    }

    pub(super) fn create_ceiling_trap(&mut self) -> Result<()> {
        self.hazard(5, 0)?;
        Ok(())
    }

    pub(super) fn start_hot_spring(&mut self) -> Result<u32> {
        self.hazard(0, 0)
    }

    pub(super) fn start_stage3_hazards(&mut self) -> Result<()> {
        let mut i: u32 = 0;
        while i < 4 {
            let body: u32 = self.hazard(2, i)?;
            if body != 0 {
                self.register_actor(body)?;
            }
            i += 1;
        }
        Ok(())
    }

    pub(super) fn update_wall_hazard(&mut self, task: u32) -> Result<()> {
        if self.hazard(3, task)? != 0 {
            self.unregister_actor(task)?;
        }
        Ok(())
    }

    pub(super) fn release_hazard(&mut self, task: u32) -> Result<()> {
        if self.hazard(4, task)? != 0 {
            self.unregister_actor(task)?;
        }
        Ok(())
    }
}
