use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn set_capture_size(&mut self, width: f32, height: f32) -> Result<()> {
        self.put(data::CAPTURE_WIDTH, width)?;
        self.put(data::CAPTURE_HEIGHT, height)?;
        Ok(())
    }

    pub(super) fn start_fade(&mut self, frames: i32, mode: i32) -> Result<()> {
        self.request(op::StartFade, [frames as u32, mode as u32, 0, 0])?;
        Ok(())
    }

    pub(super) fn finish_fade(&mut self, mode: i32) -> Result<()> {
        self.request(op::FinishFade, [mode as u32, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn fade_complete(&mut self) -> Result<i32> {
        Ok(self.request(op::FadeComplete, [0, 0, 0, 0])? as i32)
    }

    pub(super) fn enable_ramp(&mut self, player: i32) -> Result<()> {
        let value1 = self.request(
            op::SetRamp,
            [
                self.ram.read::<u32>(data::SCREEN_EFFECTS)?,
                self.ram.read::<u32>(data::GAME_FLAGS)?,
                player as u32,
                1,
            ],
        )?;
        self.put(data::SCREEN_EFFECTS, value1)?;
        Ok(())
    }

    pub(super) fn disable_ramp(&mut self, player: i32) -> Result<()> {
        let value1 = self.request(
            op::SetRamp,
            [
                self.ram.read::<u32>(data::SCREEN_EFFECTS)?,
                self.ram.read::<u32>(data::GAME_FLAGS)?,
                player as u32,
                0,
            ],
        )?;
        self.put(data::SCREEN_EFFECTS, value1)?;
        Ok(())
    }

    pub(super) fn draw_frame_effects(&mut self) -> Result<()> {
        self.request(
            op::FrameSettings,
            [
                self.ram.read::<u32>(data::SCREEN_EFFECTS)?,
                self.ram.read::<u32>(data::FRAME_BLEND)?,
                data::NORMAL_RAMP,
                data::INVERTED_RAMP,
            ],
        )?;
        let value1 = self.is_session_connected()? as u32;
        let value2 = (self.request(
            op::FrameEffects,
            [
                self.ram.read::<u32>(data::GAME_FLAGS)?,
                self.ram.read::<u32>(data::MISSION_FLAGS)?,
                self.ram.read::<u16>(data::GAME_MODE)? as u32,
                value1,
            ],
        )?) as i16;
        self.put(data::SCREEN_FADE_ALPHA, value2)?;
        Ok(())
    }

    pub(super) fn submit_deferred_fade(&mut self) -> Result<()> {
        self.request(op::SubmitFade, [0, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn submit_deferred_indicator(&mut self) -> Result<()> {
        self.request(op::SubmitIndicator, [0, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn environment_bindings(&mut self) -> Result<u32> {
        let value1 = self.device_address()?;
        self.put(data::REGISTERS, value1)?;
        Ok(data::REGISTERS)
    }

    pub(super) fn set_fog(&mut self, start: f32, end: f32, scale: f32) -> Result<()> {
        let value1 = self.environment_bindings()?;
        self.request(
            op::SetFog,
            [value1, start.to_bits(), end.to_bits(), scale.to_bits()],
        )?;
        Ok(())
    }

    pub(super) fn set_environment(&mut self, stage: i32) -> Result<()> {
        let value1 = self.environment_bindings()?;
        self.request(op::StageEnvironment, [value1, stage as u32, 0, 0])?;
        Ok(())
    }

    pub(super) fn setup_screen(&mut self) -> Result<()> {
        self.put(data::CAPTURE_WIDTH, 1280f32)?;
        self.put(data::CAPTURE_HEIGHT, 480f32)?;
        self.put(
            data::REGISTERS,
            [
                0,
                data::FOG_START,
                data::FOG_END,
                data::FOG_RANGE_SQUARED,
                data::FOG_RANGE_LIMIT,
                data::FOG_SCALE,
                data::FOG_COLOR,
                data::SAVED_FOG_COLOR,
                data::SCREEN_EFFECTS,
                data::FRAME_BLEND,
                data::STAGE_VALUE674,
                data::PROJECTION_DEPTH_MAX,
                data::STAGE_VALUE1D8,
                data::CAMERAS + 956,
                data::CAMERAS + 972,
            ],
        )?;
        Ok(())
    }
}
