use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn film_init_scene(&mut self, object_ptr: u32) -> Result<()> {
        self.put(
            object_ptr,
            self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
        )?;
        self.put(
            object_ptr + 4,
            self.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
        )?;
        self.put(object_ptr + 8, self.ram.read::<u32>(data::GAME_FLAGS)?)?;
        self.put(
            object_ptr + 12,
            self.ram.read::<u8>(data::SCENE_FLAGS)? as u32,
        )?;
        self.put(
            object_ptr + 16,
            u32::from((self.ram.read::<u16>(data::RELEASE_LANGUAGE)? as i32) == 0),
        )?;
        self.put(
            object_ptr + 20,
            self.ram.read::<u16>(data::CAPTIONS_ENABLED)? as u32,
        )?;
        self.put(object_ptr + 24, self.ram.read::<u32>(data::HELD_BUTTONS)?)?;
        self.put(
            object_ptr + 28,
            self.ram.read::<u32>(data::RELEASED_BUTTONS)?,
        )?;
        self.put(
            object_ptr + 32,
            self.ram.read::<u32>(data::PRESSED_BUTTONS)?
                | self.ram.read::<u32>(data::STICK_BUTTONS)?,
        )?;
        self.put(object_ptr + 36, self.ram.read::<u32>(data::EVENT_SCENE)?)?;
        self.put(object_ptr + 40, self.ram.read::<u32>(data::EVENT_CAPTIONS)?)?;
        self.put(object_ptr + 44, self.ram.read::<u32>(data::CAPTION_COUNT)?)?;
        self.put(object_ptr + 48, data::MISSION_FLAGS)?;
        self.put(object_ptr + 52, data::SCREEN_EFFECTS)?;
        self.put(object_ptr + 56, data::FRAME_BLEND)?;
        self.put(object_ptr + 60, data::EVENT_FLAGS)?;
        self.put(object_ptr + 64, data::EVENT_CAMERA_STEP)?;
        self.put(
            object_ptr + 68,
            self.ram.read::<u16>(data::EVENT_MASK)? as u32,
        )?;
        self.put(object_ptr + 72, data::STAGE_EVENT_INDEX)?;
        self.put(object_ptr + 76, data::STAGE_EVENT_COUNT)?;
        self.put(object_ptr + 80, data::EVENT_CUT)?;
        self.put(object_ptr + 84, data::EVENT_FRAME)?;
        self.put(object_ptr + 88, data::EVENT_CUT_COUNT)?;
        self.put(object_ptr + 92, data::PREVIOUS_EVENT_FRAME)?;
        self.put(object_ptr + 96, data::FORCE_CONTROLLER_CHECK)?;
        self.put(object_ptr + 100, data::EVENT_ORIGIN)?;
        self.put(object_ptr + 104, data::EVENT_CAMERA)?;
        self.put(object_ptr + 108, data::PREVIOUS_EVENT_CAMERA)?;
        self.put(
            object_ptr + 112,
            self.ram.read::<u32>(data::PRIMARY_CAMERA)?,
        )?;
        self.put(object_ptr + 116, data::EVENT_ROUTE)?;
        self.put(object_ptr + 120, data::SCENE_OPTIONS)?;
        self.put(object_ptr + 124, data::PROGRESS)?;
        self.put(object_ptr + 128, data::EVENT_CHOICE)?;
        self.put(object_ptr + 132, self.ram.read::<u32>(data::PLAYER_ACTORS)?)?;
        self.put(
            object_ptr + 136,
            if self.ram.read::<u32>(object_ptr + 132)? != 0 {
                data::MISSION_STATS
                    + ((self
                        .ram
                        .read::<u8>(self.ram.read::<u32>(object_ptr + 132)? + 915)?)
                        as u32)
                        * 28
            } else {
                0
            },
        )?;
        self.put(
            object_ptr + 140,
            self.ram.read::<i32>(data::FRAME_TIMERS + 8)? as u32,
        )?;
        self.put(object_ptr + 144, call::DRAW_SCENE_PROP)?;
        self.put(object_ptr + 148, 480u32)?;
        self.put(object_ptr + 152, call::FINISH_EVENT)?;
        self.put(object_ptr + 156, call::EXIT_EVENT)?;
        Ok(())
    }

    pub(super) fn play_event(&mut self, data: u32) -> Result<()> {
        self.with_frame(160, |this, frame_base| {
            this.put(data::EVENT_STATE, 8u16)?;
            let manager: u32 = data;
            if this.release_event(manager)? != 0 {
                return Ok(());
            }
            let scene = frame_base;
            this.film_init_scene(scene)?;
            let mut resume: u32 = 0;
            loop {
                resume = this.request(op::PlayScene, [manager, scene, resume, 0])?;
                if !(resume != 0) {
                    break;
                }
                match resume & 255 {
                    1 => {
                        this.set_environment(this.ram.read::<i16>(data::CURRENT_STAGE)? as i32)?;
                    }
                    2 => {
                        this.start_credits(
                            manager + 304,
                            if this.ram.read::<u16>(data::MISSION_STATS + 16)? != 0 {
                                0
                            } else {
                                this.ram.read::<u32>(data::STAGE9_EVENT_BINDINGS)? as i32
                            },
                        )?;
                    }
                    _ => {}
                }
            }
            this.update_event_music()?;
            Ok(())
        })
    }
}
