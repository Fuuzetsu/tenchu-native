use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn online_session_active(&mut self) -> Result<i32> {
        Ok(0)
    }

    pub(super) fn is_session_connected(&mut self) -> Result<i32> {
        Ok(0)
    }

    pub(super) fn is_session_host(&mut self) -> Result<i32> {
        Ok(0)
    }

    pub(super) fn init_input(&mut self) -> Result<i32> {
        self.put(data::CONFIRM_BUTTON, 256u32)?;
        self.put(data::CANCEL_BUTTON, 512u32)?;
        Ok(1)
    }

    pub(super) fn menu_input_blocked(&mut self) -> Result<i32> {
        self.ram.read::<i32>(data::MENU_REPEAT_BLOCKED)
    }

    pub(super) fn suppress_menu_repeat(&mut self) -> Result<i32> {
        self.ram.read::<i32>(data::MENU_REPEAT_BLOCKED)
    }

    pub(super) fn set_menu_repeat_block(&mut self, value: i32) -> Result<()> {
        self.put(data::MENU_REPEAT_BLOCKED, value)?;
        Ok(())
    }

    pub(super) fn prepare_console(&mut self) -> Result<u32> {
        self.release_startup_resources()?;
        self.put(data::MODEL_PACKET_BANK, 0i32)?;
        self.reset_text()?;
        self.update_primary_view(self.ram.read::<u32>(data::PRIMARY_CAMERA)?)?;
        self.update_secondary_view(self.ram.read::<u32>(data::SECONDARY_CAMERA)?)?;
        self.save_model_projection()?;
        self.sync_extra_views()?;
        self.put(
            data::IO,
            [
                data::GAME_MODE,
                data::PREVIOUS_GAME_MODE,
                data::GAME_FLAGS,
                data::TIMER_FLAGS,
                data::FRAME_TIMERS,
                data::MISSION_FLAGS,
                data::CONTROL_LOCKS,
                data::RENDER_FRAME,
                self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                self.ram.read::<u16>(data::GAME_LANGUAGE)? as u32,
                data::CONTROLLER_FLAGS,
                data::FORCE_CONTROLLER_CHECK,
                data::CHECK_BOTH_PADS,
                data::PLAYER_PORT,
                data::LEFT_MOTOR,
                data::RIGHT_MOTOR,
                data::HELD_BUTTONS,
                data::PRESSED_BUTTONS,
                data::RELEASED_BUTTONS,
                data::RECENT_BUTTONS,
                data::REPEAT_BUTTONS,
                data::MENU_BUTTONS,
                data::STICK_BUTTONS,
                data::STICK_PRESSED,
                data::RECENT_STICK_BUTTONS,
                data::STICKS,
                data::STICK_HEADING,
                data::STICK_SPEED,
                data::RIGHT_STICK_MOVED,
                data::SHARED_BUTTONS,
                data::SHARED_PRESSED,
                data::SHARED_STICK_BUTTONS,
                data::SHARED_STICK_PRESSED,
                data::SHARED_MENU_BUTTONS,
                data::INPUT_CODES,
                self.ram.read::<u32>(data::CONFIRM_BUTTON)?,
                self.ram.read::<u32>(data::CANCEL_BUTTON)?,
                data::PAUSE_SELECTION,
                data::CONSOLE_READY,
                data::PLAYER_ACTORS,
                data::PROGRESS,
                data::GAME_SAVE + 104,
                data::MISSION_STATS,
                data::ACTIVE_SKILLS,
                data::INDICATOR_GRAYSCALE,
                data::WARNING_BOX,
                data::WARNING_LAYOUTS,
                data::FREEZE_TASKS,
            ],
        )?;
        Ok(data::IO)
    }

    pub(super) fn draw_tasks(&mut self) -> Result<()> {
        self.update_audio()?;
        self.draw_model_frame()?;
        self.draw_frame_effects()?;
        Ok(())
    }

    pub(super) fn console_command(&mut self, resume: u32) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            'switch: {
                match resume {
                    1 => {
                        let layout = frame_base;
                        this.put(layout, 0i32)?;
                        this.put(layout + 4, [48i16, 318, 544, 112])?;
                        this.put(layout + 12, 0x4ffffff_i32)?;
                        let value1 = this.open_message_window(layout, data::CONSOLE_READY)?;
                        this.put(data::CONSOLE_PROMPT, value1)?;
                        break 'switch;
                    }
                    2 => {
                        this.close_message_window(this.ram.read::<u32>(data::CONSOLE_PROMPT)?)?;
                    }
                    3 => {
                        this.restore_health(0)?;
                    }
                    4 => {
                        this.restore_health(1)?;
                    }
                    5 => {
                        this.add_stealth_gauge(4, 0)?;
                    }
                    6 => {
                        this.add_stealth_gauge(4, 0)?;
                    }
                    7 => {
                        this.grant_all_items()?;
                    }
                    8 | 9 => {
                        this.clear_dynamic_lights()?;
                    }
                    10 => {
                        this.queue_movie()?;
                        this.submit_deferred_fade()?;
                        this.submit_deferred_indicator()?;
                    }
                    11 => {
                        this.request(
                            op::CaptureScreen,
                            [
                                this.ram.read::<u32>(data::DEMO_FLAGS)?,
                                this.ram.read::<i32>(data::MOVIE_FRAME_INDEX)? as u32,
                                this.ram.read::<i32>(data::MOVIE_FULL_SCREEN)? as u32,
                                0,
                            ],
                        )?;
                        this.draw_camouflage_cloth()?;
                        let value2 = this.device_address()?;
                        this.request(op::BlendHistory, [value2, 0, 0, 0])?;
                        this.flush(data::DRAW_QUEUE)?;
                    }
                    _ => {
                        return Err(this.failure(text::INVALID_TICK_COMMAND, resume));
                    }
                }
            }
            Ok(())
        })
    }

    pub(super) fn request_checkpoint(&mut self) -> Result<()> {
        if (self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000) == 0 {
            self.put(data::CHECKPOINT_PENDING, 1i32)?;
        }
        Ok(())
    }

    pub(super) fn save_checkpoint(&mut self) -> Result<()> {
        self.request(
            op::RememberCheckpoint,
            [
                self.ram.read::<u32>(data::PLAYER_ACTORS)?,
                data::CHECKPOINT_PENDING,
                self.ram.read::<u32>(data::GAME_FLAGS)?,
                self.ram.read::<u32>(data::CONTROL_LOCKS)?,
            ],
        )?;
        Ok(())
    }

    pub(super) fn init_map_input(&mut self, object_ptr: u32) -> Result<()> {
        self.put(
            object_ptr,
            self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
        )?;
        self.put(
            object_ptr + 4,
            self.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
        )?;
        self.put(
            object_ptr + 8,
            self.ram.read::<i8>(data::STAGE_EVENT_INDEX)? as i32,
        )?;
        self.put(
            object_ptr + 12,
            self.ram.read::<u16>(data::GAME_MODE)? as u32,
        )?;
        self.put(object_ptr + 16, self.ram.read::<u32>(data::MISSION_FLAGS)?)?;
        self.put(
            object_ptr + 20,
            self.ram.read::<i32>(data::FREEZE_TASKS)? as u32,
        )?;
        self.put(
            object_ptr + 24,
            self.ram.read::<u32>(data::STAGE_SIGNALS)? & 1,
        )?;
        self.put(
            object_ptr + 28,
            self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
        )?;
        self.put(
            object_ptr + 32,
            [
                self.ram.read::<u32>(data::PLAYER_ACTORS)?,
                self.ram.read::<u32>(data::PLAYER_ACTORS + 4)?,
            ],
        )?;
        self.put(
            object_ptr + 40,
            [
                self.ram.read::<u32>(data::PRESSED_BUTTONS)?,
                self.ram.read::<u32>(data::PRESSED_BUTTONS + 4)?,
            ],
        )?;
        self.put(
            object_ptr + 48,
            [
                self.ram.read::<f32>(data::VIEWPORTS + 8)?,
                self.ram.read::<f32>(data::VIEWPORTS + 172)?,
                self.ram.read::<f32>(data::VIEWPORTS + 336)?,
            ],
        )?;
        self.put(object_ptr + 60, self.ram.read::<u32>(data::ITEM_MANAGER)?)?;
        self.put(object_ptr + 64, data::CHECKPOINT_PENDING)?;
        Ok(())
    }

    pub(super) fn start_mini_maps(&mut self) -> Result<u32> {
        self.with_frame(80, |this, frame_base| {
            let input = frame_base;
            this.init_map_input(input)?;
            this.request(
                op::StartMaps,
                [input, call::UPDATE_MINI_MAP, call::DRAW_MINI_MAP, 172],
            )
        })
    }

    pub(super) fn map_frame(&mut self, task: u32, redraw: bool) -> Result<()> {
        self.with_frame(80, |this, frame_base| {
            let input = frame_base;
            this.init_map_input(input)?;
            this.request(op::StepMap, [input, task, u32::from(redraw), 0])?;
            Ok(())
        })
    }

    pub(super) fn update_pause_task(&mut self, _arg0: u32) -> Result<()> {
        self.with_frame(304, |this, frame_base| {
            let scratch = frame_base;
            let input = frame_base + 256;
            this.put(
                input,
                [
                    this.ram.read::<u32>(data::GAME_FLAGS)?,
                    this.ram.read::<u16>(data::GAME_MODE)? as u32,
                    this.ram.read::<u32>(data::INPUT_CODES)?,
                    this.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                    this.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
                    this.ram.read::<i8>(data::STAGE_EVENT_INDEX)? as u32,
                    this.ram.read::<u16>(data::GAME_LANGUAGE)? as u32,
                    data::PAUSE_MESSAGE,
                    scratch,
                ],
            )?;
            this.request(op::PauseObjective, [input, 0, 0, 0])?;
            Ok(())
        })
    }

    pub(super) fn setup_console(&mut self) -> Result<()> {
        self.put(data::REPEAT_INTERVAL, [15u16, 15])?;
        Ok(())
    }
}
