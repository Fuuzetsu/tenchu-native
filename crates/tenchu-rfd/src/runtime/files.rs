use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn init(&mut self, _object_ptr: u32, _arg0: u32) -> Result<()> {
        self.request(op::InitFiles, [0, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn shutdown(&mut self, _object_ptr: u32) -> Result<()> {
        self.request(op::ShutdownFiles, [0, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn resource(&mut self, transfer: u32, ready: u32) -> Result<i32> {
        Ok(self.request(op::ReadResource, [transfer, ready, 0, 0])? as i32)
    }

    pub(super) fn update_resource_read(&mut self, task: u32) -> Result<()> {
        if self.request(op::UpdateFileRead, [task, 0, 0, 0])? != 0 {
            self.destroy_task(task)?;
        }
        Ok(())
    }

    pub(super) fn init_resource_reads(&mut self, _arg0: i32, _arg1: i32, _arg2: i32) -> Result<()> {
        self.request(op::InitResourceReads, [0, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn poll_resource_reads(&mut self) -> Result<()> {
        self.request(op::PollResourceReads, [0, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn read_resource(
        &mut self,
        path: u32,
        buffer: u32,
        offset: i32,
        size: i32,
        ready: u32,
    ) -> Result<i32> {
        self.with_frame(32, |this, frame_base| {
            this.put(frame_base, buffer)?;
            this.put(
                frame_base + 8,
                [0, path, frame_base, size as u32, offset as u32],
            )?;
            this.resource(frame_base + 8, ready)
        })
    }

    pub(super) fn allocate_resource(
        &mut self,
        path: u32,
        buffer: u32,
        offset: i32,
        size: i32,
        ready: u32,
        _arg5: i32,
    ) -> Result<i32> {
        self.with_frame(32, |this, frame_base| {
            this.put(frame_base, [1, path, buffer, size as u32, offset as u32])?;
            this.resource(frame_base, ready)
        })
    }

    pub(super) fn read_resource_file(
        &mut self,
        path: u32,
        buffer: u32,
        size: i32,
        ready: u32,
    ) -> Result<i32> {
        self.read_resource(path, buffer, 0, size, ready)
    }

    pub(super) fn setup_files(&mut self) -> Result<()> {
        self.copy(data::MEDIA_ROOT, text::D_MEDIA, 512)?;
        Ok(())
    }
}
