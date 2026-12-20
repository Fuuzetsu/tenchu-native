use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn init_music(&mut self) -> Result<i32> {
        self.request(op::InitSongs, [0, 0, 0, 0])?;
        Ok(0)
    }

    pub(super) fn volume_setting(&mut self, percent: i8) -> Result<u16> {
        Ok((self.request(op::VolumeSetting, [percent as u32, 0, 0, 0])?) as u16)
    }
}
