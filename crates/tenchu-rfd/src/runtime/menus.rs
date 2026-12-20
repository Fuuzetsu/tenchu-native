use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn keys(&mut self, return_value: u32) -> Result<()> {
        self.put(return_value, self.ram.read::<u32>(data::INPUT_CODES)?)?;
        self.put(
            return_value + 4,
            [
                self.ram.read::<u32>(data::MENU_BUTTONS)? as u16,
                self.ram.read::<u32>(data::PRESSED_BUTTONS)? as u16,
                self.ram.read::<u32>(data::CONFIRM_BUTTON)? as u16,
                self.ram.read::<u32>(data::CANCEL_BUTTON)? as u16,
            ],
        )?;
        Ok(())
    }

    pub(super) fn play_preview(&mut self, movie: u32, lesson: bool) -> Result<()> {
        if (movie & 1) != 0 {
            self.close_movie()?;
        }
        if (movie & 2) != 0 {
            let index: u32 = movie >> 8;
            self.open_movie(
                if lesson {
                    self.ram
                        .read::<u32>(data::TUTORIAL_MOVIES + (index / 9) * 36 + (index % 9) * 4)?
                } else {
                    self.ram.read::<u32>(data::MAP_PREVIEW_MOVIES + index * 4)?
                },
                1,
            )?;
            self.set_movie_rate(
                (if (!lesson) && ((self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000) != 0) {
                    25
                } else {
                    30
                }) as u32,
            )?;
            self.put(data::MOVIE_FULL_SCREEN, 0i32)?;
        }
        if (movie & 4) != 0 {
            self.advance_movie()?;
        }
        Ok(())
    }

    pub(super) fn open_tutorial_menu(&mut self, result: u32) -> Result<u32> {
        self.request(op::StartTutorial, [call::RUN_TUTORIAL, result, 6068, 0])
    }

    pub(super) fn run_tutorial(&mut self, task: u32) -> Result<()> {
        self.with_frame(48, |this, frame_base| {
            let input = frame_base;
            this.put(input, this.ram.read::<u32>(data::INPUT_CODES)?)?;
            this.put(
                input + 4,
                [
                    this.ram.read::<u32>(data::SHARED_MENU_BUTTONS)? as u16,
                    this.ram.read::<u32>(data::SHARED_PRESSED)? as u16,
                    this.ram.read::<u32>(data::CONFIRM_BUTTON)? as u16,
                    this.ram.read::<u32>(data::CANCEL_BUTTON)? as u16,
                ],
            )?;
            this.put(
                input + 12,
                [
                    data::GAME_FLAGS,
                    data::PLAYER_PORT,
                    data::CURRENT_STAGE,
                    data::MOVIE_RECT,
                    this.ram.read::<u16>(data::GAME_MODE)? as u32,
                    this.ram.read::<u16>(data::GAME_LANGUAGE)? as u32,
                    call::DRAW_MENU_BACKDROP,
                    304,
                ],
            )?;
            let value1 = this.request(op::StepTutorial, [task, input, 0, 0])?;
            this.play_preview(value1, true)?;
            Ok(())
        })
    }

    pub(super) fn open_mission_selection(&mut self, choice: u32) -> Result<u32> {
        self.request(
            op::StartMissionMap,
            [call::UPDATE_MISSION_SELECTION, choice, 1440, 0],
        )
    }

    pub(super) fn update_mission_selection(&mut self, task: u32) -> Result<()> {
        self.with_frame(48, |this, frame_base| {
            let input = frame_base;
            this.keys(input)?;
            this.put(
                input + 12,
                [
                    data::GAME_FLAGS,
                    data::PROGRESS
                        + 216
                        + (this.ram.read::<u16>(data::MISSION_STATS + 16)? as u32) * 224,
                    this.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
                    this.ram.read::<u16>(data::GAME_MODE)? as u32,
                    data::CURRENT_STAGE,
                    data::ENEMY_LAYOUT,
                    data::MOVIE_RECT,
                ],
            )?;
            let movie: u32 = this.request(op::SelectMission, [task, input, 0, 0])?;
            this.put(data::INPUT_CODES, this.ram.read::<u32>(input)?)?;
            this.play_preview(movie, false)?;
            Ok(())
        })
    }

    pub(super) fn open_mission_preview(&mut self, choice: u32, _arg1: i32) -> Result<u32> {
        self.request(
            op::StartPreview,
            [call::RUN_MISSION_PREVIEW, choice, 384, 0],
        )
    }

    pub(super) fn run_mission_preview(&mut self, task: u32) -> Result<()> {
        self.with_frame(48, |this, frame_base| {
            let input = frame_base;
            this.put(
                input,
                [
                    data::GAME_FLAGS,
                    this.ram.read::<u16>(data::GAME_MODE)? as u32,
                    this.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                    this.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
                    this.ram.read::<i16>(data::MISSION_NUMBER)? as u32,
                    this.ram.read::<u16>(data::TEXT_LANGUAGE)? as u32,
                    this.ram.read::<u16>(data::VOICE_LANGUAGE)? as u32,
                    u32::from((this.ram.read::<u16>(data::RELEASE_LANGUAGE)? as i32) == 0),
                    this.ram.read::<u32>(data::PRESSED_BUTTONS)?,
                ],
            )?;
            this.request(op::StepPreview, [task, input, 0, 0])?;
            Ok(())
        })
    }

    pub(super) fn open_item_selection(&mut self, choice: u32) -> Result<u32> {
        self.request(
            op::StartItemRoom,
            [call::LOAD_ITEM_SELECTION, choice, 121720, 0],
        )
    }

    pub(super) fn load_item_selection(&mut self, data: u32) -> Result<()> {
        self.with_frame(304, |this, frame_base| {
            let task: u32 = data;
            let frame = frame_base;
            this.init_effect_frame(frame)?;
            let animation = frame_base + 64;
            this.init_motion_scene(animation, 0, 0)?;
            let world = frame_base + 112;
            this.init_draw_world(world)?;
            let input = frame_base + 176;
            this.keys(input)?;
            this.put(
                input + 12,
                [
                    this.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
                    this.ram.read::<u16>(data::GAME_LANGUAGE)? as u32,
                    this.ram.read::<u16>(data::RELEASE_LANGUAGE)? as u32,
                    data::GAME_FLAGS,
                    data::CURRENT_STAGE,
                    data::LOADOUTS,
                    data::INVENTORY_STORAGE + 112,
                    data::EXTRA_ITEMS,
                    data::PROGRESS
                        + 12
                        + (this.ram.read::<u16>(data::MISSION_STATS + 16)? as u32) * 68,
                    data::INVENTORY_STORAGE,
                    this.ram.read::<u32>(data::PRIMARY_CAMERA)?,
                    data::AREA_MESHES,
                    153632,
                    task + 456,
                    task + 121312,
                    task + 13512,
                    data::LEGACY_FILES,
                    this.ram.read::<u32>(data::GRAPHICS_DEVICE)?,
                    data::MEDIA_ROOT,
                    text::STG_MODEL_ITEMSELECT_ITEM_BGM,
                    data::ACTIVE_CLOTH,
                    call::UPDATE_RESOURCE_READ,
                    frame,
                    animation,
                    world,
                    this.ram.read::<u32>(frame + 20)?,
                    this.ram.read::<u32>(frame + 28)?,
                ],
            )?;
            let action: u32 = this.request(op::StepItemRoom, [task, input, 0, 0])?;
            this.put(data::INPUT_CODES, this.ram.read::<u32>(input)?)?;
            if action == 1 {
                this.native_equipment_flames()?;
                this.start_sky_preset(1)?;
                let value1 = this.start_item_window()?;
                this.put(task + 40, value1)?;
            } else {
                if action == 2 {
                    this.request(op::StageFocus, [0, 0, 0, 0])?;
                    this.put(data::DRAW_STAGE_MODEL, 0u32)?;
                    this.put(data::STAGE_ACTIVE, 0i32)?;
                    this.stop_sky()?;
                    this.stop_item_window(this.ram.read::<u32>(task + 40)?)?;
                }
            }
            Ok(())
        })
    }

    pub(super) fn open_character_selection(&mut self, choice: u32, _arg1: i32) -> Result<u32> {
        let menu: u32 = self.request(
            op::StartHeroes,
            [
                call::LOAD_CHARACTER_MENU,
                choice,
                240,
                (if (self.ram.read::<u32>(data::PROGRESS + 8)? & 4) != 0 {
                    1
                } else {
                    if self.ram.read::<u16>(data::GAME_LANGUAGE)? != 0 {
                        2
                    } else {
                        0
                    }
                }) as u32,
            ],
        )?;
        self.put(menu + 108, 0u32)?;
        self.put(menu + 104, self.ram.read::<u32>(menu + 108)?)?;
        self.start_wind(0.1, 0., 3000)?;
        Ok(menu)
    }

    pub(super) fn character_part(&mut self, data: u32, redraw: bool) -> Result<()> {
        self.with_frame(384, |this, frame_base| {
            let frame = frame_base;
            this.init_effect_frame(frame)?;
            let sources = frame_base + 64;
            this.init_figure(sources)?;
            let animation = frame_base + 88;
            this.init_motion_scene(animation, 0, 0)?;
            let world = frame_base + 136;
            this.init_draw_world(world)?;
            let input = frame_base + 200;
            this.put(
                input,
                [
                    call::LOAD_CHARACTER_MENU,
                    call::DRAW_CHARACTER_PART,
                    call::UPDATE_RESOURCE_READ,
                ],
            )?;
            this.put(input + 12, [456u32, 128, 68, 560, 900, 416, 700, 464, 48])?;
            this.put(input + 48, [48u32, 224, 56])?;
            this.put(
                input + 60,
                [
                    data::GAME_FLAGS,
                    this.ram.read::<u16>(data::GAME_MODE)? as u32,
                    this.ram.read::<u16>(data::GAME_LANGUAGE)? as u32,
                    this.ram.read::<u16>(data::RELEASE_LANGUAGE)? as u32,
                    this.ram.read::<u32>(data::PRESSED_BUTTONS)?
                        | this.ram.read::<u32>(data::STICK_PRESSED)?,
                    this.ram.read::<u32>(data::CONFIRM_BUTTON)?,
                    this.ram.read::<u32>(data::CANCEL_BUTTON)?,
                ],
            )?;
            let value1 = this.get_timer(3)? as u32;
            this.put(
                input + 88,
                [
                    value1,
                    data::MISSION_STATS + 16,
                    data::STAGE_WIND,
                    this.ram.read::<u32>(data::PRIMARY_CAMERA)?,
                    data::PRIMARY_VIEW + 112,
                    data::PROJECTION,
                    data::BOUNDS_TRANSFORM,
                    data::LEGACY_FILES,
                    this.ram.read::<u32>(data::GRAPHICS_DEVICE)?,
                    data::ACTIVE_CLOTH,
                    frame,
                    sources,
                    animation,
                    world,
                ],
            )?;
            this.zero_memory(input + 144, 4)?;
            this.zero_memory(input + 148, 4)?;
            this.zero_memory(input + 152, 4)?;
            this.zero_memory(input + 156, 4)?;
            this.zero_memory(input + 160, 4)?;
            this.zero_memory(input + 164, 4)?;
            this.zero_memory(input + 168, 4)?;
            let action: u32 = this.request(op::StepHeroes, [data, input, u32::from(redraw), 0])?;
            if action != 0 {
                let menu: u32 = data;
                if this.ram.read::<u32>(menu + 104)? != 0 {
                    this.destroy_task(this.ram.read::<u32>(menu + 104)?)?;
                }
                if action == 1 {
                    let value2 = this.start_portrait_flame(
                        input + 144,
                        this.ram.read::<f32>(input + 160)?,
                        this.ram.read::<u32>(input + 164)? as i32,
                    )?;
                    this.put(menu + 104, value2)?;
                }
                if this.ram.read::<u32>(menu + 108)? != 0 {
                    this.destroy_task(this.ram.read::<u32>(menu + 108)?)?;
                }
                if action == 1 {
                    let value3 = this.start_portrait_haze(
                        input + 144,
                        this.ram.read::<f32>(input + 160)?,
                        this.ram.read::<u32>(input + 168)? as i32,
                    )?;
                    this.put(menu + 108, value3)?;
                }
            }
            Ok(())
        })
    }

    pub(super) fn open_options(&mut self, result: u32) -> Result<u32> {
        self.request(
            op::StartOptions,
            [call::RUN_LOCALIZED_OPTIONS, result, 3300, 0],
        )
    }

    pub(super) fn run_localized_options(&mut self, task: u32) -> Result<()> {
        self.with_frame(96, |this, frame_base| {
            let input = frame_base;
            this.put(input, this.ram.read::<u32>(data::INPUT_CODES)?)?;
            this.put(
                input + 4,
                [
                    this.ram.read::<u32>(data::SHARED_MENU_BUTTONS)? as u16,
                    this.ram.read::<u32>(data::SHARED_PRESSED)? as u16,
                    this.ram.read::<u32>(data::CONFIRM_BUTTON)? as u16,
                    this.ram.read::<u32>(data::CANCEL_BUTTON)? as u16,
                ],
            )?;
            this.keys(input + 12)?;
            this.put(
                input + 24,
                [
                    this.ram.read::<u32>(data::SHARED_BUTTONS)?
                        | this.ram.read::<u32>(data::SHARED_STICK_BUTTONS)?,
                    this.ram.read::<u32>(data::SHARED_PRESSED)?
                        | this.ram.read::<u32>(data::SHARED_STICK_PRESSED)?,
                    this.ram.read::<u32>(data::PRESSED_BUTTONS)?
                        | this.ram.read::<u32>(data::STICK_PRESSED)?,
                    data::GAME_FLAGS,
                    data::PLAYER_PORT,
                    data::GAME_SAVE + 24,
                    data::PROGRESS,
                    this.ram.read::<u16>(data::GAME_MODE)? as u32,
                    this.ram.read::<u16>(data::GAME_LANGUAGE)? as u32,
                    this.ram.read::<u16>(data::RELEASE_LANGUAGE)? as u32,
                    u32::from(this.ram.read::<u32>(data::ACTIVE_SAVE_TASK)? != 0),
                    call::DRAW_MENU_BACKDROP,
                    304,
                    call::OPTION_SOUND,
                    48,
                ],
            )?;
            let action: u32 = this.request(op::StepOptions, [task, input, 0, 0])?;
            if (action & 1) != 0 {
                this.begin_save(0)?;
            }
            if (action & 2) != 0 {
                this.begin_load(0)?;
            }
            if (action & 4) != 0 {
                this.apply_settings()?;
            }
            if (action & 8) != 0 {
                this.apply_regional_effects()?;
            }
            if (action & 16) != 0 {
                this.close_scene_bank(this.ram.read::<u32>(data::GAME_AUDIO)?)?;
                this.close_player_banks(this.ram.read::<u32>(data::GAME_AUDIO)?)?;
                this.close_stage_bank(this.ram.read::<u32>(data::GAME_AUDIO)?)?;
                this.clear_bank_cache(this.ram.read::<u32>(data::GAME_AUDIO)?)?;
            }
            if (action & 32) != 0 {
                this.stop_vibration(0)?;
                this.stop_vibration(1)?;
            }
            Ok(())
        })
    }

    pub(super) fn open_multiplayer_menu(&mut self, result: u32) -> Result<u32> {
        self.request(
            op::StartRoster,
            [call::LOAD_MULTIPLAYER_MENU, result, 2260, 0],
        )
    }

    pub(super) fn load_multiplayer_menu(&mut self, data: u32) -> Result<()> {
        let menu: u32 = data;
        self.request(op::LoadRoster, [0, 0, 0, 0])?;
        self.start_wind(0.1, 0., 3000)?;
        let value1 = self.start_menu_smoke(0xff200)?;
        self.put(menu + 48, value1)?;
        self.put(menu + 44, 0u32)?;
        self.put(menu + 40, self.ram.read::<u32>(menu + 44)?)?;
        self.put(menu, call::RUN_SELECTION)?;
        self.run_selection(data)?;
        Ok(())
    }

    pub(super) fn run_selection(&mut self, data: u32) -> Result<()> {
        self.with_frame(128, |this, frame_base| {
            let menu: u32 = data;
            let input = frame_base;
            this.keys(input)?;
            this.put(input + 12, 0u32)?;
            this.put(
                input + 16,
                [
                    this.ram.read::<u32>(data::MENU_BUTTONS + 4)? as u16,
                    this.ram.read::<u32>(data::PRESSED_BUTTONS + 4)? as u16,
                    this.ram.read::<u32>(data::CONFIRM_BUTTON)? as u16,
                    this.ram.read::<u32>(data::CANCEL_BUTTON)? as u16,
                ],
            )?;
            this.put(
                input + 24,
                [
                    this.ram.read::<u16>(data::GAME_MODE)? as u32,
                    data::GAME_FLAGS,
                    data::PROGRESS,
                    data::CHECK_BOTH_PADS,
                ],
            )?;
            this.put(
                input + 40,
                i32::from(this.ram.read::<i32>(data::PLAYER_PORT + 4)? == (-2)),
            )?;
            this.put(
                input + 44,
                [
                    data::MISSING_CONTROLLER,
                    data::WARNING_LAYOUTS,
                    call::DRAW_SELECTION_PART,
                    112,
                    112,
                    this.ram.read::<u32>(data::PRIMARY_CAMERA)?,
                    data::CURRENT_STAGE,
                    data::VERSUS_TIME_CHOICE,
                ],
            )?;
            this.put(
                input + 76,
                [data::MISSION_STATS + 16, data::MISSION_STATS + 44],
            )?;
            this.zero_memory(input + 84, 32)?;
            if this.menu_input_blocked()? != 0 {
                for entry in 0..2 {
                    let pad = input + entry * 12;
                    this.put(pad + 6, 0u16)?;
                    this.put(pad + 4, this.ram.read::<u16>(pad + 6)?)?;
                }
            }
            let actions: u32 = this.request(op::StepRoster, [input, 0, 0, 0])?;
            this.put(data::INPUT_CODES, this.ram.read::<u32>(input)?)?;
            let mut i: i32 = 0;
            while i < 2 {
                let flame = menu + 40 + (i as u32) * 4;
                if ((actions & ((1 << i) as u32)) != 0) && (this.ram.read::<u32>(flame)? != 0) {
                    this.destroy_task(this.ram.read::<u32>(flame)?)?;
                    this.put(flame, 0u32)?;
                }
                if (actions & ((4 << i) as u32)) != 0 {
                    let value1 =
                        this.start_portrait_flame(input + 84 + (i as u32) * 16, 14.5, 180)?;
                    this.put(flame, value1)?;
                }
                if (this.ram.read::<u32>(flame)? != 0) && ((actions & 16) != 0) {
                    this.put(
                        this.ram.read::<u32>(flame)? + 32,
                        this.ram.read::<f32>(this.ram.read::<u32>(flame)? + 32)?
                            + (this.ram.read::<f32>(input + 84 + (i as u32) * 16)?),
                    )?;
                }
                i += 1;
            }
            if (actions & 32) != 0 {
                this.change_game_mode(9)?;
            }
            if (actions & 64) != 0 {
                this.set_menu_repeat_block(0)?;
            }
            if (actions & 128) != 0 {
                this.stop_menu_smoke(this.ram.read::<u32>(menu + 48)?)?;
            }
            if (actions & 256) != 0 {
                this.destroy_task(this.ram.read::<u32>(data::STAGE_WIND)?)?;
                this.put(data::STAGE_WIND, 0u32)?;
            }
            Ok(())
        })
    }

    pub(super) fn layer(&mut self, origin: u32, width: f32, count: u32) -> Result<u32> {
        self.with_frame(32, |this, frame_base| {
            let input = frame_base;
            this.put(input, [call::PORTRAIT, call::MENUS_PORTRAIT, origin])?;
            this.put(input + 12, width)?;
            this.put(input + 16, count)?;
            this.request(op::HeroLayer, [input, 0, 0, 0])
        })
    }

    pub(super) fn menus_layer(&mut self, origin: u32, width: f32, count: u32) -> Result<u32> {
        self.with_frame(32, |this, frame_base| {
            let input = frame_base;
            this.put(
                input,
                [call::MENUS_PORTRAIT_2, call::MENUS_PORTRAIT_3, origin],
            )?;
            this.put(input + 12, width)?;
            this.put(input + 16, count)?;
            this.request(op::HeroLayer, [input, 1, 0, 0])
        })
    }

    pub(super) fn menus_layer_2(&mut self, origin: u32, width: f32, count: u32) -> Result<u32> {
        self.with_frame(32, |this, frame_base| {
            let input = frame_base;
            this.put(
                input,
                [call::MENUS_PORTRAIT_4, call::MENUS_PORTRAIT_5, origin],
            )?;
            this.put(input + 12, width)?;
            this.put(input + 16, count)?;
            this.request(op::HeroLayer, [input, 2, 0, 0])
        })
    }

    pub(super) fn start_portrait_flame(
        &mut self,
        origin: u32,
        width: f32,
        count: i32,
    ) -> Result<u32> {
        self.layer(origin, width, count as u32)
    }

    pub(super) fn start_portrait_haze(
        &mut self,
        origin: u32,
        width: f32,
        count: i32,
    ) -> Result<u32> {
        self.menus_layer(origin, width, count as u32)
    }

    pub(super) fn start_menu_smoke(&mut self, depth: i32) -> Result<u32> {
        self.menus_layer_2(0, 0., depth as u32)
    }

    pub(super) fn stop_menu_smoke(&mut self, smoke: u32) -> Result<()> {
        self.put(smoke + 3540, 1i16)?;
        Ok(())
    }

    pub(super) fn start_window_lights(&mut self) -> Result<u32> {
        self.request(
            op::StartWindows,
            [self.ram.read::<i16>(data::CURRENT_STAGE)? as u32, 0, 0, 0],
        )
    }

    pub(super) fn start_item_window(&mut self) -> Result<u32> {
        self.request(op::StartWindows, [0, 1, 0, 0])
    }

    pub(super) fn stop_item_window(&mut self, window: u32) -> Result<()> {
        self.put(window + 32, 1i16)?;
        Ok(())
    }

    pub(super) fn portrait(&mut self, task: u32, layer: u32, advance: bool) -> Result<()> {
        self.with_frame(64, |this, frame| {
            this.init_effect_frame(frame)?;
            let end = this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1;
            this.request(
                op::StepHeroLayer,
                [task, layer, u32::from(advance) | end << 1, frame],
            )?;
            Ok(())
        })
    }
}
