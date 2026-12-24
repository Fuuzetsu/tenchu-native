use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn set_stage_active(&mut self, active: i32) -> Result<()> {
        self.put(data::STAGE_ACTIVE, active)?;
        Ok(())
    }

    pub(super) fn update_actor_lights(&mut self, actor: u32) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let context = frame_base;
            this.put(
                context,
                [
                    this.ram.read::<u32>(data::GAME_FLAGS)?,
                    this.ram.read::<u32>(data::MISSION_FLAGS)?,
                    this.ram.read::<i32>(data::STAGE_ACTIVE)? as u32,
                    this.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                ],
            )?;
            this.request(op::UpdateActorLights, [actor, context, 0, 0])?;
            Ok(())
        })
    }

    fn stage_probe(&self, actor: u32) -> Result<(u32, i32)> {
        if self.host.story_partners(&self.ram)?.any(|p| p == actor) {
            return Ok((actor + 32, self.host.story_area(&self.ram, actor)?.into()));
        }
        let mission = self.ram.read::<u32>(data::MISSION)?;
        let player = if mission == 0 {
            0
        } else {
            self.ram.read::<u32>(mission + 60)?
        };
        Ok((
            if player == 0 { 0 } else { player + 32 },
            self.ram.read::<i8>(data::CURRENT_AREA)?.into(),
        ))
    }

    pub(super) fn in_stage_box(&mut self, actor: u32) -> Result<i32> {
        self.with_frame(16, |this, position| this.query_stage_box(actor, position))
    }

    pub(super) fn query_stage_box(&mut self, actor: u32, position: u32) -> Result<i32> {
        self.with_frame(16, |this, context| {
            let (point, area) = this.stage_probe(actor)?;
            this.put(
                context,
                [
                    area,
                    this.ram.read::<u16>(data::MISSION_STATS + 16)? as i32,
                    this.ram.read::<u32>(data::MISSION_FLAGS)? as i32,
                ],
            )?;
            Ok(this.request(op::StageBox, [point, position, 0, context])? as i32)
        })
    }

    pub(super) fn check_stage_zone(&mut self, actor: u32) -> Result<i32> {
        let (point, area) = self.stage_probe(actor)?;
        // The castle has one turn signal and one camera for all ten walls.
        let wall = if self.host.story_room() && self.host.terrain.scene.zone {
            if !(60..70).contains(&area)
                || self.ram.read::<u32>(data::STAGE_EFFECT_FLAGS)? & 0x3ff != 0
            {
                return Ok(0);
            }
            let Some(wall) = self.host.tasks.ids().find(|&t| {
                self.ram.read::<u32>(t) == Ok(call::REVOLVING_RUN)
                    && self.ram.read::<u16>(t + crate::revolving::SLOT) == Ok((area - 60) as u16)
            }) else {
                return Ok(0);
            };
            Some(wall)
        } else {
            None
        };
        let entered = self.request(
            op::StageZone,
            [point, area as u32, data::STAGE_EFFECT_FLAGS, 0],
        )?;
        if let Some(wall) = wall
            && entered != 0
        {
            self.put(
                wall + crate::revolving::RIDER,
                self.ram.read::<u8>(actor + 915)?,
            )?;
        }
        Ok(entered as i32)
    }

    pub(super) fn release_stage(&mut self) -> Result<i32> {
        self.with_frame(48, |this, frame_base| {
            let context = frame_base;
            this.put(
                context,
                [
                    this.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                    data::STAGE_ACTIVE,
                    this.ram.read::<i8>(data::AREA_LOAD_ACTIVE)? as u32,
                    this.ram.read::<u32>(data::EVENT_SCENE)?,
                    this.ram.read::<u32>(data::EVENT_CAPTIONS)?,
                    data::AREA_MESHES,
                    153632,
                    data::AREA_DRAW_MESHES,
                    data::STAGE_LOAD_STEP,
                    data::STAGE4_GROUP_COUNT,
                ],
            )?;
            let result: u32 = this.request(op::ReleaseStage, [context, 0, 0, 0])?;
            if result == 2 {
                this.finish_area_load()?;
            }
            Ok(i32::from(result == 1))
        })
    }

    pub(super) fn reset_stage_resources(&mut self) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let state = frame_base;
            this.put(
                state,
                [
                    data::STAGE_ACTIVE,
                    data::STAGE_MESH_RESERVE,
                    data::STAGE7_AREA_FLAGS,
                    data::STAGE_EFFECT_FLAGS,
                    data::BAMBOO_COUNT,
                    data::STAGE4_GROUP_COUNT,
                    data::STAGE4_GROUPS + 4,
                    data::STAGE4_GROUPS + 215616,
                    data::ACTIVE_ENEMY_VOLUMES,
                    data::STAGE5_LAST_AREA,
                    data::STAGE5_ENTERED_AREA,
                    data::CURRENT_AREA,
                    data::AREA_SLOTS,
                    data::AREA_BINDING_BUFFERS,
                ],
            )?;
            this.request(op::ResetStage, [state, 0, 0, 0])?;
            this.put(data::STAGE_FALL_ZONE, 0u32)?;
            this.put(data::SELECT_ENEMY_LAYER, 0u32)?;
            this.put(data::DRAW_STAGE_MODEL, 0u32)?;
            this.put(data::STAGE_ACTOR_RESPONSE, 0u32)?;
            Ok(())
        })
    }

    pub(super) fn init_stage(&mut self) -> Result<()> {
        self.put(data::CAMERA_ZONE, 0u16)?;
        self.put(data::STAGE_VIEW, self.ram.read::<u16>(data::CAMERA_ZONE)?)?;
        self.put(
            data::STAGE_VIEW_MODE,
            self.ram.read::<u16>(data::STAGE_VIEW)?,
        )?;
        self.put(data::STAGE7_CURRENT_AREA, 0i8)?;
        self.init_area_loading()?;
        self.reset_stage_resources()?;
        self.reset_mission_script()?;
        Ok(())
    }

    pub(super) fn reset_stage(&mut self) -> Result<()> {
        self.init_stage()?;
        Ok(())
    }
}
