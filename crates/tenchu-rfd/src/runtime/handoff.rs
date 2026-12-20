use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn init_story(&mut self, object_ptr: u32) -> Result<()> {
        self.put(object_ptr, data::GAME_MODE)?;
        self.put(object_ptr + 4, data::PREVIOUS_GAME_MODE)?;
        self.put(object_ptr + 8, data::GAME_FLAGS)?;
        self.put(object_ptr + 12, data::TIMER_FLAGS)?;
        self.put(object_ptr + 16, data::FRAME_TIMERS)?;
        self.put(object_ptr + 20, data::MISSION_FLAGS)?;
        self.put(object_ptr + 24, data::CONTROL_LOCKS)?;
        self.put(object_ptr + 28, data::EVENT_STATE)?;
        self.put(object_ptr + 32, data::EVENT_REQUESTS)?;
        self.put(object_ptr + 36, data::STAGE_EVENT_FLAGS)?;
        self.put(object_ptr + 40, data::EVENT_FLAGS)?;
        self.put(object_ptr + 44, data::EVENT_MASK)?;
        self.put(object_ptr + 48, data::EVENT_CAMERA_STEP)?;
        self.put(object_ptr + 52, data::EVENT_CUT)?;
        self.put(object_ptr + 56, data::EVENT_DELAY)?;
        self.put(object_ptr + 60, data::EVENT_FRAME)?;
        self.put(object_ptr + 64, data::STAGE_EVENT_INDEX)?;
        self.put(object_ptr + 68, data::EVENT_READY)?;
        self.put(object_ptr + 72, data::STAGE_SWAP_COUNT)?;
        self.put(object_ptr + 76, data::EVENT_CAPACITY)?;
        self.put(object_ptr + 80, data::EVENT_CAPTIONS)?;
        self.put(object_ptr + 84, data::EVENT_ROUTE)?;
        self.put(object_ptr + 88, data::EVENT_CAMERA)?;
        self.put(object_ptr + 92, data::PREVIOUS_EVENT_CAMERA)?;
        self.put(object_ptr + 96, data::CAPTIONS_ENABLED)?;
        self.put(object_ptr + 100, data::EVENT_VOICE)?;
        self.put(object_ptr + 104, data::EVENT_TEXT)?;
        self.put(object_ptr + 108, data::PROGRESS)?;
        self.put(
            object_ptr + 112,
            self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
        )?;
        self.put(
            object_ptr + 116,
            self.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
        )?;
        self.put(
            object_ptr + 120,
            self.ram.read::<u16>(data::VOICE_LANGUAGE)? as u32,
        )?;
        self.put(
            object_ptr + 124,
            self.ram.read::<u16>(data::TEXT_LANGUAGE)? as u32,
        )?;
        self.put(
            object_ptr + 128,
            self.ram.read::<u8>(data::SCENE_FLAGS)? as u32,
        )?;
        self.put(
            object_ptr + 132,
            self.ram.read::<i8>(data::STAGE_EVENT_COUNT)? as u32,
        )?;
        self.put(
            object_ptr + 136,
            self.ram.read::<u16>(data::PREVIOUS_EVENT_MODE)? as u32,
        )?;
        self.put(
            object_ptr + 140,
            u32::from((self.ram.read::<i8>(data::AREA_LOAD_ACTIVE)? as i32) == 1),
        )?;
        self.put(object_ptr + 144, data::PENDING_HEALTH)?;
        self.put(object_ptr + 148, data::HEALTH_LISTS)?;
        self.put(object_ptr + 152, data::CONTROLLER_FLAGS)?;
        self.put(
            object_ptr + 156,
            if self.ram.read::<u32>(data::CLEAR_EVENT)? != 0 {
                self.ram.read::<u32>(data::CLEAR_EVENT)? + 72
            } else {
                0
            },
        )?;
        self.put(object_ptr + 160, data::PLAYER_ACTORS)?;
        self.put(object_ptr + 164, data::HEALTH_BEFORE_CHANGE)?;
        self.put(object_ptr + 168, data::HEALTH_AFTER_CHANGE)?;
        self.put(object_ptr + 172, data::MODEL_RESOURCES)?;
        self.put(object_ptr + 176, call::PREPARE_EVENT)?;
        self.put(object_ptr + 180, call::PLAY_EVENT)?;
        self.put(object_ptr + 184, call::IDLE_TASK)?;
        self.put(object_ptr + 188, call::IDLE_EVENT)?;
        self.put(object_ptr + 192, call::LOAD_EVENT)?;
        Ok(())
    }

    pub(super) fn handoff_advance(&mut self, service: u32, task: u32) -> Result<u32> {
        self.with_frame(208, |this, frame_base| {
            let story = frame_base;
            this.init_story(story)?;
            this.request(service, [story, task, 0, 0])
        })
    }

    pub(super) fn reset_mission_script(&mut self) -> Result<()> {
        self.handoff_advance(op::StoryReset, 0)?;
        Ok(())
    }

    pub(super) fn release_event(&mut self, task: u32) -> Result<i32> {
        if ((self.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) == 0)
            && ((self.ram.read::<u16>(data::GAME_MODE)? as i32) != 12)
        {
            return Ok(0);
        }
        if self.ram.read::<u32>(data::EVENT_CAPTIONS)? != 0 {
            self.pool_release(data::RESOURCE_POOL, data::EVENT_CAPTIONS)?;
        }
        self.put(data::EVENT_CAPTIONS, 0u32)?;
        self.pool_release(data::RESOURCE_POOL, data::EVENT_SCENE)?;
        self.put(data::EVENT_SCENE, 0u32)?;
        self.destroy_task(task)?;
        Ok(1)
    }

    pub(super) fn stop_stage_ambience(&mut self) -> Result<()> {
        self.request(
            op::StoryAmbience,
            [self.ram.read::<i16>(data::CURRENT_STAGE)? as u32, 0, 0, 0],
        )?;
        Ok(())
    }

    pub(super) fn restore_stage_music(&mut self) -> Result<()> {
        self.request(op::RestoreScore, [0, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn update_event_music(&mut self) -> Result<()> {
        self.request(
            op::StoryScore,
            [
                self.ram.read::<u16>(data::GAME_MODE)? as u32,
                self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                0,
                0,
            ],
        )?;
        Ok(())
    }

    pub(super) fn begin_event(&mut self, task: u32) -> Result<()> {
        if (self.handoff_advance(op::StoryBegin, task)? != 0) && (self.wait_for_area_loads()? != 0)
        {
            self.handoff_advance(op::StoryReady, task)?;
        }
        Ok(())
    }

    pub(super) fn exit_event(&mut self, task: u32) -> Result<()> {
        if self.handoff_advance(op::StoryExit, task)? != 0 {
            self.release_event(task)?;
        }
        Ok(())
    }

    pub(super) fn idle_event(&mut self, task: u32) -> Result<()> {
        self.put(data::EVENT_STATE, 32u16)?;
        if self.release_event(task)? == 0 {
            self.update_event_music()?;
        }
        Ok(())
    }
}
