use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn victim(&mut self, actor: u32, direction: u32) -> Result<()> {
        let clip: u32 = self.request(
            op::VictimClip,
            [actor, direction, data::STEALTH_SCRIPTS, 8640],
        )?;
        if clip != 0 {
            self.play_shared_animation(actor, clip as i32, 0)?;
        }
        self.step_stealth_victim(actor)?;
        Ok(())
    }

    pub(super) fn step_stealth_victim(&mut self, actor: u32) -> Result<()> {
        if self.request(
            op::StepVictim,
            [
                actor,
                self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                0,
                0,
            ],
        )? != 0
        {
            self.clear_attachment_highlight(self.ram.read::<u32>(actor + 876)?)?;
        }
        self.play_frame_events(actor, self.ram.read::<u32>(actor + 1216)?)?;
        Ok(())
    }

    pub(super) fn attack(&mut self, actor: u32, direction: u32) -> Result<()> {
        match self.request(
            op::StealthEntry,
            [actor, direction, data::STEALTH_SCRIPTS, call::IDLE_ACTOR],
        )? {
            1 => {
                self.create_stealth_needle(actor, 5)?;
                self.blend_model_channel(actor + 160, 2, 4, 10.)?;
            }
            2 => {
                self.play_frame_events(actor, self.ram.read::<u32>(actor + 1216)?)?;
            }
            _ => {}
        }
        if direction == 4 {
            self.step_air_stealth(actor)?;
        } else {
            self.step_ground_stealth(actor)?;
        }
        Ok(())
    }

    pub(super) fn follow(&mut self, actor: u32, service: u32) -> Result<()> {
        self.with_frame(48, |this, frame_base| {
            let world = frame_base;
            this.put(
                world,
                [
                    data::MODEL_RESOURCES,
                    data::MODEL_FILES,
                    data::PROJECTION,
                    data::MISSION_STATS,
                    call::IDLE_ACTOR,
                    call::FINISH_SKIPPED_STEALTH,
                    data::STEALTH_SCRIPTS,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                    this.ram.read::<u32>(data::SPRITE_BUFFER)? + 1632 + 24,
                ],
            )?;
            let mut resume: u32 = 0;
            loop {
                resume = this.request(service, [actor, world, resume, 0])?;
                match resume {
                    0 => {
                        return Ok(());
                    }
                    1 => {
                        this.splash_actor_effect(actor, 2)?;
                        this.play_footstep(actor, 7)?;
                    }
                    2 => {
                        this.play_frame_events(actor, this.ram.read::<u32>(actor + 1216)?)?;
                    }
                    3 => {
                        this.play_frame_events(actor, data::LANDING_EVENTS)?;
                    }
                    4 => {
                        this.create_stealth_needle(actor, 5)?;
                    }
                    5 => {
                        this.draw_screen_quad(0xffffff, 0x40808080, 1, 1)?;
                        return Ok(());
                    }
                    _ => {
                        if (resume < data::STEALTH_SCRIPTS)
                            || ((resume.wrapping_sub(data::STEALTH_SCRIPTS)) >= 8640)
                        {
                            return Err(this.failure(text::INVALID_STEALTH_EVENT_LIST, resume));
                        }
                        this.play_frame_events(actor, resume)?;
                        return Ok(());
                    }
                }
            }
        })
    }

    pub(super) fn step_ground_stealth(&mut self, actor: u32) -> Result<()> {
        self.follow(actor, op::GroundStealth)?;
        Ok(())
    }

    pub(super) fn step_air_stealth(&mut self, actor: u32) -> Result<()> {
        self.follow(actor, op::AirStealth)?;
        Ok(())
    }

    pub(super) fn init_conditions(&mut self, object_ptr: u32) -> Result<()> {
        self.put(
            object_ptr,
            self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
        )?;
        self.put(
            object_ptr + 4,
            self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
        )?;
        self.put(object_ptr + 8, self.ram.read::<u32>(data::PLAYER_ACTORS)?)?;
        self.put(
            object_ptr + 12,
            self.ram.read::<u16>(data::STAGE_ACTORS + 666)? as u32,
        )?;
        self.put(
            object_ptr + 16,
            self.ram.read::<u32>(data::SPRITE_BUFFER)? + 1632 + 24,
        )?;
        Ok(())
    }

    pub(super) fn stealth_init_players(&mut self, object_ptr: u32) -> Result<()> {
        self.put(
            object_ptr,
            [
                self.ram.read::<u32>(data::PLAYER_ACTORS)?,
                self.ram.read::<u32>(data::PLAYER_ACTORS + 4)?,
            ],
        )?;
        self.put(object_ptr + 8, data::HEALTH_BEFORE_CHANGE)?;
        self.put(object_ptr + 12, data::HEALTH_AFTER_CHANGE)?;
        Ok(())
    }

    pub(super) fn try_stealth_attack(
        &mut self,
        actor: u32,
        targets: u32,
        count: i32,
    ) -> Result<u32> {
        self.with_frame(48, |this, frame_base| {
            let setup = frame_base;
            this.init_stealth_frame(setup)?;
            let victim: u32 =
                this.request(op::SelectVictim, [actor, targets, count as u32, setup])?;
            if (victim != 0) && (this.try_joint_kill(actor, victim)? == 0) {
                this.request(op::SoloStealth, [actor, victim, setup, 0])?;
            }
            Ok(victim)
        })
    }

    pub(super) fn init_stealth_frame(&mut self, object_ptr: u32) -> Result<()> {
        self.init_conditions(object_ptr)?;
        self.put(object_ptr + 20, data::PLAYER_STATUS)?;
        self.put(object_ptr + 24, data::TIMER_FLAGS)?;
        self.put(object_ptr + 28, call::UPDATE_STEALTH_EFFECT)?;
        self.put(object_ptr + 32, 0u32)?;
        self.put(object_ptr + 36, 0u32)?;
        Ok(())
    }

    pub(super) fn heal_attacker(&mut self, actor: u32, amount: f32) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let players = frame_base;
            this.stealth_init_players(players)?;
            this.request(op::HealAttacker, [actor, amount.to_bits(), players, 0])?;
            Ok(())
        })
    }

    pub(super) fn destroy_on_stage_end(&mut self, task: u32) -> Result<()> {
        if (self.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) != 0 {
            self.destroy_task(task)?;
        }
        Ok(())
    }

    pub(super) fn update_stealth_effect(&mut self, task: u32) -> Result<()> {
        self.with_frame(48, |this, frame_base| {
            let world = frame_base;
            this.put(
                world,
                [
                    this.ram.read::<u32>(data::PLAYER_ACTORS)?,
                    this.ram.read::<u32>(data::PLAYER_ACTORS + 4)?,
                ],
            )?;
            this.put(
                world + 8,
                [data::HEALTH_BEFORE_CHANGE, data::HEALTH_AFTER_CHANGE],
            )?;
            this.put(
                world + 16,
                [
                    data::MODEL_RESOURCES,
                    data::MODEL_FILES,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
                    this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1,
                    data::SCREEN_EFFECTS,
                    data::FRAME_BLEND,
                    data::TIMER_FLAGS,
                    call::DESTROY_ON_STAGE_END,
                ],
            )?;
            let effect: u32 = task;
            let mut resume: u32 = 0;
            loop {
                resume = this.request(op::StealthEffect, [effect, world, resume, 0])?;
                match resume {
                    0 => {
                        return Ok(());
                    }
                    1 => {
                        this.set_environment(this.ram.read::<i16>(data::CURRENT_STAGE)? as i32)?;
                    }
                    2 => {
                        this.add_stealth_gauge(
                            this.ram.read::<i16>(effect + 50)?,
                            (this
                                .ram
                                .read::<u8>(this.ram.read::<u32>(effect + 32)? + 915)?)
                                as i16,
                        )?;
                    }
                    3 => {
                        this.draw_screen_quad(0xffffff, 0x40808080, 1, 1)?;
                        return Ok(());
                    }
                    _ => {
                        return Err(this.failure(text::INVALID_STEALTH_EFFECT, resume));
                    }
                }
            }
        })
    }
}
