use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn load_index(&mut self, _object_ptr: u32, path: u32, _arg1: u32) -> Result<i32> {
        Ok(self.request(op::OpenArchive, [path, 0, 0, 0])? as i32)
    }

    pub(super) fn set_texture(
        &mut self,
        _object_ptr: u32,
        slot: i32,
        texture: u32,
        width: u32,
        height: u32,
    ) -> Result<()> {
        let value1 = self.texture_id(texture)?;
        self.request(op::PacketRegister, [slot as u32, value1, width, height])?;
        Ok(())
    }

    pub(super) fn open(&mut self, object_ptr: u32, graphics_device: u32, path: u32) -> Result<()> {
        self.put(object_ptr, graphics_device)?;
        self.request(op::OpenArchive, [path, 0, 0, 0])?;
        Ok(())
    }
}
