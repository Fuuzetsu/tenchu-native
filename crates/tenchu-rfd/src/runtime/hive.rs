use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn swarm(&mut self, action: u32, data: u32) -> Result<u32> {
        self.with_frame(384, |this, frame_base| {
            let motion = frame_base;
            this.init_motion_scene(motion, 0, 0)?;
            let draw = frame_base + 48;
            this.init_draw_world(draw)?;
            let s = frame_base + 112;
            this.init_scenery_frame(s)?;
            this.put(s + 8, motion)?;
            this.put(s + 12, draw)?;
            let frame = frame_base + 280;
            this.init_swarm_frame(frame)?;
            let count: u32 = this.request(op::Hives, [s, frame, data, action])?;
            if action == 0 {
                return Ok(count);
            }
            let mut i: u32 = 0;
            while i < count {
                let c = frame_base + 376;
                this.copy(c, frame + 32 + i * 8, 8)?;
                match this.ram.read::<u32>(c)? {
                    1 => {
                        this.register_actor(this.ram.read::<u32>(c + 4)?)?;
                    }
                    2 => {
                        this.unregister_actor(this.ram.read::<u32>(c + 4)?)?;
                    }
                    3 => {
                        this.play_actor_sound(3829, this.ram.read::<u32>(c + 4)?)?;
                    }
                    _ => {}
                }
                i += 1;
            }
            Ok(0)
        })
    }

    pub(super) fn init_swarm_frame(&mut self, object_ptr: u32) -> Result<()> {
        self.put(
            object_ptr,
            [
                call::LOAD_HIVE,
                call::UPDATE_HIVE,
                call::REDRAW_HIVE,
                call::WAIT_FOR_HIVE,
                call::RELEASE_HIVE,
            ],
        )?;
        self.put(object_ptr + 20, data::LEGACY_ITEMS + 136448)?;
        self.put(object_ptr + 24, data::LEGACY_ITEMS + 138580)?;
        self.put(
            object_ptr + 28,
            self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
        )?;

        Ok(())
    }

    pub(super) fn start_stage_hives(&mut self) -> Result<u32> {
        self.swarm(0, 0)
    }
}
