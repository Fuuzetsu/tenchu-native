use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn bind_sky(&mut self) -> Result<()> {
        self.with_frame(80, |this, frame_base| {
            let data = frame_base;
            this.put(
                data,
                [
                    data::STAGE_SIGNALS,
                    data::STAGE_ACTIVE,
                    data::ACTIVE_AREA_MASK,
                    data::STAGE_BLOCK_COUNT,
                    data::PRIMARY_CAMERA,
                    data::PRIMARY_VIEW + 48,
                    data::VIEWPORTS,
                    data::PROJECTION,
                    data::MOON_ACTIVE,
                    data::EVENT_CUT,
                    data::STAGE_EVENT_INDEX,
                    data::GAME_MODE,
                    data::MISSION,
                    data::LOADED_AREAS,
                    data::STAGE_VIEW_MODE,
                    data::PRIMARY_VIEW + 112,
                    data::DISPLAY_FLAGS,
                ],
            )?;
            this.request(op::BindSky, [data, 0, 0, 0])?;
            Ok(())
        })
    }

    pub(super) fn start_sky_preset(&mut self, preset: i32) -> Result<()> {
        self.request(
            op::StartSky,
            [
                self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                self.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
                preset as u32,
                0,
            ],
        )?;
        Ok(())
    }

    pub(super) fn start_sky(&mut self) -> Result<()> {
        self.start_sky_preset(-1)?;
        Ok(())
    }

    pub(super) fn select_sky(&mut self, variant: i32) -> Result<()> {
        self.request(
            op::SelectSky,
            [
                self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                self.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
                variant as u32,
                0,
            ],
        )?;
        Ok(())
    }

    pub(super) fn stop_sky(&mut self) -> Result<()> {
        self.request(op::StopSky, [0, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn start_landscape(&mut self) -> Result<()> {
        self.request(
            op::StartLandscape,
            [
                self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                self.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
                0,
                0,
            ],
        )?;
        Ok(())
    }

    pub(super) fn start_footprints(&mut self) -> Result<()> {
        self.request(op::Footprints, [1, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn stop_footprints(&mut self) -> Result<()> {
        self.request(op::Footprints, [0, 0, 0, 0])?;
        Ok(())
    }
}
