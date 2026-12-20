use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn poll(&mut self, bank: u32) -> Result<i32> {
        Ok(self.request(op::PollBank, [bank, 0, 0, 0])? as i32)
    }

    pub(super) fn init_audio(&mut self) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            this.request(op::OpenAudioFiles, [0, 0, 0, 0])?;
            let value1 = (this.volume_setting(this.ram.read::<i8>(data::GAME_SAVE + 30)?)?) as u32;
            this.request(op::SongVolume, [value1, 0, 0, 0])?;
            let value2 = (this.volume_setting(this.ram.read::<i8>(data::GAME_SAVE + 29)?)?) as u32;
            this.request(op::EffectVolume, [value2, 0, 0, 0])?;
            this.request(op::CommonBank, [0, 0, 0, 0])?;
            while this.poll(0)? == 0 {}
            let origin = frame_base;
            this.zero_memory(origin, 4)?;
            this.zero_memory(origin + 4, 4)?;
            this.zero_memory(origin + 8, 4)?;
            this.zero_memory(origin + 12, 4)?;
            this.start_position_sound(79, origin, true)?;
            Ok(())
        })
    }

    pub(super) fn clear_bank_cache(&mut self, _object_ptr: u32) -> Result<()> {
        self.request(op::ClearBanks, [0, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn close_stage_bank(&mut self, _object_ptr: u32) -> Result<()> {
        self.request(op::CloseBank, [3, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn close_scene_bank(&mut self, _object_ptr: u32) -> Result<()> {
        self.request(op::CloseBank, [4, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn close_player_banks(&mut self, _object_ptr: u32) -> Result<()> {
        self.request(op::CloseBank, [1, 0, 0, 0])?;
        self.request(op::CloseBank, [2, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn load_stage_sounds(&mut self, stage: i32) -> Result<()> {
        let hero: i32 = self.ram.read::<u16>(data::MISSION_STATS + 16)? as i32;
        self.load_character_sounds(stage, if hero > 2 { 0 } else { hero })?;
        Ok(())
    }

    pub(super) fn load_character_sounds(&mut self, stage: i32, character: i32) -> Result<()> {
        self.load_stage_variant(stage, character, 0)?;
        Ok(())
    }

    pub(super) fn load_stage_variant(
        &mut self,
        stage: i32,
        character: i32,
        variant: i32,
    ) -> Result<()> {
        self.request(
            op::StageBank,
            [
                stage as u32,
                character as u32,
                variant as u32,
                self.ram.read::<u16>(data::VOICE_LANGUAGE)? as u32,
            ],
        )?;
        Ok(())
    }

    pub(super) fn load_player_sounds(&mut self, character: i32, player: i32) -> Result<()> {
        self.request(
            op::PlayerBank,
            [
                character as u32,
                (player - 1) as u32,
                0,
                self.ram.read::<u16>(data::VOICE_LANGUAGE)? as u32,
            ],
        )?;
        Ok(())
    }

    pub(super) fn player_sounds_ready(&mut self) -> Result<i32> {
        self.poll(5)
    }

    pub(super) fn stage_sounds_ready(&mut self) -> Result<i32> {
        self.poll(3)
    }

    pub(super) fn setup_banks(&mut self) -> Result<()> {
        self.put(data::GAME_AUDIO, data::COMMANDS)?;
        Ok(())
    }
}
