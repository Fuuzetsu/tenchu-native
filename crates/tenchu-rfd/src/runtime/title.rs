use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn init_title_input(&mut self, object_ptr: u32) -> Result<()> {
        self.put(object_ptr, data::GAME_MODE)?;
        self.put(object_ptr + 4, data::PREVIOUS_GAME_MODE)?;
        self.put(object_ptr + 8, data::GAME_FLAGS)?;
        self.put(object_ptr + 12, data::TIMER_FLAGS)?;
        self.put(object_ptr + 16, data::FRAME_TIMERS)?;
        self.put(object_ptr + 20, data::PLAYER_PORT)?;
        self.put(object_ptr + 24, data::TITLE_RETURN)?;
        self.put(object_ptr + 28, self.ram.read::<u32>(data::MISSION)? + 94)?;
        self.put(object_ptr + 32, data::CURRENT_STAGE)?;
        self.put(object_ptr + 36, data::VERSUS_RECORD)?;
        self.put(
            object_ptr + 40,
            u32::from(self.ram.read::<u32>(data::ACTIVE_SAVE_TASK)? != 0),
        )?;
        self.put(
            object_ptr + 44,
            (if (self.ram.read::<i8>(data::PROGRESS + 408 + 1)? as i32) >= 0 {
                5
            } else {
                4
            }) as u32,
        )?;
        self.put(
            object_ptr + 48,
            self.ram.read::<u32>(data::SHARED_BUTTONS)?
                | self.ram.read::<u32>(data::SHARED_STICK_BUTTONS)?,
        )?;
        self.put(object_ptr + 52, data::SHARED_PRESSED)?;
        self.put(
            object_ptr + 56,
            self.ram.read::<u32>(data::SHARED_MENU_BUTTONS)?,
        )?;
        self.put(object_ptr + 60, self.ram.read::<u32>(data::CONFIRM_BUTTON)?)?;
        self.put(object_ptr + 64, self.ram.read::<u32>(data::CANCEL_BUTTON)?)?;
        self.put(
            object_ptr + 68,
            [call::RUN_LOCALIZED_TITLE, call::RUN_JAPANESE_TITLE],
        )?;
        self.put(object_ptr + 76, call::DRAW_JAPANESE_TITLE)?;
        self.put(
            object_ptr + 80,
            [
                call::UPDATE_TITLE_BACKGROUND,
                call::UPDATE_TITLE_FLASH,
                call::UPDATE_TITLE_GLYPH,
                call::UPDATE_TITLE_LETTERING,
                call::UPDATE_TITLE_SHADOW,
                call::UPDATE_START_PROMPT,
            ],
        )?;
        Ok(())
    }

    pub(super) fn title_tick(&mut self, data: u32, ops: u32, japanese: u32) -> Result<()> {
        self.with_frame(112, |this, frame_base| {
            let input = frame_base;
            this.init_title_input(input)?;
            let task: u32 = data;
            match this.request(ops, [task, input, japanese, 0])? {
                1 => {
                    this.set_fog(7000., 10000., 1.)?;
                }
                2 => {
                    this.begin_load_warning()?;
                }
                3 => {
                    this.begin_space_warning()?;
                }
                4 => {
                    this.open_options(task + 40)?;
                }
                5 => {
                    this.open_tutorial_menu(task + 40)?;
                }
                _ => {}
            }
            Ok(())
        })
    }

    pub(super) fn open_loading_screen(&mut self, status: u32, stage: u32) -> Result<u32> {
        self.request(
            op::StartLoading,
            [
                call::UPDATE_LOADING_SCREEN,
                status,
                stage,
                self.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
            ],
        )
    }

    pub(super) fn update_loading_screen(&mut self, task: u32) -> Result<()> {
        let value1 = (self.request(
            op::UpdateLoading,
            [
                task,
                self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                data::GAME_FLAGS,
                data::INDICATOR_GRAYSCALE,
            ],
        )?) as i32;
        self.put(data::LOADING_SCREEN_ACTIVE, value1)?;
        Ok(())
    }
}
