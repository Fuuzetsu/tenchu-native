use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn place(
        &mut self,
        kind: u32,
        update: u32,
        alt: u32,
        input: u32,
        arg: u32,
    ) -> Result<u32> {
        self.with_frame(176, |this, frame_base| {
            let s = frame_base;
            this.init_scenery_frame(s)?;
            this.put(s + 20, update)?;
            this.put(s + 24, alt)?;
            this.request(op::PlaceScenery, [s, kind, input, arg])
        })
    }

    pub(super) fn scenery_run(
        &mut self,
        task: u32,
        kind: u32,
        drop: u32,
        mut resume: u32,
    ) -> Result<()> {
        self.with_frame(336, |this, frame_base| {
            let motion = frame_base;
            this.init_motion_scene(motion, 0, 0)?;
            let world = frame_base + 48;
            this.init_draw_world(world)?;
            let s = frame_base + 112;
            this.init_scenery_frame(s)?;
            let points = frame_base + 280;

            let figure = frame_base + 312;
            this.init_figure(figure)?;
            this.put(s + 116, figure)?;
            this.put(s + 124, points)?;
            this.put(s + 28, drop)?;
            this.put(s + 8, motion)?;
            this.put(s + 12, world)?;
            loop {
                let command: u32 = this.request(op::StepScenery, [s, kind, task, resume])?;
                'switch: {
                    match command {
                        0 => {
                            return Ok(());
                        }
                        1 | 2 => {
                            resume = (if (this.begin_area_transition(
                                if this.ram.read::<u32>(s + 60)? != 0 {
                                    25
                                } else {
                                    30
                                },
                                command as u16,
                                0,
                            )?) != 0
                            {
                                1
                            } else {
                                2
                            }) as u32;
                        }
                        3 => {
                            this.play_position_sound(3067, task + 292)?;
                            resume = 3;
                        }
                        4 => {
                            this.unregister_secondary_body(task)?;
                            resume = 4;
                        }
                        6 => {
                            this.create_wire_effect(points, points + 16, task + 32)?;
                            return Ok(());
                        }
                        7 | 8 => {
                            this.create_ground_dust(points)?;
                            this.create_ground_dust(points + 16)?;
                            if command == 8 {
                                this.shake_camera(-1, 1, 0, task + 144)?;
                            }
                            return Ok(());
                        }
                        9 => {
                            this.unregister_actor(task)?;
                            return Ok(());
                        }
                        10..=12 => {
                            let machine: u32 = task;
                            if command == 10 {
                                this.set_player_control_lock(1)?;
                            }
                            this.start_camera_event(
                                0,
                                (command.wrapping_add(2)) as i32,
                                machine + 168,
                                data::STAGE7_CAMERA_EYE,
                                0,
                            )?;
                            if command != 10 {
                                this.put(
                                    this.ram.read::<u32>(data::PLAYER_ACTORS)? + 796,
                                    this.ram.read::<u32>(
                                        this.ram.read::<u32>(data::PLAYER_ACTORS)? + 796,
                                    )? | 0x80000000,
                                )?;
                                this.set_player_control_lock(1)?;
                            }
                            break 'switch;
                        }
                        13 => {
                            this.shake_camera(-1, 1, 0, task + 292)?;
                            this.play_position_sound(3234, task + 292)?;
                        }
                        14 => {
                            this.set_player_control_lock(0)?;
                        }
                        15 => {
                            this.end_camera_event(0)?;
                        }
                        16 | 17 => {
                            this.play_position_sound(3187, task + 292)?;
                            if command == 17 {
                                this.shake_camera(-1, 0, 0, task + 292)?;
                            }
                        }
                        18 => {
                            this.play_position_sound(3256, task + 292)?;
                        }
                        _ => {
                            return Err(this.failure(text::INVALID_SCENERY_COMMAND, command));
                        }
                    }
                }
                if command >= 9 {
                    resume = command;
                }
            }
        })
    }

    pub(super) fn release_fixture(&mut self, task: u32, kind: u32) -> Result<()> {
        self.request(op::DropScenery, [task, kind, data::ACTIVE_CLOTH, 0])?;
        Ok(())
    }

    pub(super) fn create_stage1_door(&mut self) -> Result<()> {
        self.place(1, call::PORT, 0, 0, 0)?;
        Ok(())
    }

    pub(super) fn create_stage2_doors(&mut self) -> Result<()> {
        self.place(2, call::CASTLE, 0, 0, 0)?;
        Ok(())
    }

    pub(super) fn create_stage2_props(&mut self) -> Result<()> {
        self.place(3, call::ORNAMENTS, 0, 0, 0)?;
        Ok(())
    }

    pub(super) fn create_stage3_props(&mut self) -> Result<()> {
        self.place(4, call::UPDATE_SCENERY_FILE, 0, 0, 0)?;
        Ok(())
    }

    pub(super) fn create_stage4_locks(&mut self) -> Result<()> {
        self.place(6, call::UPDATE_SCENERY_FILE, 0, 0, 0)?;
        Ok(())
    }

    pub(super) fn create_stage8_fence(&mut self) -> Result<()> {
        self.place(7, call::FENCE, 0, 0, 0)?;
        Ok(())
    }

    pub(super) fn create_stage26_grass(&mut self) -> Result<()> {
        self.place(9, call::UPDATE_SCENERY_PROP, 0, 0, 0)?;
        Ok(())
    }

    pub(super) fn create_stage4_gate(&mut self) -> Result<()> {
        self.place(10, call::GATE, call::KEY, 0, 0)?;
        Ok(())
    }

    pub(super) fn create_stage30_gate(&mut self) -> Result<()> {
        self.place(12, call::PRISON, call::PRISON, 0, 0)?;
        Ok(())
    }

    pub(super) fn handle_prop9(&mut self, g: u32) -> Result<i32> {
        self.place(8, call::BOSS_DOOR, 0, g, 0)?;
        Ok(1)
    }

    pub(super) fn handle_prop2(&mut self, g: u32, variant: u8) -> Result<i32> {
        self.place(13, call::SHUTTER, call::SHOW_SHUTTER, g, variant as u32)?;
        Ok(1)
    }

    pub(super) fn create_stage29_prop(&mut self, g: u32) -> Result<()> {
        self.place(14, call::STONE, 0, g, 0)?;
        Ok(())
    }

    pub(super) fn create_sliding_screen(&mut self, position: u32, _arg1: i32) -> Result<u32> {
        self.place(
            22,
            call::UPDATE_SLIDING_SCREEN,
            call::DRAW_FALLING_PANEL,
            position,
            0,
        )
    }

    pub(super) fn create_transom(&mut self, position: u32) -> Result<u32> {
        self.place(
            23,
            call::UPDATE_TRANSOM,
            call::DRAW_FALLING_PANEL,
            position,
            0,
        )
    }

    pub(super) fn create_stage7_traps(&mut self) -> Result<()> {
        let mut i: i32 = 0;
        while i < 2 {
            let body: u32 = self.place(
                35,
                call::UPDATE_GUILLOTINE,
                call::DRAW_GUILLOTINE,
                0,
                i as u32,
            )?;
            if body != 0 {
                self.register_actor(body)?;
            }
            i += 1;
        }
        Ok(())
    }

    pub(super) fn create_stage7_gears(&mut self) -> Result<()> {
        self.place(37, call::UPDATE_GEAR_PAIR, call::DRAW_GEAR_PAIR, 0, 0)?;
        Ok(())
    }

    pub(super) fn create_stage7_large_gear(&mut self) -> Result<()> {
        self.place(39, call::UPDATE_LARGE_GEAR, call::DRAW_LARGE_GEAR, 0, 0)?;
        Ok(())
    }
}
