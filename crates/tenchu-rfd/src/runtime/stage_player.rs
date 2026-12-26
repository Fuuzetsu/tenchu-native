use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn read_stage_pad(&mut self, actor: u32, crawl: bool) -> Result<bool> {
        self.with_frame(48, |this, frame_base| {
            let id: u32 = this.ram.read::<u8>(actor + 915)? as u32;
            let manual: bool = (!crawl)
                && ((this.ram.read::<i8>(
                    data::GAME_SAVE
                        + 107
                        + this.ram.read::<i32>(data::PLAYER_PORT + id * 4)? as u32,
                )?) != 0);
            let pad = frame_base;
            this.put(
                pad,
                [
                    this.ram.read::<u32>(data::STICK_BUTTONS + id * 4)?,
                    this.ram.read::<u32>(data::RECENT_STICK_BUTTONS + id * 4)?,
                    this.ram.read::<u32>(data::STICK_PRESSED + id * 4)?,
                ],
            )?;
            this.put(pad + 12, this.ram.read::<u32>(data::STICKS + id * 4)?)?;
            this.put(
                pad + 16,
                this.ram.read::<f32>(data::STICK_HEADING + id * 4)?,
            )?;
            this.put(pad + 20, this.ram.read::<i16>(data::STICK_SPEED + id * 2)?)?;
            this.put(
                pad + 22,
                [
                    u8::from(manual),
                    this.ram.read::<i32>(data::JOINT_PLAYBACK)? as u8,
                ],
            )?;
            this.put(
                pad + 24,
                [
                    this.ram.read::<u32>(data::CONTROL_LOCKS)?,
                    data::GAME_SAVE
                        + 32
                        + (this.ram.read::<i32>(data::PLAYER_PORT + id * 4)? as u32) * 16,
                ],
            )?;
            let value1 = this.suppress_menu_repeat()?;
            this.put(pad + 32, value1)?;
            let value2 = this.camera_state(id as i32)?;
            this.put(pad + 36, value2)?;
            let value3 = this.camera_region_changed(id as i32)?;
            this.put(pad + 40, value3)?;
            if this.request(op::StagePad, [actor, pad, u32::from(crawl), 0])? != 0 {
                this.put(data::PRESSED_BUTTONS + id * 4, 0u32)?;
                this.put(data::MENU_BUTTONS + id * 4, 0u32)?;
            }
            Ok(true)
        })
    }

    pub(super) fn run_actor_actions(&mut self, actor: u32) -> Result<()> {
        self.callback(self.ram.read::<u32>(actor + 776)?, actor)?;
        self.callback(self.ram.read::<u32>(actor + 780)?, actor)?;
        self.callback(self.ram.read::<u32>(actor + 784)?, actor)?;
        self.update_actor_animation(actor)?;
        Ok(())
    }

    pub(super) fn player_tick(&mut self, data: u32, mode: u32, redraw: bool) -> Result<()> {
        if self.extra_gaisen_actor(data)? || self.extra_tenchu2_actor(data)? {
            self.update_stage(data)?;
            return Ok(());
        }
        self.with_frame(64, |this, frame_base| {
            let actor: u32 = data;
            let id: u32 = this.ram.read::<u8>(actor + 915)? as u32;
            let scene = frame_base;
            this.put(
                scene,
                [
                    mode,
                    u32::from(redraw),
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                ],
            )?;
            let value1 = this.get_game_mode()? as u32;
            this.put(scene + 12, value1)?;
            this.put(
                scene + 16,
                this.ram.read::<i16>(data::CURRENT_STAGE)? as i32,
            )?;
            this.put(scene + 20, data::MISSION_FLAGS)?;
            this.put(
                scene + 24,
                [call::UPDATE_STAGE_PLAYER, call::REDRAW_STAGE_PLAYER],
            )?;
            this.put(
                scene + 32,
                [
                    call::UPDATE_EVENT_PLAYER,
                    data::PLAYER_STATUS,
                    data::HEALTH_BEFORE_CHANGE,
                    data::HEALTH_AFTER_CHANGE,
                    data::MODEL_RESOURCES,
                    data::MODEL_FILES,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
                ],
            )?;
            let mut command: u32 = 0;
            let mut reply: u32 = 0;
            loop {
                command = this.request(op::PlayerTick, [actor, scene, command, reply])?;
                match command {
                    0 => {
                        return Ok(());
                    }
                    1 => {
                        if !this.read_stage_pad(actor, mode == 1)? {
                            return Ok(());
                        }
                    }
                    2 => {
                        this.play_enemy_ambient(actor)?;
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
                        reply = this.check_blade_clash(actor)? as u32;
                    }
                    9 => {
                        this.read_direction_input(actor, id as i32)?;
                    }
                    10 => {
                        this.exit_enemy_action(actor)?;
                    }
                    11 => {
                        this.update_player_lock_on(actor)?;
                        this.run_actor_actions(actor)?;
                    }
                    12 => {
                        this.run_actor_actions(actor)?;
                    }
                    13 => {
                        this.callback(this.ram.read::<u32>(actor + 780)?, actor)?;
                        this.update_actor_animation(actor)?;
                    }
                    14 => {
                        this.update_falling_actor(actor)?;
                    }
                    15 => {
                        this.move_on_terrain(actor)?;
                    }
                    16 => {
                        this.update_actor_lights(actor)?;
                    }
                    17 => {
                        this.draw_actor_model(actor + 160, 2)?;
                    }
                    18 => {
                        this.draw_actor_model(actor + 160, 0x3002)?;
                    }
                    19 => {
                        this.update_stage(actor)?;
                    }
                    20 => {
                        this.save_checkpoint()?;
                        return Ok(());
                    }
                    _ => {
                        return Err(this.failure(text::INVALID_STAGE_PLAYER_STEP, command));
                    }
                }
            }
        })
    }
}
