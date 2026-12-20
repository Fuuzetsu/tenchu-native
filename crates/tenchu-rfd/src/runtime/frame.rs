use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn create_x_ray(&mut self, kind: i16) -> Result<u32> {
        self.request(
            op::XRay,
            [
                kind as u32,
                call::UPDATE_X_RAY,
                call::DRAW_X_RAY,
                if (self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000) != 0 {
                    0
                } else {
                    data::TIMER_FLAGS
                },
            ],
        )
    }

    pub(super) fn update_x_ray(&mut self, task: u32) -> Result<()> {
        let value1 = u32::from(
            ((self.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) != 0)
                || ((self.remap_buttons(self.ram.read::<u32>(data::RELEASED_BUTTONS)?, 0)? & 512)
                    != 0),
        );
        self.request(
            op::StepXRay,
            [
                task,
                data::TIMER_FLAGS,
                self.ram.read::<f32>(data::VIEWPORTS + 8)?.to_bits(),
                value1,
            ],
        )?;
        Ok(())
    }

    pub(super) fn draw_aim_marker(&mut self, visible: i32, valid: i32, player: i32) -> Result<()> {
        if visible != 0 {
            self.request(
                op::AimMarker,
                [
                    player as u32,
                    valid as u32,
                    self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
                    0,
                ],
            )?;
        }
        Ok(())
    }

    pub(super) fn play_frame_events(&mut self, actor: u32, events: u32) -> Result<i32> {
        self.with_frame(64, |this, frame_base| {
            let call = frame_base;
            this.zero_memory(call, 4)?;
            this.zero_memory(call + 4, 4)?;
            this.zero_memory(call + 8, 4)?;
            this.zero_memory(call + 12, 4)?;
            this.zero_memory(call + 16, 4)?;
            this.zero_memory(call + 20, 4)?;
            this.zero_memory(call + 24, 4)?;
            this.zero_memory(call + 28, 4)?;
            loop {
                let result: u32 = this.request(
                    op::ActorFrame,
                    [
                        actor,
                        events,
                        call,
                        u32::from(
                            (this.ram.read::<u16>(data::RELEASE_LANGUAGE)? == 0)
                                && ((this.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000) == 0),
                        ),
                    ],
                )?;
                if result < 2 {
                    return Ok(result as i32);
                }
                let value = frame_base + 32;
                this.copy(value, call, 32)?;
                'switch: {
                    match result.wrapping_sub(1) {
                        1 => {
                            this.play_actor_sound(
                                this.ram.read::<u32>(value + 8)? as u16,
                                this.ram.read::<u32>(value + 4)?,
                            )?;
                        }
                        3 => {
                            this.play_footstep(
                                this.ram.read::<u32>(value + 4)?,
                                this.ram.read::<u32>(value + 8)? as i32,
                            )?;
                        }
                        4 => {
                            this.play_effect(this.ram.read::<u32>(value + 8)? as u16, 0)?;
                        }
                        5 => {
                            this.play_actor_voice(
                                this.ram.read::<u32>(value + 4)?,
                                this.ram.read::<u32>(value + 8)? as i32,
                            )?;
                        }
                        6 => {
                            this.apply_frame_effect(
                                this.ram.read::<u32>(value + 4)?,
                                this.ram.read::<u32>(value + 8)? as u16,
                                this.ram.read::<u32>(value + 12)? as u16,
                            )?;
                        }
                        15 => {
                            this.begin_attack(
                                this.ram.read::<u32>(value + 4)?,
                                this.ram
                                    .read::<f32>(this.ram.read::<u32>(value + 4)? + 76)?,
                                this.ram.read::<u32>(value + 8)?,
                                this.ram.read::<u32>(value + 12)?,
                                this.ram
                                    .read::<i16>(this.ram.read::<u32>(value + 4)? + 90)?,
                            )?;
                        }
                        17 => {
                            this.shake_camera(
                                -1,
                                this.ram.read::<u32>(value + 8)? as i32,
                                this.ram.read::<u32>(value + 12)? as i32,
                                this.ram.read::<u32>(value + 4)? + 600,
                            )?;
                        }
                        18 => {
                            this.callback(
                                this.ram.read::<u32>(value + 8)?,
                                this.ram.read::<u32>(value + 4)?,
                            )?;
                        }
                        19 => {
                            this.pair_callback(
                                this.ram.read::<u32>(value + 8)?,
                                this.ram.read::<u32>(value + 4)?,
                                this.ram.read::<u32>(value)? + 8,
                            )?;
                        }
                        20 => {
                            this.start_joint_discharge(
                                this.ram.read::<u32>(value + 4)?,
                                this.ram.read::<u32>(value + 8)? as f32,
                            )?;
                        }
                        21 => {
                            this.break_model_apart(this.ram.read::<u32>(value + 4)? + 160)?;
                        }
                        23 => {
                            let pulse: i32 =
                                if ((this.ram.read::<u16>(this.ram.read::<u32>(value)? + 2)?)
                                    as i32)
                                    == 24
                                {
                                    3
                                } else {
                                    if ((this.ram.read::<u16>(this.ram.read::<u32>(value)? + 2)?)
                                        as i32)
                                        == 25
                                    {
                                        5
                                    } else {
                                        1
                                    }
                                };
                            this.vibrate(
                                pulse,
                                (this
                                    .ram
                                    .read::<u8>(this.ram.read::<u32>(value + 4)? + 915)?)
                                    as i32,
                                1,
                                this.ram.read::<u32>(value + 8)? as i16,
                                this.ram.read::<u32>(value + 12)? as i32,
                            )?;
                            break 'switch;
                        }
                        28 => {
                            this.create_cut_effect(
                                this.ram.read::<u32>(value + 4)?,
                                this.ram.read::<u32>(value + 4)? + 160,
                                this.ram.read::<u32>(value + 8)? as u16,
                                value + 16,
                                this.ram.read::<u32>(value + 12)? as i16,
                            )?;
                        }
                        29 => {
                            this.heal_attacker(
                                this.ram.read::<u32>(value + 4)?,
                                this.ram.read::<u32>(value + 8)? as f32,
                            )?;
                        }
                        30 => {
                            this.set_model_effect(
                                this.ram.read::<u32>(value + 4)? + 160,
                                this.ram.read::<u32>(value + 8)? as i16,
                                this.ram.read::<u32>(value + 12)? as i16,
                            )?;
                        }
                        33 => {
                            this.start_negative(
                                this.ram.read::<u32>(value + 4)?,
                                this.ram.read::<u32>(value + 8)? as u16,
                                this.ram.read::<u32>(value + 12)? as i32,
                            )?;
                        }
                        34 => {
                            this.stop_negative(this.ram.read::<u32>(value + 8)? as i32)?;
                        }
                        35 => {
                            this.create_heart(
                                this.ram.read::<u32>(value + 4)?,
                                this.ram.read::<u32>(value + 8)? as i32,
                                this.ram.read::<u32>(value + 12)? as f32,
                            )?;
                        }
                        40 => {
                            this.create_x_ray(this.ram.read::<u32>(value + 8)? as i16)?;
                        }
                        42 => {
                            this.spawn_material_effect(
                                this.ram.read::<u32>(value + 4)?,
                                value + 16,
                            )?;
                        }
                        47 => {
                            this.create_poem()?;
                        }
                        _ => {
                            return Err(
                                this.failure(text::INVALID_FRAME_CALLBACK, result.wrapping_sub(1))
                            );
                        }
                    }
                }
            }
        })
    }

    pub(super) fn record_noise(&mut self, point: u32, squared: f32) -> Result<()> {
        self.request(
            op::RecordNoise,
            [
                data::STAGE_ACTORS,
                self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                point,
                squared.to_bits(),
            ],
        )?;
        Ok(())
    }

    pub(super) fn play_actor_cue(&mut self, actor: u32, sound: u32) -> Result<()> {
        if (sound & 0x10000) != 0 {
            self.play_effect(sound as u16, 0)?;
        } else {
            self.play_actor_sound(sound as u16, actor)?;
        }
        Ok(())
    }

    pub(super) fn play_actor_voice(&mut self, actor: u32, voice: i32) -> Result<()> {
        let sound: u32 = self.request(
            op::ActorVoice,
            [actor, voice as u32, data::STAGE_ACTORS + 688, 0],
        )?;
        if sound != 0xffff {
            self.play_actor_cue(actor, sound)?;
        }
        Ok(())
    }

    pub(super) fn play_footstep(&mut self, actor: u32, step: i32) -> Result<()> {
        let sound: u32 = self.request(
            op::StepSound,
            [
                actor,
                step as u32,
                data::STAGE_ACTORS,
                ((self.ram.read::<i16>(data::CURRENT_STAGE)? as i32)
                    | (if (self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000) != 0 {
                        256
                    } else {
                        0
                    })) as u32,
            ],
        )?;
        self.play_actor_cue(actor, sound)?;
        Ok(())
    }

    pub(super) fn create_heart(&mut self, actor: u32, joint: i32, duration: f32) -> Result<u32> {
        self.with_frame(16, |this, frame_base| {
            let options = frame_base;
            this.put(
                options,
                [
                    call::UPDATE_HEART,
                    this.ram.read::<u16>(data::REGIONAL_EFFECT_MODE)? as u32,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                ],
            )?;
            this.request(
                op::Heart,
                [actor, joint as u32, duration.to_bits(), options],
            )
        })
    }

    pub(super) fn heart(&mut self, data: u32, update: bool) -> Result<()> {
        self.with_frame(160, |this, frame_base| {
            let world = frame_base;
            this.init_draw_world(world)?;
            let motion = frame_base + 64;
            this.init_motion_scene(motion, data + 32, 0)?;
            let input = frame_base + 112;
            this.put(
                input,
                [
                    world,
                    motion,
                    data::BOUNDS_TRANSFORM,
                    data::ACTIVE_CLOTH,
                    this.ram.read::<u32>(data::GRAPHICS_DEVICE)?,
                    this.ram.read::<u32>(data::LEGACY_FILES + 280)?,
                    this.ram.read::<u32>(data::PRIMARY_CAMERA)?,
                    this.ram.read::<u32>(data::DISPLAY_FLAGS)?,
                    this.ram.read::<u16>(data::REGIONAL_EFFECT_MODE)? as u32,
                    this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1,
                    call::REDRAW_HEART,
                ],
            )?;
            this.request(op::StepHeart, [data, input, u32::from(update), 0])?;
            Ok(())
        })
    }
}
