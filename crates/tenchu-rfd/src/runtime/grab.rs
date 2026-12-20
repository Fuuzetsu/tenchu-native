use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn grab_attempt(&mut self, actor: u32, mode: u32, force: i32) -> Result<i32> {
        self.with_frame(96, |this, frame_base| {
            let scene = frame_base;
            this.init_grapple_frame(scene)?;
            Ok((this.request(op::TryGrab, [actor, mode, force as u32, scene])?) as i32)
        })
    }

    pub(super) fn init_grapple_frame(&mut self, object_ptr: u32) -> Result<()> {
        self.init_native_health_queue(object_ptr)?;
        self.put(object_ptr + 44, data::PLAYER_ACTORS)?;
        self.put(object_ptr + 48, self.ram.read::<u32>(data::ACTOR_BODIES)?)?;
        self.put(object_ptr + 52, data::PLAYER_BODIES)?;
        self.put(
            object_ptr + 56,
            self.ram.read::<i16>(data::ACTOR_BODY_COUNT)? as i32,
        )?;
        self.put(object_ptr + 60, data::NEARBY_FALLEN)?;
        self.put(object_ptr + 64, data::FALLEN_DISTANCE)?;
        self.put(object_ptr + 68, call::STAND_BY_ACTION)?;
        self.put(
            object_ptr + 72,
            self.ram.read::<u32>(data::SPRITE_BUFFER)? + 1632 + 24,
        )?;
        let value1 = self.stage9_phase()?;
        self.put(object_ptr + 76, value1)?;
        self.put(
            object_ptr + 80,
            self.ram.read::<u16>(data::STAGE_ACTORS + 666)? as i32,
        )?;
        self.put(
            object_ptr + 84,
            self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
        )?;
        Ok(())
    }

    pub(super) fn try_grab_actor(&mut self, actor: u32) -> Result<i32> {
        self.grab_attempt(actor, 0, 0)
    }

    pub(super) fn try_running_grab(&mut self, actor: u32, force: i32) -> Result<i32> {
        self.grab_attempt(actor, 1, force)
    }

    pub(super) fn try_drag_body(&mut self, actor: u32, _arg1: i32) -> Result<i32> {
        self.grab_attempt(actor, 2, 0)
    }
}
