use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn init_native_gauge(&mut self, object_ptr: u32) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let world = frame_base;
            this.put(world, data::MISSION_STATS)?;
            this.put(
                world + 4,
                [
                    this.ram.read::<u16>(data::ACTIVE_SKILLS)?,
                    this.ram.read::<u16>(data::ACTIVE_SKILLS + 2)?,
                ],
            )?;
            this.put(world + 8, data::TIMER_FLAGS)?;
            this.put(
                world + 12,
                this.ram.read::<i16>(data::CURRENT_STAGE)? as i32,
            )?;
            this.put(
                world + 16,
                [
                    this.ram.read::<u32>(data::GAME_FLAGS)?,
                    this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1,
                ],
            )?;
            this.put(
                world + 24,
                [call::UPDATE_GAUGE_AWARD, call::DRAW_GAUGE_AWARD],
            )?;
            this.put(
                world + 32,
                [call::UPDATE_GAUGE_INCREASE, call::DRAW_GAUGE_INCREASE],
            )?;
            this.put(world + 40, [call::UPDATE_GAUGE_DECREASE, call::EMPTY_TASK])?;
            this.put(
                world + 48,
                [call::UPDATE_GAUGE_FRAGMENTS, call::DRAW_GAUGE_FRAGMENTS],
            )?;
            this.put(world + 56, call::UPDATE_SKILL_DEMO)?;
            this.memcpy(object_ptr, world, 60)?;
            Ok(())
        })
    }

    pub(super) fn gauge(&mut self, service: u32, a: u32, b: u32, resume: u32) -> Result<u32> {
        self.with_frame(64, |this, frame_base| {
            let world = frame_base;
            this.init_native_gauge(world)?;
            this.request(service, [world, a, b, resume])
        })
    }

    pub(super) fn add_stealth_gauge(&mut self, amount: i16, player: i16) -> Result<()> {
        self.gauge(op::AwardGauge, amount as u32, player as u32, 0)?;
        Ok(())
    }

    pub(super) fn lower_gauge(&mut self, amount: i16, player: i16) -> Result<u32> {
        self.gauge(op::LowerGauge, amount as u32, player as u32, 0)
    }

    pub(super) fn update_gauge_award(&mut self, task: u32) -> Result<()> {
        let award: u32 = task;
        let released: u32 = self.remap_buttons(self.ram.read::<u32>(data::RELEASED_BUTTONS)?, 0)?;
        let mut resume: u32 = 0;
        loop {
            resume = self.gauge(op::StepAward, task, released, resume)?;
            match resume {
                0 => {
                    return Ok(());
                }
                1 => {
                    self.play_effect(43, 0)?;
                    self.shake_camera(
                        -1,
                        4,
                        0,
                        self.ram.read::<u32>(
                            data::PLAYER_ACTORS + (self.ram.read::<i16>(award + 34)? as u32) * 4,
                        )? + 600,
                    )?;
                }
                2 => {
                    self.draw_gauge_award(task)?;
                }
                3 => {
                    self.disable_clear_event()?;
                    self.change_game_mode(5)?;
                }
                _ => {
                    return Err(self.failure(text::INVALID_GAUGE_AWARD, resume));
                }
            }
        }
    }

    pub(super) fn draw_gauge_award(&mut self, task: u32) -> Result<()> {
        self.shake_player_view(0)?;
        self.request(
            op::GaugeAwardDraw,
            [
                task,
                self.ram.read::<f32>(data::VIEWPORTS + 8)?.to_bits(),
                0,
                0,
            ],
        )?;
        Ok(())
    }

    pub(super) fn update_gauge_increase(&mut self, task: u32) -> Result<()> {
        if self.gauge(op::StepIncrease, task, 0, 0)? != 0 {
            self.draw_gauge_increase(task)?;
        }
        Ok(())
    }

    pub(super) fn draw_gauge_increase(&mut self, _arg0: u32) -> Result<()> {
        self.request(op::GaugeIncreaseDraw, [0, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn show_stage_overlay(&mut self) -> Result<i32> {
        Ok((self.request(
            op::StageOverlay,
            [
                self.ram.read::<u32>(data::DISPLAY_FLAGS)?,
                self.ram.read::<u32>(data::MISSION_FLAGS)?,
                self.ram.read::<i16>(data::SCREEN_FADE_ALPHA)? as u32,
                self.ram.read::<u8>(data::HIDE_OVERLAY)? as u32,
            ],
        )?) as i32)
    }

    pub(super) fn create_stealth_gauge(&mut self, player: i16) -> Result<u32> {
        self.with_frame(16, |this, frame_base| {
            let callbacks = frame_base;
            this.put(
                callbacks,
                [call::UPDATE_STEALTH_GAUGE, call::DRAW_STEALTH_GAUGE],
            )?;
            this.gauge(
                op::CreateGauge,
                player as u32,
                this.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
                callbacks,
            )
        })
    }

    pub(super) fn display(&mut self, service: u32, task: u32, update: bool) -> Result<()> {
        let data: u32 = if (service as i32) == (op::GaugeMeter as i32) {
            data::MISSION_STATS
        } else {
            self.ram.read::<f32>(data::VIEWPORTS + 8)?.to_bits()
        };
        let flags: u32 = ((if update { 1 } else { 0 })
            | (if (self.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) != 0 {
                2
            } else {
                0
            })) as u32;
        let value1 = self.show_stage_overlay()? as u32;
        self.request(service, [task, data, flags, value1])?;
        Ok(())
    }

    pub(super) fn life(&mut self, service: u32, task: u32, update: bool) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let i: i32 = this.ram.read::<u16>(task + 62)? as i32;
            let health = frame_base;
            this.put(
                health,
                [
                    this.ram
                        .read::<f32>(data::HEALTH_BEFORE_CHANGE + (i as u32) * 4)?,
                    this.ram
                        .read::<f32>(data::HEALTH_AFTER_CHANGE + (i as u32) * 4)?,
                ],
            )?;
            let value1 = ((i32::from(update))
                | (if this.show_stage_overlay()? != 0 {
                    2
                } else {
                    0
                })) as u32;
            this.request(
                service,
                [task, health, data::PLAYER_STATUS + (i as u32) * 2, value1],
            )?;
            Ok(())
        })
    }

    pub(super) fn bars(&mut self, task: u32, update: bool) -> Result<()> {
        let bits: u32 = (((if update { 1 } else { 0 })
            | (if (self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000) != 0 {
                2
            } else {
                0
            }))
            | (if self.show_stage_overlay()? != 0 {
                4
            } else {
                0
            })) as u32;
        self.request(
            op::HudHealth,
            [task, data::PENDING_HEALTH, data::HEALTH_LISTS, bits],
        )?;
        Ok(())
    }

    pub(super) fn update_funds_display(&mut self, task: u32) -> Result<()> {
        let value1 = self.show_stage_overlay()? as u32;
        self.request(
            op::HudFunds,
            [
                task,
                self.ram.read::<u32>(data::PLAYER_ACTORS)?,
                self.ram.read::<u32>(data::GAME_FLAGS)? & 0x80000000,
                value1,
            ],
        )?;
        Ok(())
    }

    pub(super) fn carried(&mut self, service: u32, display: u32) -> Result<()> {
        let player: u32 = self
            .ram
            .read::<u32>(data::PLAYER_ACTORS + (self.ram.read::<i32>(display + 48)? as u32) * 4)?;
        self.request(
            service,
            [
                display,
                (if (player != 0) && (self.ram.read::<u32>(player + 816)? != 0) {
                    (self.ram.read::<u8>(self.ram.read::<u32>(player + 816)?)?) as i32
                } else {
                    0
                }) as u32,
                0,
                0,
            ],
        )?;
        Ok(())
    }

    pub(super) fn draw_carried_items(&mut self, display: u32) -> Result<()> {
        self.carried(op::CarriedIcons, display)?;
        Ok(())
    }

    pub(super) fn extra(&mut self, service: u32, display: u32) -> Result<()> {
        let value1 = self.is_session_host()? as u32;
        self.request(
            service,
            [
                display,
                data::EXTRA_ITEMS + (self.ram.read::<i32>(display + 48)? as u32) * 30,
                self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
                value1,
            ],
        )?;
        Ok(())
    }

    pub(super) fn draw_extra_items(&mut self, display: u32) -> Result<()> {
        self.extra(op::ExtraIcons, display)?;
        Ok(())
    }

    pub(super) fn start_player_info(&mut self, i: i32) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let signals = frame_base;
            this.put(
                signals,
                [
                    data::NEAREST_ENEMY_DISTANCE + (i as u32) * 4,
                    data::PLAYER_ALERT + (i as u32) * 4,
                    data::PLAYER_STATUS + (i as u32) * 2,
                ],
            )?;
            this.request(
                op::StartInfo,
                [i as u32, call::UPDATE_STAGE_HUD, signals, 0],
            )?;
            this.setup_loadout(i, 0)?;
            Ok(())
        })
    }

    pub(super) fn update_stage_hud(&mut self, data: u32) -> Result<()> {
        self.with_frame(112, |this, frame_base| {
            let owner: u32 = data;
            let i: i32 = this.ram.read::<u16>(owner + 50)? as i32;
            let scene = frame_base;
            this.put(
                scene,
                [
                    data::NEAREST_ENEMY_DISTANCE + (i as u32) * 4,
                    data::PLAYER_ALERT + (i as u32) * 4,
                    data::HIDE_OVERLAY,
                    this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1,
                    data::PENDING_HEALTH,
                    data::HEALTH_LISTS + (i as u32) * 204,
                    this.ram.read::<u32>(data::PLAYER_BODIES + (i as u32) * 4)?,
                    data::DEBUG_TEXT,
                ],
            )?;
            this.put(
                scene + 32,
                this.ram
                    .read::<f32>(data::HEALTH_AFTER_CHANGE + (i as u32) * 4)?,
            )?;
            this.put(
                scene + 36,
                [
                    (this
                        .ram
                        .read::<u16>(data::MISSION_STATS + (i as u32) * 28 + 16)?)
                        as u32,
                    this.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
                    call::DRAW_HUD_FRAME,
                ],
            )?;
            this.put(
                scene + 52,
                [call::UPDATE_ALERT_DISPLAY, call::DRAW_ALERT_DISPLAY],
            )?;
            this.put(
                scene + 60,
                [call::UPDATE_PLAYER_GAUGE, call::REDRAW_PLAYER_GAUGE],
            )?;
            this.put(
                scene + 68,
                [call::UPDATE_DAMAGE_TRAIL, call::REDRAW_DAMAGE_TRAIL],
            )?;
            this.put(
                scene + 76,
                [call::UPDATE_HEALTH_DISPLAY, call::REDRAW_HEALTH_DISPLAY],
            )?;
            this.put(
                scene + 84,
                [
                    call::UPDATE_ITEM_DISPLAY,
                    call::REDRAW_ITEM_DISPLAY,
                    call::UPDATE_ITEM_CURSOR,
                    call::REDRAW_ITEM_CURSOR,
                ],
            )?;
            this.put(scene + 100, call::UPDATE_FUNDS_DISPLAY)?;
            this.request(op::StageHud, [data, scene, 0, 0])?;
            Ok(())
        })
    }

    pub(super) fn draw_hud_frame(&mut self, task: u32) -> Result<()> {
        let value1 = self.show_stage_overlay()? as u32;
        self.request(op::HudFrame, [task, value1, 0, 0])?;
        Ok(())
    }

    pub(super) fn redraw_item_display(&mut self, task: u32) -> Result<()> {
        if self.show_stage_overlay()? != 0 {
            self.draw_carried_items(task)?;
        }
        Ok(())
    }

    pub(super) fn alert(&mut self, service: u32, task: u32, update: bool) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let mode: u32 = ((((i32::from(update))
                | (if this.show_stage_overlay()? != 0 {
                    2
                } else {
                    0
                }))
                | (if (this.ram.read::<u16>(data::GAME_LANGUAGE)? as i32) == 0 {
                    4
                } else {
                    0
                }))
                | (if (this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) != 0 {
                    8
                } else {
                    0
                })) as u32;
            let callbacks = frame_base;
            this.put(
                callbacks,
                [call::UPDATE_ALERT_SPARKS, call::DRAW_ALERT_SPARKS],
            )?;
            let value1 = this.float_bits(this.ram.read::<f32>(data::VIEWPORTS + 8)?)?;
            if this.request(service, [task, mode, value1, callbacks])? != 0 {
                this.play_effect(13, 0)?;
                this.vibrate(9, this.ram.read::<u16>(task + 38)? as i32, 120, 120, 5)?;
            }
            Ok(())
        })
    }

    pub(super) fn update_pickup_notice(&mut self, icons: u32) -> Result<()> {
        self.request(
            op::PickupNotice,
            [
                icons,
                self.ram.read::<u16>(data::RELEASE_LANGUAGE)? as u32,
                self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
                u32::from((self.ram.read::<u16>(data::GAME_LANGUAGE)? as i32) == 0),
            ],
        )?;
        Ok(())
    }

    pub(super) fn begin_icons(&mut self, icons: u32, playback: bool) -> Result<bool> {
        Ok((self.request(
            op::BeginItemDisplay,
            [
                icons,
                data::REPEAT_INTERVAL + (self.ram.read::<i32>(icons + 48)? as u32) * 2,
                u32::from(
                    ((self.ram.read::<u32>(data::MISSION_FLAGS)? & 1) != 0)
                        || ((self.ram.read::<u8>(data::HIDE_OVERLAY)? as i32) == 1),
                ),
                u32::from(playback),
            ],
        )?) != 0)
    }

    pub(super) fn click_item(&mut self) -> Result<()> {
        self.play_channel_effect(22, 1, 0x3fff, 0x3fff)?;
        Ok(())
    }

    pub(super) fn update_item_display(&mut self, task: u32) -> Result<()> {
        let icons: u32 = task;
        if !self.begin_icons(icons, false)? {
            return Ok(());
        }
        self.update_pickup_notice(icons)?;
        let i: i32 = self.ram.read::<i32>(icons + 48)?;
        let options: u32 = (((self
            .ram
            .read::<i32>(data::LOADOUTS + (i as u32) * 56 + 12)?)
            as u16) as u32)
            | ((self.ram.read::<u32>(data::CONTROL_LOCKS)? & 1) << 16);
        if (self.request(
            op::ControlItems,
            [
                task,
                self.ram.read::<u32>(data::PLAYER_ACTORS + (i as u32) * 4)?,
                self.ram
                    .read::<u32>(data::REPEAT_BUTTONS + (i as u32) * 4)?,
                options,
            ],
        )?) != 0
        {
            self.click_item()?;
        }
        if ((self.ram.read::<i16>(data::SCREEN_FADE_ALPHA)? as i32) < 128)
            && ((self.ram.read::<u32>(data::DISPLAY_FLAGS)? & 0x40000) == 0)
        {
            self.draw_carried_items(icons)?;
            self.draw_extra_items(icons)?;
        }
        Ok(())
    }

    pub(super) fn cursor(&mut self, task: u32, mode: u32) -> Result<()> {
        let flags: u32 = (if self.show_stage_overlay()? != 0 {
            1
        } else {
            0
        }) | (if (self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000) != 0 {
            2
        } else {
            0
        });
        if self.request(op::ItemCursor, [task, data::PROJECTION, mode, flags])? != 0 {
            self.click_item()?;
        }
        Ok(())
    }
}
