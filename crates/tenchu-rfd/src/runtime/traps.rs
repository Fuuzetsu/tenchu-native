use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn init_figure(&mut self, object_ptr: u32) -> Result<()> {
        self.put(object_ptr, data::ACTIVE_CLOTH)?;
        self.put(object_ptr + 4, self.ram.read::<u32>(data::GRAPHICS_DEVICE)?)?;
        self.put(object_ptr + 8, data::MODEL_RESOURCES)?;
        self.put(object_ptr + 12, data::MODEL_FILES)?;
        self.put(
            object_ptr + 16,
            self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
        )?;
        Ok(())
    }

    pub(super) fn init_scenery_frame(&mut self, object_ptr: u32) -> Result<()> {
        self.put(object_ptr, self.ram.read::<u32>(data::GRAPHICS_DEVICE)?)?;
        self.put(object_ptr + 4, data::LEGACY_FILES)?;
        self.put(object_ptr + 8, 0u32)?;
        self.put(object_ptr + 12, 0u32)?;
        self.put(object_ptr + 16, data::BOUNDS_TRANSFORM)?;
        self.put(object_ptr + 20, 0u32)?;
        self.put(object_ptr + 24, 0u32)?;
        self.put(object_ptr + 28, 0u32)?;
        self.put(
            object_ptr + 32,
            self.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
        )?;
        self.put(
            object_ptr + 36,
            self.ram.read::<u32>(data::STAGE_SIGNALS)? & 1,
        )?;
        self.put(
            object_ptr + 40,
            self.ram.read::<i32>(data::STAGE_ACTIVE)? as u32,
        )?;
        self.put(object_ptr + 44, self.ram.read::<u32>(data::MISSION_FLAGS)?)?;
        self.put(
            object_ptr + 48,
            self.ram.read::<u32>(data::ACTIVE_AREA_MASK)?,
        )?;
        self.put(
            object_ptr + 52,
            self.ram.read::<i8>(data::STAGE_EVENT_INDEX)? as i32,
        )?;
        self.put(
            object_ptr + 56,
            self.ram.read::<i8>(data::CURRENT_AREA)? as i32,
        )?;
        self.put(
            object_ptr + 60,
            self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
        )?;
        self.put(object_ptr + 64, self.ram.read::<u32>(data::PLAYER_ACTORS)?)?;
        self.init_area_activity(object_ptr + 68)?;
        self.put(
            object_ptr + 112,
            self.ram.read::<u32>(data::GAME_FLAGS)? & 0x80000000,
        )?;
        self.put(object_ptr + 116, 0u32)?;
        self.put(object_ptr + 120, data::ACTIVE_CLOTH)?;
        self.put(object_ptr + 124, 0u32)?;
        self.put(
            object_ptr + 128,
            [
                self.ram.read::<u32>(data::CAMERA_CONTROLLERS)?,
                self.ram.read::<u32>(data::CAMERA_CONTROLLERS + 4)?,
            ],
        )?;
        self.put(object_ptr + 136, data::STAGE_EFFECT_FLAGS)?;
        self.put(object_ptr + 140, self.ram.read::<u32>(data::STAGE_SIGNALS)?)?;
        self.put(
            object_ptr + 144,
            self.ram.read::<i8>(data::GAME_SAVE + 28)? as i32,
        )?;
        self.put(
            object_ptr + 148,
            self.ram.read::<i8>(data::STAGE7_CURRENT_AREA)? as i32,
        )?;
        self.put(
            object_ptr + 152,
            if self.ram.read::<u32>(data::MISSION)? != 0 {
                self.ram
                    .read::<u32>(self.ram.read::<u32>(data::MISSION)? + 60)?
            } else {
                0
            },
        )?;
        self.put(
            object_ptr + 156,
            self.ram.read::<u16>(data::GAME_MODE)? as u32,
        )?;
        self.put(
            object_ptr + 160,
            self.ram.read::<u16>(data::REGIONAL_EFFECT_MODE)? as u32,
        )?;
        self.put(
            object_ptr + 164,
            self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
        )?;
        Ok(())
    }

    pub(super) fn traps_run(&mut self, kind: u32, task: u32) -> Result<u32> {
        self.with_frame(1104, |this, frame_base| {
            let motion = frame_base;
            this.init_motion_scene(motion, 0, 0)?;
            let draw = frame_base + 48;
            this.init_draw_world(draw)?;
            let figure = frame_base + 112;
            this.init_figure(figure)?;
            let scene = frame_base + 136;
            this.init_scenery_frame(scene)?;
            this.put(scene + 8, motion)?;
            this.put(scene + 12, draw)?;
            this.put(scene + 116, figure)?;
            let effects = frame_base + 304;
            this.init_effect_frame(effects)?;
            this.put(
                effects + 60,
                this.ram.read::<u32>(data::GAME_FLAGS)? & 0x80000000,
            )?;
            let commands = frame_base + 368;

            let lights = frame_base + 944;

            let frame = frame_base + 1008;
            this.init_trap_frame(frame)?;
            this.put(frame + 48, data::PROJECTION)?;
            this.put(frame + 52, data::PRIMARY_VIEW + 112)?;
            this.put(frame + 56, effects)?;
            this.put(frame + 60, lights)?;
            this.put(frame + 64, commands)?;
            let mut resume: u32 = 0;
            loop {
                let reply: u32 =
                    this.request(op::StageTraps, [scene, frame, task, kind | (resume << 8)])?;
                if kind == 0 {
                    return Ok(reply);
                }
                let mut i: u32 = 0;
                while i < (reply & 255) {
                    let value = frame_base + 1080;
                    this.copy(value, commands + i * 12, 12)?;
                    let body: u32 = this.ram.read::<u32>(value + 4)?;
                    'switch: {
                        match this.ram.read::<u32>(value)? {
                            1 => {
                                this.register_actor(body)?;
                            }
                            2 => {
                                this.unregister_actor(body)?;
                            }
                            3 => {
                                this.play_actor_sound(
                                    this.ram.read::<u32>(value + 8)? as u16,
                                    body,
                                )?;
                            }
                            4 => {
                                this.create_smoke_ball(0, this.ram.read::<u32>(value + 4)?)?;
                            }
                            5 => {
                                this.play_item_sound(body, 18, 3, 10)?;
                            }
                            6 => {
                                this.create_item_light(this.ram.read::<u32>(value + 4)?)?;
                            }
                            7 => {
                                this.shake_camera(-1, 0, 0, this.ram.read::<u32>(value + 4)?)?;
                            }
                            8 => {
                                this.start_item_explosion(body, this.ram.read::<u32>(value + 8)?)?;
                            }
                            9 => {
                                let arrow: u32 = this.allocate_weapon_effect(
                                    this.ram.read::<u32>(value + 8)? as i32,
                                    0,
                                    0,
                                    this.ram.read::<u32>(value + 4)?,
                                )?;
                                this.put(arrow + 588, this.ram.read::<u32>(arrow + 588)? | 2)?;
                                this.copy(arrow + 620, this.ram.read::<u32>(value + 4)? + 160, 16)?;
                                break 'switch;
                            }
                            10 => {
                                let value1 = this.spawn_item_by_code(
                                    this.ram.read::<u32>(value + 4)?,
                                    this.ram.read::<u32>(value + 8)? as i32,
                                    10,
                                )?;
                                this.put(this.ram.read::<u32>(value + 4)? + 188, value1)?;
                            }
                            _ => {
                                return Err(this.failure(
                                    text::INVALID_TRAP_EFFECT,
                                    this.ram.read::<u32>(value)?,
                                ));
                            }
                        }
                    }
                    i += 1;
                }
                resume = reply >> 8;
                if resume == 0 {
                    return Ok(0);
                }
            }
        })
    }

    pub(super) fn init_trap_frame(&mut self, object_ptr: u32) -> Result<()> {
        self.put(
            object_ptr,
            [
                call::EMPTY_TASK,
                call::LOAD_STAGE_TRAPS,
                call::UPDATE_STAGE_TRAPS,
                call::REDRAW_STAGE_TRAPS,
                call::RELEASE_STAGE_TRAPS,
                call::DRAW_TRAP_SHADOWS,
                call::UPDATE_GAS_TRAP,
                call::UPDATE_MAGMA_TRAP,
                call::FIRE_TRAP_CANNON,
                call::FIRE_ITEM_CANNON,
            ],
        )?;
        self.put(object_ptr + 40, data::LAYOUT)?;
        self.put(object_ptr + 44, data::LEGACY_EQUIPMENT + 36244)?;
        Ok(())
    }

    pub(super) fn start_stage_traps(&mut self) -> Result<u32> {
        self.traps_run(0, 0)
    }
}
