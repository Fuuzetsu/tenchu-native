use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn start_wind(
        &mut self,
        horizontal: f32,
        vertical: f32,
        period: i32,
    ) -> Result<u32> {
        self.request(
            op::StartWind,
            [horizontal.to_bits(), vertical.to_bits(), period as u32, 0],
        )
    }

    pub(super) fn start_stage_wind(&mut self, stage: i32) -> Result<u32> {
        self.request(
            op::WindStage,
            [
                stage as u32,
                self.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
                self.ram.read::<u32>(data::PRIMARY_CAMERA)?,
                0,
            ],
        )
    }

    pub(super) fn create_gust(
        &mut self,
        center: u32,
        strength: f32,
        radius: f32,
        step: f32,
    ) -> Result<()> {
        if self.ram.read::<u32>(data::WEAPON_MASTER)? != 0 {
            self.request(
                op::CreateGust,
                [center, strength.to_bits(), radius.to_bits(), step.to_bits()],
            )?;
        }
        Ok(())
    }
}
