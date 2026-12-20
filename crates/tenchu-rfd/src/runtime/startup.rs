use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn init_startup(&mut self, object_ptr: u32) -> Result<()> {
        self.put(
            object_ptr + 4,
            self.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
        )?;
        self.put(object_ptr + 8, data::STAGE_LOAD_STEP)?;
        self.put(object_ptr + 12, data::STAGE_VIEW)?;
        self.put(object_ptr + 16, data::STAGE_VIEW_MODE)?;
        self.put(object_ptr + 20, data::CAMERA_ZONE)?;
        self.put(object_ptr + 24, data::STAGE_MESH_RESERVE)?;
        self.put(object_ptr + 28, data::STAGE_ACTIVE)?;
        self.put(object_ptr + 32, data::STAGE4_GROUP_COUNT)?;
        self.put(object_ptr + 36, data::CONTROL_LOCKS)?;
        self.put(object_ptr + 40, data::MISSION_FLAGS)?;
        self.put(object_ptr + 44, data::STAGE_EVENT_FLAGS)?;
        self.put(object_ptr + 48, data::STAGE7_ZONE_STATE)?;
        self.put(object_ptr + 52, data::MOON_ACTIVE)?;
        self.put(object_ptr + 56, 288u32)?;
        self.put(object_ptr + 60, self.ram.read::<u32>(data::PRIMARY_CAMERA)?)?;
        self.put(object_ptr + 64, data::PRIMARY_VIEW)?;
        self.put(object_ptr + 68, call::UPDATE_STAGE16_GIRL)?;
        self.put(object_ptr + 72, call::UPDATE_STAGE16_BELL_TOWER)?;
        self.put(object_ptr + 76, call::DRAW_STAGE16_BELL_TOWER)?;
        self.put(object_ptr + 80, call::UPDATE_STAGE4_TREE)?;
        self.put(object_ptr + 84, call::UPDATE_STAGE5_TREE)?;
        self.put(object_ptr + 88, call::DRAW_SCENERY)?;
        self.put(object_ptr + 92, call::UPDATE_STAGE5_BIRD)?;
        self.put(object_ptr + 96, call::UPDATE_SCENERY_PROP)?;
        self.put(object_ptr + 100, call::DRAW_SCENERY_PROP)?;
        self.put(object_ptr + 104, call::UPDATE_EVENT_DOOR)?;
        self.put(object_ptr + 108, call::UPDATE_SCENERY_FILE)?;
        self.put(
            object_ptr + 112,
            self.ram.read::<u32>(data::GRAPHICS_DEVICE)?,
        )?;
        self.put(object_ptr + 116, data::LEGACY_FILES)?;
        self.put(object_ptr + 128, call::UPDATE_STAGE3_NPC)?;
        self.put(object_ptr + 132, call::UPDATE_STAGE4_BODY)?;
        self.put(object_ptr + 136, call::UPDATE_STAGE4_MASK)?;
        self.put(object_ptr + 140, call::UPDATE_STAGE5_NPC)?;
        self.put(object_ptr + 144, call::UPDATE_KIKU)?;
        self.put(object_ptr + 148, call::DRAW_KIKU)?;
        self.put(object_ptr + 152, call::UPDATE_KIKU_SCENERY)?;
        self.put(object_ptr + 156, call::UPDATE_HANGING_PROP)?;
        self.put(object_ptr + 160, call::DRAW_STAGE_PROP)?;
        self.put(
            object_ptr + 164,
            [
                data::STAGE30_SCENERY,
                data::STAGE30_SCENERY + 2132,
                data::STAGE30_SCENERY + 4264,
            ],
        )?;
        self.put(object_ptr + 176, 0u32)?;
        self.put(object_ptr + 180, 0u32)?;
        self.zero_memory(object_ptr + 184, 20)?;
        Ok(())
    }

    pub(super) fn start_stage_scene(&mut self, stage: i32) -> Result<i32> {
        self.with_frame(288, |this, frame_base| {
            let s = frame_base;
            this.init_startup(s)?;
            let figure = frame_base + 208;
            this.init_figure(figure)?;
            let motion = frame_base + 232;
            this.init_motion_scene(motion, 0, 0)?;
            this.put(s + 120, figure)?;
            this.put(s + 124, motion)?;
            this.put(s, stage as u32)?;
            loop {
                let a: u32 = s + 184;
                let action: u32 = this.request(op::StartStageScene, [s, 0, 0, 0])?;
                match action {
                    0 => {
                        return Ok(this.ram.read::<u32>(s + 180)? as i32);
                    }
                    1 => {
                        this.start_events()?;
                    }
                    2 => {
                        this.start_flame_contacts()?;
                    }
                    3 => {
                        this.create_stage0_boss()?;
                    }
                    4 => {
                        this.create_stage1_door()?;
                    }
                    5 => {
                        this.create_stage2_doors()?;
                    }
                    6 => {
                        this.create_stage2_boss()?;
                    }
                    7 => {
                        this.create_stage2_props()?;
                    }
                    8 => {
                        this.create_stage3_props()?;
                    }
                    9 => {
                        this.create_stage3_dust()?;
                    }
                    10 => {
                        this.create_stage4_locks()?;
                    }
                    11 => {
                        this.create_stage6_fire()?;
                    }
                    12 => {
                        this.create_stage7_traps()?;
                    }
                    13 => {
                        this.create_stage7_gears()?;
                    }
                    14 => {
                        this.create_stage7_large_gear()?;
                    }
                    15 => {
                        this.create_stage8_fence()?;
                    }
                    16 => {
                        this.create_stage26_grass()?;
                    }
                    17 => {
                        this.request(op::StartRiver, [0, 0, 0, 0])?;
                    }
                    18 => {
                        this.setup_flames(
                            this.ram.read::<u32>(a)? as u16,
                            this.ram.read::<u32>(a + 4)? as i16,
                            this.ram.read::<u32>(a + 8)? as i8,
                            this.ram.read::<u32>(a + 12)? as i8,
                            this.ram.read::<u32>(a + 16)? as i16,
                        )?;
                    }
                    19 => {
                        this.native_place_flames(stage as u32)?;
                    }
                    20 => {
                        this.create_rain(30, this.ram.read::<u32>(a)?)?;
                    }
                    21 => {
                        this.create_sliding_screen(a, 0)?;
                    }
                    22 => {
                        this.create_transom(a)?;
                    }
                    23 => {
                        this.put(data::STAGE_FALL_ZONE, 0u32)?;
                        this.put(data::SELECT_ENEMY_LAYER, 0u32)?;
                        this.put(data::STAGE_ACTOR_RESPONSE, 0u32)?;
                    }
                    _ => {
                        return Err(this.failure(text::INVALID_STAGE_STARTUP_CALLBACK, action));
                    }
                }
            }
        })
    }

    pub(super) fn setup_startup(&mut self) -> Result<()> {
        for entry in 0..3 {
            self.init_legacy_model(data::STAGE30_SCENERY + entry * 2132)?;
        }
        Ok(())
    }
}
