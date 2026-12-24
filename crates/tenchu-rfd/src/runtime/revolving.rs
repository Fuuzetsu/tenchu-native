use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn position_player_pair(&mut self, index: i32) -> Result<()> {
        let mut i: u32 = 0;
        while i < 2 {
            let a: u32 = self.ram.read::<u32>(data::PLAYER_ACTORS + i * 4)?;
            if a == 0 {
                break;
            }
            self.request(op::PositionPair, [a, index as u32, i, 0])?;
            self.reset_camera_controller(
                self.ram.read::<u32>(data::CAMERA_CONTROLLERS + i * 4)?,
                a + 600,
                self.ram.read::<f32>(a + 288 + 4)?,
                0,
            )?;
            i += 1;
        }
        Ok(())
    }

    pub(super) fn revolving_draw(&mut self, data: u32) -> Result<()> {
        if self.ram.read::<i32>(data::STAGE_ACTIVE)? == 0 {
            return Ok(());
        }
        let model: u32 = data + 52;
        self.advance_model_animation(model)?;
        self.update_model_bounds(model)?;
        self.draw_model(model, 2)?;
        Ok(())
    }

    pub(super) fn revolving_release(&mut self, data: u32) -> Result<()> {
        if self.request(op::ReleaseRevolving, [data, 0, 0, 0])? != 0 {
            self.release_legacy_model(data + 52)?;
        }
        Ok(())
    }

    pub(super) fn revolving_run(&mut self, data: u32) -> Result<()> {
        self.with_frame(32, |this, frame_base| {
            let wall: u32 = data;
            let scene = frame_base;
            let rider = if this.host.story_room() {
                this.ram.read::<u8>(wall + crate::revolving::RIDER)?
            } else {
                0
            };
            let player = this
                .ram
                .read::<u32>(data::PLAYER_ACTORS + u32::from(rider) * 4)?;
            let (player, room) = if rider == 0 {
                (player, this.ram.read::<i8>(data::CURRENT_AREA)?)
            } else if player == 0 || this.ram.read::<f32>(player + 72)? < 1. {
                (0, -1)
            } else {
                (player, this.host.story_area(&this.ram, player)?)
            };
            this.put(
                scene,
                [
                    player,
                    data::STAGE_EFFECT_FLAGS,
                    data::PROJECTION,
                    call::REVOLVING_RELEASE,
                    this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1,
                ],
            )?;
            this.put(
                scene + 20,
                [this.ram.read::<i32>(data::STAGE_ACTIVE)?, i32::from(room)],
            )?;
            let mut command: u32 = 0;
            let camera = frame_base + 28;
            this.put(camera, 0u32)?;
            loop {
                command = this.request(op::StepRevolving, [wall, scene, command, camera])?;
                match command {
                    0 => {
                        return Ok(());
                    }
                    1 => {
                        this.revolving_draw(data)?;
                        return Ok(());
                    }
                    2 => {
                        this.start_camera_event(
                            0,
                            this.ram.read::<u32>(camera)? as i32,
                            wall + 36,
                            data::STAGE7_CAMERA_EYE,
                            0,
                        )?;
                    }
                    3 | 4 => {
                        this.play_position_sound(3187, wall + 164)?;
                    }
                    5 => {
                        this.create_ceiling_trap()?;
                    }
                    6 => {
                        this.end_camera_event(0)?;
                    }
                    _ => {
                        return Err(this.failure(text::INVALID_REVOLVING_WALL_COMMAND, command));
                    }
                }
            }
        })
    }

    pub(super) fn create_revolving_wall(&mut self, geometry: u32) -> Result<()> {
        self.with_frame(32, |this, frame_base| {
            let item = frame_base;

            let wall: u32 = this.request(
                op::CreateRevolving,
                [
                    this.ram.read::<u16>(geometry + 4)? as u32,
                    call::REVOLVING_RUN,
                    call::REVOLVING_DRAW,
                    item,
                ],
            )?;
            if wall == 0 {
                return Ok(());
            }
            this.init_legacy_item(
                wall + 52,
                this.ram.read::<u32>(data::STAGE_OBJECT_DATA)? + this.ram.read::<u32>(item)?,
                0,
                this.ram.read::<u32>(item + 4)? as i32,
                1,
            )?;
            this.memcpy(wall + 164, item + 8, 12)?;
            Ok(())
        })
    }

    pub(super) fn stage1_fall_zone(&mut self, p: u32, layer: i32) -> Result<i32> {
        Ok((self.request(op::FallZone, [1, p, layer as u32, 0])?) as i32)
    }

    pub(super) fn stage2_fall_zone(&mut self, p: u32, layer: i32) -> Result<i32> {
        Ok((self.request(op::FallZone, [2, p, layer as u32, 0])?) as i32)
    }

    pub(super) fn stage4_fall_zone(&mut self, p: u32, layer: i32) -> Result<i32> {
        Ok((self.request(op::FallZone, [4, p, layer as u32, 0])?) as i32)
    }

    pub(super) fn stage6_fall_zone(&mut self, p: u32, layer: i32) -> Result<i32> {
        Ok((self.request(op::FallZone, [6, p, layer as u32, 0])?) as i32)
    }

    pub(super) fn stage7_fall_zone(&mut self, p: u32, layer: i32) -> Result<i32> {
        Ok((self.request(op::FallZone, [7, p, layer as u32, 0])?) as i32)
    }

    pub(super) fn stage8_fall_zone(&mut self, p: u32, layer: i32) -> Result<i32> {
        Ok((self.request(op::FallZone, [8, p, layer as u32, 0])?) as i32)
    }

    pub(super) fn stage9_fall_zone(&mut self, p: u32, layer: i32) -> Result<i32> {
        Ok((self.request(op::FallZone, [9, p, layer as u32, 0])?) as i32)
    }

    pub(super) fn stage30_fall_zone(&mut self, p: u32, layer: i32) -> Result<i32> {
        Ok((self.request(op::FallZone, [30, p, layer as u32, 0])?) as i32)
    }

    pub(super) fn trapdoor(&mut self, data: u32, alternate: bool) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let lid: u32 = data;
            let scene = frame_base;
            this.init_area_activity(scene)?;
            this.put(
                scene + 44,
                [
                    data::STAGE7_ZONE_STATE,
                    call::RELEASE_STAGE_MECHANISM,
                    this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1,
                    u32::from(alternate),
                ],
            )?;
            let mut resume: u32 = 0;
            loop {
                resume = this.request(op::Trapdoor, [lid, scene, resume, 0])?;
                match resume {
                    0 => {
                        return Ok(());
                    }
                    1 => {
                        this.advance_model_animation(lid + 180)?;
                        this.update_model_bounds(lid + 180)?;
                        this.draw_model(lid + 180, 2)?;
                        return Ok(());
                    }
                    2 => {
                        this.vibrate(8, 0, 1, 60, 5)?;
                    }
                    3 => {
                        this.play_position_sound(3229, lid + 292)?;
                    }
                    _ => {
                        return Err(this.failure(text::INVALID_TRAPDOOR_EVENT, resume));
                    }
                }
            }
        })
    }

    pub(super) fn create_trapdoor(&mut self, geometry: u32) -> Result<()> {
        self.with_frame(32, |this, frame_base| {
            let item = frame_base;

            let lid: u32 = this.request(
                op::CreateTrapdoor,
                [geometry, call::UPDATE_TRAPDOOR, call::DRAW_TRAPDOOR, item],
            )?;
            if lid == 0 {
                return Ok(());
            }
            this.init_legacy_item(
                lid + 180,
                this.ram.read::<u32>(data::STAGE_OBJECT_DATA)? + this.ram.read::<u32>(item)?,
                0,
                this.ram.read::<u32>(item + 4)? as i32,
                1,
            )?;
            this.memcpy(lid + 292, item + 8, 12)?;
            this.put(lid + 308 + 4, this.ram.read::<f32>(item + 20)?)?;
            Ok(())
        })
    }

    pub(super) fn animate_stage_model(&mut self, model: u32, mode: i32) -> Result<i32> {
        self.advance_model_animation(model)?;
        self.update_model_bounds(model)?;
        self.draw_model(model, mode)
    }

    pub(super) fn init_door_scene(&mut self, object_ptr: u32) -> Result<()> {
        self.zero_memory(object_ptr, 16)?;
        self.put(
            object_ptr + 16,
            self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
        )?;
        self.put(
            object_ptr + 20,
            self.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
        )?;
        self.put(
            object_ptr + 24,
            self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
        )?;
        self.put(
            object_ptr + 28,
            self.ram.read::<u32>(data::STAGE_SIGNALS)? & 1,
        )?;
        self.put(
            object_ptr + 32,
            self.ram.read::<i32>(data::STAGE_ACTIVE)? as u32,
        )?;
        self.put(object_ptr + 36, self.ram.read::<u32>(data::MISSION_FLAGS)?)?;
        self.put(
            object_ptr + 40,
            self.ram.read::<u16>(data::STAGE_EVENT_FLAGS)? as u32,
        )?;
        self.put(
            object_ptr + 44,
            self.ram.read::<i8>(data::CURRENT_AREA)? as i32,
        )?;
        self.put(
            object_ptr + 48,
            self.ram
                .read::<u32>(self.ram.read::<u32>(data::MISSION)? + 60)?,
        )?;
        self.put(object_ptr + 52, self.ram.read::<u32>(data::PLAYER_ACTORS)?)?;
        self.put(object_ptr + 56, call::UPDATE_DOOR_LOCK)?;
        self.put(object_ptr + 60, call::RELEASE_DOORS)?;
        self.put(object_ptr + 64, call::RELEASE_STAGE_PROP)?;
        self.put(object_ptr + 68, data::ACTIVE_CLOTH)?;
        self.init_area_activity(object_ptr + 72)?;
        Ok(())
    }

    pub(super) fn door_call(&mut self, ops: u32, task: u32, group: u32) -> Result<()> {
        self.with_frame(144, |this, frame_base| {
            let scene = frame_base;
            this.init_door_scene(scene)?;
            let mut reply: u32 = 0;
            loop {
                reply = this.request(ops, [scene, task, group, reply])?;
                let model: u32 = this.ram.read::<u32>(scene)?;
                'switch: {
                    match reply {
                        0 => {
                            return Ok(());
                        }
                        1..=3 => {
                            this.init_legacy_item(
                                model,
                                if reply == 3 {
                                    this.ram.read::<u32>(data::STAGE_EFFECT_DATA)?
                                } else {
                                    this.ram.read::<u32>(data::STAGE_OBJECT_DATA)?
                                } + this.ram.read::<u32>(scene + 4)?,
                                0,
                                this.ram.read::<u32>(scene + 8)? as i32,
                                1,
                            )?;
                        }
                        4 => {
                            this.advance_model_animation(model)?;
                            this.update_model_bounds(model)?;
                            this.test_callback(
                                this.ram.read::<u32>(data::DRAW_STAGE_MODEL)?,
                                model,
                                0,
                            )?;
                        }
                        5 => {
                            this.test_callback(
                                this.ram.read::<u32>(data::DRAW_STAGE_MODEL)?,
                                model,
                                0,
                            )?;
                        }
                        6 => {
                            let p = frame_base + 120;
                            this.copy(p, this.ram.read::<u32>(scene)?, 16)?;
                            this.put(p + 12, 1f32)?;
                            this.play_position_sound(this.ram.read::<u32>(scene + 4)? as u16, p)?;
                            break 'switch;
                        }
                        7 => {
                            this.animate_stage_model(model, 0)?;
                            return Ok(());
                        }
                        8 => {
                            this.play_effect(this.ram.read::<u32>(scene)? as u16, 0)?;
                            return Ok(());
                        }
                        _ => {
                            return Err(this.failure(text::INVALID_DOOR_ACTION, reply));
                        }
                    }
                }
            }
        })
    }

    pub(super) fn create_doors(&mut self) -> Result<()> {
        let manager: u32 = self.request(
            op::DoorManager,
            [
                call::UPDATE_DOORS,
                call::DRAW_DOORS,
                self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                0,
            ],
        )?;
        if manager != 0 {
            self.put(data::DOOR_MANAGER, manager)?;
            self.put(data::KEY_DOORS, self.ram.read::<u32>(data::DOOR_MANAGER)?)?;
        }
        Ok(())
    }

    pub(super) fn register_door(&mut self, group: u32) -> Result<()> {
        self.door_call(
            op::RegisterDoor,
            self.ram.read::<u32>(data::DOOR_MANAGER)?,
            group,
        )?;
        Ok(())
    }

    pub(super) fn encounter(&mut self, mut actor: u32, callback: u32, castle: bool) -> Result<()> {
        self.with_frame(160, |this, frame_base| {
            let scene = frame_base;
            this.put(scene, actor)?;
            this.zero_memory(scene + 4, 4)?;
            this.zero_memory(scene + 8, 4)?;
            this.zero_memory(scene + 12, 4)?;
            this.zero_memory(scene + 16, 4)?;
            this.zero_memory(scene + 20, 4)?;
            this.zero_memory(scene + 24, 4)?;
            this.zero_memory(scene + 28, 4)?;
            this.zero_memory(scene + 32, 4)?;
            this.zero_memory(scene + 36, 4)?;
            this.zero_memory(scene + 40, 4)?;
            this.zero_memory(scene + 44, 4)?;
            this.put(
                scene + 48,
                [
                    this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1,
                    this.ram.read::<i32>(data::STAGE_ACTIVE)? as u32,
                    this.ram.read::<u32>(data::MISSION_FLAGS)?,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x80000000,
                ],
            )?;
            this.put(
                scene + 64,
                this.ram.read::<i8>(data::STAGE_EVENT_INDEX)? as i32,
            )?;
            this.put(
                scene + 68,
                [
                    this.ram.read::<u8>(data::LOADED_AREAS)? as u32,
                    this.ram
                        .read::<u32>(this.ram.read::<u32>(data::MISSION)? + 60)?,
                    this.ram.read::<u32>(data::PLAYER_ACTORS)?,
                    data::STAGE_EVENT_FLAGS,
                    data::NEAREST_ENEMY_DISTANCE,
                    data::ACTOR_TYPES,
                    call::RELEASE_SCENERY_ACTOR,
                ],
            )?;
            this.init_area_activity(scene + 96)?;
            let mut reply: u32 = 0;
            loop {
                reply =
                    this.request(op::SceneTarget, [scene, callback, u32::from(castle), reply])?;
                actor = this.ram.read::<u32>(scene)?;
                'switch: {
                    match reply {
                        0 => {
                            return Ok(());
                        }
                        1 => {
                            this.load_actor_model(
                                actor + 160,
                                this.ram.read::<i32>(scene + 4)?,
                                0,
                            )?;
                            this.init_model_animation(
                                actor + 160,
                                this.ram.read::<i32>(scene + 12)?,
                                this.ram.read::<i32>(scene + 8)?,
                            )?;
                        }
                        2 => {
                            this.register_actor(actor)?;
                        }
                        3 => {
                            this.unregister_actor(actor)?;
                        }
                        4 => {
                            this.init_model_animation(
                                actor + 160,
                                this.ram.read::<i32>(scene + 12)?,
                                this.ram.read::<i32>(scene + 8)?,
                            )?;
                        }
                        5 => {
                            let direction = frame_base + 144;
                            this.put(direction, [0f32, -1., 0., 0.])?;
                            this.add_blood_mark(scene + 16, direction, 0., 3)?;
                            this.spawn_stage_pickup(scene + 32, 10000 + 49)?;
                            break 'switch;
                        }
                        6 => {
                            this.advance_model_animation(actor + 160)?;
                        }
                        7 => {
                            this.draw_actor_model(actor + 160, 2)?;
                            return Ok(());
                        }
                        _ => {
                            return Err(this.failure(text::INVALID_SCENE_TARGET_ACTION, reply));
                        }
                    }
                }
            }
        })
    }

    pub(super) fn create_stage0_boss(&mut self) -> Result<()> {
        self.encounter(0, call::UPDATE_STAGE0_BOSS, false)?;
        Ok(())
    }

    pub(super) fn create_stage2_boss(&mut self) -> Result<()> {
        self.encounter(0, call::UPDATE_STAGE2_BOSS, true)?;
        Ok(())
    }
}
