use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn call(&mut self, action: u32, task: u32, arg: u32) -> Result<u32> {
        self.with_frame(432, |this, frame_base| {
            let motion = frame_base;
            this.init_motion_scene(motion, 0, 0)?;
            let draw = frame_base + 48;
            this.init_draw_world(draw)?;
            let figure = frame_base + 112;
            this.init_figure(figure)?;
            let effects = frame_base + 136;
            this.init_effect_frame(effects)?;
            let s = frame_base + 200;
            this.init_scenery_frame(s)?;
            this.put(s + 8, motion)?;
            this.put(s + 12, draw)?;
            this.put(s + 116, figure)?;
            this.put(s + 28, call::RELEASE_STAGE_MECHANISM)?;
            let frame = frame_base + 368;
            this.init_seal_frame(frame)?;
            this.put(frame + 4, effects)?;
            let result: u32 =
                this.request(op::StageSeals, [s, frame, task, action | (arg << 8)])?;
            if action < 2 {
                return Ok(result);
            }
            if (result & 1) != 0 {
                this.play_position_sound(3187, frame + 36)?;
            }
            if (result & 2) != 0 {
                this.shake_camera(-1, 1, 0, task + 292)?;
            }
            if (result & 4) != 0 {
                this.request_checkpoint()?;
            }
            if (result & 8) != 0 {
                let stone: u32 = task;
                this.unregister_secondary_body(stone)?;
                this.play_actor_sound(35, stone)?;
                this.start_fade(15, 3)?;
            }
            Ok(0)
        })
    }

    pub(super) fn init_seal_frame(&mut self, object_ptr: u32) -> Result<()> {
        self.put(object_ptr, data::STAGE_EVENT_FLAGS)?;
        self.put(
            object_ptr + 8,
            [
                call::WALL,
                call::SEALS_GATE,
                call::SHOW,
                call::SEALS_STONE,
                call::UPDATE_SEALS,
                call::DRAW_SEALS,
            ],
        )?;
        self.put(
            object_ptr + 32,
            if self.ram.read::<u32>(data::PRIMARY_CAMERA)? != 0 {
                self.ram.read::<u32>(data::PRIMARY_CAMERA)? + 64
            } else {
                0
            },
        )?;

        Ok(())
    }

    pub(super) fn handle_prop5(&mut self, g: u32, variant: u8) -> Result<i32> {
        let result: u32 = self.call(0, g, variant as u32)?;
        if result > 1 {
            self.register_secondary_body(result)?;
        }
        Ok(i32::from(result != 0))
    }

    pub(super) fn start_seals(&mut self) -> Result<u32> {
        self.call(1, 0, 0)
    }

    pub(super) fn hands(&mut self, action: u32, task: u32) -> Result<u32> {
        self.with_frame(480, |this, frame_base| {
            let motion = frame_base;
            this.init_motion_scene(motion, 0, 0)?;
            let draw = frame_base + 48;
            this.init_draw_world(draw)?;
            let figure = frame_base + 112;
            this.init_figure(figure)?;
            let s = frame_base + 136;
            this.init_scenery_frame(s)?;
            this.put(s + 8, motion)?;
            this.put(s + 12, draw)?;
            this.put(s + 116, figure)?;
            let frame = frame_base + 304;
            this.init_seal_effect_frame(frame)?;
            let n: u32 = this.request(op::Hands, [s, frame, task, action])?;
            if action == 0 {
                return Ok(n);
            }
            let mut i: u32 = 0;
            while i < n {
                let c = frame_base + 464;
                this.copy(c, frame + 16 + i * 12, 12)?;
                match this.ram.read::<u32>(c)? {
                    1 => {
                        this.register_actor(this.ram.read::<u32>(c + 4)?)?;
                    }
                    2 => {
                        this.unregister_actor(this.ram.read::<u32>(c + 4)?)?;
                    }
                    3 => {
                        this.play_actor_sound(
                            this.ram.read::<u32>(c + 8)? as u16,
                            this.ram.read::<u32>(c + 4)?,
                        )?;
                    }
                    _ => {}
                }
                i += 1;
            }
            Ok(0)
        })
    }

    pub(super) fn init_seal_effect_frame(&mut self, object_ptr: u32) -> Result<()> {
        self.put(
            object_ptr,
            [
                call::UPDATE_HAND_TRAP,
                call::REDRAW_HAND_TRAP,
                call::WAIT_FOR_HAND_TRAP,
                call::RELEASE_HAND_TRAP,
            ],
        )?;

        Ok(())
    }

    pub(super) fn start_hand_trap(&mut self) -> Result<u32> {
        self.hands(0, 0)
    }
}
