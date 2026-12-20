use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn skill_submit(&mut self, data: u32, update: bool) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let frame = frame_base;
            this.init_effect_frame(frame)?;
            let flags: u32 = ((this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1)
                | (this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000))
                | ((if update { 2 } else { 0 }) as u32);
            this.request(op::SkillEffect, [data, frame, flags, 0])?;
            Ok(())
        })
    }

    pub(super) fn init_context(&mut self, object_ptr: u32) -> Result<()> {
        self.put(object_ptr, self.ram.read::<u32>(data::GAME_FLAGS)?)?;
        self.put(
            object_ptr + 4,
            self.ram.read::<u32>(data::STAGE_SIGNALS)? & 1,
        )?;
        self.put(object_ptr + 8, self.ram.read::<u32>(data::PRESSED_BUTTONS)?)?;
        self.put(
            object_ptr + 12,
            self.ram.read::<i16>(data::CURRENT_STAGE)? as i32,
        )?;
        self.put(
            object_ptr + 16,
            self.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
        )?;
        self.put(object_ptr + 20, data::ACTIVE_SKILLS)?;
        self.put(object_ptr + 24, data::TIMER_FLAGS)?;
        self.put(object_ptr + 28, data::DEMO_FLAGS)?;
        self.put(object_ptr + 32, data::FORCE_CONTROLLER_CHECK)?;
        self.put(object_ptr + 36, data::SKILL_DISPLAY)?;
        self.put(object_ptr + 40, call::UPDATE_SKILL_DISPLAY)?;
        self.put(object_ptr + 44, call::SKILL_STEP)?;
        self.put(object_ptr + 48, call::SKILL_DRAW)?;
        self.put(object_ptr + 52, self.ram.read::<u32>(data::PLAYER_ACTORS)?)?;
        self.put(object_ptr + 56, self.ram.read::<u32>(data::PLAYER_CAMERAS)?)?;
        self.put(object_ptr + 60, 2008u32)?;
        self.put(object_ptr + 64, call::LOAD_SCENE_PLAYER)?;
        self.put(object_ptr + 68, call::RELEASE_SCENE_PLAYER)?;
        Ok(())
    }

    pub(super) fn update_skill_display(&mut self, data: u32) -> Result<()> {
        self.with_frame(80, |this, frame_base| {
            let context = frame_base;
            this.init_context(context)?;
            this.request(op::SkillDisplay, [context, data, 0, 0])?;
            Ok(())
        })
    }

    pub(super) fn update_skill_demo(&mut self, data: u32) -> Result<()> {
        self.with_frame(80, |this, frame_base| {
            let sequence: u32 = data;
            let context = frame_base;
            this.init_context(context)?;
            let mut action: u32 = 0;
            loop {
                action = this.request(op::SkillDemo, [context, data, action, 0])?;
                let actor: u32 = this.ram.read::<u32>(sequence + 32)?;
                match action {
                    0 => {
                        return Ok(());
                    }
                    1 => {
                        this.unlock_player_view(
                            (this
                                .ram
                                .read::<u8>(this.ram.read::<u32>(context + 52)? + 915)?)
                                as i16,
                        )?;
                    }
                    2 => {
                        this.start_camera_shot(
                            0,
                            9,
                            [
                                actor + 272,
                                actor + 272,
                                actor + 288 + 4,
                                actor + 288 + 4,
                                actor + 272,
                            ],
                        )?;
                    }
                    3 => {
                        this.disable_shot_collision(0)?;
                    }
                    4 => {
                        this.set_environment(201)?;
                    }
                    5 => {
                        this.set_environment(this.ram.read::<i16>(data::CURRENT_STAGE)? as i32)?;
                    }
                    6 => {
                        this.enable_clear_event()?;
                        this.change_game_mode(3)?;
                    }
                    7 => {
                        this.update_player_camera(
                            0,
                            actor + 272,
                            this.ram.read::<f32>(actor + 288 + 4)?,
                            0,
                        )?;
                        return Ok(());
                    }
                    _ => {
                        return Err(this.failure(text::INVALID_SKILL_DEMO, action));
                    }
                }
            }
        })
    }
}
