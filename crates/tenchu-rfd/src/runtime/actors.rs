use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn is_player_actor(&mut self, actor: u32) -> Result<i32> {
        Ok(i32::from(crate::arena::is_player(
            self.ram.read::<u8>(actor + 915)?,
        )))
    }

    pub(super) fn request_actor_action(&mut self, actor: u32, flags: i16) -> Result<()> {
        if actor != 0 {
            self.put(
                actor + 760,
                self.ram.read::<u16>(actor + 760)? | ((flags as i32) as u16),
            )?;
        }
        Ok(())
    }

    pub(super) fn actor_state(&mut self, actor: u32) -> Result<u32> {
        self.ram.read::<u32>(actor + 800)
    }

    pub(super) fn stage9_phase(&mut self) -> Result<i32> {
        Ok(
            if ((self.ram.read::<u16>(data::MISSION_STATS + 16)? as i32) == 0)
                && ((self.ram.read::<i16>(data::CURRENT_STAGE)? as i32) == 9)
            {
                self.ram.read::<i8>(data::STAGE_EVENT_INDEX)? as i32
            } else {
                0
            },
        )
    }

    pub(super) fn in_stage9_final_phase(&mut self, actor: u32) -> Result<i32> {
        Ok(i32::from(
            (self.is_player_actor(actor)? != 0) && (self.stage9_phase()? == 4),
        ))
    }

    pub(super) fn actor_effect(&mut self, actor: u32) -> Result<u8> {
        Ok(((self.ram.read::<u8>(actor + 1366)? as i32) & 3) as u8)
    }

    pub(super) fn actor_effect_level(&mut self, actor: u32) -> Result<i32> {
        Ok((self.request(
            op::ActorLevel,
            [
                self.ram.read::<u32>(actor + 800)?,
                self.ram.read::<u8>(actor + 914)? as u32,
                0,
                0,
            ],
        )?) as i32)
    }

    pub(super) fn update_actor_timers(&mut self, a: u32) -> Result<i32> {
        self.with_frame(32, |this, frame_base| {
            let player: i32 = this.ram.read::<u8>(a + 915)? as i32;
            let t = frame_base;
            this.put(t, this.ram.read::<u32>(a + 800)?)?;
            this.put(t + 4, this.ram.read::<f32>(a + 72)?)?;
            this.put(
                t + 8,
                [
                    this.ram.read::<i16>(a + 900)?,
                    this.ram.read::<i16>(a + 902)?,
                    this.ram.read::<i16>(a + 904)?,
                    this.ram.read::<i16>(a + 906)?,
                    this.ram.read::<i16>(a + 908)?,
                    this.ram.read::<i16>(a + 1242)?,
                    this.ram.read::<i16>(a + 1370)?,
                    this.ram.read::<i16>(a + 1410)?,
                    this.ram.read::<i16>(a + 1412)?,
                ],
            )?;
            this.put(
                t + 26,
                (if crate::arena::is_player(player as u8) {
                    (this
                        .ram
                        .read::<u16>(data::PLAYER_STATUS + (player as u32) * 2)?)
                        as i32
                } else {
                    0
                }) as u16,
            )?;
            this.put(
                t + 28,
                [
                    this.ram.read::<u8>(a + 914)?,
                    this.ram.read::<u8>(a + 1366)?,
                ],
            )?;
            this.put(t + 30, 0u16)?;
            let actions: u32 = this.request(
                op::ActorTimers,
                [t, this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000, 0, 0],
            )?;
            if crate::arena::is_player(player as u8) {
                this.put(
                    data::PLAYER_STATUS + (player as u32) * 2,
                    this.ram.read::<u16>(t + 26)?,
                )?;
            }
            this.put(a + 900, this.ram.read::<i16>(t + 8)?)?;
            this.put(a + 1366, this.ram.read::<u8>(t + 29)?)?;
            if (actions & 1) != 0 {
                this.put(a + 920, 0u32)?;
            }
            this.put(a + 902, this.ram.read::<i16>(t + 10)?)?;
            this.put(a + 904, this.ram.read::<i16>(t + 12)?)?;
            if (actions & 2) != 0 {
                this.put(this.ram.read::<u32>(a + 1236)? + 1260, 0i16)?;
            }
            this.put(a + 1242, this.ram.read::<i16>(t + 18)?)?;
            if (actions & 4) != 0 {
                this.spawn_change_effect(a + 272, this.ram.read::<u16>(t + 30)? as i32)?;
                this.put(a + 236, this.ram.read::<u32>(a + 236)? | 4096)?;
            }
            if (actions & 8) != 0 {
                this.set_actor_appearance(
                    a + 160,
                    (this.ram.read::<u8>(this.ram.read::<u32>(a + 816)? + 1)?) as i32,
                )?;
            }
            if (actions & 16) != 0 {
                this.put(a + 236, this.ram.read::<u32>(a + 236)? & (!0x20000u32))?;
                this.spawn_change_effect(a + 272, this.ram.read::<u16>(t + 30)? as i32)?;
            }
            if (actions & 32) != 0 {
                this.put(a + 236, this.ram.read::<u32>(a + 236)? | 0x20000)?;
            }
            this.put(a + 906, this.ram.read::<i16>(t + 14)?)?;
            this.put(a + 908, this.ram.read::<i16>(t + 16)?)?;
            this.put(a + 914, this.ram.read::<u8>(t + 28)?)?;
            this.put(a + 1370, this.ram.read::<i16>(t + 20)?)?;
            this.put(a + 1410, this.ram.read::<i16>(t + 22)?)?;
            this.put(a + 1412, this.ram.read::<i16>(t + 24)?)?;
            Ok(0)
        })
    }

    pub(super) fn clear_actor_effect(&mut self, actor: u32) -> Result<()> {
        self.request(op::ActorClear, [actor, data::PLAYER_STATUS, 0, 0])?;
        Ok(())
    }

    pub(super) fn event_eligibility(&mut self, actor: u32) -> Result<i32> {
        Ok((if actor != 0 {
            self.request(op::ActorEligibility, [actor, 0, 0, 0])?
        } else {
            0
        }) as i32)
    }

    pub(super) fn begin_actor_event(&mut self, actor: u32) -> Result<i32> {
        if self.event_eligibility(actor)? != 1 {
            return Ok(0);
        }
        self.put(actor + 796, self.ram.read::<u32>(actor + 796)? | 0x2000)?;
        self.clear_actor_effect(actor)?;
        self.put(
            data::CONTROL_LOCKS,
            self.ram.read::<u32>(data::CONTROL_LOCKS)? | 9,
        )?;
        Ok(1)
    }

    pub(super) fn defeat_state(&mut self, actor: u32) -> Result<i32> {
        Ok(self.request(op::ActorDefeat, [actor, data::DEFEAT_SOURCE, 0, 0])? as i32)
    }

    pub(super) fn begin_area_transition(
        &mut self,
        frames: i32,
        index: u16,
        flags: u16,
    ) -> Result<i32> {
        if (self.ram.read::<u32>(data::PLAYER_ACTORS)? == 0)
            || (self.request(
                op::ActorAreaTransition,
                [
                    self.ram.read::<u32>(data::PLAYER_ACTORS)?,
                    self.ram.read::<u32>(data::MISSION_FLAGS)?,
                    0,
                    0,
                ],
            )? == 0)
        {
            return Ok(0);
        }
        self.start_fade(frames, 0)?;
        self.put(
            data::MISSION_FLAGS,
            self.ram.read::<u32>(data::MISSION_FLAGS)? | 32768,
        )?;
        self.put(data::AREA_FADE_FRAMES, frames as u16)?;
        self.put(
            data::STAGE_EVENT_FLAGS,
            self.ram.read::<u16>(data::STAGE_EVENT_FLAGS)? | ((flags as i32) as u16),
        )?;
        self.put(data::AREA_CHANGE_INDEX, index)?;
        self.set_player_control_lock(1)?;
        self.put(
            data::TIMER_FLAGS,
            self.ram.read::<u32>(data::TIMER_FLAGS)? | 1,
        )?;
        self.put(
            data::GAME_FLAGS,
            self.ram.read::<u32>(data::GAME_FLAGS)? | 0x1000000,
        )?;
        Ok(1)
    }

    pub(super) fn stage2_defeat_pending(&mut self) -> Result<i32> {
        Ok(self.request(op::StageDefeatPending, [data::STAGE_ACTORS, 0, 0, 0])? as i32)
    }

    pub(super) fn step_cord(&mut self, data: u32, update: bool) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let frame = frame_base;
            this.init_effect_frame(frame)?;
            this.request(
                op::StepCord,
                [
                    data,
                    frame,
                    if update { call::REDRAW_CORD } else { 0 },
                    this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1,
                ],
            )?;
            Ok(())
        })
    }

    pub(super) fn init_puppets(&mut self) -> Result<u32> {
        let value1 = self.request(op::StartPuppets, [call::UPDATE_PUPPETS, 0, 0, 0])?;
        self.put(data::PUPPET_MANAGER, value1)?;
        self.ram.read::<u32>(data::PUPPET_MANAGER)
    }

    pub(super) fn apply_timed_effect(
        &mut self,
        actor: u32,
        duration: i16,
        delay: i16,
        flags: u8,
        source: u32,
    ) -> Result<()> {
        self.with_frame(32, |this, frame_base| {
            let setup = frame_base;
            this.put(
                setup,
                [
                    call::UPDATE_PUPPET,
                    call::DRAW_PUPPET,
                    this.ram.read::<u32>(data::PUPPET_MANAGER)?,
                    source,
                ],
            )?;
            this.put(setup + 16, [duration as i32, delay as i32])?;
            this.put(
                setup + 24,
                [
                    flags as u32,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                ],
            )?;
            this.request(op::ApplyTimedEffect, [actor, setup, 0, 0])?;
            Ok(())
        })
    }

    pub(super) fn create_puppet(&mut self, model: u32, health: u32, duration: i16) -> Result<u32> {
        self.with_frame(16, |this, frame_base| {
            let callbacks = frame_base;
            this.put(callbacks, [call::UPDATE_PUPPET, call::DRAW_PUPPET])?;
            this.request(op::StartPuppet, [model, health, duration as u32, callbacks])
        })
    }

    pub(super) fn create_handle(&mut self, point: u32) -> Result<u32> {
        self.request(
            op::StartPuppetHandle,
            [point, call::UPDATE_HANDLE, call::DRAW_HANDLE, 0],
        )
    }

    pub(super) fn puppet(&mut self, service: u32, data: u32, update: bool) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let frame = frame_base;
            this.init_effect_frame(frame)?;
            this.request(
                service,
                [
                    data,
                    frame,
                    u32::from(update),
                    this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1,
                ],
            )?;
            Ok(())
        })
    }
}
