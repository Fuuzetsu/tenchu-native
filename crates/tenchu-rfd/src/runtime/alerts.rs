use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn update_enemy_master(&mut self, task: u32) -> Result<()> {
        self.with_frame(112, |this, frame_base| {
            if (this.ram.read::<u32>(data::DEMO_FLAGS)? & 1) != 0 {
                return Ok(());
            }
            let scene = frame_base;
            this.init_enemy_master_frame(scene)?;
            loop {
                let actor: u32 = this.request(op::EnemyMaster, [task, scene, 0, 0])?;

                if !(actor != 0) {
                    break;
                }
                this.revive_enemy(actor)?;
            }
            if this.ram.read::<u32>(scene + 88)? != 0 {
                this.play_effect(this.ram.read::<u32>(scene + 88)? as u16, 0)?;
            }
            if this.ram.read::<u32>(scene + 92)? != 0 {
                this.play_defeat_response(
                    this.ram.read::<u32>(scene + 92)?,
                    this.ram.read::<u32>(scene + 96)? as i32,
                )?;
            }
            this.request(op::EnemyAlerts, [task, scene, 0, 0])?;
            Ok(())
        })
    }

    pub(super) fn init_enemy_master_frame(&mut self, object_ptr: u32) -> Result<()> {
        self.put(object_ptr, data::STAGE_ACTORS)?;
        self.put(
            object_ptr + 4,
            self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
        )?;
        self.put(
            object_ptr + 8,
            [
                self.ram.read::<u32>(data::PLAYER_ACTORS)?,
                self.ram.read::<u32>(data::PLAYER_ACTORS + 4)?,
            ],
        )?;
        self.put(
            object_ptr + 16,
            self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
        )?;
        self.put(
            object_ptr + 20,
            self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
        )?;
        self.put(object_ptr + 24, self.ram.read::<u32>(data::MISSION_FLAGS)?)?;
        self.put(object_ptr + 28, data::DEFEAT_SOURCE)?;
        self.put(object_ptr + 32, data::PENDING_DEFEAT_SOURCE)?;
        self.put(
            object_ptr + 36,
            self.ram.read::<i8>(data::GAME_SAVE + 28)? as i32,
        )?;
        self.put(object_ptr + 40, data::CONTROL_LOCKS)?;
        self.put(object_ptr + 44, data::INPUT_CODES)?;
        self.put(object_ptr + 48, data::ENEMY_MODE)?;
        self.put(object_ptr + 52, [data::MODEL_RESOURCES, data::MODEL_FILES])?;
        self.put(object_ptr + 60, self.ram.read::<u32>(data::PRIMARY_CAMERA)?)?;
        self.put(object_ptr + 64, data::NEAREST_ENEMY_DISTANCE)?;
        self.put(object_ptr + 68, data::PLAYER_ALERT)?;
        self.put(object_ptr + 72, 0u32)?;
        self.put(object_ptr + 76, 0u32)?;
        self.put(
            object_ptr + 80,
            self.ram.read::<i32>(data::ENEMY_SHUTDOWN)? as u32,
        )?;
        self.put(object_ptr + 84, 0u32)?;
        self.put(object_ptr + 88, 0u32)?;
        self.put(object_ptr + 92, 0u32)?;
        self.put(object_ptr + 96, 0u32)?;
        Ok(())
    }
}
