use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn idle_task(&mut self, _arg0: u32) -> Result<()> {
        Ok(())
    }

    pub(super) fn empty_task(&mut self, _arg0: u32) -> Result<()> {
        Ok(())
    }

    pub(super) fn init_tasks(&mut self) -> Result<i32> {
        let value1 = self.request(op::InitTasks, [call::IDLE_TASK, 0, 0, 0])?;
        self.put(data::TASK_HEAD, value1)?;
        self.put(data::FREEZE_TASKS, 0i32)?;
        Ok(0)
    }

    pub(super) fn create_task(
        &mut self,
        callback: u32,
        priority: i16,
        size: u32,
        name: u32,
    ) -> Result<u32> {
        self.request(op::CreateTask, [callback, priority as u32, size, name])
    }

    pub(super) fn destroy_task(&mut self, task: u32) -> Result<()> {
        self.request(op::DestroyTask, [task, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn set_actor_suspension(&mut self, value: i16) -> Result<()> {
        self.request(op::SuspendActors, [value as u32, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn set_gameplay_suspension(&mut self, value: i16) -> Result<()> {
        self.request(op::SuspendGameplay, [value as u32, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn gameplay_suspended(&mut self) -> Result<i16> {
        Ok(self.request(op::GameplaySuspended, [0, 0, 0, 0])? as i16)
    }
}
