use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn idle_actor(&mut self, _arg0: u32) -> Result<()> {
        Ok(())
    }

    pub(super) fn prepare_mission_menu(&mut self) -> Result<()> {
        Ok(())
    }

    pub(super) fn prepare_resource(&mut self, _arg0: i32) -> Result<()> {
        Ok(())
    }

    pub(super) fn set_local_players(&mut self, _arg0: i32) -> Result<()> {
        Ok(())
    }

    pub(super) fn start_stage30_effects(&mut self) -> Result<()> {
        Ok(())
    }
}
