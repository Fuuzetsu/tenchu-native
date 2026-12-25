use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn follow_civilian_route(&mut self, actor: u32) -> Result<u32> {
        if (self.ram.read::<u32>(data::PLAYER_ACTORS)? == 0)
            && (self.ram.read::<u32>(data::PLAYER_ACTORS + 4)? == 0)
        {
            return Ok(0);
        }
        self.request(
            op::EscortRoute,
            [actor, data::MODEL_RESOURCES, data::MODEL_FILES, 0],
        )
    }

    pub(super) fn objective(&mut self, event: u32, guest: bool) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let draw: u32 = this.ram.read::<u32>(event + 4)?;
            let context = frame_base;
            this.put(
                context,
                [
                    this.ram.read::<u32>(data::PLAYER_ACTORS)?,
                    this.ram.read::<u32>(data::PLAYER_ACTORS + 4)?,
                    data::STAGE_ACTORS,
                    data::MISSION_STATS,
                    data::CONTROL_LOCKS,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                ],
            )?;
            let value1 = this.online_session_active()? as u32;
            this.put(
                context + 24,
                [
                    value1,
                    0,
                    u32::from(guest),
                    data::MISSION_FLAGS,
                    data::HEALTH_BEFORE_CHANGE,
                    data::HEALTH_AFTER_CHANGE,
                ],
            )?;
            let value2 = u32::from(
                ((this.ram.read::<i16>(event + 68)? as i32) == 9) && (this.fade_complete()? != 0),
            );
            this.put(context + 48, value2)?;
            let mut resume: u32 = 0;
            loop {
                let mut action: u32 =
                    this.request(op::CoopObjective, [event, 0, context, resume])?;
                let round: u32 = (action >> 8) & 255;
                let duration: u32 = action >> 16;
                action &= 255;
                match action {
                    1 => {
                        this.start_mission_intro(event + 60)?;
                        return Ok(());
                    }
                    2 => {
                        this.start_mission_verdict(event + 60, 1)?;
                        return Ok(());
                    }
                    3 => {
                        this.start_mission_verdict(event + 60, -1)?;
                        return Ok(());
                    }
                    4 => {
                        this.start_time_up(event + 60)?;
                        return Ok(());
                    }
                    7 => {
                        this.start_time_up(event + 60)?;
                        return Ok(());
                    }
                    8 | 9 => {
                        this.start_mission_verdict(event + 60, if action == 8 { 1 } else { -1 })?;
                        return Ok(());
                    }
                    10 | 11 => {
                        this.start_mission_verdict(event + 60, if action == 10 { 1 } else { -1 })?;
                        return Ok(());
                    }
                    12 | 13 => {
                        this.callback(draw, event)?;
                        resume = 1;
                    }
                    15 => {
                        let row = if this.host.tools.waves.is_some() {
                            0
                        } else {
                            round
                        };
                        this.position_player_pair(row as i32)?;
                        resume = 1;
                    }
                    16 => {
                        if this.host.tools.waves.is_some() {
                            // All requested profiles were loaded with the stage.
                            this.put(event + 60, 1i32)?;
                            resume = 1;
                            continue;
                        }
                        this.start_stage21_pair(round as i32, event + 60)?;
                        this.change_game_mode(5)?;
                        return Ok(());
                    }
                    17 | 18 => {
                        if let Some(active) = &mut this.host.tools.waves {
                            let count = active.begin(round as usize)?;
                            for index in 0..count {
                                if this.spawn_placed_enemy(index as i32)? == 0 {
                                    return Err("No free slots for the next RFD wave".into());
                                }
                            }
                        } else {
                            this.spawn_placed_enemy((round.wrapping_mul(2)) as i32)?;
                            this.spawn_placed_enemy(
                                ((round.wrapping_mul(2)).wrapping_add(1)) as i32,
                            )?;
                        }
                        this.start_fade(duration as i32, 1)?;
                        if action == 17 {
                            this.start_mission_intro(event + 60)?;
                        }
                        this.change_game_mode(3)?;
                        return Ok(());
                    }
                    19 => {
                        this.start_round_intro(event + 60, round as i32)?;
                        return Ok(());
                    }
                    21 => {
                        this.start_fade(duration as i32, 0)?;
                        resume = 1;
                    }
                    22 | 23 => {
                        this.start_mission_verdict(event + 60, 1)?;
                        this.put(event + 60, 0i32)?;
                        return Ok(());
                    }
                    _ => {
                        return Ok(());
                    }
                }
            }
        })
    }

    pub(super) fn objectives_display(&mut self, data: u32, stage: u32) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let config = frame_base;
            this.put(config, this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000)?;
            let value1 = this.is_session_connected()? as u32;
            this.put(
                config + 4,
                [
                    value1,
                    u32::from((this.ram.read::<u16>(data::GAME_LANGUAGE)? as i32) == 0),
                    data::DEBUG_TEXT,
                ],
            )?;
            this.request(op::ObjectiveDisplay, [data, stage, config, 0])?;
            Ok(())
        })
    }

    pub(super) fn draw_stage7_timer(&mut self, data: u32) -> Result<()> {
        if (self.ram.read::<u32>(data::MISSION_FLAGS)? & 2) == 0 {
            self.objectives_display(data, 7)?;
        }
        Ok(())
    }

    pub(super) fn init_mission_context(&mut self, object_ptr: u32) -> Result<()> {
        self.put(object_ptr, self.ram.read::<u32>(data::PLAYER_ACTORS)?)?;
        self.put(object_ptr + 4, data::STAGE_ACTORS)?;
        self.put(object_ptr + 8, data::MISSION_FLAGS)?;
        self.put(object_ptr + 12, data::STAGE_EVENT_FLAGS)?;
        self.put(
            object_ptr + 16,
            self.ram.read::<u16>(data::EVENT_REQUESTS)? as u32,
        )?;
        self.put(object_ptr + 20, call::UPDATE_EVENT_PLAYER)?;
        self.put(object_ptr + 24, self.ram.read::<u32>(data::ITEM_MANAGER)?)?;
        self.put(object_ptr + 28, data::CONTROL_LOCKS)?;
        self.put(object_ptr + 32, data::MISSION_STATS)?;
        let value1 = self.get_timer(2)? as u32;
        self.put(object_ptr + 36, value1)?;
        let value2 = self.get_game_mode()? as u32;
        self.put(object_ptr + 40, value2)?;
        self.put(
            object_ptr + 44,
            self.ram.read::<u32>(data::TIME_LIMIT_FLAGS)?,
        )?;
        self.put(
            object_ptr + 48,
            self.ram.read::<i8>(data::GAME_SAVE + 28)? as i32,
        )?;
        self.put(
            object_ptr + 52,
            self.ram.read::<i8>(data::STAGE_EVENT_INDEX)? as i32,
        )?;
        self.put(object_ptr + 56, self.ram.read::<i8>(data::PROGRESS)? as i32)?;
        self.put(
            object_ptr + 60,
            self.ram.read::<i16>(data::ENEMY_LAYOUT)? as i32,
        )?;
        self.put(object_ptr + 64, self.ram.read::<u32>(data::RENDER_FRAME)?)?;
        self.put(object_ptr + 68, data::AREA_FADE_FRAMES)?;
        self.put(object_ptr + 72, data::MODEL_RESOURCES)?;
        self.put(object_ptr + 76, data::MODEL_FILES)?;
        self.put(object_ptr + 80, 0u32)?;
        self.put(object_ptr + 84, 0u32)?;
        self.put(object_ptr + 88, self.ram.read::<u32>(data::PLAYER_CAMERAS)?)?;
        self.put(object_ptr + 92, data::STAGE_EVENT_INDEX)?;
        self.put(
            object_ptr + 96,
            [
                self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                1,
                u32::from((self.ram.read::<u16>(data::GAME_LANGUAGE)? as i32) == 0),
                data::DEBUG_TEXT,
            ],
        )?;
        Ok(())
    }

    pub(super) fn update_wave_light(&mut self, data: u32) -> Result<()> {
        let glow: u32 = data;
        let mode: u32 = (self.ram.read::<u32>(data::STAGE_SIGNALS)? & 1)
            | ((if (self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000) != 0 {
                2
            } else {
                0
            }) as u32);
        if (self.request(
            op::WaveLight,
            [
                self.ram.read::<u32>(glow + 32)?,
                glow + 36,
                self.ram.read::<u32>(glow + 40)?,
                mode,
            ],
        )?) != 0
        {
            self.destroy_task(glow)?;
        }
        Ok(())
    }

    pub(super) fn watch(&mut self, event: u32, actor: u32) -> Result<()> {
        let glow: u32 = self.create_task(call::UPDATE_WAVE_LIGHT, 9100, 44, text::ST05_PE)?;
        self.put(glow + 32, actor)?;
        self.put(glow + 36, 0i16)?;
        self.put(glow + 40, event + 74)?;
        Ok(())
    }

    pub(super) fn solo(&mut self, event: u32) -> Result<()> {
        self.with_frame(144, |this, frame_base| {
            let spawn = frame_base;

            let context = frame_base + 24;
            this.init_mission_context(context)?;
            this.put(context + 84, spawn)?;
            loop {
                match this.request(op::SoloClear, [event, context, 0, 0])? {
                    1 => {
                        this.start_time_up(event + 60)?;
                        return Ok(());
                    }
                    2 => {
                        this.detach_actor(this.ram.read::<u32>(event + 40)?)?;
                        return Ok(());
                    }
                    3 => {
                        this.unregister_actor(this.ram.read::<u32>(event + 44)?)?;
                    }
                    4 => {
                        this.restore_stage_music()?;
                        return Ok(());
                    }
                    5 => {
                        let mut i: i32 = 14;
                        while i < 30 {
                            this.spawn_placed_enemy(i)?;
                            i += 1;
                        }
                        return Ok(());
                    }
                    6 => {
                        if this.begin_actor_event(this.ram.read::<u32>(data::PLAYER_ACTORS)?)? == 0
                        {
                            return Ok(());
                        }
                        this.put(context + 80, 1u32)?;
                    }
                    7 => {
                        this.revive_enemy(this.ram.read::<u32>(event + 40)?)?;
                        this.put(context + 80, 2u32)?;
                    }
                    8 => {
                        this.watch(event, this.ram.read::<u32>(data::STAGE_ACTORS + 20)?)?;
                        this.watch(event, this.ram.read::<u32>(data::STAGE_ACTORS + 24)?)?;
                        return Ok(());
                    }
                    9 => {
                        this.spawn_enemy(this.ram.read::<i32>(spawn)?, 62, 0., spawn + 4)?;
                        this.put(context + 80, 3u32)?;
                    }
                    10 => {
                        this.watch(event, this.ram.read::<u32>(event + 44)?)?;
                        this.create_dark_spout(this.ram.read::<u32>(event + 44)? + 32)?;
                        return Ok(());
                    }
                    11 => {
                        this.start_stage_lesson(
                            event + 60,
                            this.ram.read::<i8>(data::STAGE_EVENT_INDEX)? as i16,
                        )?;
                        return Ok(());
                    }
                    _ => {
                        return Ok(());
                    }
                }
            }
        })
    }

    pub(super) fn draw_versus_timer(&mut self, data: u32) -> Result<()> {
        if (self.ram.read::<i16>(data::VERSUS_TIME_CHOICE)? as i32) != 3 {
            self.objectives_display(data, 10)?;
        }
        Ok(())
    }

    pub(super) fn clear_versus(&mut self, event: u32) -> Result<()> {
        self.with_frame(48, |this, frame_base| {
            let context = frame_base;
            this.put(
                context,
                [
                    this.ram.read::<u32>(data::PLAYER_ACTORS)?,
                    this.ram.read::<u32>(data::PLAYER_ACTORS + 4)?,
                    data::CONTROL_LOCKS,
                    data::VERSUS_RECORD + 13,
                    this.ram.read::<i16>(data::VERSUS_TIME_CHOICE)? as u32,
                ],
            )?;
            let value1 = this.online_session_active()? as u32;
            this.put(
                context + 20,
                [
                    value1,
                    0,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                ],
            )?;
            let value2 = this.is_session_connected()? as u32;
            this.put(
                context + 32,
                [
                    value2,
                    u32::from((this.ram.read::<u16>(data::GAME_LANGUAGE)? as i32) == 0),
                    data::DEBUG_TEXT,
                ],
            )?;
            match this.request(op::VersusClear, [event, context, 0, 0])? {
                1 => {
                    this.start_versus_intro(event + 60)?;
                }
                2 => {
                    this.start_time_up(event + 60)?;
                }
                3 => {
                    this.start_versus_verdict(event + 60)?;
                }
                5 => {
                    this.start_versus_results(event + 60)?;
                }
                6 => {
                    this.start_versus_results(event + 60)?;
                }
                _ => {}
            }
            Ok(())
        })
    }

    pub(super) fn enable_clear_event(&mut self) -> Result<()> {
        if self.ram.read::<u32>(data::CLEAR_EVENT)? != 0 {
            self.put(self.ram.read::<u32>(data::CLEAR_EVENT)? + 72, 1i16)?;
        }
        Ok(())
    }

    pub(super) fn disable_clear_event(&mut self) -> Result<()> {
        if self.ram.read::<u32>(data::CLEAR_EVENT)? != 0 {
            self.put(self.ram.read::<u32>(data::CLEAR_EVENT)? + 72, 0i16)?;
        }
        Ok(())
    }

    pub(super) fn set_clear_event_finished(&mut self, finished: i32) -> Result<()> {
        self.put(data::CLEAR_EVENT_FINISHED, finished)?;
        Ok(())
    }

    pub(super) fn update_clear_event(&mut self, data: u32) -> Result<()> {
        let event: u32 = data;
        if self.ram.read::<i32>(data::CLEAR_EVENT_FINISHED)? != 0 {
            self.request(
                op::EndObjective,
                [
                    event,
                    self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
                    data::CONTROL_LOCKS,
                    0,
                ],
            )?;
            self.put(data::CLEAR_EVENT, 0u32)?;
        } else {
            if self.ram.read::<u32>(event + 32)? != 0 {
                self.callback(self.ram.read::<u32>(event + 32)?, event)?;
            }
        }
        Ok(())
    }

    pub(super) fn create_clear_event(&mut self) -> Result<u32> {
        self.with_frame(64, |this, frame_base| {
            let config = frame_base;
            this.put(
                config,
                [
                    call::UPDATE_CLEAR_EVENT,
                    call::SOLO,
                    call::COOPERATIVE,
                    call::GUEST,
                    call::CLEAR_VERSUS,
                    call::DRAW_STAGE7_TIMER,
                    call::DRAW_VERSUS_TIMER,
                    call::DRAW_STAGE20_STATUS,
                    call::DRAW_STAGE22_STATUS,
                    call::DRAW_STAGE23_STATUS,
                    data::ZONE,
                    data::TIME_LIMIT_FLAGS,
                    data::CONTROL_LOCKS,
                ],
            )?;
            let remote: u32 = u32::from(
                (((this.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000) != 0)
                    && (this.online_session_active()? != 0))
                    && (this.is_session_host()? == 0),
            );
            let value1 = this.request(
                op::StartObjective,
                [
                    this.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                    this.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
                    remote,
                    config,
                ],
            )?;
            this.put(data::CLEAR_EVENT, value1)?;
            this.put(data::CLEAR_EVENT_FINISHED, 0i32)?;
            this.ram.read::<u32>(data::CLEAR_EVENT)
        })
    }

    pub(super) fn start_stage_lesson(&mut self, done: u32, lesson: i16) -> Result<u32> {
        self.request(
            op::StartLesson,
            [
                done,
                lesson as u32,
                call::UPDATE_STAGE_LESSON,
                call::IDLE_TASK,
            ],
        )
    }

    pub(super) fn update_stage_lesson(&mut self, data: u32) -> Result<()> {
        self.with_frame(48, |this, frame_base| {
            let actor: u32 = this.ram.read::<u32>(data::PLAYER_ACTORS)?;
            let context = frame_base;
            this.put(
                context,
                [
                    actor,
                    data::STAGE_ACTORS,
                    data::MISSION_FLAGS,
                    data::TIMER_FLAGS,
                    data::CONTROL_LOCKS,
                    data::STAGE_EVENT_INDEX,
                    data::FORCE_CONTROLLER_CHECK,
                    this.ram.read::<u32>(data::PRESSED_BUTTONS)?,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                ],
            )?;
            let value1 = this.get_game_mode()? as u32;
            this.put(
                context + 36,
                [value1, data::MODEL_RESOURCES, data::MODEL_FILES],
            )?;
            if this.request(op::StepLesson, [data, context, 0, 0])? != 0 {
                this.reset_camera_controller(
                    this.ram.read::<u32>(data::CAMERA_CONTROLLERS)?,
                    actor + 272,
                    this.ram.read::<f32>(actor + 288 + 4)?,
                    0,
                )?;
                this.request(op::StepLesson, [data, context, 1, 0])?;
            }
            Ok(())
        })
    }
}
