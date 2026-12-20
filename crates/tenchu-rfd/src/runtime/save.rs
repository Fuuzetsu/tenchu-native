use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn settings(&mut self, command: u32) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let state = frame_base;
            this.put(
                state,
                [
                    this.ram.read::<u16>(data::RELEASE_LANGUAGE)?,
                    this.ram.read::<u16>(data::GAME_LANGUAGE)?,
                    this.ram.read::<u16>(data::DEFAULT_VOICE)?,
                    this.ram.read::<u16>(data::TEXT_LANGUAGE)?,
                    this.ram.read::<u16>(data::VOICE_LANGUAGE)?,
                    this.ram.read::<u16>(data::REGIONAL_EFFECT_MODE)?,
                ],
            )?;
            this.request(command, [data::GAME_SAVE + 24, state, 0, 0])?;
            this.put(data::RELEASE_LANGUAGE, this.ram.read::<u16>(state)?)?;
            this.put(data::GAME_LANGUAGE, this.ram.read::<u16>(state + 2)?)?;
            this.put(data::DEFAULT_VOICE, this.ram.read::<u16>(state + 4)?)?;
            this.put(data::TEXT_LANGUAGE, this.ram.read::<u16>(state + 6)?)?;
            this.put(data::VOICE_LANGUAGE, this.ram.read::<u16>(state + 8)?)?;
            this.put(
                data::REGIONAL_EFFECT_MODE,
                this.ram.read::<u16>(state + 10)?,
            )?;
            Ok(())
        })
    }

    pub(super) fn init_languages(&mut self) -> Result<()> {
        self.settings(op::InitLanguages)?;
        Ok(())
    }

    pub(super) fn apply_regional_effects(&mut self) -> Result<()> {
        self.settings(op::RegionalEffects)?;
        Ok(())
    }

    pub(super) fn apply_settings(&mut self) -> Result<()> {
        self.settings(op::ApplySettings)?;
        Ok(())
    }

    pub(super) fn restore_progress(&mut self) -> Result<()> {
        self.copy(data::PROGRESS, data::GAME_SAVE + 112, 984)?;
        Ok(())
    }

    pub(super) fn restore_retry_inventory(&mut self) -> Result<()> {
        self.memcpy(data::PROGRESS + 12, data::RETRY_PROGRESS + 12, 204)?;
        Ok(())
    }

    pub(super) fn reset_save_data(&mut self) -> Result<()> {
        self.copy(data::GAME_SAVE + 24, data::NEW_GAME, 1076)?;
        self.restore_progress()?;
        Ok(())
    }

    pub(super) fn initialize_save_state(&mut self) -> Result<()> {
        self.request(op::NewGame, [data::NEW_GAME, 1076, 0, 0])?;
        self.reset_save_data()?;
        Ok(())
    }

    pub(super) fn save_update(&mut self, data: u32) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let task: u32 = data;
            let dialog: bool = this.ram.read::<i8>(task + 33)? != 0;
            if (dialog && ((this.ram.read::<i8>(task + 32)? as i32) > 0))
                && (this.draw_dialog(data::WARNING_BOX)? == 0)
            {
                return Ok(());
            }
            let out = frame_base;

            if (this.request(
                op::UpdateTransfer,
                [
                    if dialog {
                        this.ram.read::<u32>(data::SHARED_PRESSED)?
                    } else {
                        this.ram.read::<u32>(data::PRESSED_BUTTONS)?
                    },
                    data::GAME_SAVE + 24,
                    out,
                    0,
                ],
            )?) != 0
            {
                this.restore_progress()?;
            }
            this.put(data::AUTO_LOAD_RESULT, this.ram.read::<i32>(out)?)?;
            this.put(task + 32, this.ram.read::<i32>(out + 4)? as i8)?;
            if this.ram.read::<i32>(out + 8)? != 0 {
                this.put(data::ACTIVE_SAVE_TASK, 0u32)?;
                this.destroy_task(task)?;
            }
            Ok(())
        })
    }

    pub(super) fn begin(&mut self, kind: u32, confirm_exit: i8) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let out = frame_base;

            this.request(op::BeginTransfer, [kind, confirm_exit as u32, out, 0])?;
            this.put(data::AUTO_LOAD_RESULT, this.ram.read::<i32>(out)?)?;
            let task: u32 = this.create_task(
                call::SAVE_UPDATE,
                31000,
                52,
                if (kind == 0) || (kind == 3) {
                    text::MCGALOAD
                } else {
                    text::MCGSAVE
                },
            )?;
            this.put(data::ACTIVE_SAVE_TASK, task)?;
            this.put(task + 32, this.ram.read::<i32>(out + 4)? as i8)?;
            this.put(task + 33, i8::from((kind == 3) || (kind == 4)))?;
            if this.ram.read::<i8>(task + 33)? != 0 {
                this.open_dialog(data::WARNING_BOX, data::WARNING_LAYOUTS, 0x8fffffd, 10)?;
            }
            Ok(())
        })
    }

    pub(super) fn begin_auto_load(&mut self) -> Result<()> {
        self.begin(0, 0)?;
        Ok(())
    }

    pub(super) fn begin_load_warning(&mut self) -> Result<()> {
        self.begin(3, 0)?;
        Ok(())
    }

    pub(super) fn begin_space_warning(&mut self) -> Result<()> {
        self.begin(4, 0)?;
        Ok(())
    }

    pub(super) fn begin_load(&mut self, confirm_exit: i8) -> Result<()> {
        self.begin(1, confirm_exit)?;
        Ok(())
    }

    pub(super) fn begin_save(&mut self, confirm_exit: i8) -> Result<()> {
        self.copy(data::GAME_SAVE + 112, data::PROGRESS, 984)?;
        self.begin(2, confirm_exit)?;
        Ok(())
    }
}
