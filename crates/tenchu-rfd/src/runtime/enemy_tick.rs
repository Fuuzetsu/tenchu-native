use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn tick(&mut self, actor: u32, remote: bool, redraw: bool) -> Result<()> {
        if self.extra_gaisen_actor(actor)? || self.extra_tenchu2_actor(actor)? {
            return Ok(());
        }
        self.with_frame(96, |this, frame_base| {
            let scene = frame_base;
            this.init_enemy_tick_frame(scene)?;
            this.put(scene + 64, u32::from(remote))?;
            this.put(scene + 68, u32::from(redraw))?;
            let mut command: u32 = 0;
            let mut reply: u32 = 0;
            loop {
                command = this.request(op::EnemyTick, [actor, scene, command, reply])?;
                match command {
                    0 => {
                        return Ok(());
                    }
                    1 => {
                        reply = this.remove_enemy(actor)? as u32;
                    }
                    2 => {
                        if !redraw {
                            this.update_actor_lights(actor)?;
                        }
                        if this.update_enemy_area(actor)? == 0 {
                            return Ok(());
                        }
                    }
                    3 => {
                        this.update_actor_timers(actor)?;
                    }
                    4 => {
                        reply = this.check_stage_response(actor)? as u32;
                    }
                    5 => {
                        reply = this.check_actor_damage(actor)? as u32;
                    }
                    6 => {
                        reply = this.check_actor_effect(actor)? as u32;
                    }
                    7 => {
                        reply = this.check_item_contact(actor)? as u32;
                    }
                    8 => {
                        this.exit_enemy_action(actor)?;
                    }
                    9 => {
                        this.read_actor_input(actor, 1)?;
                    }
                    10 => {
                        this.callback(this.ram.read::<u32>(actor + 788)?, actor)?;
                    }
                    11 => {
                        this.play_actor_voice(actor, 0)?;
                    }
                    12 => {
                        this.run_actor_actions(actor)?;
                    }
                    13 => {
                        this.play_enemy_ambient(actor)?;
                    }
                    14 => {
                        this.update_falling_actor(actor)?;
                    }
                    15 => {
                        this.move_on_terrain(actor)?;
                    }
                    16 => {
                        this.select_enemy_target(actor)?;
                        reply = (this.can_see_actor(
                            actor + 1264,
                            actor,
                            this.ram.read::<u32>(actor + 1268)?,
                            this.ram.read::<u32>(actor + 1228)? & 0x80000000,
                        )?) as u32;
                    }
                    17 => {
                        this.draw_actor_model(actor + 160, 3)?;
                    }
                    19 => {
                        this.update_actor_animation(actor)?;
                    }
                    _ => {
                        return Err(this.failure(text::INVALID_ENEMY_TICK, command));
                    }
                }
            }
        })
    }

    pub(super) fn init_enemy_tick_frame(&mut self, object_ptr: u32) -> Result<()> {
        self.put(
            object_ptr,
            [
                self.ram.read::<u32>(data::PLAYER_ACTORS)?,
                self.ram.read::<u32>(data::PLAYER_ACTORS + 4)?,
            ],
        )?;
        self.put(object_ptr + 8, data::STAGE_ACTORS)?;
        self.put(object_ptr + 12, data::MISSION_FLAGS)?;
        self.put(object_ptr + 16, data::CONTROL_LOCKS)?;
        self.put(object_ptr + 20, self.ram.read::<u32>(data::RENDER_FRAME)?)?;
        self.put(object_ptr + 24, data::DEMO_FLAGS)?;
        self.put(
            object_ptr + 28,
            self.ram.read::<i32>(data::ENEMY_SHUTDOWN)? as u32,
        )?;
        self.put(
            object_ptr + 32,
            self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
        )?;
        self.put(
            object_ptr + 36,
            self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
        )?;
        self.put(
            object_ptr + 40,
            self.ram.read::<i16>(data::CURRENT_STAGE)? as i32,
        )?;
        self.put(object_ptr + 44, self.ram.read::<i32>(data::ENEMY_MODE)?)?;
        self.put(
            object_ptr + 48,
            [
                self.ram.read::<u32>(data::HELD_BUTTONS + 4)?,
                self.ram.read::<u32>(data::RECENT_BUTTONS + 4)?,
                self.ram.read::<u32>(data::PRESSED_BUTTONS + 4)?,
            ],
        )?;
        self.put(
            object_ptr + 60,
            self.ram.read::<i32>(data::JOINT_PLAYBACK)? as u32,
        )?;
        self.put(object_ptr + 72, 0u32)?;
        self.put(object_ptr + 76, data::ACTOR_TYPES)?;
        self.put(object_ptr + 80, data::PLAYER_STATUS)?;
        self.put(
            object_ptr + 84,
            self.ram.read::<u32>(data::SPRITE_BUFFER)? + 1632 + 24,
        )?;
        Ok(())
    }
}
