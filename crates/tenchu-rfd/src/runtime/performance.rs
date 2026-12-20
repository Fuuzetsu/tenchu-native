use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn init_roles(&mut self, object_ptr: u32) -> Result<()> {
        self.put(
            object_ptr,
            self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
        )?;
        self.put(
            object_ptr + 4,
            self.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
        )?;
        self.put(object_ptr + 8, data::MISSION_FLAGS)?;
        self.put(
            object_ptr + 12,
            self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
        )?;
        self.put(
            object_ptr + 16,
            self.ram.read::<i32>(data::ENEMY_SHUTDOWN)? as u32,
        )?;
        self.put(object_ptr + 20, self.ram.read::<u32>(data::EVENT_SCENE)?)?;
        self.put(
            object_ptr + 24,
            self.ram.read::<i32>(data::PREVIOUS_EVENT_FRAME)?,
        )?;
        self.put(
            object_ptr + 28,
            self.ram.read::<i16>(data::EVENT_CUT)? as i32,
        )?;
        self.put(
            object_ptr + 32,
            self.ram.read::<i16>(data::EVENT_CUT_COUNT)? as i32,
        )?;
        self.put(
            object_ptr + 36,
            self.ram.read::<u8>(data::SCENE_FLAGS)? as u32,
        )?;
        self.put(object_ptr + 40, data::EVENT_ORIGIN)?;
        self.put(object_ptr + 44, data::PREVIOUS_EVENT_CAMERA)?;
        self.put(
            object_ptr + 48,
            self.ram.read::<u32>(data::SPRITE_BUFFER)? + 1632 + 24,
        )?;
        self.put(object_ptr + 52, call::UPDATE_EVENT_PLAYER)?;
        self.put(object_ptr + 56, call::DRAW_EVENT_ACTOR)?;
        self.put(object_ptr + 60, call::WAIT_FOR_MISSION)?;
        self.put(object_ptr + 64, call::RESUME_EVENT_ACTOR)?;
        self.put(object_ptr + 68, call::DRAW_EQUIPPED_PROP)?;
        self.put(object_ptr + 72, call::DRAW_ATTACHED_PROP)?;
        self.put(object_ptr + 76, call::DRAW_LAYERED_PROP)?;
        self.put(object_ptr + 80, call::DRAW_ACTOR_PROP)?;
        self.put(object_ptr + 84, call::UPDATE_PROP_LIGHT)?;

        Ok(())
    }

    pub(super) fn actor_task(&mut self, task: u32, service: u32) -> Result<()> {
        self.with_frame(160, |this, frame_base| {
            let actor: u32 = task;
            let weapons = frame_base;
            this.init_weapon_bindings(weapons)?;
            let ctx = frame_base + 40;
            this.init_roles(ctx)?;
            this.put(ctx + 88, weapons)?;
            let mut step: u32 = 0;
            loop {
                step = this.request(service, [actor, ctx, step, 0])?;
                if !(step != 0) {
                    break;
                }
                match step & 255 {
                    1 => {
                        this.update_stage(actor)?;
                    }
                    2 => {
                        this.update_actor_timers(actor)?;
                    }
                    3 => {
                        this.destroy_enemy(actor)?;
                    }
                    4 => {
                        this.init_motion_at_offset(
                            actor + 160,
                            this.ram.read::<u32>(ctx + 108)?,
                            0,
                        )?;
                    }
                    5 => {
                        this.advance_model_animation(actor + 160)?;
                    }
                    6 => {
                        this.draw_actor_model(
                            actor + 160,
                            this.ram.read::<u32>(ctx + 108)? as i32,
                        )?;
                    }
                    7 => {
                        this.play_actor_animation(
                            actor,
                            this.ram.read::<u32>(ctx + 108)? as i32,
                            0,
                        )?;
                    }
                    8 => {
                        this.change_camera_mode(
                            this.ram.read::<u8>(actor + 915)? as i32,
                            this.ram.read::<i32>(actor + 768)?,
                            0,
                            actor + 600,
                            this.ram.read::<f32>(actor + 1188)?,
                            1,
                        )?;
                    }
                    9 => {
                        this.request_checkpoint()?;
                    }
                    10 => {
                        this.copy(data::CUT_EXPLOSION_POSITION, ctx + 92, 16)?;
                        this.start_explosion(data::CUT_EXPLOSION_POSITION)?;
                    }
                    _ => {}
                }
                if step < 256 {
                    break;
                }
            }
            Ok(())
        })
    }

    pub(super) fn init_models(&mut self, object_ptr: u32) -> Result<()> {
        self.put(object_ptr, self.ram.read::<u32>(data::MISSION_FLAGS)?)?;
        self.put(object_ptr + 4, self.ram.read::<u32>(data::DISPLAY_FLAGS)?)?;
        self.put(object_ptr + 8, data::MODEL_RESOURCES)?;
        self.put(object_ptr + 12, data::BOUNDS_TRANSFORM)?;
        self.put(object_ptr + 16, data::ACTIVE_CLOTH)?;
        self.put(
            object_ptr + 20,
            self.ram.read::<u32>(data::GRAPHICS_DEVICE)?,
        )?;
        self.put(object_ptr + 24, data::LEGACY_FILES)?;
        self.put(object_ptr + 28, call::RELEASE_EVENT_PROP)?;
        self.put(object_ptr + 32, call::DRAW_EQUIPPED_PROP)?;
        self.put(object_ptr + 36, call::DRAW_ATTACHED_PROP)?;
        self.put(object_ptr + 40, call::DRAW_ACTOR_PROP)?;
        self.put(object_ptr + 44, call::DRAW_SCENE_PROP)?;
        Ok(())
    }

    pub(super) fn prop_task(&mut self, task: u32, service: u32) -> Result<()> {
        self.with_frame(48, |this, frame_base| {
            let models = frame_base;
            this.init_models(models)?;
            let prop: u32 = task;
            let mut step: u32 = 0;
            loop {
                step = this.request(service, [task, models, step, 0])?;
                if !(step != 0) {
                    break;
                }
                match step & 255 {
                    1 => {
                        this.init_base_motion(prop + 72, 0)?;
                    }
                    2 => {
                        this.advance_model_animation(prop + 72)?;
                    }
                    3 => {
                        this.draw_model(prop + 72, (step >> 8) as i32)?;
                        return Ok(());
                    }
                    _ => {}
                }
            }
            Ok(())
        })
    }
}
