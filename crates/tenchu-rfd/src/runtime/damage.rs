use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn init_damage_scene(&mut self, object_ptr: u32) -> Result<()> {
        self.init_native_gauge(object_ptr)?;
        self.put(
            object_ptr + 60,
            [
                self.ram.read::<u32>(data::PLAYER_ACTORS)?,
                self.ram.read::<u32>(data::PLAYER_ACTORS + 4)?,
            ],
        )?;
        self.put(object_ptr + 68, data::HEALTH_BEFORE_CHANGE)?;
        self.put(object_ptr + 72, data::HEALTH_AFTER_CHANGE)?;
        self.put(object_ptr + 76, data::PLAYER_STATUS)?;
        self.put(object_ptr + 80, data::AUTO_REVIVE)?;
        self.put(object_ptr + 84, data::ACTIVE_CLOTH)?;
        self.put(
            object_ptr + 88,
            self.ram.read::<i8>(data::GAME_SAVE + 28)? as i32,
        )?;
        self.put(
            object_ptr + 92,
            self.ram.read::<u16>(data::STAGE_ACTORS + 666)? as i32,
        )?;
        self.put(object_ptr + 96, 0u32)?;
        Ok(())
    }

    pub(super) fn check_actor_damage(&mut self, actor: u32) -> Result<i32> {
        self.with_frame(224, |this, frame_base| {
            let scene = frame_base;
            this.init_damage_scene(scene)?;
            this.init_native_health_queue(scene + 100)?;
            this.put(
                scene + 144,
                [
                    call::IDLE_ACTOR,
                    call::STEP_HIT_RECOIL,
                    this.ram.read::<u32>(data::SPRITE_BUFFER)? + 1632 + 24,
                ],
            )?;
            this.put(
                scene + 156,
                [
                    call::STAND_BY_ACTION,
                    data::ACTIVE_SKILLS,
                    this.ram.read::<u32>(data::INPUT_CODES)?,
                ],
            )?;
            let value1 = this.is_player_actor(actor)? as u32;
            this.put(
                scene + 168,
                [
                    value1,
                    this.ram.read::<u32>(actor + 144)?,
                    data::STAGE_ACTORS + 716,
                    data::STAGE_ACTORS + 718,
                    this.ram.read::<u32>(data::MISSION_FLAGS)?,
                ],
            )?;
            let value2 = this.in_stage9_final_phase(actor)? as u32;
            this.put(scene + 188, [value2, call::RETURN_HOOK])?;
            this.zero_memory(scene + 196, 4)?;
            this.zero_memory(scene + 200, 4)?;
            let mut event: u32 = 0;
            loop {
                event = this.request(op::DispatchDamage, [actor, scene, event, 0])?;
                'switch: {
                    match event {
                        0 | 2 => {
                            return Ok(event as i32);
                        }
                        3 => {
                            this.callback(
                                this.ram.read::<u32>(
                                    this.ram
                                        .read::<u32>(this.ram.read::<u32>(actor + 816)? + 24)?
                                        + 28,
                                )?,
                                actor,
                            )?;
                        }
                        4 => {
                            this.play_actor_sound(27, this.ram.read::<u32>(scene + 196)?)?;
                        }
                        5 => {
                            this.create_guard_cancel(
                                this.ram.read::<u32>(scene + 196)?,
                                this.ram.read::<u32>(scene + 200)?,
                                6,
                                0,
                            )?;
                        }
                        6 => {
                            this.play_hit_effects(actor, this.ram.read::<u32>(scene + 172)?, 1)?;
                            this.update_attacker_effect(actor, this.ram.read::<u32>(scene + 172)?)?;
                        }
                        7 => {
                            let handle = frame_base + 208;

                            this.create_puppet(
                                actor + 160,
                                actor + 72,
                                this.ram.read::<u32>(scene + 200)? as i16,
                            )?;
                            this.joint_position(
                                handle,
                                this.ram.read::<u32>(scene + 172)? + 160,
                                19,
                            )?;
                            this.create_handle(handle)?;
                            break 'switch;
                        }
                        8 => {
                            this.start_paired_scene(this.ram.read::<u32>(scene + 196)?, actor)?;
                            return Ok(2);
                        }
                        9 => {
                            this.start_timed_flash(2, 6)?;
                        }
                        10 => {
                            this.start_breath_hit_effect(
                                actor + 160,
                                this.ram.read::<u32>(scene + 200)? as i16,
                            )?;
                            return Ok(2);
                        }
                        11 => {
                            this.apply_timed_effect(
                                actor,
                                20,
                                0,
                                2,
                                this.ram.read::<u32>(scene + 196)?,
                            )?;
                        }
                        _ => {
                            return Err(this.failure(text::RFD_DAMAGE_EVENT, event));
                        }
                    }
                }
            }
        })
    }
}
