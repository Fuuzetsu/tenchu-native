use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn initialize_jump_events(&mut self) -> Result<()> {
        self.request(op::AirEvents, [data::SCRIPTS, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn try_wall_kick(&mut self, actor: u32) -> Result<i32> {
        Ok((self.request(
            op::StartKick,
            [
                actor,
                data::ACTIVE_SKILLS,
                self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                call::IDLE_ACTOR,
            ],
        )?) as i32)
    }

    pub(super) fn run(&mut self, actor: u32, service: u32) -> Result<()> {
        self.with_frame(144, |this, frame_base| {
            let world = frame_base;
            this.put(
                world,
                [
                    data::MODEL_RESOURCES,
                    data::MODEL_FILES,
                    data::PROJECTION,
                    call::IDLE_ACTOR,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                ],
            )?;
            let value1 = this.in_stage9_final_phase(actor)? as u32;
            this.put(
                world + 20,
                [value1, this.ram.read::<u32>(data::INPUT_CODES)?],
            )?;
            this.put(
                world + 28,
                [
                    this.ram.read::<u16>(data::MISSION_STATS + 18)?,
                    this.ram.read::<u16>(data::MISSION_STATS + 46)?,
                ],
            )?;
            this.put(
                world + 32,
                [
                    data::BOUNDS_TRANSFORM,
                    call::LEVEL_GRAPPLE_PITCH,
                    call::ADVANCE_FALL,
                    call::DELAY_FALL,
                    this.ram.read::<i8>(data::GAME_SAVE + 28)? as u32,
                    call::ADVANCE_JUMP,
                    call::ADVANCE_WALL_REBOUND,
                    data::ACTIVE_SKILLS,
                    this.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                    this.ram.read::<u32>(data::SPRITE_BUFFER)? + 1632 + 24,
                ],
            )?;
            this.zero_memory(world + 72, 68)?;
            this.memcpy(world + 72, data::SCRIPTS, 68)?;
            let mut resume: u32 = 0;
            let mut success: u32 = 0;
            loop {
                resume = this.request(service, [actor, world, resume, success])?;
                match resume {
                    0 => {
                        return Ok(());
                    }
                    1 => {
                        this.play_frame_events(actor, this.ram.read::<u32>(actor + 1216)?)?;
                    }
                    2 => {
                        this.play_frame_events(actor, data::WALL_KICK_EVENTS)?;
                    }
                    3 => {
                        this.play_actor_sound(24, actor)?;
                    }
                    4 => {
                        this.play_actor_voice(actor, 17)?;
                    }
                    5 => {
                        this.shake_camera(-1, 1, 0, actor + 600)?;
                    }
                    6 => {
                        this.play_footstep(actor, 7)?;
                        return Ok(());
                    }
                    7 => {
                        this.dusty_joint_effect(actor, 3)?;
                    }
                    8 | 9 => {
                        this.vibrate(6, this.ram.read::<u8>(actor + 915)? as i32, 1, 100, 30)?;
                        if resume == 9 {
                            this.record_noise(actor + 272, 4.0E+6)?;
                        }
                    }
                    10 => {
                        if (this.try_air_stealth_attack(actor)? != 0)
                            || (this.try_wall_kick(actor)? != 0)
                        {
                            return Ok(());
                        }
                    }
                    11 => {
                        this.shake_camera(-1, 1, 0, actor + 272)?;
                    }
                    12 => {
                        this.set_model_effect(actor + 160, 0, 0)?;
                    }
                    13 => {
                        this.play_actor_sound(1010, actor)?;
                    }
                    14 => {
                        success = u32::from(this.try_air_stealth_attack(actor)? != 0);
                    }
                    15 | 17 => {
                        success = this.try_jump_attack(actor)? as u32;
                    }
                    16 => {
                        success =
                            (this.try_wall_cling(actor, 1, this.ram.read::<f32>(actor + 1784)?)?)
                                as u32;
                    }
                    _ => {
                        return Err(this.failure(text::INVALID_AIRBORNE_ACTION, resume));
                    }
                }
            }
        })
    }

    pub(super) fn enemy_running_jump(&mut self, actor: u32) -> Result<()> {
        self.run(actor, op::EnemyRun)?;
        Ok(())
    }

    pub(super) fn setup_air(&mut self) -> Result<()> {
        self.put(
            data::SCRIPTS,
            [
                data::WALL_KICK_EVENTS,
                data::LANDING_EVENTS,
                data::LONG_FALL_EVENTS,
                data::STRIKES,
                data::STRIKES + 156,
                data::STRIKES + 312,
                data::STRIKES + 468,
                data::JUMPS,
                data::JUMPS + 36,
                data::JUMPS + 72,
                data::JUMPS + 108,
                data::JUMPS + 144,
                data::JUMPS + 180,
                data::WALL_JUMP_EVENTS,
                data::WALLS,
                data::WALLS + 96,
                data::WALLS + 192,
                data::LEDGE_GRAB_EVENTS,
                data::LEDGE_CLIMB_EVENTS,
                data::GRAPPLE_EVENTS,
            ],
        )?;
        Ok(())
    }
}
