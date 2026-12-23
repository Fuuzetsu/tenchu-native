use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn start_events(&mut self) -> Result<()> {
        self.reset_mission_script()?;
        if (self.request(
            op::EventStart,
            [
                self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                self.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
                (self.ram.read::<u8>(
                    data::EVENT_ROUTE + self.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
                )?) as u32,
                ((self.ram.read::<u16>(data::EVENT_VOICE)? as i32)
                    | ((self.ram.read::<u16>(data::EVENT_TEXT)? as i32) << 16))
                    as u32,
            ],
        )?) == 0
        {
            return Ok(());
        }
        let manager: u32 = self.create_task(call::LOAD_EVENT, 60, 308, text::E_MNG)?;
        if manager != 0 {
            self.put(manager + 32, 0u16)?;
        }
        Ok(())
    }

    pub(super) fn load_event(&mut self, task: u32) -> Result<()> {
        self.with_frame(80, |this, frame_base| {
            let manager: u32 = task;
            this.put(data::EVENT_STATE, 1u16)?;
            let status: u32 =
                (((i32::from((this.ram.read::<i8>(data::AREA_LOAD_ACTIVE)? as i32) == 1))
                    | (if this.ram.read::<i8>(data::EVENT_READY)? != 0 {
                        2
                    } else {
                        0
                    }))
                    | (if (this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) != 0 {
                        4
                    } else {
                        0
                    })) as u32;
            let io = frame_base;

            let action: u32 = this.request(
                op::EventLoad,
                [
                    io,
                    this.ram.read::<i8>(data::STAGE_EVENT_INDEX)? as u32,
                    status,
                    0,
                ],
            )?;
            match action {
                1 => {
                    this.prepare_resource(0)?;
                    this.put(data::EVENT_READY, 0i8)?;
                    this.put(data::EVENT_CUT, 0i16)?;
                    if this.ram.read::<u32>(io)? != 0 {
                        this.put(data::EVENT_CAPACITY, this.ram.read::<u32>(io)?)?;
                        this.allocate(
                            data::RESOURCE_POOL,
                            data::EVENT_SCENE,
                            this.ram.read::<u32>(data::EVENT_CAPACITY)?,
                        )?;
                        this.put(data::STAGE_EVENT_COUNT, this.ram.read::<u32>(io + 8)? as i8)?;
                    }
                    this.put(data::EVENT_CAPACITY, this.ram.read::<u32>(io + 4)?)?;
                }
                2 => {
                    this.allocate_resource(
                        io + 16,
                        data::EVENT_CAPTIONS,
                        this.ram.read::<u32>(io)? as i32,
                        this.ram.read::<u32>(io + 4)? as i32,
                        data::EVENT_READY,
                        0,
                    )?;
                }
                3 => {
                    if this.ram.read::<u32>(io + 12)? != 0 {
                        this.put(
                            data::CAPTION_COUNT,
                            this.ram
                                .read::<u32>(this.ram.read::<u32>(data::EVENT_CAPTIONS)? + 4)?,
                        )?;
                    }
                    this.read_resource_file(
                        io + 16,
                        this.ram.read::<u32>(data::EVENT_SCENE)?,
                        this.ram.read::<u32>(io + 4)? as i32,
                        data::EVENT_READY,
                    )?;
                }
                4 | 5 => {
                    this.put(
                        data::SCENE_FLAGS,
                        this.ram
                            .read::<u8>(this.ram.read::<u32>(data::EVENT_SCENE)? + 28)?,
                    )?;
                    if ((this.ram.read::<u16>(data::EVENT_FLAGS)? as i32) & 2) != 0 {
                        this.put(
                            data::GAME_FLAGS,
                            this.ram.read::<u32>(data::GAME_FLAGS)? & (!0x1800000u32),
                        )?;
                    }
                    if action == 5 {
                        if this.ram.read::<u32>(data::EVENT_CAPTIONS)? != 0 {
                            this.pool_release(data::RESOURCE_POOL, data::EVENT_CAPTIONS)?;
                        }
                        this.put(data::EVENT_CAPTIONS, 0u32)?;
                        this.pool_release(data::RESOURCE_POOL, data::EVENT_SCENE)?;
                        this.put(data::EVENT_SCENE, 0u32)?;
                        this.destroy_task(manager)?;
                    } else {
                        this.put(manager, call::CHECK_EVENT)?;
                    }
                }
                _ => {}
            }
            this.update_event_music()?;
            Ok(())
        })
    }

    pub(super) fn evaluate(&mut self) -> Result<i32> {
        self.with_frame(48, |this, frame_base| {
            let c = frame_base;
            this.zero_memory(c, 4)?;
            this.zero_memory(c + 4, 4)?;
            this.zero_memory(c + 8, 4)?;
            this.zero_memory(c + 12, 4)?;
            this.zero_memory(c + 16, 2)?;
            this.zero_memory(c + 18, 2)?;
            this.zero_memory(c + 20, 2)?;
            this.zero_memory(c + 22, 2)?;
            this.zero_memory(c + 24, 2)?;
            this.zero_memory(c + 26, 1)?;
            this.zero_memory(c + 27, 1)?;
            this.zero_memory(c + 28, 1)?;
            this.zero_memory(c + 29, 1)?;
            this.zero_memory(c + 30, 1)?;
            this.zero_memory(c + 31, 1)?;
            this.zero_memory(c + 32, 1)?;
            this.zero_memory(c + 33, 1)?;
            this.zero_memory(c + 34, 2)?;
            if (this.ram.read::<u32>(data::MISSION)? != 0)
                && ((this
                    .ram
                    .read::<u32>(this.ram.read::<u32>(data::MISSION)? + 60)?)
                    != 0)
            {
                this.memcpy(
                    c,
                    this.ram
                        .read::<u32>(this.ram.read::<u32>(data::MISSION)? + 60)?
                        + 32,
                    12,
                )?;
            }
            let actor: u32 = this.ram.read::<u32>(data::PLAYER_ACTORS)?;
            if actor != 0 {
                this.put(c + 12, this.ram.read::<f32>(actor + 288 + 4)?)?;
                this.put(
                    c + 29,
                    u8::from(!((this.ram.read::<u32>(actor + 800)? & 8) == 0)),
                )?;
            }
            this.put(c + 16, this.ram.read::<i16>(data::CURRENT_STAGE)? as u16)?;
            this.put(c + 18, this.ram.read::<u16>(data::MISSION_STATS + 16)?)?;
            this.put(c + 20, this.ram.read::<u16>(data::STAGE_EVENT_FLAGS)?)?;
            this.put(c + 22, this.ram.read::<u16>(data::EVENT_STATE)?)?;
            this.put(c + 24, this.ram.read::<i16>(data::EVENT_DELAY)?)?;
            this.put(c + 26, this.ram.read::<i8>(data::STAGE_EVENT_INDEX)?)?;
            this.put(c + 27, this.ram.read::<i8>(data::CURRENT_AREA)?)?;
            this.put(c + 28, this.ram.read::<i8>(data::STAGE_SWAP_COUNT)?)?;
            this.host.story_event(&mut this.ram, c)?;
            if ((((this.ram.read::<i16>(data::CURRENT_STAGE)? as i32) == 2)
                && (this.ram.read::<u16>(data::MISSION_STATS + 16)? == 0))
                && ((this.ram.read::<i8>(data::STAGE_EVENT_INDEX)? as i32) == 1))
                && (((this.ram.read::<i8>(c + 27)? as i32) == 40)
                    || (((this.ram.read::<u16>(data::STAGE_EVENT_FLAGS)? as i32) & 1024) != 0))
            {
                let value1 = this.stage2_defeat_pending()? as u8;
                this.put(c + 30, value1)?;
            }
            let value2 = u8::from((this.get_game_mode()? as i32) == 5);
            this.put(c + 31, value2)?;
            this.put(
                c + 32,
                u8::from(!((this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000) == 0)),
            )?;
            let value: i32 = this.request(op::EventTrigger, [c, 0, 0, 0])? as i32;
            this.put(data::STAGE_EVENT_FLAGS, this.ram.read::<u16>(c + 20)?)?;
            this.put(data::EVENT_DELAY, this.ram.read::<i16>(c + 24)?)?;
            if ((this.ram.read::<u8>(c + 33)? as i32) & 1) != 0 {
                this.reset_door_locks()?;
            }
            if ((this.ram.read::<u8>(c + 33)? as i32) & 2) != 0 {
                this.enable_clear_event()?;
            }
            this.put(data::STAGE_SWAP_COUNT, this.ram.read::<i8>(c + 28)?)?;
            if ((this.ram.read::<u8>(c + 33)? as i32) & 4) != 0 {
                this.disable_clear_event()?;
            }
            if this.ram.read::<u16>(c + 34)? != 0 {
                this.begin_area_transition(this.ram.read::<u16>(c + 34)? as i32, 0, 0)?;
            }
            Ok(value)
        })
    }

    pub(super) fn enter(&mut self, manager: u32) -> Result<()> {
        self.put(manager + 32, 0u16)?;
        let value1 = self.change_game_mode(5)?;
        self.put(data::PREVIOUS_EVENT_MODE, value1)?;
        self.put(manager, call::BEGIN_EVENT)?;
        Ok(())
    }

    pub(super) fn check_event(&mut self, task: u32) -> Result<()> {
        let manager: u32 = task;
        self.put(data::EVENT_STATE, 2u16)?;
        if self.release_event(manager)? != 0 {
            return Ok(());
        }
        self.update_event_music()?;
        let trigger: u32 = (if ((self.ram.read::<u16>(data::EVENT_REQUESTS)? as i32) & 1) != 0 {
            0
        } else {
            self.evaluate()?
        }) as u32;
        if (trigger == 0) && (((self.ram.read::<u16>(data::EVENT_REQUESTS)? as i32) & 1) == 0) {
            return Ok(());
        }
        let value1 = self.event_eligibility(self.ram.read::<u32>(data::PLAYER_ACTORS)?)? as u32;
        let action: u32 =
            self.request(op::EventResolve, [trigger, value1, data::EVENT_REQUESTS, 0])?;
        if action == 0 {
            return Ok(());
        }
        if action != 3 {
            self.disable_clear_event()?;
            self.put(
                data::TIMER_FLAGS,
                self.ram.read::<u32>(data::TIMER_FLAGS)? | 1,
            )?;
        }
        if action == 1 {
            self.put(
                data::CONTROL_LOCKS,
                self.ram.read::<u32>(data::CONTROL_LOCKS)? | 9,
            )?;
            self.start_fade(
                if (self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000) != 0 {
                    25
                } else {
                    30
                },
                0,
            )?;
            self.put(manager + 32, 0u16)?;
            self.put(manager, call::WAIT_FOR_EVENT_FADE)?;
        } else {
            self.enter(manager)?;
        }
        Ok(())
    }

    pub(super) fn wait_for_event_fade(&mut self, task: u32) -> Result<()> {
        let manager: u32 = task;
        if (self.release_event(manager)? == 0) && (self.fade_complete()? == 1) {
            self.enter(manager)?;
        }
        Ok(())
    }
}
