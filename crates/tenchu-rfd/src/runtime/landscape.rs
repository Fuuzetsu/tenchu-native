use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn init_stage_mesh(&mut self, object_ptr: u32) -> Result<()> {
        self.memset(object_ptr, 0, 153632)?;
        Ok(())
    }

    pub(super) fn set_name(&mut self, object_ptr: u32, path: u32) -> Result<()> {
        self.strcpy(object_ptr + 12, path)?;
        Ok(())
    }

    pub(super) fn landscape_open(
        &mut self,
        object_ptr: u32,
        gpu: u32,
        filename: u32,
    ) -> Result<i32> {
        Ok(self.request(op::OpenArea, [object_ptr, gpu, filename, data::MEDIA_ROOT])? as i32)
    }

    pub(super) fn close(&mut self, object_ptr: u32) -> Result<i32> {
        Ok(self.request(op::CloseArea, [object_ptr, 0, 0, 0])? as i32)
    }

    pub(super) fn init_stage_draw(&mut self, node: u32, mesh: u32, _arg2: i32) -> Result<()> {
        self.request(op::InitStageDraw, [node, mesh, 0, 0])?;
        Ok(())
    }
}
