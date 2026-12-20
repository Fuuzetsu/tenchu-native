use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn start_item_manager(&mut self) -> Result<u32> {
        let value1 = self.request(
            op::CreateItemManager,
            [
                call::UPDATE_ITEM_MANAGER,
                call::DRAW_ITEM_MANAGER,
                data::ITEM_DEFINITIONS + 40,
                self.ram.read::<u16>(data::RELEASE_LANGUAGE)? as u32,
            ],
        )?;
        self.put(data::ITEM_MANAGER, value1)?;
        if self.ram.read::<u32>(data::ITEM_MANAGER)? != 0 {
            self.start_item_shadows()?;
        }
        self.ram.read::<u32>(data::ITEM_MANAGER)
    }

    pub(super) fn update_item_manager(&mut self, data: u32) -> Result<()> {
        let mut item: u32 = self.request(
            op::BeginItems,
            [
                data,
                self.ram.read::<u16>(data::STAGE_ACTORS + 666)? as u32,
                0,
                0,
            ],
        )?;
        while item != 0 {
            self.callback(self.ram.read::<u32>(item)?, item)?;
            item = self.ram.read::<u32>(item + 12)?;
        }
        if self.request(
            op::FinishItems,
            [data, self.ram.read::<u32>(data::STAGE_SIGNALS)? & 1, 0, 0],
        )? != 0
        {
            self.put(data::ITEM_MANAGER, 0u32)?;
        }
        Ok(())
    }

    pub(super) fn draw_item_manager(&mut self, data: u32) -> Result<()> {
        let mut item: u32 = self.ram.read::<u32>(data + 36)?;
        while item != 0 {
            if self.ram.read::<u32>(item + 4)? != 0 {
                self.callback(self.ram.read::<u32>(item + 4)?, item)?;
            }
            item = self.ram.read::<u32>(item + 12)?;
        }
        Ok(())
    }

    pub(super) fn release_world_item(&mut self, item: u32) -> Result<()> {
        self.request(
            op::ReleaseItem,
            [self.ram.read::<u32>(data::ITEM_MANAGER)?, item, 0, 0],
        )?;
        Ok(())
    }

    pub(super) fn emit(
        &mut self,
        source: u32,
        sound: u16,
        channel: u32,
        delay: i16,
    ) -> Result<i32> {
        self.play_actor_sound(sound, source)?;
        self.request(
            op::FinishItemSound,
            [
                self.ram.read::<u32>(data::ITEM_MANAGER)?,
                channel,
                delay as u32,
                self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
            ],
        )?;
        Ok(1)
    }

    pub(super) fn play_item_sound(
        &mut self,
        source: u32,
        sound: u16,
        channel: i16,
        delay: i16,
    ) -> Result<i32> {
        if (self.request(
            op::ItemSound,
            [
                self.ram.read::<u32>(data::ITEM_MANAGER)?,
                channel as u32,
                0,
                0,
            ],
        )?) == 0
        {
            return Ok(0);
        }
        self.emit(source, sound, channel as u32, delay)
    }

    pub(super) fn play_item_alert(&mut self, source: u32, alternate: i16) -> Result<i32> {
        let cue: u32 = self.request(
            op::ItemAlert,
            [
                self.ram.read::<u32>(data::ITEM_MANAGER)?,
                alternate as u32,
                0,
                0,
            ],
        )?;
        if cue == 0 {
            return Ok(0);
        }
        self.emit(
            source,
            cue as u16,
            (if alternate != 0 { 0x8005 } else { 0x8004 }) as u32,
            (cue >> 16) as i16,
        )
    }

    pub(super) fn start_stage_items(&mut self) -> Result<u32> {
        let value1 =
            u32::from((self.online_session_active()? != 0) && (self.is_session_host()? == 0));
        self.request(
            op::StartStageItems,
            [
                self.ram.read::<u32>(data::ITEM_MANAGER)?,
                call::LOAD_STAGE_ITEMS,
                value1,
                0,
            ],
        )
    }

    pub(super) fn placement(&mut self, ops: u32, data: u32, arg: u32) -> Result<u32> {
        self.with_frame(48, |this, frame_base| {
            let stage = frame_base;
            this.put(
                stage,
                [
                    this.ram.read::<u32>(data::ITEM_MANAGER)?,
                    this.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                    this.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
                    this.ram.read::<i16>(data::ENEMY_LAYOUT)? as u32,
                    this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
                    data::INVENTORY_STORAGE + 112,
                    data::LOADOUTS,
                    call::SETUP_STAGE_PICKUP,
                    call::EMPTY_TASK,
                ],
            )?;
            this.request(ops, [stage, data, arg, 0])
        })
    }

    pub(super) fn spawn_stage_pickup(&mut self, pos: u32, category: i32) -> Result<u32> {
        self.placement(op::SpawnPickup, pos, category as u32)
    }

    pub(super) fn scatter_loadout(&mut self, player: i32) -> Result<u32> {
        self.placement(
            op::ScatterLoadout,
            call::DROP_LOADOUT,
            data::LOADOUTS + (player as u32) * 56,
        )
    }

    pub(super) fn init_native_item_factory(&mut self, object_ptr: u32) -> Result<()> {
        self.put(
            object_ptr,
            [
                self.ram.read::<u32>(data::ITEM_MANAGER)?,
                data::ITEM_DEFINITIONS,
                call::EMPTY_TASK,
                call::SETUP_WORLD_ITEM,
                call::SETUP_REVIVAL_ITEM,
                call::SETUP_PINWHEEL_BLADE,
                call::UPDATE_DROPPED_ITEM,
                call::UPDATE_WORLD_ITEM,
                call::DRAW_WORLD_ITEM,
                call::DRAW_WORLD_KEY,
                call::UPDATE_CALTROP_GROUP,
                call::UPDATE_EQUIPMENT,
            ],
        )?;
        Ok(())
    }

    pub(super) fn create_karyu_contact(&mut self, actor: u32) -> Result<u32> {
        let effect: u32 = self.create_karyu(actor + 32)?;
        let item: u32 = self.request(
            op::CreateKaryuContact,
            [
                self.ram.read::<u32>(data::ITEM_MANAGER)?,
                actor,
                effect,
                call::UPDATE_KARYU_CONTACT,
            ],
        )?;
        if item != 0 {
            self.play_actor_sound(3188, item)?;
        }
        Ok(item)
    }

    pub(super) fn create_kekkai_contact(&mut self, actor: u32) -> Result<u32> {
        self.with_frame(16, |this, frame_base| {
            let actions = frame_base;
            this.put(actions, [call::UPDATE_KEKKAI_CONTACT, call::EMPTY_TASK, 0])?;
            let item: u32 = this.request(
                op::CreateKekkaiContact,
                [
                    this.ram.read::<u32>(data::ITEM_MANAGER)?,
                    actor,
                    actions,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                ],
            )?;
            if item != 0 {
                this.play_actor_sound(3188, item)?;
            }
            this.create_kekkai(actor + 32, this.ram.read::<u32>(actions + 8)? as i16)?;
            Ok(item)
        })
    }

    pub(super) fn world_items_contact(&mut self, ops: u32, item: u32) -> Result<()> {
        let result: u32 = self.request(
            ops,
            [
                item,
                self.ram.read::<u32>(data::ITEM_MANAGER)?,
                self.ram.read::<u32>(data::STAGE_SIGNALS)? & 1,
                data::CAMERA_CONTROLLERS,
            ],
        )?;
        if (result & 1) != 0 {
            self.register_actor(item)?;
        }
        if (result & 2) != 0 {
            self.unregister_actor(item)?;
        }
        if (result & 4) != 0 {
            self.release_world_item(item)?;
        }
        if (result & 8) != 0 {
            self.create_gun_fire(self.ram.read::<u32>(item + 168)? + 160, item + 208)?;
            self.play_actor_sound(3125, item)?;
            self.record_noise(item + 32, 6.25E+6)?;
        }
        if (result & 16) != 0 {
            let work: u32 = self.ram.read::<u32>(data::SPRITE_BUFFER)?;
            if (self.request(
                op::MoveRangedShot,
                [
                    item,
                    work + 1656,
                    self.ram.read::<f32>(data::HEIGHT_MAP_SPACING)?.to_bits(),
                    self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                ],
            )?) != 0
            {
                self.create_gun_hit(item + 32)?;
                self.play_actor_sound(3126, item)?;
            }
        }
        Ok(())
    }

    pub(super) fn update_equipment(&mut self, item: u32) -> Result<()> {
        if self.request(
            op::UpdateEquipment,
            [
                self.ram.read::<u32>(data::ITEM_MANAGER)?,
                item,
                self.ram.read::<u32>(data::STAGE_SIGNALS)? & 1,
                0,
            ],
        )? != 0
        {
            self.unregister_actor(item)?;
        }
        Ok(())
    }

    pub(super) fn spawn(&mut self, ops: u32, data: u32, code: i32, mode: i32) -> Result<u32> {
        self.with_frame(48, |this, frame_base| {
            let factory = frame_base;
            this.init_native_item_factory(factory)?;
            this.request(ops, [factory, data, code as u32, mode as u32])
        })
    }

    pub(super) fn try_lose_items(&mut self, actor: u32) -> Result<i32> {
        Ok(self.request(
            op::LoseItems,
            [actor, call::DROP_LOST_ITEMS, call::DESTROY_ON_STAGE_END, 0],
        )? as i32)
    }

    pub(super) fn update_caltrop_group(&mut self, data: u32) -> Result<()> {
        let group: u32 = data;
        match self.spawn(
            op::UpdateCaltrops,
            group,
            (self.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) as i32,
            0,
        )? {
            1 => {
                self.register_actor(group)?;
            }
            2 => {
                self.unregister_actor(group)?;
                self.release_world_item(group)?;
            }
            _ => {}
        }
        Ok(())
    }

    pub(super) fn spawn_item_by_code(&mut self, owner: u32, code: i32, mode: i32) -> Result<u32> {
        self.spawn(op::SpawnWorld, owner, code, mode)
    }

    pub(super) fn spawn_item(&mut self, owner: u32, id: i32, mode: i32) -> Result<u32> {
        self.spawn_item_by_code(owner, id + 10000, mode)
    }

    pub(super) fn create_pinwheel_blade(&mut self, item: u32) -> Result<u32> {
        self.spawn(op::SpawnBlade, item, 0, 0)
    }

    pub(super) fn setup_item_model(&mut self, item: u32, mesh: i32, phase: i32) -> Result<()> {
        if (self.ram.read::<i16>(item + 164)? as i32) == phase {
            self.init_shared_model(
                item + 192,
                0,
                0,
                data::LEGACY_ITEMS + (mesh as u32) * 2132,
                0,
            )?;
            self.put(item + 164, self.ram.read::<i16>(item + 164)? + 1)?;
            self.put(item + 544 + 6, 30u16)?;
        }
        if (self.ram.read::<i16>(item + 164)? as i32) == (phase + 1) {
            self.init_base_motion(item + 192, 0)?;
        }
        Ok(())
    }

    pub(super) fn setup_hand_item(&mut self, item: u32, revival: bool) -> Result<()> {
        self.setup_item_model(
            item,
            if revival {
                66
            } else {
                (self.ram.read::<i16>(item + 132)? as i32) - 10000
            },
            0,
        )?;
        if (self.ram.read::<i16>(item + 164)? as i32) == 1 {
            self.spawn(op::FinishWorld, item, i32::from(revival), 0)?;
        }
        Ok(())
    }

    pub(super) fn release_held_item(&mut self, data: u32) -> Result<()> {
        self.spawn(op::ReleaseHeld, data, 0, 0)?;
        Ok(())
    }

    pub(super) fn setup_stage_pickup(&mut self, data: u32) -> Result<()> {
        self.with_frame(32, |this, frame_base| {
            let item: u32 = data;
            let actions = frame_base;
            this.put(
                actions,
                [
                    call::UPDATE_PLACED_ITEM,
                    call::ARM_MINE,
                    call::PLACE_TRAP,
                    call::LAND_KEY,
                    call::EMPTY_TASK,
                    call::UPDATE_WORLD_ITEM,
                    call::DRAW_WORLD_ITEM,
                    call::DRAW_WORLD_KEY,
                ],
            )?;
            this.setup_item_model(item, (this.ram.read::<i16>(item + 132)? as i32) - 10000, 1)?;
            match this.request(
                op::SetupPickup,
                [item, this.ram.read::<u32>(data::ITEM_MANAGER)?, actions, 0],
            )? {
                1 => {
                    this.register_actor(item)?;
                }
                2 => {
                    this.create_pinwheel_blade(item)?;
                }
                _ => {}
            }
            Ok(())
        })
    }

    pub(super) fn register_world_item(&mut self, item: u32) -> Result<()> {
        if self.request(op::WorldRegistration, [item, 1, 0, 0])? != 0 {
            self.register_actor(item)?;
        }
        Ok(())
    }

    pub(super) fn unregister_world_item(&mut self, item: u32) -> Result<()> {
        if self.request(op::WorldRegistration, [item, 0, 0, 0])? != 0 {
            self.unregister_actor(item)?;
        }
        Ok(())
    }

    pub(super) fn retire_world_item(&mut self, item: u32) -> Result<()> {
        self.request(op::RetireWorldItem, [item, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn shutdown_world_item(&mut self, data: u32) -> Result<()> {
        let item: u32 = data;
        let steps: u32 = self.request(
            op::ShutdownWorldItem,
            [item, self.ram.read::<u32>(data::ITEM_MANAGER)?, 0, 0],
        )?;
        if (steps & 1) != 0 {
            self.unregister_actor(item)?;
        }
        if (steps & 2) != 0 {
            self.unregister_noticeable_item(item)?;
        }
        if (steps & 4) != 0 {
            self.release_legacy_model(item + 192)?;
        }
        if (steps & 8) != 0 {
            self.request(
                op::ReleaseItem,
                [self.ram.read::<u32>(data::ITEM_MANAGER)?, item, 1, 0],
            )?;
        }
        Ok(())
    }

    pub(super) fn update_world_item(&mut self, data: u32) -> Result<()> {
        let item: u32 = data;
        if self.request(
            op::BeginWorldItem,
            [
                item,
                self.ram.read::<u32>(data::STAGE_SIGNALS)? & 1,
                call::SHUTDOWN_WORLD_ITEM,
                0,
            ],
        )? != 0
        {
            self.shutdown_world_item(data)?;
            return Ok(());
        }
        self.callback(self.ram.read::<u32>(item + 172)?, item)?;
        self.callback(self.ram.read::<u32>(item + 176)?, item)?;
        let value1 = self.enemy_layer_map()?;
        let value2 = self.fall_map()?;
        self.request(op::FinishWorldItem, [item, value1, value2, 0])?;
        Ok(())
    }

    pub(super) fn check_item_contact(&mut self, actor: u32) -> Result<i32> {
        self.with_frame(16, |this, frame_base| {
            let actions = frame_base;
            this.put(
                actions,
                [
                    call::WAIT_TO_REPLACE_ITEM,
                    call::WAIT_TO_TOSS_BAIT,
                    call::TOSS_BAIT_ASIDE,
                ],
            )?;
            Ok(this.request(
                op::ItemContact,
                [
                    actor,
                    data::PLAYER_ACTORS,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
                    actions,
                ],
            )? as i32)
        })
    }

    pub(super) fn collect_world_item(&mut self, actor: u32, item: u32) -> Result<()> {
        self.request(
            op::CollectWorldItem,
            [actor, item, data::EXTRA_ITEMS, data::MISSION_STATS],
        )?;
        Ok(())
    }

    pub(super) fn item_view(&mut self, service: u32, item: u32) -> Result<u32> {
        self.with_frame(64, |this, frame_base| {
            let query = frame_base;
            this.init_area_activity(query)?;
            let eyes = frame_base + 48;
            this.put(
                eyes,
                [
                    this.ram.read::<u32>(data::PRIMARY_CAMERA)?,
                    if this.ram.read::<u32>(data::SECONDARY_CAMERA)? != 0 {
                        this.ram.read::<u32>(data::SECONDARY_CAMERA)?
                    } else {
                        0
                    },
                ],
            )?;
            let mode: u32 = (((if (this.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000) != 0 {
                1
            } else {
                0
            }) as u32)
                | ((this.ram.read::<u32>(data::MISSION_FLAGS)? & 1) << 1))
                | ((if (this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000) != 0 {
                    4
                } else {
                    0
                }) as u32);
            this.request(service, [item, eyes, query, mode])
        })
    }

    pub(super) fn world_item_visible(&mut self, item: u32) -> Result<i32> {
        Ok(self.item_view(op::ItemVisible, item)? as i32)
    }

    pub(super) fn draw_item(&mut self, service: u32, item: u32) -> Result<()> {
        let passes: u32 = self.item_view(service, item)?;
        if (passes & 1) != 0 {
            self.advance_model_animation(item + 192)?;
            self.update_model_bounds(item + 192)?;
            self.draw_model(item + 192, 0x1002)?;
        }
        if (passes & 2) != 0 {
            self.reuse_item_shadow(item)?;
        }
        Ok(())
    }

    pub(super) fn draw_item_model(&mut self, item: u32) -> Result<()> {
        self.draw_item(op::ItemVisible, item)?;
        Ok(())
    }

    pub(super) fn start_item_shadows(&mut self) -> Result<u32> {
        let value1 = self.request(op::StartItemShadows, [call::DRAW_ITEM_SHADOWS, 0, 0, 0])?;
        self.put(data::ITEM_SHADOWS, value1)?;
        self.ram.read::<u32>(data::ITEM_SHADOWS)
    }

    pub(super) fn project_item_shadow(&mut self, item: u32) -> Result<i32> {
        Ok(self.request(
            op::ProjectShadow,
            [item, self.ram.read::<u32>(data::ITEM_SHADOWS)?, 0, 0],
        )? as i32)
    }

    pub(super) fn reuse_item_shadow(&mut self, item: u32) -> Result<i32> {
        Ok(self.request(
            op::ReuseShadow,
            [item, self.ram.read::<u32>(data::ITEM_SHADOWS)?, 0, 0],
        )? as i32)
    }

    pub(super) fn draw_item_shadows(&mut self, data: u32) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let frame = frame_base;
            this.init_effect_frame(frame)?;
            if this.request(
                op::DrawItemShadows,
                [
                    data,
                    frame,
                    this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1,
                    0,
                ],
            )? != 0
            {
                this.put(data::ITEM_SHADOWS, 0u32)?;
            }
            Ok(())
        })
    }

    pub(super) fn support(&mut self, service: u32, item: u32) -> Result<u32> {
        self.with_frame(16, |this, frame_base| {
            let work: u32 = this.ram.read::<u32>(data::SPRITE_BUFFER)?;
            let data = frame_base;
            this.put(
                data,
                [
                    this.ram.read::<f32>(data::HEIGHT_MAP_SPACING)?.to_bits(),
                    call::THROW_WORLD_ITEM,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                ],
            )?;
            this.request(
                service,
                [
                    item,
                    this.ram.read::<u32>(data::ITEM_MANAGER)?,
                    work + 1656,
                    data,
                ],
            )
        })
    }

    pub(super) fn settle(&mut self, service: u32, item: u32) -> Result<()> {
        if self.support(service, item)? != 0 {
            self.register_actor(item)?;
        }
        self.draw_item_model(item)?;
        self.reuse_item_shadow(item)?;
        self.stagger_item_contact(item, 2, 0)?;
        Ok(())
    }

    pub(super) fn wait_to_replace_item(&mut self, data: u32) -> Result<()> {
        self.request(op::WaitReplaceItem, [data, call::UPDATE_PLACED_ITEM, 0, 0])?;
        self.draw_item_model(data)?;
        Ok(())
    }

    pub(super) fn wait_to_toss_bait(&mut self, data: u32) -> Result<()> {
        self.request(op::WaitTossBait, [data, call::TOSS_BAIT_ASIDE, 0, 0])?;
        self.draw_item_model(data)?;
        Ok(())
    }

    pub(super) fn follow_retrieving_hook(&mut self, data: u32) -> Result<()> {
        let item: u32 = data;
        let steps: u32 = self.request(op::FollowHook, [item, call::UPDATE_DROPPED_ITEM, 0, 0])?;
        if (steps & 1) != 0 {
            self.unregister_actor(item)?;
        }
        if (steps & 2) != 0 {
            self.play_actor_sound(21, self.ram.read::<u32>(item + 168)?)?;
            self.collect_world_item(self.ram.read::<u32>(item + 168)?, item)?;
            self.retire_world_item(item)?;
        } else {
            self.draw_item_model(item)?;
        }
        Ok(())
    }

    pub(super) fn pickup_action(&mut self, service: u32, actor: u32) -> Result<()> {
        self.with_frame(32, |this, frame_base| {
            let scene = frame_base;
            this.put(
                scene,
                [
                    data::MODEL_RESOURCES,
                    data::MODEL_FILES,
                    call::STANDING_PICKUP,
                    call::LOW_PICKUP,
                    this.ram.read::<u32>(data::ITEM_MANAGER)?,
                    data::EXTRA_ITEMS,
                    data::MISSION_STATS,
                    data::ITEM_DEFINITIONS,
                ],
            )?;
            let effect: u32 = this.request(service, [actor, scene, 0, 0])?;
            if effect == 0 {
                return Ok(());
            }
            if effect == 1 {
                this.play_actor_sound(21, actor)?;
            } else {
                this.apply_timed_effect(
                    actor,
                    effect as i16,
                    0,
                    1,
                    this.ram.read::<u32>(actor + 920)?,
                )?;
            }
            this.request(service, [actor, scene, effect, 0])?;
            Ok(())
        })
    }

    pub(super) fn drop_attached_bait(&mut self, model: u32) -> Result<()> {
        self.request(
            op::DropBait,
            [
                self.ram.read::<u32>(data::ITEM_MANAGER)?,
                model,
                call::UPDATE_DROPPED_ITEM,
                0,
            ],
        )?;
        Ok(())
    }

    pub(super) fn place_world_item(&mut self, item: u32, position: u32) -> Result<()> {
        if self.request(op::PlaceItem, [item, position, call::UPDATE_PLACED_ITEM, 0])? != 0 {
            self.register_actor(item)?;
        }
        Ok(())
    }

    pub(super) fn hold_world_item(&mut self, data: u32) -> Result<()> {
        let item: u32 = data;
        let mut effect: u32 =
            self.request(op::HoldItem, [item, call::UPDATE_DROPPED_ITEM, 0, 0])?;
        if (effect & 4) != 0 {
            self.play_item_sound(item, 7, 2, 18)?;
            effect = self.request(op::HoldItem, [item, call::UPDATE_DROPPED_ITEM, 1, 0])?;
        }
        if (effect & 2) != 0 {
            self.create_fuse(item + 192, item + 32)?;
        }
        if (effect & 1) != 0 {
            self.draw_item_model(item)?;
        }
        Ok(())
    }

    pub(super) fn fuse(&mut self, service: u32, item: u32) -> Result<u32> {
        self.with_frame(32, |this, frame_base| {
            let frame = frame_base;
            this.put(
                frame,
                [
                    data::PLAYER_ACTORS,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                    this.ram.read::<u32>(data::ITEM_MANAGER)? + 54,
                    call::EMPTY_TASK,
                    call::UPDATE_GRENADE_TIMER,
                    call::EXPLODE_GRENADE,
                ],
            )?;
            this.request(service, [item, frame, 0, 0])
        })
    }

    pub(super) fn update_grenade_timer(&mut self, data: u32) -> Result<()> {
        let item: u32 = data;
        if self.fuse(op::GrenadeTimer, item)? != 0 {
            self.play_item_sound(item, 7, 2, 18)?;
        }
        Ok(())
    }

    pub(super) fn update_smoke_bomb(&mut self, data: u32) -> Result<()> {
        let item: u32 = data;
        let effects: u32 = self.fuse(op::SmokeBomb, item)?;
        if (effects & 1) != 0 {
            self.register_actor(item)?;
        }
        if (effects & 2) != 0 {
            self.play_actor_sound(9, item)?;
            self.create_smoke_ball(item + 192, item + 304)?;
        }
        if (effects & 4) != 0 {
            self.play_item_sound(item, 10, 1, 11)?;
        }
        Ok(())
    }

    pub(super) fn blast(&mut self, source: u32, position: u32) -> Result<()> {
        self.create_gust(position, 15., 100., 13.)?;
        self.shake_camera(-1, 2, 0, position)?;
        self.play_item_sound(source, 28, 0, 10)?;
        Ok(())
    }

    pub(super) fn start_item_explosion(&mut self, source: u32, position: u32) -> Result<()> {
        self.blast(source, position)?;
        self.start_explosion(position)?;
        self.record_noise(position, 6.25E+6)?;
        Ok(())
    }

    pub(super) fn flash_enemies(&mut self, item: u32, index: u32) -> Result<()> {
        if self.fade_complete()? != 0 {
            self.start_fade(
                if (self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000) != 0 {
                    50
                } else {
                    60
                },
                3,
            )?;
        }
        let mut cursor: u32 = 0;
        loop {
            cursor = self.request(
                op::FlashCandidate,
                [data::STAGE_ACTORS, cursor, call::WAIT_FOR_MISSION, 0],
            )?;
            if !(cursor != 0) {
                break;
            }
            let actor: u32 = self
                .ram
                .read::<u32>(data::STAGE_ACTORS + (cursor.wrapping_sub(1)) * 4)?;
            if (self.update_enemy_area(actor)? == 0)
                || (self.request(op::FlashVisible, [actor, item, index, 0])? == 0)
            {
                continue;
            }
            self.apply_hit_reaction(actor, item, 0x8f0020)?;
            self.request(op::FlashAlert, [actor, 0, 0, 0])?;
            self.exit_enemy_action(actor)?;
        }
        Ok(())
    }

    pub(super) fn hook_trail(&mut self, service: u32, item: u32) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let frame = frame_base;
            this.init_effect_frame(frame)?;
            this.request(
                service,
                [
                    item,
                    frame,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                    0,
                ],
            )?;
            Ok(())
        })
    }

    pub(super) fn redraw_returning_hook(&mut self, item: u32) -> Result<()> {
        self.draw_item_model(item)?;
        self.hook_trail(op::HookWave, item)?;
        Ok(())
    }

    pub(super) fn redraw_outgoing_hook(&mut self, item: u32) -> Result<()> {
        self.draw_item_model(item)?;
        self.hook_trail(op::HookOut, item)?;
        Ok(())
    }

    pub(super) fn blade_step(&mut self, item: u32, service: u32) -> Result<u32> {
        self.with_frame(32, |this, frame_base| {
            let links = frame_base;
            this.put(
                links,
                [
                    call::UPDATE_PINWHEEL_BLADE,
                    call::DRAW_PINWHEEL_BLADE,
                    call::DRAW_HELD_BLADE,
                    call::DRAW_FREE_BLADE,
                    call::DRAW_ATTACHED_BLADE,
                    call::SHUTDOWN_WORLD_ITEM,
                ],
            )?;
            this.request(
                service,
                [
                    item,
                    links,
                    this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1,
                    this.ram.read::<u32>(data::DISPLAY_FLAGS)?,
                ],
            )
        })
    }

    pub(super) fn setup_pinwheel_blade(&mut self, data: u32) -> Result<()> {
        let item: u32 = data;
        self.setup_item_model(item, 60, 0)?;
        self.blade_step(item, op::InitPinwheelBlade)?;
        Ok(())
    }

    pub(super) fn draw_pinwheel_blade(&mut self, data: u32) -> Result<()> {
        self.callback(self.ram.read::<u32>(data + 172)?, data)?;
        Ok(())
    }

    pub(super) fn update_pinwheel_blade(&mut self, data: u32) -> Result<()> {
        if self.blade_step(data, op::StepPinwheelBlade)? != 0 {
            self.shutdown_world_item(data)?;
        } else {
            self.draw_pinwheel_blade(data)?;
        }
        Ok(())
    }

    pub(super) fn draw_blade(&mut self, data: u32, service: u32) -> Result<()> {
        let item: u32 = data;
        let mode: u32 = self.blade_step(item, service)?;
        if mode == 0 {
            return Ok(());
        }
        if mode == 1 {
            self.advance_model_animation(item + 192)?;
        }
        self.update_model_bounds(item + 192)?;
        if mode == 3 {
            self.set_joint_matrices(item + 192)?;
        }
        self.draw_model(item + 192, 0x1002)?;
        Ok(())
    }

    pub(super) fn world_items_flight(&mut self, service: u32, item: u32, step: u32) -> Result<u32> {
        self.with_frame(208, |this, frame_base| {
            let work: u32 = this.ram.read::<u32>(data::SPRITE_BUFFER)?;
            let frame = frame_base;
            this.put(
                frame,
                [
                    this.ram.read::<u32>(data::ITEM_MANAGER)?,
                    data::PLAYER_ACTORS,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                    work + 1656,
                    this.ram.read::<f32>(data::HEIGHT_MAP_SPACING)?.to_bits(),
                    data::ITEM_DEFINITIONS,
                    call::EMPTY_TASK,
                    call::SPIN_DROPPED_ITEM,
                    call::THROW_BAIT,
                    call::LAND_BAIT,
                    call::BOUNCE_BAIT,
                    call::BOUNCE_DROPPED_ITEM,
                    call::RETURN_HOOK,
                    call::SETTLE_WORLD_ITEM,
                    call::BOUNCE_GRENADE,
                    call::CHECK_PINWHEEL_TRIGGER,
                    call::UPDATE_SMOKE_BOMB,
                    call::UPDATE_GRENADE_TIMER,
                    call::UPDATE_DROPPED_ITEM,
                    call::THROW_WORLD_ITEM,
                    data::EXTRA_ITEMS,
                    data::MISSION_STATS,
                    call::THROW_GRENADE,
                    call::LAND_GRENADE,
                    call::BOUNCE_WORLD_ITEM,
                    call::BOUNCE_SMOKE_BOMB,
                    call::LAND_SMOKE_BOMB,
                    call::LAND_FLASH_BOMB,
                    call::LAND_POTION,
                    call::REDRAW_SPINNING_ITEM,
                    call::REDRAW_DART,
                    call::HIT_DART,
                    data::PLAYER_CAMERAS,
                    this.ram.read::<u16>(data::RELEASE_LANGUAGE)? as u32,
                    call::HIT_SPREAD_SHOT,
                    call::REDRAW_SPREAD_SHOT,
                    call::REDRAW_OUTGOING_HOOK,
                    call::REDRAW_RETURNING_HOOK,
                    call::FOLLOW_RETRIEVING_HOOK,
                    call::DRAW_WORLD_ITEM,
                    call::LAND_SHURIKEN,
                    call::DEFLECT_SHURIKEN,
                    call::LAND_NEEDLE,
                    call::DEFLECT_NEEDLE,
                    call::LAND_MAGAZINE,
                    call::BOUNCE_MAGAZINE,
                    call::UPDATE_DOG_WHISTLE,
                    this.ram.read::<u32>(data::DISPLAY_FLAGS)?,
                    call::LAND_PINWHEEL,
                    call::BOUNCE_PINWHEEL,
                ],
            )?;
            let mut effects: u32 = this.request(service, [item, frame, 0, step])?;
            if (effects & 0x8000000) != 0 {
                this.play_actor_sound(36, item)?;
                effects = this.request(service, [item, frame, 1, 0])?;
            }
            if (effects & 0x40000000) != 0 {
                if (effects & 0x20000000) != 0 {
                    this.release_legacy_model(item + 192)?;
                }
                this.init_shared_model(
                    item + 192,
                    0,
                    0,
                    data::LEGACY_ITEMS
                        + ((if (service as i32) == (op::OpenTrap as i32) {
                            62
                        } else {
                            63
                        }) as u32)
                            * 2132,
                    0,
                )?;
                effects = this.request(service, [item, frame, 1, 0])?;
            }
            if (effects & 0x10000) != 0 {
                this.play_item_flash(item, item + 304)?;
                if (effects & 0x20000) != 0 {
                    this.record_noise(item + 304, 1.0E+6)?;
                }
                effects = this.request(service, [item, frame, 1, 0])?;
            }
            if (effects & 0x2000) != 0 {
                this.flash_enemies(item, work + 1656)?;
                effects = this.request(service, [item, frame, 1, 0])?;
            }
            if ((service as i32) == (op::OpenTrap as i32)) && ((effects & 1) != 0) {
                this.register_actor(item)?;
                effects = this.request(service, [item, frame, 1, 0])?;
            }
            if (effects & 0x8000) != 0 {
                this.unregister_actor(item)?;
            }
            if (effects & 0x10000000) != 0 {
                this.play_actor_sound(56, item)?;
            }
            if (effects & 64) != 0 {
                this.play_actor_sound(23, item)?;
                effects = this.request(service, [item, frame, 1, 0])?;
            }
            if (effects & 128) != 0 {
                this.play_actor_sound(23, item)?;
            }
            if (effects & 1024) != 0 {
                this.create_fuse(item + 192, item + 32)?;
            }
            if (effects & 2048) != 0 {
                this.play_item_sound(item, 7, 2, 18)?;
            }
            if (effects & 4096) != 0 {
                this.create_fire_burst(item + 32)?;
                this.blast(item, item + 32)?;
            }
            if (effects & 1) != 0 {
                this.register_actor(item)?;
            }
            if (effects & 0x400000) != 0 {
                this.create_gun_fire(this.ram.read::<u32>(item + 168)? + 160, item + 616)?;
                effects = this.request(service, [item, frame, 1, 0])?;
            }
            if (effects & (256 | 512)) != 0 {
                this.start_item_explosion(
                    item,
                    if (effects & 512) != 0 {
                        item + 32
                    } else {
                        item + 304
                    },
                )?;
                effects = this.request(service, [item, frame, 1, 0])?;
            }
            if (effects & 2) != 0 {
                this.register_noticeable_item(item)?;
            }
            if (effects & 4) != 0 {
                this.create_fuse(item + 192, item + 304)?;
            }
            if (effects & 8) != 0 {
                this.draw_item_model(item)?;
            }
            if (effects & 0x1000000) != 0 {
                effects = this.request(service, [item, frame, 1, 0])?;
                if (effects & 0x4000000) != 0 {
                    this.hook_trail(op::HookOut, item)?;
                }
                if (effects & 0x2000000) != 0 {
                    this.hook_trail(op::HookIn, item)?;
                }
            }
            if (effects & 0x40000) != 0 {
                this.draw_spinning_item(item)?;
            }
            if (effects & 0x800000) != 0 {
                this.draw_spread_shot(item)?;
                this.stagger_item_contact(item, 0, 2)?;
            }
            if (effects & 0x200000) != 0 {
                this.draw_dart(item)?;
            }
            if (effects & 0x80000) != 0 {
                this.draw_needle(item)?;
            }
            if (effects & 16) != 0 {
                this.project_item_shadow(item)?;
            }
            if (effects & 0x4000) != 0 {
                this.reuse_item_shadow(item)?;
            }
            if (effects & 0x80000000) != 0 {
                if this.world_item_visible(item)? != 0 {
                    this.blade_step(item, op::PosePinwheel)?;
                    this.update_model_bounds(item + 192)?;
                    this.set_joint_matrices(item + 192)?;
                    this.draw_model(item + 192, 0x1002)?;
                }
                this.joint_position(
                    item + 32,
                    this.ram.read::<u32>(item + 260)?,
                    this.ram.read::<u16>(item + 412)? as i32,
                )?;
            }
            if (effects & 32) != 0 {
                this.stagger_item_contact(item, 2, 0)?;
            }
            Ok(effects)
        })
    }

    pub(super) fn draw_motion_trail(&mut self, trail: u32, transform: u32) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let context = frame_base;
            this.init_effect_frame(context)?;
            this.put(
                context + 60,
                this.ram.read::<u32>(data::GAME_FLAGS)? & 0x80000000,
            )?;
            this.request(
                op::DrawMotionTrail,
                [trail, transform, context, data::PROJECTION],
            )?;
            Ok(())
        })
    }

    pub(super) fn draw_shot(&mut self, data: u32, kind: i32) -> Result<()> {
        let item: u32 = data;
        let dart: bool = kind == 1;
        if (!dart) && (self.world_item_visible(item)? == 0) {
            return Ok(());
        }
        if dart || (kind == 0) {
            self.request(op::OrientShot, [item, u32::from(dart), 0, 0])?;
        } else {
            self.advance_model_animation(item + 192)?;
        }
        self.update_model_bounds(item + 192)?;
        if ((self.draw_model(item + 192, if dart { 4096 } else { 0x1002 })?) != (-1))
            && ((self.ram.read::<u32>(item + 160)? & 0x2000) != 0)
        {
            let slot: i32 = (if kind == 3 {
                self.ram.read::<i16>(item + 712 + 2)?
            } else {
                self.ram.read::<i16>(item + 716)?
            }) as i32;
            self.draw_motion_trail(
                self.ram.read::<u32>(data::ITEM_MANAGER)? + 47680 + (slot as u32) * 336,
                item + 480,
            )?;
        }
        Ok(())
    }

    pub(super) fn draw_spinning_item(&mut self, data: u32) -> Result<()> {
        self.draw_shot(data, 0)?;
        Ok(())
    }

    pub(super) fn draw_needle(&mut self, data: u32) -> Result<()> {
        self.draw_shot(data, 2)?;
        Ok(())
    }

    pub(super) fn draw_spread_shot(&mut self, data: u32) -> Result<()> {
        self.draw_shot(data, 3)?;
        Ok(())
    }

    pub(super) fn draw_dart(&mut self, data: u32) -> Result<()> {
        self.draw_shot(data, 1)?;
        Ok(())
    }

    pub(super) fn check_pinwheel_trigger(&mut self, data: u32) -> Result<()> {
        self.with_frame(48, |this, frame_base| {
            let query = frame_base;
            this.init_area_activity(query)?;
            this.request(
                op::TriggerPinwheel,
                [data, query, call::EXPLODE_PINWHEEL, call::EMPTY_TASK],
            )?;
            Ok(())
        })
    }

    pub(super) fn start_explosion(&mut self, position: u32) -> Result<()> {
        self.request(op::StartExplosion, [position, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn create_g_effect(
        &mut self,
        count: i32,
        position: u32,
        start: u32,
        end: u32,
    ) -> Result<u32> {
        self.request(op::StartStrikeSparks, [count as u32, position, start, end])
    }

    pub(super) fn launch_fireworks(&mut self, data: u32) -> Result<()> {
        let item: u32 = data;
        let event: u32 = self.request(
            op::LaunchRocket,
            [
                item,
                self.ram.read::<u32>(data::ITEM_MANAGER)?,
                self.ram.read::<u32>(data::GAME_FLAGS)? & 0x08000000,
                0,
            ],
        )?;
        if event == 1 {
            self.register_world_item(item)?;
            self.play_actor_sound(76, item)?;
        } else {
            if event == 2 {
                self.unregister_world_item(item)?;
                self.play_actor_sound(77, item)?;
            } else {
                if event == 3 {
                    self.unregister_world_item(item)?;
                    self.request(
                        op::LaunchRocket,
                        [
                            item,
                            self.ram.read::<u32>(data::ITEM_MANAGER)?,
                            self.ram.read::<u32>(data::GAME_FLAGS)? & 0x08000000,
                            1,
                        ],
                    )?;
                    self.register_world_item(item)?;
                    self.shake_camera(-1, 2, 0, item + 680)?;
                    self.play_item_sound(item, 28, 0, 10)?;
                    self.start_explosion(item + 680)?;
                    self.record_noise(item + 680, 6.25E+6)?;
                    self.request(
                        op::LaunchRocket,
                        [
                            item,
                            self.ram.read::<u32>(data::ITEM_MANAGER)?,
                            self.ram.read::<u32>(data::GAME_FLAGS)? & 0x08000000,
                            2,
                        ],
                    )?;
                } else {
                    if event == 4 {
                        return Ok(());
                    }
                }
            }
        }
        self.draw_item_model(item)?;
        Ok(())
    }
}
