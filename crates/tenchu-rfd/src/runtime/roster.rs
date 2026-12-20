use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn init_weapon_bindings(&mut self, object_ptr: u32) -> Result<()> {
        self.put(
            object_ptr,
            [
                call::UPDATE_MODEL_ATTACHMENT,
                call::UPDATE_PAIRED_ATTACHMENT,
                call::UPDATE_EMPTY_ATTACHMENT,
            ],
        )?;
        self.put(
            object_ptr + 12,
            [
                call::UPDATE_REMOTE_ATTACHMENT,
                call::UPDATE_REMOTE_PAIR,
                call::UPDATE_REMOTE_EMPTY,
            ],
        )?;
        self.put(object_ptr + 24, call::RETIRE_ATTACHMENT)?;
        self.put(object_ptr + 28, data::ENEMY_SHUTDOWN)?;
        let value1 =
            u32::from((self.online_session_active()? != 0) && (self.is_session_host()? == 0));
        self.put(object_ptr + 32, value1)?;
        Ok(())
    }

    pub(super) fn init_enemies(&mut self, _arg0: i32) -> Result<()> {
        self.with_frame(48, |this, frame_base| {
            let scene = frame_base;
            this.put(
                scene,
                [
                    data::STAGE_ACTORS,
                    this.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                    this.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
                    this.ram.read::<i16>(data::ENEMY_LAYOUT)? as u32,
                    this.ram.read::<u32>(data::ENEMY_BANK + 16)?,
                    data::STAGE_ENEMY_COUNTS,
                    call::UPDATE_ENEMY_MASTER,
                    call::IDLE_TASK,
                    call::UPDATE_ENEMY,
                    data::PENDING_DEFEAT_SOURCE,
                    data::DEBUG_TEXT,
                ],
            )?;
            this.request(op::EnemyRoster, [0, scene, 0, 0])?;
            this.put(data::ENEMY_MODE, 0i32)?;
            this.put(
                data::ENEMY_SHUTDOWN,
                this.ram.read::<i32>(data::ENEMY_MODE)?,
            )?;
            Ok(())
        })
    }

    pub(super) fn stop_enemies(&mut self, _arg0: i32) -> Result<()> {
        self.put(data::ENEMY_SHUTDOWN, 1i32)?;
        Ok(())
    }

    pub(super) fn roster_retire(&mut self, actor: u32, service: u32) -> Result<u32> {
        self.with_frame(32, |this, frame_base| {
            let scene = frame_base;
            this.put(
                scene,
                [
                    data::STAGE_ACTORS,
                    this.ram.read::<u32>(data::ITEM_MANAGER)?,
                    this.ram.read::<u32>(data::ACTOR_BODIES)?,
                    data::ACTOR_BODY_COUNT,
                    data::ACTIVE_CLOTH,
                    call::RETIRE_ATTACHMENT,
                    call::RELEASE_ENEMY,
                ],
            )?;
            this.request(service, [actor, scene, 0, 0])
        })
    }

    pub(super) fn remove_enemy(&mut self, actor: u32) -> Result<i32> {
        Ok(self.roster_retire(actor, op::RemoveEnemy)? as i32)
    }

    pub(super) fn destroy_enemy(&mut self, actor: u32) -> Result<()> {
        self.roster_retire(actor, op::DestroyEnemy)?;
        Ok(())
    }

    pub(super) fn init_placement(&mut self, object_ptr: u32) -> Result<()> {
        self.put(
            object_ptr,
            self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
        )?;
        self.put(object_ptr + 4, data::STAGE_ACTORS)?;
        self.put(object_ptr + 8, data::ACTOR_TYPES)?;
        self.put(object_ptr + 12, call::UPDATE_ENEMY)?;
        self.put(object_ptr + 16, call::RUN_ENEMY)?;
        self.put(object_ptr + 20, call::DRAW_ENEMY)?;
        self.put(object_ptr + 24, data::DEBUG_TEXT)?;
        self.put(
            object_ptr + 28,
            self.ram.read::<i8>(data::GAME_SAVE + 28)? as u32,
        )?;
        self.put(object_ptr + 32, 0u32)?;
        self.put(object_ptr + 36, 0u32)?;
        self.put(object_ptr + 40, 0u32)?;
        self.put(object_ptr + 44, 0u32)?;
        self.put(object_ptr + 48, 0f32)?;
        Ok(())
    }

    pub(super) fn update_dog_whistle(&mut self, data: u32) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let scene = frame_base;
            this.init_placement(scene)?;
            let frames: i32 = this.request(
                op::WhistleDog,
                [
                    data,
                    scene,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                    0,
                ],
            )? as i32;
            if frames != 0 {
                this.spawn_change_effect(data + 304, frames)?;
            }
            Ok(())
        })
    }

    pub(super) fn spawn_placed_enemy(&mut self, index: i32) -> Result<i32> {
        self.with_frame(64, |this, frame_base| {
            let scene = frame_base;
            this.init_placement(scene)?;
            this.put(scene + 32, this.ram.read::<u32>(data::ENEMY_BANK + 16)?)?;
            this.put(scene + 36, index as u32)?;
            Ok(this.request(op::PlaceEnemy, [0, scene, 0, 0])? as i32)
        })
    }

    pub(super) fn spawn_enemy(
        &mut self,
        kind: i32,
        id: u16,
        heading: f32,
        position: u32,
    ) -> Result<i32> {
        self.with_frame(64, |this, frame_base| {
            let scene = frame_base;
            this.init_placement(scene)?;
            this.put(scene + 36, kind as u32)?;
            this.put(scene + 44, id as u32)?;
            this.put(scene + 48, heading)?;
            this.put(scene + 40, position)?;
            Ok(this.request(op::PlaceEnemy, [0, scene, 0, 0])? as i32)
        })
    }

    pub(super) fn update_enemy(&mut self, task: u32) -> Result<()> {
        self.with_frame(176, |this, frame_base| {
            let actor: u32 = task;
            let scene = frame_base;
            this.init_stage_roster_frame(scene)?;
            this.put(scene + 32, this.ram.read::<u32>(data::ENEMY_BANK + 16)?)?;
            this.put(scene + 36, this.ram.read::<u16>(actor + 1220)? as u32)?;
            this.put(scene + 148, actor)?;
            this.put(scene + 152, actor + 160)?;
            let mut step: u32 = 0;
            loop {
                step = this.request(op::ActivateEnemy, [actor, scene, step, 0])?;
                match step {
                    0 => {
                        return Ok(());
                    }
                    1 => {
                        this.measure_local_anchor(actor)?;
                    }
                    2 => {
                        this.register_actor(actor)?;
                    }
                    3 => {
                        this.init_model_animation(
                            actor + 160,
                            this.ram.read::<u32>(scene + 156)? as i32,
                            this.ram.read::<u32>(scene + 160)? as i32,
                        )?;
                        this.advance_model_animation(actor + 160)?;
                    }
                    4 => {
                        this.start_enemy_effects(actor)?;
                    }
                    _ => {
                        return Err(this.failure(text::INVALID_RFD_ENEMY_STARTUP, step));
                    }
                }
            }
        })
    }

    pub(super) fn init_stage_roster_frame(&mut self, object_ptr: u32) -> Result<()> {
        self.init_placement(object_ptr)?;
        self.put(
            object_ptr + 52,
            self.ram.read::<i32>(data::ENEMY_SHUTDOWN)? as u32,
        )?;
        self.put(object_ptr + 56, self.ram.read::<u32>(data::PLAYER_ACTORS)?)?;
        self.put(object_ptr + 60, data::MISSION_STATS)?;
        let value1 = self.enemy_layer_map()?;
        self.put(object_ptr + 64, value1)?;
        self.put(object_ptr + 68, call::WAIT_FOR_MISSION)?;
        self.put(object_ptr + 72, call::IDLE_ACTOR)?;
        self.put(
            object_ptr + 76,
            [call::RUN_REMOTE_ENEMY, call::DRAW_REMOTE_ENEMY],
        )?;
        self.put(object_ptr + 84, self.ram.read::<u32>(data::ENEMY_BANK + 4)?)?;
        self.put(object_ptr + 88, 0u32)?;
        self.init_figure(object_ptr + 92)?;
        self.init_weapon_bindings(object_ptr + 112)?;
        Ok(())
    }
}
