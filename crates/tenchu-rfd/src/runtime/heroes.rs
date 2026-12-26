use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn create_player(&mut self, player: u8, kind: i16) -> Result<u32> {
        self.request(
            op::CreatePlayer,
            [
                player as u32,
                self.ram
                    .read::<u32>(data::ACTOR_TYPES + (kind as u32) * 4)?,
                call::LOAD_PLAYER,
                data::ACTOR_TYPES,
            ],
        )
    }

    pub(super) fn activate_actor(&mut self, actor: u32) -> Result<i32> {
        Ok(self.request(op::ActivateActor, [actor, 0, 0, 0])? as i32)
    }

    pub(super) fn restore_health(&mut self, player: u16) -> Result<()> {
        self.request(
            op::RestoreHealth,
            [
                player as u32,
                data::PLAYER_ACTORS,
                data::HEALTH_BEFORE_CHANGE,
                data::HEALTH_AFTER_CHANGE,
            ],
        )?;
        Ok(())
    }

    pub(super) fn clear_active_skills(&mut self) -> Result<()> {
        self.request(op::ClearSkills, [data::ACTIVE_SKILLS, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn release_player(&mut self, task: u32) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let scene = frame_base;
            this.put(
                scene,
                [
                    data::PLAYER_ACTORS,
                    data::ACTIVE_CLOTH,
                    data::INVENTORY_STORAGE + 112,
                    data::LOADOUTS,
                ],
            )?;
            this.request(op::ReleasePlayer, [task, scene, 0, 0])?;
            Ok(())
        })
    }

    pub(super) fn remove_player(&mut self, actor: u32) -> Result<()> {
        self.request(
            op::RemovePlayer,
            [
                actor,
                call::RELEASE_PLAYER,
                data::PLAYER_BODIES,
                data::PLAYER_CAMERAS,
            ],
        )?;
        Ok(())
    }

    pub(super) fn load_player(&mut self, task: u32) -> Result<()> {
        self.with_frame(160, |this, frame_base| {
            let actor: u32 = task;
            let scene = frame_base;
            this.init_player_tick_frame(scene)?;
            this.put(scene + 56, actor)?;
            this.put(scene + 60, actor + 160)?;
            let mut step: u32 = 0;
            let slot: i32 = this.ram.read::<u8>(actor + 915)? as i32;
            let world_effects = slot == 0
                || this
                    .host
                    .tools
                    .arena
                    .as_ref()
                    .is_none_or(|a| a.config.mission.is_none());
            loop {
                step = this.request(op::LoadPlayer, [actor, scene, step, 0])?;
                match step {
                    0 => {
                        return Ok(());
                    }
                    1 => {
                        this.measure_local_anchor(actor)?;
                    }
                    2 => {
                        this.create_camera_controller(
                            slot,
                            actor + 272,
                            this.ram.read::<f32>(actor + 288 + 4)?,
                            this.ram.read::<u32>(scene + 148)? as i32,
                        )?;
                    }
                    3 => {
                        this.start_player_info(slot)?;
                    }
                    4 => {
                        this.scatter_loadout(slot)?;
                    }
                    5 => {
                        this.create_muramasa(this.ram.read::<u32>(actor + 876)?)?;
                    }
                    6 => {
                        this.create_timed_aura(actor + 160, actor + 1370)?;
                    }
                    7 => {
                        if this
                            .host
                            .tools
                            .arena
                            .as_ref()
                            .is_none_or(|a| a.config.mission.is_some() && slot == 0)
                        {
                            if this.ram.read::<i16>(data::CURRENT_STAGE)?
                                != i16::from(crate::extra::STAGE)
                            {
                                this.create_clear_event()?;
                            }
                            this.create_death_manager()?;
                        }
                    }
                    8 => {
                        this.create_negative(slot)?;
                    }
                    9 => {
                        let value1 = this.create_player_camera(actor)?;
                        this.put(data::PLAYER_CAMERAS + (slot as u32) * 4, value1)?;
                    }
                    10 => {
                        this.play_actor_animation(actor, this.ram.read::<i32>(actor + 792)?, 0)?;
                    }
                    11 => {
                        this.start_player_storm(actor)?;
                    }
                    12 => {
                        this.create_breath(actor + 160, actor + 72)?;
                        this.create_ripple_source(actor + 160)?;
                        if world_effects {
                            this.start_hot_spring()?;
                        }
                        this.start_player_snow(actor)?;
                    }
                    13 => {
                        this.create_thunder(actor + 160)?;
                    }
                    14 => {
                        if world_effects {
                            this.start_stage3_hazards()?;
                        }
                    }
                    15 => {
                        if world_effects {
                            this.start_stage_hives()?;
                        }
                    }
                    16 => {
                        this.request(op::StartDrips, [actor + 600, 0, 0, 0])?;
                    }
                    17 => {
                        if world_effects {
                            this.start_hand_trap()?;
                        }
                    }
                    18 => {
                        if world_effects {
                            this.start_stage_traps()?;
                        }
                    }
                    19 => {
                        if world_effects {
                            this.create_stage_mist()?;
                        }
                    }
                    20 => {
                        if world_effects {
                            this.start_stage_haze()?;
                        }
                    }
                    21 => {
                        this.create_ripple_source(actor + 160)?;
                        this.create_attachment_spray(
                            this.ram.read::<u32>(actor + 876)?,
                            actor + 796,
                            1.,
                        )?;
                    }
                    22 => {
                        this.start_player_effects(actor)?;
                    }
                    23 => {
                        this.create_bubbles(actor + 160, actor + 72)?;
                        return Ok(());
                    }
                    _ => {
                        return Err(this.failure(text::INVALID_RFD_PLAYER_STARTUP, step));
                    }
                }
            }
        })
    }

    pub(super) fn init_player_tick_frame(&mut self, object_ptr: u32) -> Result<()> {
        self.init_figure(object_ptr)?;
        self.init_weapon_bindings(object_ptr + 20)?;
        self.put(
            object_ptr + 64,
            self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
        )?;
        self.put(object_ptr + 68, data::CHECKPOINT_PENDING)?;
        self.put(object_ptr + 72, data::DEFEAT_SOURCE)?;
        self.put(object_ptr + 76, data::MISSION_STATS)?;
        self.put(object_ptr + 80, data::LOADOUTS)?;
        self.put(object_ptr + 84, data::ACTIVE_SKILLS)?;
        self.put(object_ptr + 88, data::PROGRESS)?;
        self.put(object_ptr + 92, 0u32)?;
        self.put(object_ptr + 96, 0u32)?;
        self.put(object_ptr + 100, data::PLAYER_ACTORS)?;
        self.put(object_ptr + 104, data::PLAYER_DIRECTIONS)?;
        self.put(object_ptr + 108, data::HEALTH_BEFORE_CHANGE)?;
        self.put(object_ptr + 112, data::HEALTH_AFTER_CHANGE)?;
        self.put(object_ptr + 116, call::IDLE_ACTOR)?;
        self.put(object_ptr + 120, data::PLAYER_BODIES)?;
        self.put(
            object_ptr + 124,
            [call::UPDATE_STAGE_PLAYER, call::REDRAW_STAGE_PLAYER],
        )?;
        self.zero_memory(object_ptr + 132, 8)?;
        self.put(
            object_ptr + 140,
            [data::PRIMARY_CAMERA, data::SECONDARY_CAMERA],
        )?;
        self.put(object_ptr + 148, 0u32)?;
        Ok(())
    }
}
