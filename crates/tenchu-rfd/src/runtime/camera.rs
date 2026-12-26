use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn camera_state(&mut self, player: i32) -> Result<i32> {
        Ok((self.request(
            op::CameraState,
            [
                self.ram
                    .read::<u32>(data::CAMERA_CONTROLLERS + (player as u32) * 4)?,
                0,
                0,
                0,
            ],
        )?) as i32)
    }

    pub(super) fn lock_view(&mut self, player: u32, lock: bool) -> Result<()> {
        if crate::arena::is_player(player as u8) {
            self.request(
                op::PlayerViewLock,
                [
                    self.ram.read::<u32>(data::PLAYER_CAMERAS + player * 4)?,
                    self.ram
                        .read::<u32>(data::CAMERA_CONTROLLERS + player * 4)?,
                    u32::from(lock),
                    0,
                ],
            )?;
        }
        Ok(())
    }

    pub(super) fn unlock_player_view(&mut self, player: i16) -> Result<()> {
        self.lock_view(player as u32, false)?;
        Ok(())
    }

    pub(super) fn lock_player_view(&mut self, player: i16) -> Result<()> {
        self.lock_view(player as u32, true)?;
        Ok(())
    }

    pub(super) fn init_view_change(&mut self, object_ptr: u32) -> Result<()> {
        self.put(object_ptr, data::CAMERA_CONTROLLERS)?;
        self.put(
            object_ptr + 4,
            self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
        )?;
        self.put(
            object_ptr + 8,
            self.ram.read::<u16>(data::STAGE_VIEW)? as u32,
        )?;

        self.put(object_ptr + 68, self.ram.read::<u32>(data::GAME_FLAGS)?)?;
        Ok(())
    }

    pub(super) fn update_player_view(&mut self, data: u32) -> Result<()> {
        self.with_frame(80, |this, frame_base| {
            let binding: u32 = data;
            let change = frame_base;
            this.init_view_change(change)?;
            match this.request(
                op::PlayerCamera,
                [
                    binding,
                    change,
                    this.ram.read::<u32>(data::MISSION_FLAGS)?,
                    0,
                ],
            )? {
                0 => {
                    return Ok(());
                }
                2 => {
                    this.change_camera_mode(
                        this.ram.read::<u32>(change + 12)? as i32,
                        this.ram.read::<u32>(change + 16)? as i32,
                        this.ram.read::<u32>(change + 20)? as i32,
                        change + 32,
                        this.ram.read::<f32>(change + 28)?,
                        0,
                    )?;
                }
                3 => {
                    this.start_camera_shot(
                        this.ram.read::<u32>(change + 12)? as i32,
                        this.ram.read::<u32>(change + 20)? as i32,
                        [
                            this.ram.read::<u32>(change + 48)?,
                            this.ram.read::<u32>(change + 52)?,
                            this.ram.read::<u32>(change + 56)?,
                            this.ram.read::<u32>(change + 60)?,
                            this.ram.read::<u32>(change + 64)?,
                        ],
                    )?;
                }
                _ => {}
            }
            this.put(binding + 44, this.ram.read::<u32>(change + 16)? as i32)?;
            this.update_player_camera(
                this.ram.read::<u32>(change + 12)? as i32,
                change + 32,
                this.ram.read::<f32>(change + 28)?,
                this.ram.read::<u32>(change + 24)? as i32,
            )?;
            Ok(())
        })
    }

    pub(super) fn create_player_camera(&mut self, owner: u32) -> Result<u32> {
        self.request(
            op::NewPlayerCamera,
            [owner, call::UPDATE_PLAYER_VIEW, call::EMPTY_TASK, 0],
        )
    }

    pub(super) fn refresh_player_camera(&mut self, player: i16) -> Result<()> {
        self.request(op::RefreshView, [data::PLAYER_CAMERAS, player as u32, 0, 0])?;
        Ok(())
    }

    pub(super) fn update_player_camera(
        &mut self,
        player: i32,
        subject: u32,
        heading: f32,
        view_type: i32,
    ) -> Result<()> {
        self.with_frame(80, |this, frame_base| {
            let track = frame_base;
            this.put(
                track,
                [
                    this.ram
                        .read::<u32>(data::CAMERA_CONTROLLERS + (player as u32) * 4)?,
                    this.ram
                        .read::<u32>(data::PLAYER_ACTORS + (player as u32) * 4)?,
                    subject,
                ],
            )?;
            this.put(track + 12, heading)?;
            this.put(track + 16, view_type)?;
            this.put(
                track + 20,
                this.ram.read::<u32>(data::STICKS + (player as u32) * 4)?,
            )?;
            this.put(
                track + 24,
                [
                    this.ram.read::<f32>(data::CAMERA_FOCAL_LENGTHS)?,
                    this.ram.read::<f32>(data::CAMERA_FOCAL_LENGTHS + 4)?,
                ],
            )?;
            this.zero_memory(track + 32, 12)?;
            this.put(
                track + 44,
                [
                    this.ram.read::<u32>(data::GAME_FLAGS)?,
                    this.ram.read::<u32>(data::CONTROL_LOCKS)?,
                    0,
                    this.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                    this.ram.read::<u16>(data::CAMERA_ZONE)? as u32,
                    this.ram.read::<u32>(data::SPRITE_BUFFER)? + 304,
                    0,
                ],
            )?;
            this.put(track + 72, 0i32)?;
            this.put(track + 76, 0u32)?;
            this.put(
                track + 52,
                (this
                    .ram
                    .read::<u16>(data::ACTIVE_SKILLS + (player as u32) * 2)?)
                    as u32,
            )?;
            this.request(op::CameraTracking, [track, 0, 0, 0])?;
            Ok(())
        })
    }

    pub(super) fn change_camera_mode(
        &mut self,
        player: i32,
        mode: i32,
        param: i32,
        subject: u32,
        heading: f32,
        reset: i32,
    ) -> Result<()> {
        self.with_frame(80, |this, frame_base| {
            let track = frame_base;
            this.put(
                track,
                [
                    this.ram
                        .read::<u32>(data::CAMERA_CONTROLLERS + (player as u32) * 4)?,
                    0,
                    subject,
                ],
            )?;
            this.put(track + 12, heading)?;
            this.zero_memory(track + 16, 4)?;
            this.zero_memory(track + 20, 4)?;
            this.put(
                track + 24,
                [
                    this.ram.read::<f32>(data::CAMERA_FOCAL_LENGTHS)?,
                    this.ram.read::<f32>(data::CAMERA_FOCAL_LENGTHS + 4)?,
                ],
            )?;
            this.zero_memory(track + 32, 12)?;
            this.put(
                track + 44,
                [
                    this.ram.read::<u32>(data::GAME_FLAGS)?,
                    this.ram.read::<u32>(data::CONTROL_LOCKS)?,
                    0,
                    this.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                    this.ram.read::<u16>(data::CAMERA_ZONE)? as u32,
                    this.ram.read::<u32>(data::SPRITE_BUFFER)? + 304,
                    0,
                ],
            )?;
            this.put(track + 72, 0i32)?;
            this.put(track + 76, 0u32)?;
            this.put(track + 32, mode)?;
            this.put(track + 36, param)?;
            this.put(track + 40, reset)?;
            this.request(op::ChangeView, [track, 0, 0, 0])?;
            Ok(())
        })
    }

    pub(super) fn reset_camera_controller(
        &mut self,
        c: u32,
        position: u32,
        heading: f32,
        mode: i32,
    ) -> Result<()> {
        self.with_frame(80, |this, frame_base| {
            let track = frame_base;
            this.put(track, [c, 0, position])?;
            this.put(track + 12, heading)?;
            this.zero_memory(track + 16, 4)?;
            this.zero_memory(track + 20, 4)?;
            this.put(
                track + 24,
                [
                    this.ram.read::<f32>(data::CAMERA_FOCAL_LENGTHS)?,
                    this.ram.read::<f32>(data::CAMERA_FOCAL_LENGTHS + 4)?,
                ],
            )?;
            this.zero_memory(track + 32, 12)?;
            this.put(
                track + 44,
                [
                    this.ram.read::<u32>(data::GAME_FLAGS)?,
                    this.ram.read::<u32>(data::CONTROL_LOCKS)?,
                    0,
                    this.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                    this.ram.read::<u16>(data::CAMERA_ZONE)? as u32,
                    this.ram.read::<u32>(data::SPRITE_BUFFER)? + 304,
                    0,
                ],
            )?;
            this.put(track + 72, 0i32)?;
            this.put(track + 76, 0u32)?;
            this.put(track + 40, mode)?;
            this.request(op::ResetController, [track, 0, 0, 0])?;
            Ok(())
        })
    }

    pub(super) fn sequence(
        &mut self,
        c: u32,
        operation: u32,
        a: u32,
        b: u32,
        d: u32,
    ) -> Result<()> {
        self.with_frame(128, |this, frame_base| {
            let track = frame_base;
            this.put(track, c)?;
            this.zero_memory(track + 4, 4)?;
            this.zero_memory(track + 8, 4)?;
            this.zero_memory(track + 12, 4)?;
            this.zero_memory(track + 16, 4)?;
            this.zero_memory(track + 20, 4)?;
            this.put(
                track + 24,
                [
                    this.ram.read::<f32>(data::CAMERA_FOCAL_LENGTHS)?,
                    this.ram.read::<f32>(data::CAMERA_FOCAL_LENGTHS + 4)?,
                ],
            )?;
            this.zero_memory(track + 32, 12)?;
            this.put(
                track + 44,
                [
                    this.ram.read::<u32>(data::GAME_FLAGS)?,
                    this.ram.read::<u32>(data::CONTROL_LOCKS)?,
                    0,
                    this.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                    this.ram.read::<u16>(data::CAMERA_ZONE)? as u32,
                    this.ram.read::<u32>(data::SPRITE_BUFFER)? + 304,
                    0,
                ],
            )?;
            this.put(track + 72, 0i32)?;
            this.put(track + 76, 0u32)?;
            this.put(
                track + 72,
                this.ram.read::<i8>(data::STAGE_ACTORS + 730)? as i32,
            )?;
            this.put(
                track + 68,
                this.ram.read::<u32>(
                    data::RELEASED_BUTTONS + (this.ram.read::<u8>(c + 579)? as u32) * 4,
                )?,
            )?;
            if (this.ram.read::<i16>(data::CURRENT_STAGE)? as i32) == 4 {
                let activity = frame_base + 80;
                this.init_area_activity(activity)?;
                this.put(track + 76, activity)?;
                this.request(operation, [track, a, b, d])?;
            } else {
                this.request(operation, [track, a, b, d])?;
            }
            Ok(())
        })
    }

    pub(super) fn update_camera_sequence(&mut self, task: u32) -> Result<()> {
        let c: u32 = task;
        if (self.ram.read::<i32>(c + 524)? == 50) || (self.ram.read::<i32>(c + 524)? == 49) {
            self.sequence(c, op::RunCameraSequence, 0, 0, 0)?;
        }
        Ok(())
    }

    pub(super) fn start_camera_shot(
        &mut self,
        player: i32,
        id: i32,
        targets: [u32; 5],
    ) -> Result<()> {
        self.with_frame(32, |this, frame_base| {
            let anchors = frame_base;
            this.put(anchors, targets)?;
            this.sequence(
                this.ram
                    .read::<u32>(data::CAMERA_CONTROLLERS + (player as u32) * 4)?,
                op::StartShot,
                anchors,
                id as u32,
                0,
            )?;
            Ok(())
        })
    }

    pub(super) fn disable_shot_collision(&mut self, player: i32) -> Result<()> {
        self.request(
            op::DisableShotCollision,
            [
                self.ram
                    .read::<u32>(data::CAMERA_CONTROLLERS + (player as u32) * 4)?,
                0,
                0,
                0,
            ],
        )?;
        Ok(())
    }

    pub(super) fn start_camera_event(
        &mut self,
        player: i32,
        id: i32,
        finished: u32,
        eye: u32,
        skip: u8,
    ) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let out = frame_base;
            this.put(out, [finished, eye])?;
            this.sequence(
                this.ram
                    .read::<u32>(data::CAMERA_CONTROLLERS + (player as u32) * 4)?,
                op::StartCameraEvent,
                id as u32,
                out,
                skip as u32,
            )?;
            Ok(())
        })
    }

    pub(super) fn end_camera_event(&mut self, player: i32) -> Result<()> {
        self.sequence(
            self.ram
                .read::<u32>(data::CAMERA_CONTROLLERS + (player as u32) * 4)?,
            op::EndCameraEvent,
            0,
            0,
            0,
        )?;
        Ok(())
    }

    pub(super) fn create_camera_controller(
        &mut self,
        player: i32,
        position: u32,
        heading: f32,
        character: i32,
    ) -> Result<()> {
        self.with_frame(80, |this, frame_base| {
            let view: u32 = data::CAMERAS + ((player + 2) as u32) * 432;
            this.put(
                match player {
                    0 => data::PRIMARY_CAMERA,
                    1 => data::SECONDARY_CAMERA,
                    _ => super::arena_view_pointer(player as u32),
                },
                view,
            )?;
            let extra_view = player > 2
                || player == 1
                    && this
                        .host
                        .tools
                        .arena
                        .as_ref()
                        .is_some_and(|a| a.config.mission.is_some());
            if extra_view {
                this.copy(view, data::CAMERAS + 2 * 432, 432)?;
            }
            let viewport: i32 = if extra_view {
                0
            } else if player != 0 {
                2
            } else {
                if (this.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000) != 0 {
                    1
                } else {
                    0
                }
            };
            let viewport = if extra_view {
                let address = super::arena_viewport(player as u32);
                this.copy(address, data::VIEWPORTS, 164)?;
                address
            } else {
                data::VIEWPORTS + viewport as u32 * 164
            };
            let track = frame_base;
            this.put(track, [0, 0, position])?;
            this.put(track + 12, heading)?;
            this.zero_memory(track + 16, 4)?;
            this.zero_memory(track + 20, 4)?;
            this.put(
                track + 24,
                [
                    this.ram.read::<f32>(data::CAMERA_FOCAL_LENGTHS)?,
                    this.ram.read::<f32>(data::CAMERA_FOCAL_LENGTHS + 4)?,
                ],
            )?;
            this.zero_memory(track + 32, 12)?;
            this.put(
                track + 44,
                [
                    this.ram.read::<u32>(data::GAME_FLAGS)?,
                    this.ram.read::<u32>(data::CONTROL_LOCKS)?,
                    0,
                    this.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                    this.ram.read::<u16>(data::CAMERA_ZONE)? as u32,
                    this.ram.read::<u32>(data::SPRITE_BUFFER)? + 304,
                    0,
                ],
            )?;
            this.put(track + 72, 0i32)?;
            this.put(track + 76, 0u32)?;
            this.put(track + 32, player)?;
            this.put(track + 36, character)?;
            let value1 = this.request(
                op::NewController,
                [track, call::UPDATE_CAMERA_SEQUENCE, view, viewport],
            )?;
            this.put(data::CAMERA_CONTROLLERS + (player as u32) * 4, value1)?;
            Ok(())
        })
    }

    pub(super) fn clear_camera_controllers(&mut self) -> Result<()> {
        if self.host.tools.arena.is_some() {
            self.zero_memory(data::CAMERA_CONTROLLERS, crate::arena::SLOTS as u32 * 4)?;
            return Ok(());
        }
        self.put(data::CAMERA_CONTROLLERS + 4, 0u32)?;
        self.put(
            data::CAMERA_CONTROLLERS,
            self.ram.read::<u32>(data::CAMERA_CONTROLLERS + 4)?,
        )?;
        Ok(())
    }

    pub(super) fn release_camera_controllers(&mut self) -> Result<()> {
        for entry in 0..if self.host.tools.arena.is_some() {
            crate::arena::SLOTS as u32
        } else {
            2
        } {
            let c = self.ram.read::<u32>(data::CAMERA_CONTROLLERS + entry * 4)?;
            if c != 0 {
                self.destroy_task(c)?;
            }
        }
        self.clear_camera_controllers()?;
        self.put(data::PRIMARY_CAMERA, data::CAMERAS)?;
        Ok(())
    }

    pub(super) fn camera_region_changed(&mut self, player: i32) -> Result<i32> {
        Ok((self.ram.read::<u8>(
            self.ram
                .read::<u32>(data::CAMERA_CONTROLLERS + (player as u32) * 4)?
                + 585,
        )?) as i32)
    }

    pub(super) fn apply_camera_shake(&mut self, c: u32) -> Result<()> {
        self.request(
            op::CameraShake,
            [c, self.ram.read::<u32>(data::GAME_FLAGS)?, 0, 0],
        )?;
        Ok(())
    }

    pub(super) fn shake_player_view(&mut self, player: i32) -> Result<()> {
        self.apply_camera_shake(
            self.ram
                .read::<u32>(data::CAMERA_CONTROLLERS + (player as u32) * 4)?,
        )?;
        Ok(())
    }

    pub(super) fn shake_camera(
        &mut self,
        player: i32,
        index: i32,
        kind: i32,
        source: u32,
    ) -> Result<()> {
        let mut i: i32 = 0;
        while i < 2 {
            if ((player == (-1)) || (player == i))
                && ((self
                    .ram
                    .read::<u32>(data::CAMERA_CONTROLLERS + (i as u32) * 4)?)
                    != 0)
            {
                self.request(
                    op::StartShake,
                    [
                        self.ram
                            .read::<u32>(data::CAMERA_CONTROLLERS + (i as u32) * 4)?,
                        index as u32,
                        kind as u32,
                        source,
                    ],
                )?;
            }
            i += 1;
        }
        Ok(())
    }

    pub(super) fn project_view(&mut self, camera: u32, state: u32, index: i32) -> Result<()> {
        self.extra_gaisen_camera(camera)?;
        self.extra_tenchu2_camera(camera)?;
        self.with_frame(32, |this, frame_base| {
            let view = frame_base;
            this.put(
                view,
                [
                    camera,
                    state,
                    data::VIEWPORTS + (index as u32) * 164,
                    data::PROJECTION,
                    data::PRIMARY_VIEW + 112,
                ],
            )?;
            this.put(view + 20, this.ram.read::<f32>(data::PROJECTION_DEPTH_MAX)?)?;
            this.put(view + 24, index)?;
            this.request(op::ProjectView, [view, 0, 0, 0])?;
            Ok(())
        })
    }

    pub(super) fn update_primary_view(&mut self, camera: u32) -> Result<()> {
        self.project_view(
            camera,
            data::PRIMARY_VIEW,
            if (self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000) != 0 {
                1
            } else {
                0
            },
        )?;
        Ok(())
    }

    pub(super) fn update_secondary_view(&mut self, camera: u32) -> Result<()> {
        self.project_view(camera, data::SECONDARY_VIEW, 2)?;
        Ok(())
    }

    pub(super) fn init_cameras(&mut self) -> Result<()> {
        self.put(data::PRIMARY_CAMERA, data::CAMERAS)?;
        self.put(data::SECONDARY_CAMERA, data::CAMERAS + 1296)?;
        self.put(data::STAGE_VALUE1D8, 0i32)?;
        self.put(data::PROJECTION_DEPTH_MAX, 2.3E+8)?;
        self.request(op::InitViews, [data::CAMERAS, data::VIEWPORTS, 0, 0])?;
        self.update_primary_view(self.ram.read::<u32>(data::PRIMARY_CAMERA)?)?;
        Ok(())
    }

    pub(super) fn setup_camera(&mut self) -> Result<()> {
        self.put(data::CAMERA_FOCAL_LENGTHS, [500f32, 500.])?;
        Ok(())
    }
}
