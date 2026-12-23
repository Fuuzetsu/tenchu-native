use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn set_area_mesh_names(&mut self) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let directory = frame_base;
            this.request(
                op::AreaDirectory,
                [
                    this.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                    directory,
                    0,
                    0,
                ],
            )?;
            for entry in 0..8 {
                let mesh = data::AREA_MESHES + entry * 153632;
                this.set_name(mesh, directory)?;
            }
            Ok(())
        })
    }

    pub(super) fn init_area_loading(&mut self) -> Result<()> {
        self.request(op::ResetAreas, [data::LOADED_AREAS, 0, 0, 0])?;
        self.put(data::AREA_LOAD_ACTIVE, 0i8)?;
        self.put(
            data::AREA_LOAD_STEP,
            self.ram.read::<i8>(data::AREA_LOAD_ACTIVE)? as u8,
        )?;
        self.put(data::PENDING_AREA, -1i8)?;
        Ok(())
    }

    pub(super) fn advance(&mut self, operation: u32, id: i32) -> Result<i32> {
        self.with_frame(144, |this, frame_base| {
            let io = frame_base;
            this.zero_memory(io, 4)?;
            this.zero_memory(io + 4, 4)?;
            this.zero_memory(io + 8, 4)?;
            this.zero_memory(io + 12, 4)?;
            this.zero_memory(io + 16, 4)?;
            this.zero_memory(io + 20, 4)?;
            this.zero_memory(io + 24, 4)?;
            this.zero_memory(io + 28, 4)?;
            this.zero_memory(io + 32, 8)?;
            this.zero_memory(io + 40, 16)?;
            this.zero_memory(io + 56, 4)?;
            this.zero_memory(io + 60, 4)?;
            this.zero_memory(io + 64, 4)?;
            this.zero_memory(io + 68, 4)?;
            this.zero_memory(io + 72, 4)?;
            this.zero_memory(io + 76, 4)?;
            this.zero_memory(io + 80, 64)?;
            this.put(io, this.ram.read::<i16>(data::CURRENT_STAGE)? as u32)?;
            this.put(
                io + 4,
                this.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
            )?;
            this.put(io + 8, this.ram.read::<u32>(data::DISPLAY_FLAGS)?)?;
            this.put(io + 12, this.ram.read::<i8>(data::READY)? as u32)?;
            this.put(io + 16, this.ram.read::<i32>(data::STAGE_LOAD_STEP)? as u32)?;
            this.put(io + 20, this.ram.read::<i8>(data::STAGE_SLOT_INDEX)? as u32)?;
            this.put(
                io + 24,
                if (this.ram.read::<u32>(data::MISSION)? != 0)
                    && ((this
                        .ram
                        .read::<u32>(this.ram.read::<u32>(data::MISSION)? + 60)?)
                        != 0)
                {
                    this.ram.read::<f32>(
                        this.ram
                            .read::<u32>(this.ram.read::<u32>(data::MISSION)? + 60)?
                            + 32,
                    )?
                } else {
                    0.
                },
            )?;
            this.put(io + 28, data::AREA_SLOTS)?;
            this.memcpy(io + 32, data::LOADED_AREAS, 8)?;
            this.memcpy(io + 40, data::AREA_DRAW_MODES, 16)?;
            let action: i32 = (this.request(operation, [io, id as u32, 0, 0])?) as i32;
            if action == 2 {
                this.close(data::AREA_MESHES + (this.ram.read::<i32>(io + 64)? as u32) * 153632)?;
            }
            if (action == 3) || (action == 2) {
                if (this.landscape_open(
                    data::AREA_MESHES + (this.ram.read::<i32>(io + 64)? as u32) * 153632,
                    this.ram.read::<u32>(data::GRAPHICS_DEVICE)?,
                    io + 80,
                )?) != 0
                {
                    this.request(op::AreaOpened, [io, 0, 0, 0])?;
                }
            } else {
                if action == 4 {
                    this.request(
                        op::ReadBindings,
                        [
                            this.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                            this.ram.read::<i32>(io + 68)? as u32,
                            this.ram.read::<u32>(
                                data::AREA_SLOTS + (this.ram.read::<i32>(io + 64)? as u32) * 8 + 4,
                            )?,
                            data::READY,
                        ],
                    )?;
                }
            }
            if this.ram.read::<i32>(io + 72)? >= 0 {
                let mesh: u32 =
                    data::AREA_MESHES + (this.ram.read::<i32>(io + 64)? as u32) * 153632;
                this.put(
                    data::AREA_DRAW_MESHES + (this.ram.read::<i32>(io + 72)? as u32) * 4,
                    mesh,
                )?;
                this.init_stage_draw(
                    data::AREA_DRAW_NODES + (this.ram.read::<i32>(io + 72)? as u32) * 107800,
                    mesh,
                    i32::from(
                        ((this
                            .ram
                            .read::<u16>(io + 40 + (this.ram.read::<i32>(io + 72)? as u32) * 2)?)
                            as i32)
                            == 2,
                    ),
                )?;
            }
            this.put(data::STAGE_LOAD_STEP, this.ram.read::<u32>(io + 16)? as i32)?;
            this.put(data::STAGE_SLOT_INDEX, this.ram.read::<u32>(io + 20)? as i8)?;
            this.put(data::AREA_LOAD_STEP, this.ram.read::<i32>(io + 56)? as u8)?;
            this.put(data::PENDING_AREA, this.ram.read::<i32>(io + 60)? as i8)?;
            this.put(
                data::AREA_LOAD_ACTIVE,
                i8::from(this.ram.read::<i32>(io + 60)? != (-1)),
            )?;
            this.memcpy(data::LOADED_AREAS, io + 32, 8)?;
            this.memcpy(data::AREA_DRAW_MODES, io + 40, 16)?;
            if this.ram.read::<i32>(io + 76)? != 0 {
                this.request_checkpoint()?;
            }
            Ok(i32::from(action == 1))
        })
    }

    pub(super) fn load_initial_areas(&mut self) -> Result<i32> {
        self.advance(op::InitialAreas, -1)
    }

    pub(super) fn load_area_geometry(&mut self) -> Result<i32> {
        self.advance(op::ReplaceArea, -1)
    }

    pub(super) fn request_area(&mut self, area: i8) -> Result<()> {
        self.advance(op::AreaRequest, area as i32)?;
        Ok(())
    }

    pub(super) fn finish_area_load(&mut self) -> Result<()> {
        self.advance(op::AreaUpdate, -1)?;
        Ok(())
    }

    pub(super) fn area_queue_empty(&mut self) -> Result<i8> {
        Ok(self.request(op::AreaEmpty, [0, 0, 0, 0])? as i8)
    }

    pub(super) fn wait_for_area_loads(&mut self) -> Result<i32> {
        self.advance(op::AreaUpdate, -1)?;
        Ok(i32::from(
            (self.ram.read::<i8>(data::AREA_LOAD_ACTIVE)? == 0) && (self.area_queue_empty()? != 0),
        ))
    }

    pub(super) fn check_area_transition(&mut self, destination: i8) -> Result<()> {
        let fade: i32 = (self.request(
            op::AreaTransition,
            [
                self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                destination as u32,
                data::LOADED_AREAS,
                data::GAME_FLAGS,
            ],
        )?) as i32;
        if fade != 0 {
            self.start_fade(15, fade)?;
        }
        Ok(())
    }

    pub(super) fn init_hooks(&mut self, object_ptr: u32) -> Result<()> {
        self.put(object_ptr, self.ram.read::<u32>(data::STAGE_FALL_ZONE)?)?;
        self.put(
            object_ptr + 4,
            self.ram.read::<u32>(data::SELECT_ENEMY_LAYER)?,
        )?;
        self.put(
            object_ptr + 8,
            self.ram.read::<u32>(data::DRAW_STAGE_MODEL)?,
        )?;
        self.put(
            object_ptr + 12,
            self.ram.read::<u32>(data::STAGE_ACTOR_RESPONSE)?,
        )?;
        Ok(())
    }

    pub(super) fn install(&mut self) -> Result<()> {
        self.with_frame(32, |this, frame_base| {
            let hooks = frame_base;
            this.init_hooks(hooks)?;
            let layer = frame_base + 16;
            this.put(
                layer,
                [
                    this.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
                    data::STAGE5_AREA_LAYER,
                    data::STAGE5_DRAW_MASKS,
                ],
            )?;
            if (this.request(
                op::MountScene,
                [
                    this.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                    hooks,
                    data::FUNCTIONS,
                    layer,
                ],
            )?) != 0
            {
                this.put(data::STAGE5_DRAW_TABLE, data::STAGE5_DRAW_MASKS)?;
            }
            this.put(data::STAGE_FALL_ZONE, this.ram.read::<u32>(hooks)?)?;
            this.put(data::SELECT_ENEMY_LAYER, this.ram.read::<u32>(hooks + 4)?)?;
            this.put(data::DRAW_STAGE_MODEL, this.ram.read::<u32>(hooks + 8)?)?;
            this.put(
                data::STAGE_ACTOR_RESPONSE,
                this.ram.read::<u32>(hooks + 12)?,
            )?;
            Ok(())
        })
    }

    pub(super) fn load_stage(&mut self) -> Result<i32> {
        self.with_frame(48, |this, frame_base| {
            let io = frame_base;
            this.put(
                io,
                [
                    this.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                    this.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
                    data::STAGE_LOAD_STEP,
                    data::CAMERA_STEP,
                    data::MAP_READY,
                    data::HEIGHT_MAP_SPACING,
                ],
            )?;
            let actors = frame_base + 32;
            this.put(
                actors,
                [
                    this.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
                    this.ram.read::<u16>(data::MISSION_STATS + 44)? as u32,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
                ],
            )?;
            let mut action: u32;
            loop {
                action = this.request(op::LoadStage, [io, actors, 0, 0])?;
                if !(action == 2) {
                    break;
                }
                this.reset_mission_script()?;
            }
            if action == 0 {
                return Ok(0);
            }
            this.clear_view_boxes()?;
            if action == 3 {
                this.set_area_mesh_names()?;
                this.install()?;
            }
            if this.load_initial_areas()? == 0 {
                return Ok(0);
            }
            let jobs: u32 = this.request(
                op::StageReady,
                [
                    this.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                    this.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
                    0,
                    0,
                ],
            )?;
            if (jobs & 1) != 0 {
                this.create_doors()?;
            }
            if (jobs & 2) != 0 {
                this.init_shard_slots()?;
            }
            if (jobs & 4) != 0 {
                this.create_stage4_gate()?;
            }
            if (jobs & 8) != 0 {
                this.create_stage30_gate()?;
            }
            if (jobs & 16) != 0 {
                this.native_place_flames(10)?;
            }
            if (jobs & 32) != 0 {
                this.native_place_flames(12)?;
            }
            if (jobs & 64) != 0 {
                this.put(
                    data::STAGE9_EVENT_BINDINGS,
                    this.ram.read::<u32>(data::AREA_SLOTS + 12)?,
                )?;
            }
            if (jobs & 128) != 0 {
                this.put(data::STAGE9_EVENT_BINDINGS, 0u32)?;
            }
            Ok(1)
        })
    }

    pub(super) fn native_swap_heights(&mut self, index: i32) -> Result<i32> {
        Ok((self.request(
            op::ReplaceHeights,
            [
                self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                index as u32,
                data::SWAP_READY,
                data::MISSION_FLAGS,
            ],
        )?) as i32)
    }

    pub(super) fn native_change_area(&mut self, stage: i32, index: i32) -> Result<i32> {
        self.with_frame(16, |this, frame_base| {
            let io = frame_base;
            this.put(io, [data::MISSION_FLAGS, data::LOADED_AREAS])?;
            let mut result: u32 = 0;
            loop {
                let action: u32 =
                    this.request(op::SwitchAreas, [stage as u32, index as u32, io, result])?;
                if action < 2 {
                    return Ok(action as i32);
                }
                if action == 3 {
                    this.put(data::AREA_LOAD_STEP, 0u8)?;
                }
                result = (1
                    + (if action == 2 {
                        this.wait_for_area_loads()?
                    } else {
                        this.load_area_geometry()?
                    })) as u32;
            }
        })
    }

    pub(super) fn finish_area_transition(&mut self) -> Result<i32> {
        let value1 = self.fade_complete()? as u32;
        if self.request(
            op::EndTransition,
            [
                data::GAME_FLAGS,
                data::MISSION_FLAGS,
                data::TIMER_FLAGS,
                value1,
            ],
        )? == 0
        {
            return Ok(0);
        }
        self.set_player_control_lock(0)?;
        Ok(1)
    }

    pub(super) fn native_arrive(&mut self, stage: i32, index: i32) -> Result<()> {
        self.with_frame(48, |this, frame_base| {
            let p: u32 = this
                .ram
                .read::<u32>(this.ram.read::<u32>(data::MISSION)? + 60)?;
            let io = frame_base;
            this.put(
                io,
                [
                    p + 768,
                    p + 600,
                    p + 288 + 4,
                    p + 616,
                    p + 272,
                    p + 32,
                    data::STAGE_EVENT_FLAGS,
                    data::MISSION_FLAGS,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                ],
            )?;
            let action: u32 = this.request(op::Relocate, [stage as u32, index as u32, io, 0])?;
            this.host.regroup(&mut this.ram, p)?;
            if (action & 256) != 0 {
                this.reset_camera_controller(
                    this.ram.read::<u32>(data::CAMERA_CONTROLLERS)?,
                    this.ram.read::<u32>(data::PLAYER_ACTORS)? + 600,
                    this.ram
                        .read::<f32>(this.ram.read::<u32>(data::PLAYER_ACTORS)? + 160 + 132)?,
                    0,
                )?;
            }
            if (action & 255) != 0 {
                this.start_fade((action & 255) as i32, 1)?;
            }
            Ok(())
        })
    }

    pub(super) fn setup_areas(&mut self) -> Result<()> {
        for entry in 0..8 {
            self.init_stage_mesh(data::AREA_MESHES + entry * 153632)?;
        }
        self.put(
            data::FUNCTIONS,
            [
                call::STAGE1_FALL_ZONE,
                call::STAGE2_FALL_ZONE,
                call::STAGE4_FALL_ZONE,
                call::STAGE6_FALL_ZONE,
                call::STAGE7_FALL_ZONE,
                call::STAGE8_FALL_ZONE,
                call::STAGE9_FALL_ZONE,
                call::STAGE30_FALL_ZONE,
            ],
        )?;
        self.put(
            data::FUNCTIONS + 32,
            [call::STAGE2_ENEMY_LAYER, call::STAGE9_ENEMY_LAYER],
        )?;
        self.put(
            data::FUNCTIONS + 40,
            [call::ANIMATE_STAGE_MODEL, call::STAGE7_ACTOR_RESPONSE],
        )?;
        Ok(())
    }
}
