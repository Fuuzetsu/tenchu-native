use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn device_address(&mut self) -> Result<u32> {
        Ok(data::DEVICE)
    }

    pub(super) fn texture_id(&mut self, texture: u32) -> Result<u32> {
        Ok(if texture != 0 {
            self.ram.read::<u32>(texture + 4)?
        } else {
            0
        })
    }

    pub(super) fn create_texture(&mut self, w: u32, h: u32, format: u32, out: u32) -> Result<i32> {
        let value1 = self.request(op::CreateTexture, [w, h, format, 0])?;
        self.put(out, value1)?;
        Ok(0)
    }

    pub(super) fn upload_texture(&mut self, src: u32, bytes: u32) -> Result<u32> {
        self.request(op::Texture, [src, bytes, 0, 0])
    }

    pub(super) fn load_texture_memory(&mut self, src: u32, bytes: u32, out: u32) -> Result<i32> {
        let value1 = self.upload_texture(src, bytes)?;
        self.put(out, value1)?;
        Ok(0)
    }

    pub(super) fn release_graphics_resource(&mut self, resource: u32) -> Result<u32> {
        self.request(op::Release, [resource, 0, 0, 0])
    }

    pub(super) fn clear(
        &mut self,
        _arg0: u32,
        _arg1: u32,
        flags: u32,
        color: u32,
        z: f32,
        _arg5: u32,
    ) -> Result<i32> {
        Ok((self.request(
            op::ClearTarget,
            [
                self.ram.read::<u32>(data::DEVICE + 5752)?,
                flags,
                color,
                z.to_bits(),
            ],
        )?) as i32)
    }
}
