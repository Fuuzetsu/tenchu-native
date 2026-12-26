use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn rust_task(&mut self, service: u32) -> Result<u32> {
        Ok(0x80000000 | service)
    }

    pub(super) fn mission_loaded(&mut self) -> Result<bool> {
        Ok((self.ram.read::<u32>(self.ram.read::<u32>(data::MISSION)?)?
            == self.rust_task(op::RunMission)?
            && ((self
                .ram
                .read::<u32>(self.ram.read::<u32>(data::MISSION)? + 40)?)
                >= 3))
            && ((self
                .ram
                .read::<u32>(self.ram.read::<u32>(data::MISSION)? + 40)?)
                <= 7))
    }

    pub(super) fn set_player_control_lock(&mut self, locked: i32) -> Result<()> {
        self.request(
            op::ControlLock,
            [
                data::CONTROL_LOCKS,
                data::STAGE_ACTORS + 729,
                locked as u32,
                0,
            ],
        )?;
        Ok(())
    }

    pub(super) fn init_clock(&mut self, object_ptr: u32) -> Result<()> {
        self.put(object_ptr, data::GAME_MODE)?;
        self.put(object_ptr + 4, data::PREVIOUS_GAME_MODE)?;
        self.put(object_ptr + 8, data::GAME_FLAGS)?;
        self.put(object_ptr + 12, data::TIMER_FLAGS)?;
        self.put(object_ptr + 16, data::FRAME_TIMERS)?;
        Ok(())
    }

    pub(super) fn update_mission_timer(&mut self, data: u32) -> Result<()> {
        self.with_frame(48, |this, frame_base| {
            let clock = frame_base;
            this.init_clock(clock)?;
            let controls = frame_base + 24;
            this.put(
                controls,
                [
                    data::RIGHT_STICK_MOVED,
                    data::STICK_SPEED,
                    data::HELD_BUTTONS,
                    data::DEBUG_TEXT,
                ],
            )?;
            let color: u32 = this.request(
                op::MissionTimer,
                [data, clock, data::TIME_LIMIT_FLAGS, controls],
            )?;
            if color != 0 {
                this.draw_colored_text(304, 8, data::DEBUG_TEXT, 0, color)?;
            }
            this.restore_extra_players()?;
            this.update_extra_objective()?;
            this.update_extra_gaisen()?;
            this.update_extra_tenchu2()?;
            Ok(())
        })
    }

    pub(super) fn init_world(&mut self, object_ptr: u32) -> Result<()> {
        self.init_clock(object_ptr)?;
        self.put(object_ptr + 20, data::STAGE_SIGNALS)?;
        self.put(object_ptr + 24, data::SCREEN_EFFECTS)?;
        self.put(object_ptr + 28, data::FRAME_BLEND)?;
        self.put(object_ptr + 32, data::CONTROL_LOCKS)?;
        self.put(object_ptr + 36, data::DISPLAY_FLAGS)?;
        self.put(object_ptr + 40, data::INDICATOR_GRAYSCALE)?;
        self.put(object_ptr + 44, data::STAGE_VALUE674)?;
        self.put(object_ptr + 48, data::STAGE_LOAD_STEP)?;
        self.put(object_ptr + 52, data::TITLE_RETURN)?;
        self.put(object_ptr + 56, data::SESSION_EXIT)?;
        self.put(object_ptr + 60, data::SESSION_INTERRUPTED)?;
        self.put(object_ptr + 64, data::RETURNING_TO_LOBBY)?;
        self.put(object_ptr + 68, data::COMMON_RESOURCES_READY)?;
        self.put(object_ptr + 72, data::VERSUS_RECORD + 12)?;
        self.put(object_ptr + 76, data::MISSION_STATS + 24)?;
        self.put(object_ptr + 80, data::STORY_MOVIE)?;
        self.put(object_ptr + 84, data::MOVIE_STOP_REQUESTED)?;
        self.put(object_ptr + 88, data::CREDITS_COMPLETE)?;
        self.put(object_ptr + 92, data::STORY_MOVIE_PLAYING)?;
        self.put(object_ptr + 96, data::PLAYER_ACTORS)?;
        self.put(object_ptr + 100, data::PROGRESS)?;
        self.put(object_ptr + 104, data::RETRY_PROGRESS)?;
        self.put(object_ptr + 108, data::LOADOUTS)?;
        self.put(object_ptr + 112, data::INVENTORY_STORAGE)?;
        self.put(object_ptr + 116, data::GAME_SAVE + 24)?;
        self.put(object_ptr + 120, data::NEW_GAME)?;
        self.put(object_ptr + 124, data::ACTIVE_SAVE_TASK)?;
        self.put(object_ptr + 128, 2u32)?;
        self.put(object_ptr + 132, call::RUN_GAME_OVER)?;
        self.put(object_ptr + 136, data::PRESSED_BUTTONS)?;
        self.put(object_ptr + 140, data::MENU_REPEAT_BLOCKED)?;
        self.put(object_ptr + 144, data::CURRENT_STAGE)?;
        self.put(object_ptr + 148, data::MISSION_NUMBER)?;
        self.put(object_ptr + 152, data::ENEMY_LAYOUT)?;
        self.put(object_ptr + 156, data::PLAYER_PORT)?;
        self.put(object_ptr + 160, data::MISSION_STATS + 16)?;
        self.put(object_ptr + 164, data::HEALTH_BEFORE_CHANGE)?;
        self.put(object_ptr + 168, data::HEALTH_AFTER_CHANGE)?;
        self.put(object_ptr + 172, data::PLAYER_BODIES)?;
        self.put(object_ptr + 176, data::MODEL_RESOURCES)?;
        self.put(object_ptr + 180, data::MODEL_FILES)?;
        self.put(object_ptr + 184, data::STAGE_ACTORS + 714)?;
        self.put(object_ptr + 188, data::PLAYER_STATUS)?;
        self.put(object_ptr + 192, data::STAGE_ACTORS + 729)?;
        self.put(object_ptr + 196, data::STAGE_EFFECT_FLAGS)?;
        self.put(object_ptr + 200, data::MISSION_STATS)?;
        self.put(object_ptr + 204, data::CONTROLLER_FLAGS)?;
        self.put(object_ptr + 208, data::TIME_LIMIT_FLAGS)?;
        self.put(object_ptr + 212, call::UPDATE_MISSION_TIMER)?;
        Ok(())
    }

    fn create_room_partners(&mut self, first: usize) -> Result<()> {
        let fighters = self
            .host
            .tools
            .arena
            .as_ref()
            .unwrap()
            .config
            .fighters
            .clone();
        for (slot, &fighter) in fighters.iter().enumerate().skip(first) {
            let id = crate::arena::id(slot) as u32;
            self.copy(data::MISSION_STATS + id * 28, data::MISSION_STATS, 28)?;
            self.put(data::MISSION_STATS + id * 28 + 16, u16::from(fighter))?;
            self.put(data::PLAYER_PORT + id * 4, if id == 1 { 1i32 } else { 0 })?;
            let actor = self.create_player(id as u8, i16::from(fighter))?;
            self.put(data::PLAYER_ACTORS + id * 4, actor)?;
        }
        Ok(())
    }

    pub(super) fn mission_command(&mut self, command: u32, task: u32) -> Result<u32> {
        if self.host.extra.is_some()
            && self.ram.read::<i16>(data::CURRENT_STAGE)? == i16::from(crate::extra::STAGE)
            && let Some(result) = self.extra_mission_command(command, task)?
        {
            return Ok(result);
        }
        let m: u32 = task;
        let mut result: u32 = 0;
        'switch: {
            match command {
                1 => {
                    self.put(self.ram.read::<u32>(data::PRIMARY_CAMERA)? + 92, 0f32)?;
                }
                2 => {
                    self.reset_lights()?;
                    self.put(self.ram.read::<u32>(data::PRIMARY_CAMERA)? + 92, 0f32)?;
                }
                4 => {
                    self.launch_dashboard(7)?;
                }
                3 => {
                    if self
                        .host
                        .extra_route
                        .as_mut()
                        .is_some_and(|route| !route.cleanup())
                    {
                        self.host.extra_route = None;
                    }
                    if let Some(mut extra) = self.host.extra.take() {
                        extra
                            .subtitles
                            .release(&mut self.host.graphics, &mut self.ram)?;
                    }
                    self.reset_inventory(0)?;
                    self.reset_inventory(1)?;
                    self.request(
                        op::StartTitle,
                        [
                            if (self.ram.read::<u16>(data::RELEASE_LANGUAGE)? as i32) == 0 {
                                call::UPDATE_JAPANESE_TITLE
                            } else {
                                call::UPDATE_LOCALIZED_TITLE
                            },
                            m + 48,
                            0,
                            0,
                        ],
                    )?;
                    self.clear_active_skills()?;
                    self.put(
                        data::GAME_FLAGS,
                        self.ram.read::<u32>(data::GAME_FLAGS)? & (!0x4000000),
                    )?;
                }
                5 => {
                    self.setup_loadout(1, 1)?;
                }
                6 => {
                    self.start_scene_load(0, m + 80)?;
                }
                7 => {
                    self.begin_auto_load()?;
                }
                8 => {
                    self.apply_regional_effects()?;
                }
                9 => {
                    self.load_stage_sounds(self.ram.read::<i16>(data::CURRENT_STAGE)? as i32)?;
                }
                10 => {
                    result = self.stage_sounds_ready()? as u32;
                }
                11 => {
                    self.start_scene_load(1, m + 80)?;
                    self.reset_lights()?;
                    self.start_body_contacts()?;
                    self.begin_collision_load(self.ram.read::<i16>(data::CURRENT_STAGE)?)?;
                    self.reset_noticeable_items()?;
                    self.reset_fallen_actors()?;
                }
                12 => {
                    self.open_loading_screen(
                        m + 84,
                        self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                    )?;
                }
                13 => {
                    self.reset_stage()?;
                    self.put(m + 80, 0i8)?;
                    let value1 = self.stage_resource_index()? as u16;
                    self.start_scene_load(value1, m + 80)?;
                }
                14 => {
                    result = self.load_stage()? as u32;
                }
                15 => {
                    result = self.load_collision()? as u32;
                }
                16 => {
                    self.create_stage_props()?;
                }
                17 => {
                    result = self
                        .create_player(0, self.ram.read::<u16>(data::MISSION_STATS + 16)? as i16)?;
                    if self
                        .host
                        .tools
                        .arena
                        .as_ref()
                        .is_some_and(|a| a.config.mission.is_some())
                    {
                        self.create_room_partners(1)?;
                    }
                }
                18 => {
                    if self.host.tools.arena.is_some() {
                        self.create_room_partners(2)?;
                    }
                    result = self
                        .create_player(1, self.ram.read::<u16>(data::MISSION_STATS + 44)? as i16)?;
                }
                19 => {
                    self.init_weapon_effects()?;
                    self.load_stage_lighting(self.ram.read::<i16>(data::CURRENT_STAGE)? as i32)?;
                }
                20 => {
                    result = (self
                        .start_stage_scene(self.ram.read::<i16>(data::CURRENT_STAGE)? as i32)?)
                        as u32;
                }
                21 => {
                    result = (self.activate_actor(self.ram.read::<u32>(m + 60)?)?) as u32;
                    if let Some(arena) = &self.host.tools.arena {
                        let count = arena.config.fighters.len();
                        let first = if arena.config.mission.is_some() { 1 } else { 2 };
                        for slot in first..count {
                            let actor = self.ram.read::<u32>(
                                data::PLAYER_ACTORS + crate::arena::id(slot) as u32 * 4,
                            )?;
                            result &= self.activate_actor(actor)? as u32;
                        }
                    }
                }
                22 => {
                    self.activate_actor(self.ram.read::<u32>(m + 64)?)?;
                    if let Some(arena) = &self.host.tools.arena {
                        let count = arena.config.fighters.len();
                        let first = if arena.config.mission.is_some() { 1 } else { 2 };
                        for slot in first..count {
                            let actor = self.ram.read::<u32>(
                                data::PLAYER_ACTORS + crate::arena::id(slot) as u32 * 4,
                            )?;
                            self.activate_actor(actor)?;
                        }
                    }
                }
                23 => {
                    self.set_capture_size(960., 360.)?;
                }
                24 => {
                    self.give_starting_items(0)?;
                }
                25 => {
                    self.start_fire_breath_manager()?;
                }
                26 => {
                    self.start_seals()?;
                }
                27 => {
                    self.start_stage30_effects()?;
                }
                28 => {
                    self.set_stage_active(1)?;
                    self.set_environment(self.ram.read::<i16>(data::CURRENT_STAGE)? as i32)?;
                    self.start_ambient_sounds()?;
                    self.start_item_manager()?;
                    self.init_enemies(self.ram.read::<i16>(data::CURRENT_STAGE)? as i32)?;
                    self.start_stage_animals(self.ram.read::<i16>(data::CURRENT_STAGE)? as i32)?;
                    self.create_blood_marks()?;
                    self.create_burning_manager()?;
                    self.init_puppets()?;
                    self.start_stage_items()?;
                    self.create_stealth_gauge(0)?;
                    self.start_window_lights()?;
                    self.start_stage_wind(self.ram.read::<i16>(data::CURRENT_STAGE)? as i32)?;
                    self.start_mini_maps()?;
                    self.start_footprints()?;
                }
                29 => {
                    self.start_sky()?;
                }
                30 => {
                    self.start_landscape()?;
                }
                31 => {
                    self.start_continue(m + 48)?;
                }
                32 => {
                    self.end_camera_event(0)?;
                }
                33 => {
                    let model = self.ram.read::<u32>(data::PLAYER_ACTORS)? + 160;
                    self.reset_camera_controller(
                        self.ram.read::<u32>(data::CAMERA_CONTROLLERS)?,
                        model + 112,
                        self.ram.read::<f32>(model + 132)?,
                        0,
                    )?;
                    break 'switch;
                }
                34 => {
                    self.stop_ambient_sounds()?;
                }
                35 => {
                    self.stop_footprints()?;
                }
                36 => {
                    if let Some(arena) = &self.host.tools.arena {
                        let first = if arena.config.mission.is_some() { 1 } else { 2 };
                        let count = arena.config.fighters.len();
                        for slot in first..count {
                            let actor = self.ram.read::<u32>(
                                data::PLAYER_ACTORS + crate::arena::id(slot) as u32 * 4,
                            )?;
                            if actor != 0 {
                                self.remove_player(actor)?;
                            }
                        }
                    }
                    self.remove_player(self.ram.read::<u32>(m + 60)?)?;
                }
                37 => {
                    self.remove_player(self.ram.read::<u32>(m + 64)?)?;
                }
                38 => {
                    self.stop_enemies(0)?;
                    self.stop_weapon_effects()?;
                    self.set_clear_event_finished(1)?;
                    self.release_camera_controllers()?;
                    self.stop_sky()?;
                }
                39 => {
                    result = self.release_stage()? as u32;
                }
                40 => {
                    self.put(data::CAMERAS + 972, -1f32)?;
                    self.put(
                        data::CAMERAS + 956,
                        self.ram.read::<f32>(data::CAMERAS + 972)?,
                    )?;
                    self.set_fog(7000., 10000., 1.)?;
                }
                41 => {
                    self.stop_body_contacts()?;
                    self.release_collision()?;
                }
                42 => {
                    self.check_effect_volumes(0, 0, 0)?;
                }
                43 => {
                    self.release_mission_scene(self.ram.read::<i16>(data::CURRENT_STAGE)? as i32)?;
                }
                44 => {
                    self.release_scene(1)?;
                }
                45 => {
                    self.setup_loadout(0, 1)?;
                }
                46 => {
                    self.reset_effects()?;
                }
                47 => {
                    self.set_fog(4000., 5000., 1.)?;
                    self.put(
                        data::SCREEN_EFFECTS,
                        self.ram.read::<u32>(data::SCREEN_EFFECTS)? | 32,
                    )?;
                    self.put(self.ram.read::<u32>(data::PRIMARY_CAMERA)? + 92, 0f32)?;
                }
                48 => {
                    self.start_credits(m + 48, 0)?;
                }
                49 => {
                    self.set_stage_active(1)?;
                    self.set_environment(200)?;
                }
                50 => {
                    self.set_stage_active(0)?;
                }
                51 => {
                    self.open_item_selection(m + 48)?;
                }
                52 => {
                    self.open_multiplayer_menu(m + 48)?;
                }
                53 => {
                    self.setup_loadout(0, 1)?;
                    self.give_starting_items(0)?;
                }
                54 => {
                    self.setup_loadout(1, 1)?;
                    self.give_starting_items(1)?;
                }
                55 => {
                    self.set_fog(4000., 5000., 1.)?;
                }
                56 => {
                    self.load_player_sounds(
                        self.ram.read::<u16>(data::MISSION_STATS + 16)? as i32,
                        1,
                    )?;
                }
                57 => {
                    self.load_player_sounds(
                        self.ram.read::<u16>(data::MISSION_STATS + 44)? as i32,
                        2,
                    )?;
                }
                58 => {
                    result = self.player_sounds_ready()? as u32;
                }
                59 => {
                    self.start_scene_load(18, m + 80)?;
                    self.put(data::CAMERAS + 972, 1f32)?;
                    self.put(
                        data::CAMERAS + 956,
                        self.ram.read::<f32>(data::CAMERAS + 972)?,
                    )?;
                }
                60 => {
                    self.set_environment(200)?;
                }
                61 => {
                    self.open_character_selection(m + 48, 0)?;
                }
                62 => {
                    self.release_scene(18)?;
                }
                63 => {
                    self.open_mission_selection(m + 48)?;
                }
                64 => {
                    self.put(self.ram.read::<u32>(data::PRIMARY_CAMERA)? + 92, 0f32)?;
                    self.start_scene_load(19, m + 80)?;
                }
                65 => {
                    self.open_mission_preview(
                        m + 48,
                        self.ram.read::<i16>(data::CURRENT_STAGE)? as i32,
                    )?;
                }
                66 => {
                    self.release_scene(19)?;
                }
                67 => {
                    self.open_results(m + 48, 0)?;
                }
                68 => {
                    self.begin_save(1)?;
                }
                69 => {
                    self.set_local_players(2)?;
                }
                _ => {
                    return Err(self.failure(text::INVALID_CAMPAIGN_ACTION, command));
                }
            }
        }
        Ok(result)
    }

    pub(super) fn control(&mut self, ops: u32, m: u32, value: u32) -> Result<u32> {
        self.request(ops, [m, 0, value, 0])
    }

    pub(super) fn init_timers(&mut self) -> Result<i32> {
        self.with_frame(32, |this, frame_base| {
            let c = frame_base;
            this.init_clock(c)?;
            Ok(this.request(op::InitTimers, [c, 0, 0, 0])? as i32)
        })
    }

    pub(super) fn get_timer(&mut self, timer: i32) -> Result<i32> {
        self.ram
            .read::<i32>(data::FRAME_TIMERS + (timer as u32) * 4)
    }

    pub(super) fn get_game_mode(&mut self) -> Result<u16> {
        self.ram.read::<u16>(data::GAME_MODE)
    }

    pub(super) fn set_game_mode(&mut self, mode: u16) -> Result<()> {
        self.with_frame(32, |this, frame_base| {
            let c = frame_base;
            this.init_clock(c)?;
            this.request(op::SetMode, [c, mode as u32, 0, 0])?;
            Ok(())
        })
    }

    pub(super) fn change_game_mode(&mut self, mode: u16) -> Result<u16> {
        self.with_frame(32, |this, frame_base| {
            let c = frame_base;
            this.init_clock(c)?;
            Ok((this.request(op::ChangeMode, [c, mode as u32, 0, 0])?) as u16)
        })
    }

    pub(super) fn create_mission(&mut self, idle: i16, limit: i16) -> Result<()> {
        self.with_frame(224, |this, frame_base| {
            let world = frame_base;
            this.init_world(world)?;
            let value1 = this.request(
                op::CreateMission,
                [0, world, (idle as u16) as u32, (limit as u16) as u32],
            )?;
            this.put(data::MISSION, value1)?;
            Ok(())
        })
    }

    pub(super) fn return_to_title(&mut self, m: u32) -> Result<()> {
        self.control(op::BackToTitle, m, 0)?;
        Ok(())
    }

    pub(super) fn change_mission_process(&mut self, m: u32, next: u32) -> Result<()> {
        self.control(op::ChangeProcess, m, next)?;
        Ok(())
    }

    pub(super) fn release_mission_scene(&mut self, _arg0: i32) -> Result<()> {
        let value1 = self.stage_resource_index()?;
        self.release_scene(value1)?;
        Ok(())
    }

    pub(super) fn save_after_mission(&mut self, m: u32) -> Result<i32> {
        if self.control(op::PostMissionSave, m, 0)? == 0 {
            return Ok(0);
        }
        self.begin_save(1)?;
        Ok(1)
    }

    pub(super) fn mission_save_finished(&mut self, m: u32) -> Result<i32> {
        Ok(self.control(op::PostMissionWait, m, 0)? as i32)
    }
}
