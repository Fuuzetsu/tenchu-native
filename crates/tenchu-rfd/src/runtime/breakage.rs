use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn init_objects(&mut self, object_ptr: u32) -> Result<()> {
        self.init_scenery_frame(object_ptr)?;
        self.put(
            object_ptr + 168,
            self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
        )?;
        self.put(object_ptr + 172, self.ram.read::<u32>(data::RENDER_FRAME)?)?;
        self.put(
            object_ptr + 176,
            self.ram.read::<u32>(data::COLLISION_DATA)?,
        )?;
        self.put(
            object_ptr + 180,
            self.ram.read::<i16>(data::COLLISION_GROUP_COUNT)? as i32,
        )?;
        self.put(
            object_ptr + 184,
            self.ram.read::<u32>(data::COLLISION_GROUPS)?,
        )?;
        self.put(object_ptr + 188, data::SHARD_SLOTS)?;
        self.put(object_ptr + 192, data::BAMBOO_COUNT)?;
        self.put(object_ptr + 196, data::BAMBOO)?;
        self.put(object_ptr + 200, data::BAMBOO_MODELS)?;
        self.put(
            object_ptr + 204,
            self.ram.read::<u32>(data::STAGE_OBJECT_DATA)?,
        )?;
        self.put(object_ptr + 208, data::LOADED_AREAS)?;
        self.put(object_ptr + 212, data::STAGE4_GROUPS)?;
        self.put(object_ptr + 216, data::ACTIVE_ENEMY_VOLUMES)?;
        self.put(object_ptr + 220, call::INIT_BREAKABLE)?;
        self.put(object_ptr + 224, call::UPDATE_BREAKABLE)?;
        self.put(object_ptr + 228, call::DRAW_BREAKABLE)?;
        self.put(object_ptr + 232, call::RELEASE_BREAKABLE)?;
        self.put(object_ptr + 236, call::UPDATE_PROP_SHAKE)?;
        self.put(object_ptr + 240, call::UPDATE_PROP_DUST)?;
        self.put(object_ptr + 244, call::DRAW_PROP_DUST)?;
        self.put(object_ptr + 248, call::UPDATE_PROP_CHIPS)?;
        self.put(object_ptr + 252, call::DRAW_PROP_CHIPS)?;
        self.put(object_ptr + 256, call::UPDATE_BAMBOO_PIECE)?;
        self.put(object_ptr + 260, call::UPDATE_SHARD)?;
        self.put(object_ptr + 264, call::DRAW_SHARD)?;
        self.put(object_ptr + 268, call::RELEASE_SHARD)?;
        self.put(object_ptr + 272, call::UPDATE_STAGE4_WALL)?;
        self.put(object_ptr + 276, call::UPDATE_STAGE4_SWITCH)?;
        self.put(object_ptr + 280, call::UPDATE_STAGE4_BREAKABLE)?;
        self.put(object_ptr + 284, call::RELEASE_STAGE_MECHANISM)?;
        self.put(object_ptr + 288, call::UPDATE_CASTLE_GATE)?;
        self.put(object_ptr + 292, call::UPDATE_STAGE7_LIFT)?;
        self.put(object_ptr + 296, call::DRAW_STAGE7_LIFT)?;
        self.put(object_ptr + 300, call::UPDATE_MOVING_GEAR)?;
        self.put(object_ptr + 304, call::DRAW_MOVING_GEAR)?;
        self.put(object_ptr + 308, data::PROJECTION)?;
        self.put(
            object_ptr + 312,
            self.ram.read::<u32>(data::ACTIVE_VIEW)? + 112,
        )?;
        self.put(object_ptr + 316, object_ptr + 320)?;
        self.put(object_ptr + 320, 0u32)?;
        Ok(())
    }

    pub(super) fn step(&mut self, kind: u32, task: u32) -> Result<()> {
        self.with_frame(480, |this, frame_base| {
            let w = frame_base;
            this.init_objects(w)?;
            let motion = frame_base + 328;
            this.init_motion_scene(motion, 0, 0)?;
            let draw = frame_base + 376;
            this.init_draw_world(draw)?;
            let figure = frame_base + 440;
            this.init_figure(figure)?;
            let out = frame_base + 464;
            this.zero_memory(out, 12)?;
            this.put(w + 8, motion)?;
            this.put(w + 12, draw)?;
            this.put(w + 116, figure)?;
            loop {
                let action: u32 = this.request(op::Breakable, [w, kind, task, out])?;
                let body: u32 = this.ram.read::<u32>(out + 4)?;
                let group: u32 = this.ram.read::<u32>(out + 4)?;
                match action {
                    0 => {
                        return Ok(());
                    }
                    1 => {
                        this.register_secondary_body(body)?;
                    }
                    2 => {
                        this.handle_prop2(group, this.ram.read::<u8>(group + 4)?)?;
                    }
                    3 => {
                        this.register_door(group)?;
                    }
                    4 => {
                        this.handle_prop5(group, this.ram.read::<u8>(group + 4)?)?;
                    }
                    5 => {
                        this.create_trapdoor(group)?;
                    }
                    14 => {
                        this.create_revolving_wall(group)?;
                    }
                    6 => {
                        this.handle_prop9(group)?;
                    }
                    7 => {
                        this.create_stage29_prop(group)?;
                    }
                    8 => {
                        this.play_actor_sound(this.ram.read::<u32>(out + 8)? as u16, body)?;
                    }
                    9 => {
                        this.unregister_secondary_body(body)?;
                    }
                    10 => {
                        this.start_fade(
                            this.ram.read::<u32>(out + 4)? as i32,
                            this.ram.read::<u32>(out + 8)? as i32,
                        )?;
                    }
                    _ => {
                        return Err(this.failure(text::INVALID_OBJECT_COMMAND, action));
                    }
                }
            }
        })
    }

    pub(super) fn create_stage_props(&mut self) -> Result<()> {
        self.step(1, 0)?;
        Ok(())
    }

    pub(super) fn init_shard_slots(&mut self) -> Result<()> {
        self.step(8, 0)?;
        Ok(())
    }

    pub(super) fn update_bamboo(&mut self) -> Result<()> {
        self.step(7, 0)?;
        Ok(())
    }
}
