use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn reset_area_draws(&mut self) -> Result<()> {
        self.request(op::ResetRoomDraws, [data::AREA_MESHES, 153632, 0, 0])?;
        Ok(())
    }

    pub(super) fn init_room(&mut self, object_ptr: u32) -> Result<()> {
        self.put(
            object_ptr + 4,
            self.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
        )?;
        self.put(
            object_ptr + 8,
            self.ram.read::<i8>(data::STAGE_EVENT_INDEX)? as i32,
        )?;
        self.put(object_ptr + 12, data::MISSION_FLAGS)?;
        self.put(
            object_ptr + 20,
            if self.ram.read::<u32>(data::MISSION)? != 0 {
                self.ram
                    .read::<u32>(self.ram.read::<u32>(data::MISSION)? + 60)?
            } else {
                0
            },
        )?;
        self.put(object_ptr + 24, self.ram.read::<u32>(data::PLAYER_ACTORS)?)?;
        self.put(object_ptr + 28, data::CURRENT_AREA)?;
        self.put(object_ptr + 32, data::STAGE7_CURRENT_AREA)?;
        self.put(object_ptr + 36, data::STAGE5_LAST_AREA)?;
        self.put(object_ptr + 40, data::STAGE5_ENTERED_AREA)?;
        self.put(object_ptr + 44, data::STAGE7_AREA_FLAGS)?;
        self.put(object_ptr + 48, data::STAGE_EFFECT_FLAGS)?;
        self.put(object_ptr + 52, data::ACTIVE_AREA_MASK)?;
        self.put(object_ptr + 56, data::STAGE_EVENT_MASK)?;
        self.put(
            object_ptr + 60,
            self.ram.read::<u32>(data::STAGE5_DRAW_TABLE)?,
        )?;
        self.put(object_ptr + 64, data::STAGE_VIEW)?;
        self.put(object_ptr + 68, data::CAMERA_ZONE)?;
        self.put(object_ptr + 72, data::STAGE_VIEW_MODE)?;
        self.put(object_ptr + 76, data::AREA_FADE_FRAMES)?;
        self.put(object_ptr + 80, data::AREA_CHANGE_INDEX)?;
        self.put(object_ptr + 84, data::STAGE_EVENT_FLAGS)?;
        self.put(
            object_ptr + 88,
            self.ram.read::<u16>(data::STAGE5_AREA_LAYER)? as u32,
        )?;
        self.put(object_ptr + 92, 0u32)?;
        self.put(object_ptr + 96, data::LOADED_AREAS)?;
        self.put(object_ptr + 100, data::AREA_DRAW_MODES)?;
        self.put(object_ptr + 104, data::AREA_DRAW_MESHES)?;
        self.put(object_ptr + 108, data::AREA_SLOTS)?;
        let value1 = self.gameplay_suspended()? as u32;
        self.put(object_ptr + 112, value1)?;
        self.put(
            object_ptr + 116,
            self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
        )?;
        self.put(object_ptr + 120, data::STAGE_SLOT_INDEX)?;
        self.put(
            object_ptr + 124,
            self.ram.read::<u16>(data::EVENT_STATE)? as u32,
        )?;
        self.put(object_ptr + 128, 0u32)?;
        self.put(object_ptr + 132, data::CONTROLLER_FLAGS)?;
        self.put(object_ptr + 136, data::STAGE_ACTORS + 512)?;
        self.put(object_ptr + 140, data::GAME_FLAGS)?;
        self.put(
            object_ptr + 144,
            self.ram.read::<u8>(data::EVENT_ROUTE)? as u32,
        )?;
        self.put(object_ptr + 148, data::STAGE_SWAP_COUNT)?;
        self.put(object_ptr + 152, data::ROOMS_SWAP_READY)?;
        self.put(object_ptr + 156, data::STAGE_ACTORS)?;
        self.put(
            object_ptr + 160,
            self.ram.read::<i16>(data::STAGE_ENEMY_COUNTS + 18)? as i32,
        )?;
        self.put(
            object_ptr + 164,
            self.ram.read::<i16>(data::EVENT_CUT)? as i32,
        )?;
        self.put(object_ptr + 168, data::HIDE_OVERLAY)?;
        self.put(object_ptr + 172, data::PROGRESS + 3)?;
        self.put(object_ptr + 176, data::CONTROL_LOCKS)?;
        self.put(object_ptr + 180, data::STAGE_ACTORS + 729)?;
        self.put(object_ptr + 184, 0u32)?;
        self.put(object_ptr + 188, data::MISSION_STATS)?;
        let value2 = self.get_timer(2)? as u32;
        self.put(object_ptr + 192, value2)?;
        self.put(object_ptr + 196, 0u32)?;
        self.put(object_ptr + 200, 0u32)?;
        self.put(object_ptr + 204, 0u32)?;
        self.zero_memory(object_ptr + 208, 24)?;
        self.zero_memory(object_ptr + 232, 32)?;
        Ok(())
    }

    pub(super) fn room(&mut self, stage: u32, focus: u32) -> Result<()> {
        self.with_frame(272, |this, frame_base| {
            let s = frame_base;
            this.init_room(s)?;
            this.put(s, stage)?;
            this.put(s + 16, focus)?;
            let mut i: i32 = 0;
            while i < this.ram.read::<i32>(data::STAGE4_GROUP_COUNT)? {
                this.put(
                    s + 92,
                    this.ram.read::<u32>(s + 92)?
                        | ((this
                            .ram
                            .read::<u8>(data::STAGE4_GROUPS + (i as u32) * 215612)?)
                            as u32),
                )?;
                i += 1;
            }
            if stage != 18 {
                this.reset_area_draws()?;
            }
            if stage == 26 {
                let value1 = this.environment_bindings()?;
                this.put(s + 184, value1)?;
            }
            if ((stage != 10) && (stage != 12)) && (stage != 18) {
                this.build_view_boxes(5000., 5)?;
            }
            let mut action: u32 = 0;
            let mut result: u32 = 0;
            loop {
                action = this.request(op::StepRoom, [s, action, result, 0])?;
                let a: u32 = s + 208;
                match action {
                    0 => {
                        let mut i_2: u32 = 0;
                        while i_2 < this.ram.read::<u32>(s + 204)? {
                            this.submit_model_node(
                                data::AREA_DRAW_NODES
                                    + (this.ram.read::<u32>(s + 232 + i_2 * 4)? >> 16) * 107800,
                                (this.ram.read::<u32>(s + 232 + i_2 * 4)? & 0xffff) as i32,
                            )?;
                            i_2 += 1;
                        }
                        return Ok(());
                    }
                    1 => {
                        this.finish_area_transition()?;
                    }
                    2 => {
                        result = (this
                            .native_change_area(stage as i32, this.ram.read::<u32>(a)? as i32)?)
                            as u32;
                    }
                    3 => {
                        result = (this.begin_area_transition(
                            this.ram.read::<u32>(a)? as i32,
                            this.ram.read::<u32>(a + 4)? as u16,
                            this.ram.read::<u32>(a + 8)? as u16,
                        )?) as u32;
                    }
                    4 => {
                        if this.ram.read::<u32>(a)? != 0 {
                            this.check_area_transition(this.ram.read::<u32>(a + 4)? as i8)?;
                        }
                        if this.ram.read::<u32>(a + 8)? != 0 {
                            this.request_area(this.ram.read::<u32>(a + 12)? as i8)?;
                        }
                    }
                    5 => {
                        if this.ram.read::<u32>(a)? != 0 {
                            this.start_fade(this.ram.read::<u32>(a)? as i32, 1)?;
                        }
                        this.set_player_control_lock(0)?;
                        return Ok(());
                    }
                    6 => {
                        if this.ram.read::<u32>(a)? != 0 {
                            this.reset_camera_controller(
                                this.ram.read::<u32>(data::CAMERA_CONTROLLERS)?,
                                this.ram.read::<u32>(s + 24)? + 600,
                                this.ram
                                    .read::<f32>(this.ram.read::<u32>(s + 24)? + 160 + 132)?,
                                0,
                            )?;
                        }
                        if this.ram.read::<u32>(a + 4)? != 0 {
                            this.set_actor_action(this.ram.read::<u32>(s + 20)?, 0)?;
                            this.play_actor_animation(this.ram.read::<u32>(s + 20)?, 0, 0)?;
                        }
                        this.start_fade(this.ram.read::<u32>(a + 8)? as i32, 1)?;
                    }
                    8 => {
                        result =
                            (this.native_swap_heights(this.ram.read::<u32>(a)? as i32)?) as u32;
                    }
                    9 => {
                        this.end_stage_rain()?;
                    }
                    10 => {
                        this.native_arrive(stage as i32, this.ram.read::<u32>(a)? as i32)?;
                    }
                    11 => {
                        this.update_bamboo()?;
                    }
                    12 => {
                        this.select_sky(1)?;
                    }
                    14 => {
                        this.set_player_control_lock(0)?;
                    }
                    15 => {
                        this.start_fade(0, 0)?;
                    }
                    16 => {
                        this.start_stage9_swap(data::ROOMS_SWAP_READY)?;
                    }
                    17 => {
                        this.create_stage9_boss_effect()?;
                    }
                    18 => {
                        this.start_fade(this.ram.read::<u32>(a)? as i32, 0)?;
                    }
                    19 => {
                        result = this.fade_complete()? as u32;
                    }
                    20 => {
                        this.request_actor_action(this.ram.read::<u32>(s + 24)?, 2)?;
                    }
                    21 => {
                        this.submit_model_node(data::AREA_DRAW_NODES, 0)?;
                    }
                    22 => {
                        this.reset_area_draws()?;
                        return Ok(());
                    }
                    _ => {
                        return Err(this.failure(text::UNEXPECTED_ROOM_CALLBACK, action));
                    }
                }
            }
        })
    }

    pub(super) fn update_stage(&mut self, actor: u32) -> Result<()> {
        if self.host.extra.is_some()
            && self.ram.read::<i16>(data::CURRENT_STAGE)? == i16::from(crate::extra::STAGE)
        {
            if self.ram.read::<i32>(data::STAGE_ACTIVE)? != 0 {
                self.reset_area_draws()?;
                let meshes = self.host.extra.as_ref().unwrap().meshes;
                for index in 0..meshes {
                    self.submit_model_node(data::AREA_DRAW_NODES + index * 107800, 0)?;
                }
            }
            return Ok(());
        }
        let id: u32 = self.request(
            op::StageFocus,
            [
                self.ram.read::<i32>(data::STAGE_ACTIVE)? as u32,
                if (self.ram.read::<u32>(data::MISSION)? != 0)
                    && ((self
                        .ram
                        .read::<u32>(self.ram.read::<u32>(data::MISSION)? + 60)?)
                        != 0)
                {
                    actor
                } else {
                    0
                },
                data::CAMERAS + 864,
                data::STAGE_FOCUS,
            ],
        )?;
        if id != 0 {
            self.room(id.wrapping_sub(1), data::STAGE_FOCUS)?;
        }
        Ok(())
    }
}
