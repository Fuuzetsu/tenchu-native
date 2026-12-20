use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn run_game_over(&mut self, data: u32) -> Result<()> {
        let flow: u32 = data;
        let mut previous: u32 = 0;
        let mut result: u32 = 0;
        loop {
            let mut flags: u32 = (self.ram.read::<u16>(data::MISSION_STATS + 16)? as u32)
                | ((self.ram.read::<u16>(data::GAME_MODE)? as u32) << 16);
            if (self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000) != 0 {
                flags |= 256;
            }
            if ((self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000) == 0)
                && ((self.ram.read::<i8>(data::GAME_SAVE + 28)? as i32) <= 1)
            {
                flags |= 512;
            }
            if ((self.ram.read::<u32>(flow + 40)? == 3) && (self.ram.read::<u32>(flow + 60)? != 0))
                && ((self
                    .ram
                    .read::<f32>(self.ram.read::<u32>(flow + 60)? + 72)?)
                    < 1.)
            {
                flags |= 1024;
            }
            if self.ram.read::<u32>(flow + 40)? == 32 {
                flags |= ((self.ram.read::<u16>(data::MISSION_STATS + 16)? as u32) & 3) << 11;
            }
            previous = self.request(op::GameOver, [data, flags, previous, result])?;
            match previous {
                2 => {
                    self.put(data::CAMERAS + 972, 1f32)?;
                    self.put(
                        data::CAMERAS + 956,
                        self.ram.read::<f32>(data::CAMERAS + 972)?,
                    )?;
                    return Ok(());
                }
                20 => {
                    self.put(
                        data::GAME_FLAGS,
                        self.ram.read::<u32>(data::GAME_FLAGS)? | 0x1000000,
                    )?;
                    self.put(
                        data::SCREEN_EFFECTS,
                        self.ram.read::<u32>(data::SCREEN_EFFECTS)? & (!7u32),
                    )?;
                }
                22 => {
                    self.put(
                        data::STAGE_SIGNALS,
                        self.ram.read::<u32>(data::STAGE_SIGNALS)? | 1,
                    )?;
                    self.remove_player(self.ram.read::<u32>(flow + 60)?)?;
                    self.put(flow + 60, 0u32)?;
                    if (self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000) != 0 {
                        self.remove_player(self.ram.read::<u32>(flow + 64)?)?;
                        self.put(flow + 64, 0u32)?;
                    }
                    self.stop_enemies(0)?;
                    self.stop_weapon_effects()?;
                    self.set_clear_event_finished(1)?;
                    self.stop_sky()?;
                    self.release_camera_controllers()?;
                }
                23 => {
                    result = self.release_stage()? as u32;
                }
                24 => {
                    self.stop_footprints()?;
                    self.stop_body_contacts()?;
                    self.release_collision()?;
                    self.release_mission_scene(self.ram.read::<i16>(data::CURRENT_STAGE)? as i32)?;
                    self.release_scene(1)?;
                    self.put(data::CAMERAS + 972, 0f32)?;
                    self.put(
                        data::CAMERAS + 956,
                        self.ram.read::<f32>(data::CAMERAS + 972)?,
                    )?;
                    return Ok(());
                }
                30 => {
                    self.change_game_mode(6)?;
                }
                31 => {
                    self.start_scene_load(20, flow + 80)?;
                    self.prepare_mission_menu()?;
                    self.put(
                        data::GAME_FLAGS,
                        self.ram.read::<u32>(data::GAME_FLAGS)? & (!0x4000000),
                    )?;
                    return Ok(());
                }
                32..=34 => {
                    let result_2: u32 = flow + 48;
                    self.store_equipment(0)?;
                    self.save_inventory(0)?;
                    self.set_environment(
                        ((100u32.wrapping_add(previous)).wrapping_sub(32)) as i32,
                    )?;
                    self.open_defeat(result_2, previous.wrapping_sub(32))?;
                    return Ok(());
                }
                35 | 36 => {
                    self.release_scene(20)?;
                    if previous == 36 {
                        self.restore_retry_inventory()?;
                    }
                }
                100 => {
                    result = self.save_after_mission(flow)? as u32;
                }
                101 => {
                    result = self.mission_save_finished(flow)? as u32;
                }
                102 => {
                    self.put(
                        data::GAME_FLAGS,
                        self.ram.read::<u32>(data::GAME_FLAGS)? | 0x1000000,
                    )?;
                    self.return_to_title(data)?;
                    if (self.ram.read::<i16>(data::CURRENT_STAGE)? as i32) == 28 {
                        self.put(data::TITLE_RETURN, 1i32)?;
                    }
                    return Ok(());
                }
                103 => {
                    self.put(
                        data::SCREEN_EFFECTS,
                        self.ram.read::<u32>(data::SCREEN_EFFECTS)? & (!7u32),
                    )?;
                    self.finish_fade(1)?;
                    self.put(
                        data::SCREEN_EFFECTS,
                        self.ram.read::<u32>(data::SCREEN_EFFECTS)? | 32,
                    )?;
                    self.prepare_mission_menu()?;
                    self.set_fog(4000., 5000., 1.)?;
                    self.put(
                        data::SCREEN_EFFECTS,
                        self.ram.read::<u32>(data::SCREEN_EFFECTS)? | 32,
                    )?;
                    return Ok(());
                }
                200 => {
                    let value1 = self.rust_task(op::ItemRoute)?;
                    self.change_mission_process(data, value1)?;
                    self.change_game_mode(8)?;
                    return Ok(());
                }
                _ => {
                    return Ok(());
                }
            }
        }
    }

    pub(super) fn prompt(&mut self, task: u32) -> Result<()> {
        let mut flags: u32 = 0;
        if self.ram.read::<u32>(data::PRESSED_BUTTONS)?
            & self.ram.read::<u32>(data::CONFIRM_BUTTON)?
            != 0
        {
            flags |= 2;
        }
        if self.ram.read::<u32>(data::PRESSED_BUTTONS)?
            & self.ram.read::<u32>(data::CANCEL_BUTTON)?
            != 0
        {
            flags |= 4;
        }
        if (self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000) != 0 {
            flags |= 8;
        }
        match self.request(
            op::StepContinue,
            [
                task,
                self.ram.read::<u32>(data::PLAYER_ACTORS)?,
                flags,
                self.ram.read::<u16>(data::GAME_MODE)? as u32,
            ],
        )? {
            1 => {
                self.put(
                    data::TIMER_FLAGS,
                    self.ram.read::<u32>(data::TIMER_FLAGS)? | 1,
                )?;
                self.put(
                    data::CONTROL_LOCKS,
                    self.ram.read::<u32>(data::CONTROL_LOCKS)? | 7,
                )?;
            }
            2 => {
                self.put(
                    data::TIMER_FLAGS,
                    self.ram.read::<u32>(data::TIMER_FLAGS)? & (!1u32),
                )?;
                self.put(
                    data::CONTROL_LOCKS,
                    self.ram.read::<u32>(data::CONTROL_LOCKS)? & (!7u32),
                )?;
            }
            _ => {}
        }
        Ok(())
    }

    pub(super) fn start_continue(&mut self, result: u32) -> Result<u32> {
        self.put(
            data::CONTROL_LOCKS,
            self.ram.read::<u32>(data::CONTROL_LOCKS)? | 8,
        )?;
        self.request(op::ContinuePrompt, [call::PROMPT, result, 0, 0])
    }

    pub(super) fn open_defeat(&mut self, result: u32, hero: u32) -> Result<()> {
        self.request(
            op::OpenDefeat,
            [
                result,
                hero,
                self.ram.read::<u32>(data::CALLBACKS + hero * 4)?,
                0,
            ],
        )?;
        Ok(())
    }

    pub(super) fn defeat_scene(&mut self, task: u32, kind: u32) -> Result<()> {
        self.with_frame(320, |this, frame_base| {
            let motion = frame_base;
            this.init_motion_scene(motion, 0, 0)?;
            let world = frame_base + 48;
            this.init_draw_world(world)?;
            let figure = frame_base + 112;
            this.init_figure(figure)?;
            let effects = frame_base + 136;
            this.init_effect_frame(effects)?;
            let input = frame_base + 200;
            this.put(
                input,
                [
                    this.ram.read::<u16>(data::GAME_LANGUAGE)? as u32,
                    this.ram.read::<u32>(data::PRESSED_BUTTONS)?,
                    this.ram.read::<u32>(data::CONFIRM_BUTTON)?,
                    this.ram.read::<u32>(data::CANCEL_BUTTON)?,
                    data::GAME_FLAGS,
                    data::STAGE_SIGNALS,
                    this.ram.read::<u32>(data::PRIMARY_CAMERA)?,
                    data::AREA_MESHES,
                    153632,
                    this.ram.read::<u32>(data::GRAPHICS_DEVICE)?,
                    data::MEDIA_ROOT,
                    text::STG_MODEL_GAMEOVER3_GAMEOVER3_BGM,
                    text::STG_MODEL_GAMEOVER3_SUSUKI_BGM,
                    data::LEGACY_FILES,
                    data::ACTIVE_CLOTH,
                    data::BOUNDS_TRANSFORM,
                    figure,
                    motion,
                    world,
                    effects,
                    data::DIALOG,
                    data::CALLBACKS,
                    call::TEXT,
                    call::TICK_PROMPT,
                    call::UPDATE_RESOURCE_READ,
                    data::SAVED_FOG_COLOR,
                    data::PRIMARY_VIEW + 112,
                    this.ram.read::<u32>(data::ACTIVE_VIEW)? + 112,
                    data::PROJECTION,
                ],
            )?;
            let action: u32 = this.request(op::DefeatScene, [task, kind, input, 0])?;
            // results/rikimaru_scene.cpp returns a camera pointer. Tesshu
            // returns commands. His load command selects layer preset 28
            // (stage_layers.cpp), whose state has no readers in this build.
            match (kind, action) {
                (_, 0) | (2, 1) => {}
                (0, shot) => {
                    this.start_scene_smoke(shot + 80, task + 76, task + 92, 0)?;
                }
                (2, _) => this.put(data::EFFECT_VIEW_INDEX, this.ram.read::<u32>(effects + 4)?)?,
                _ => {}
            }
            Ok(())
        })
    }

    pub(super) fn setup_failure(&mut self) -> Result<()> {
        self.put(data::DIALOG, 0i32)?;
        self.put(data::DIALOG + 4, [48i16, 184, 544, 112])?;
        self.put(data::DIALOG + 12, 0x4ffffff_i32)?;
        self.put(
            data::CALLBACKS,
            [
                call::DEFEAT,
                call::FAILURE_DEFEAT,
                call::FAILURE_DEFEAT_2,
                call::FAILURE_DEFEAT_3,
                call::FAILURE_DEFEAT_4,
                call::FAILURE_DEFEAT_5,
                call::FAILURE_DEFEAT_6,
                call::FAILURE_DEFEAT_7,
                call::FAILURE_DEFEAT_8,
                call::FAILURE_DEFEAT_9,
                call::FAILURE_DEFEAT_10,
                call::FAILURE_DEFEAT_11,
                call::FAILURE_DEFEAT_12,
                call::FAILURE_DEFEAT_13,
                call::FAILURE_DEFEAT_14,
                call::FAILURE_DEFEAT_15,
            ],
        )?;
        Ok(())
    }
}
