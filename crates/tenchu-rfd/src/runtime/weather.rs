use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn weather_start(&mut self, kind: u32, data: u32, extra: i32) -> Result<u32> {
        self.request(op::StartWeather, [kind, data, extra as u32, 0])
    }

    pub(super) fn create_stage3_dust(&mut self) -> Result<()> {
        self.weather_start(7, 0, 0)?;
        Ok(())
    }

    pub(super) fn create_stage_mist(&mut self) -> Result<u32> {
        self.weather_start(0, 0, 0)
    }

    pub(super) fn start_stage_haze(&mut self) -> Result<u32> {
        self.weather_start(1, 0, 0)
    }

    pub(super) fn start_player_snow(&mut self, _arg0: u32) -> Result<()> {
        self.weather_start(
            2,
            self.ram.read::<u32>(data::PLAYER_ACTORS)?,
            self.ram.read::<u16>(data::MISSION_STATS + 16)? as i32,
        )?;
        Ok(())
    }

    pub(super) fn create_smoke_wind(&mut self, flags: u32) -> Result<u32> {
        self.weather_start(10, flags, call::EMPTY_TASK as i32)
    }

    pub(super) fn start_scene_smoke(
        &mut self,
        anchor: u32,
        _arg1: u32,
        out: u32,
        _arg3: i32,
    ) -> Result<i32> {
        let value1 = self.create_smoke_wind(0)?;
        self.put(out, value1)?;
        let value2 = self.weather_start(11, anchor, self.ram.read::<u32>(out)? as i32)?;
        self.put(out + 4, value2)?;
        Ok(1)
    }

    pub(super) fn start_player_storm(&mut self, actor: u32) -> Result<()> {
        self.create_smoke_wind(3)?;
        self.create_rain(12, actor + 160)?;
        self.start_stage_rain()?;
        self.create_thunder(actor + 160)?;
        Ok(())
    }

    pub(super) fn start_stage_rain(&mut self) -> Result<u32> {
        self.request(op::StartRain, [0, 0, 0, 0])
    }

    pub(super) fn end_stage_rain(&mut self) -> Result<()> {
        self.request(op::EndRain, [0, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn create_rain(&mut self, amount: i32, model: u32) -> Result<u32> {
        if (self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000) != 0 {
            return Ok(0);
        }
        self.request(op::StartRain, [model, amount as u32, 0, 0])
    }

    pub(super) fn create_thunder(&mut self, source: u32) -> Result<u32> {
        self.request(op::StartLightning, [source, 0, 0, 0])
    }
}
