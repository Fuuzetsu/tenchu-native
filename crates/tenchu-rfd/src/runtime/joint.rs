use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn start_paired_scene(&mut self, attacker: u32, target: u32) -> Result<i32> {
        self.with_frame(48, |this, frame_base| {
            let setup = frame_base;
            this.put(setup, this.ram.read::<i16>(data::CURRENT_STAGE)? as i32)?;
            this.put(
                setup + 4,
                [
                    this.ram.read::<u32>(data::PENDING_DEFEAT_SOURCE)?,
                    data::STAGE_ACTORS + 730,
                    data::CONTROL_LOCKS,
                    data::TIMER_FLAGS,
                    call::UPDATE_PAIRED_SCENE,
                    call::IDLE_ACTOR,
                    data::EM15_PAIRED_EVENTS,
                    data::BS05_PAIRED_EVENTS,
                ],
            )?;
            Ok(this.request(op::StartEnemyPair, [attacker, target, setup, 0])? as i32)
        })
    }

    pub(super) fn try_joint_kill(&mut self, attacker: u32, victim: u32) -> Result<i32> {
        self.with_frame(48, |this, frame_base| {
            let setup = frame_base;
            this.put(setup, this.ram.read::<i16>(data::CURRENT_STAGE)? as i32)?;
            this.put(
                setup + 4,
                [
                    this.ram.read::<u32>(data::PLAYER_ACTORS)?,
                    this.ram.read::<u32>(data::PLAYER_ACTORS + 4)?,
                ],
            )?;
            this.put(
                setup + 12,
                [
                    data::JOINT_LEADER,
                    this.ram.read::<u32>(data::SPRITE_BUFFER)? + 1632 + 24,
                    data::STAGE_ACTORS + 730,
                    data::CONTROL_LOCKS,
                    data::TIMER_FLAGS,
                    call::UPDATE_JOINT_SCENE,
                    data::EVENTS,
                    384,
                ],
            )?;
            let task: u32 = this.request(op::TryJoint, [attacker, victim, setup, 0])?;
            if task != 0 {
                this.put(data::JOINT_SCENE, task)?;
            }
            Ok(i32::from(task != 0))
        })
    }

    pub(super) fn playback(&mut self, data: u32, enemy: bool) -> Result<()> {
        self.with_frame(128, |this, frame_base| {
            let scene: u32 = data;
            let world = frame_base;
            this.init_paired_playback_frame(world)?;
            if enemy {
                this.put(world + 56, call::UPDATE_KAGURA_WOLF_EFFECT)?;
                this.put(world + 60, call::DRAW_KAGURA_WOLF_EFFECT)?;
                this.put(world + 64, 1084u32)?;
            } else {
                if (this.ram.read::<i16>(scene + 72)? as i32) == 4 {
                    let value1 =
                        this.remap_buttons(this.ram.read::<u32>(data::RECENT_BUTTONS)?, 0)?;
                    this.put(world + 52, value1)?;
                    let value2 = this.ram.read::<u32>(world + 52)?
                        | (if this.online_session_active()? != 0 {
                            this.ram.read::<u32>(data::RECENT_BUTTONS + 4)?
                        } else {
                            this.remap_buttons(this.ram.read::<u32>(data::RECENT_BUTTONS + 4)?, 1)?
                        });
                    this.put(world + 52, value2)?;
                }
            }
            let mut resume: u32 = 0;
            loop {
                resume = this.request(op::JointScene, [scene, world, resume, u32::from(enemy)])?;
                'switch: {
                    match resume {
                        0 => {
                            return Ok(());
                        }
                        1 => {
                            let actor: u32 = this.ram.read::<u32>(
                                scene + 60 + (this.ram.read::<i16>(scene + 74)? as u32) * 4,
                            )?;
                            let original: u32 = this.ram.read::<u32>(
                                scene + 48 + (this.ram.read::<i16>(scene + 74)? as u32) * 4,
                            )?;
                            let value3 = this.create_attachment(
                                (this
                                    .ram
                                    .read::<u16>(this.ram.read::<u32>(original + 876)? + 164)?)
                                    as i32,
                                5,
                                actor + 160,
                                actor,
                            )?;
                            this.put(actor + 876, value3)?;
                            this.set_attachment_visibility(
                                actor + 160,
                                i32::from((this.ram.read::<u32>(original + 372)? & 0x100000) == 0),
                                0,
                            )?;
                            break 'switch;
                        }
                        2 => {
                            this.queue_health_display(2, this.ram.read::<u32>(scene + 56)?, 0, 0)?;
                            return Ok(());
                        }
                        _ => {
                            return Err(this.failure(text::INVALID_JOINT_SCENE, resume));
                        }
                    }
                }
            }
        })
    }

    pub(super) fn init_paired_playback_frame(&mut self, object_ptr: u32) -> Result<()> {
        self.put(object_ptr, 2008u32)?;
        self.put(object_ptr + 4, call::LOAD_JOINT_ACTOR)?;
        self.put(object_ptr + 8, call::RELEASE_JOINT)?;
        self.put(object_ptr + 12, data::JOINT_PLAYBACK)?;
        self.put(object_ptr + 16, data::STAGE_ACTIVE)?;
        self.put(object_ptr + 20, data::STAGE_ACTORS + 730)?;
        self.put(object_ptr + 24, data::CONTROL_LOCKS)?;
        self.put(object_ptr + 28, data::TIMER_FLAGS)?;
        self.put(object_ptr + 32, data::MISSION_STATS)?;
        self.put(
            object_ptr + 36,
            [
                self.ram.read::<u32>(data::PLAYER_CAMERAS)?,
                self.ram.read::<u32>(data::PLAYER_CAMERAS + 4)?,
            ],
        )?;
        self.put(object_ptr + 44, data::MODEL_RESOURCES)?;
        self.put(object_ptr + 48, data::MODEL_FILES)?;
        self.put(object_ptr + 52, 0u32)?;
        self.put(object_ptr + 56, call::UPDATE_PLAYER_JOINT_EFFECT)?;
        self.put(object_ptr + 60, call::DRAW_PLAYER_JOINT_EFFECT)?;
        self.put(object_ptr + 64, 3544u32)?;
        self.init_effect_frame(object_ptr + 68)?;
        Ok(())
    }

    pub(super) fn role(&mut self, actor: u32, clip: u32) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let world = frame_base;
            this.put(
                world,
                [
                    data::MODEL_RESOURCES,
                    data::MODEL_FILES,
                    data::PROJECTION,
                    call::DRAW_SCENE_ACTOR,
                ],
            )?;
            'switch: {
                match this.request(op::JointAction, [actor, clip, world, 0])? {
                    1 => {
                        let victim: u32 = this.ram.read::<u32>(actor + 1160)?;
                        this.start_camera_shot(
                            this.ram.read::<u8>(actor + 915)? as i32,
                            this.ram.read::<i32>(actor + 772)?,
                            [
                                actor + 272,
                                victim + 272,
                                actor + 288 + 4,
                                victim + 288 + 4,
                                victim + 272,
                            ],
                        )?;
                        break 'switch;
                    }
                    2 => {
                        this.play_frame_events(actor, this.ram.read::<u32>(actor + 1216)?)?;
                    }
                    _ => {}
                }
            }
            Ok(())
        })
    }

    pub(super) fn kagura(&mut self, data: u32, update: bool) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let frame = frame_base;
            this.init_effect_frame(frame)?;
            let active: bool = ((this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) == 0)
                && (this.ram.read::<i8>(data::STAGE_ACTORS + 730)? != 0);
            this.request(
                op::KaguraMist,
                [
                    data,
                    frame,
                    u32::from(update),
                    (u32::from(active))
                        | (if (this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000) != 0 {
                            2
                        } else {
                            0
                        }),
                ],
            )?;
            Ok(())
        })
    }

    pub(super) fn mist(&mut self, data: u32, update: bool) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let frame = frame_base;
            this.init_effect_frame(frame)?;
            let active: bool = ((this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) == 0)
                && (this.ram.read::<i8>(data::STAGE_ACTORS + 730)? != 0);
            if this.request(
                op::JointMist,
                [data, frame, u32::from(update), u32::from(active)],
            )? != 0
            {
                this.put(data::EFFECT_VIEW_INDEX, 1i32)?;
            }
            Ok(())
        })
    }
}
