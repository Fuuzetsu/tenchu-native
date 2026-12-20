use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn init_block_pool(&mut self, object_ptr: u32) -> Result<()> {
        self.put(object_ptr, 0i32)?;
        self.put(object_ptr + 4, 0u32)?;
        self.put(object_ptr + 12, 0u32)?;
        self.put(object_ptr + 24, 0u32)?;
        Ok(())
    }

    pub(super) fn pool_init(
        &mut self,
        object_ptr: u32,
        memory: u32,
        bytes: u32,
        unit: u32,
        slots: u32,
    ) -> Result<i32> {
        self.put(object_ptr, 1i32)?;
        Ok(self.request(op::InitPool, [memory, bytes, unit, slots])? as i32)
    }

    pub(super) fn allocate(&mut self, _object_ptr: u32, handle: u32, size: u32) -> Result<()> {
        self.request(op::PoolAllocate, [handle, size, 0, 0])?;
        Ok(())
    }

    pub(super) fn pool_release(&mut self, _object_ptr: u32, handle: u32) -> Result<()> {
        self.request(op::PoolRelease, [handle, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn setup_pool(&mut self) -> Result<()> {
        self.init_block_pool(data::RESOURCE_POOL)?;
        Ok(())
    }
}
