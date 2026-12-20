use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn initialize_model_sounds(&mut self) -> Result<()> {
        self.request(op::ModelSounds, [data::MODEL_SOUNDS, 0, 0, 0])?;
        let mut i: i32 = 0;
        while i < 7 {
            self.put(
                data::SOUND_GROUPS + (i as u32) * 4,
                data::MODEL_SOUNDS + (i as u32) * 8,
            )?;
            i += 1;
        }
        Ok(())
    }

    pub(super) fn apply(&mut self, object_ptr: u32, actor: u32, source: u32) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let point = frame_base;

            if (this.ram.read::<u32>(object_ptr)? & 1) != 0 {
                this.create_cut_effect(
                    actor,
                    actor + 160,
                    this.ram.read::<u32>(object_ptr + 4)? as u16,
                    object_ptr + 16,
                    this.ram.read::<u32>(object_ptr + 8)? as i16,
                )?;
            }
            if (this.ram.read::<u32>(object_ptr)? & 2) != 0 {
                this.joint_position(
                    point,
                    actor + 160,
                    this.ram.read::<u32>(object_ptr + 4)? as i32,
                )?;
                this.create_blow_effect(point, source + 160)?;
            }
            if (this.ram.read::<u32>(object_ptr)? & 4) != 0 {
                this.start_burning(actor + 160)?;
            }
            if (this.ram.read::<u32>(object_ptr)? & 8) != 0 {
                this.joint_position(
                    point,
                    actor + 160,
                    this.ram.read::<u32>(object_ptr + 4)? as i32,
                )?;
                this.gunfire_create_gun_hit(point, true)?;
            }
            if this.ram.read::<i32>(object_ptr + 12)? != (-1) {
                if (this.ram.read::<u32>(object_ptr)? & 16) != 0 {
                    this.play_effect(this.ram.read::<i32>(object_ptr + 12)? as u16, 0)?;
                } else {
                    this.play_actor_sound(this.ram.read::<i32>(object_ptr + 12)? as u16, actor)?;
                }
            }
            if (this.ram.read::<u32>(object_ptr)? & 32) != 0 {
                let value1 = u32::from((this.actor_effect(actor)? as i32) != 0);
                this.queue_health_display(
                    i32::from(
                        ((this
                            .ram
                            .read::<u8>(this.ram.read::<u32>(actor + 1164)? + 915)?)
                            as i32)
                            != 0,
                    ),
                    actor,
                    0,
                    value1,
                )?;
            }
            Ok(())
        })
    }

    pub(super) fn apply_frame_effect(&mut self, actor: u32, effect: u16, value: u16) -> Result<()> {
        self.with_frame(32, |this, frame_base| {
            let impact = frame_base;

            match effect as i32 {
                1 => {
                    this.step_joint_effect(actor, value)?;
                }
                2 => {
                    this.dusty_joint_effect(actor, value)?;
                }
                3 => {
                    this.ripple_joint_effect(actor, value)?;
                }
                4 => {
                    this.splash_actor_effect(actor, value)?;
                }
                7 => {
                    this.request_model_effect(actor + 160, value as i32)?;
                }
                _ => {
                    this.request(
                        op::FrameImpact,
                        [
                            actor + 160,
                            this.ram.read::<u32>(actor + 1164)?,
                            (effect as u32) | ((value as u32) << 16),
                            impact,
                        ],
                    )?;
                    this.apply(impact, actor, 0)?;
                }
            }
            Ok(())
        })
    }

    pub(super) fn play_hit_effects(&mut self, actor: u32, source: u32, joint: i32) -> Result<()> {
        self.with_frame(48, |this, frame_base| {
            let impact = frame_base;

            let context = frame_base + 32;
            this.put(
                context,
                [
                    this.ram.read::<i32>(actor + 808)? as u32,
                    this.ram.read::<u16>(actor + 1408)? as u32,
                    joint as u32,
                ],
            )?;
            this.request(op::HitImpact, [actor + 160, source, context, impact])?;
            this.apply(impact, actor, source)?;
            Ok(())
        })
    }

    pub(super) fn update_attacker_effect(&mut self, actor: u32, source: u32) -> Result<()> {
        let enable: i32 = (self.request(
            op::ImpactAttacker,
            [self.ram.read::<u16>(actor + 376)? as u32, source, 0, 0],
        )?) as i32;
        if enable != (-1) {
            self.request_model_effect(source + 160, enable)?;
        }
        Ok(())
    }

    pub(super) fn break_model_apart(&mut self, model: u32) -> Result<()> {
        let value1 = u32::from((self.get_game_mode()? as i32) == 3);
        let cut: u32 = self.request(
            op::BreakApart,
            [
                model,
                self.ram.read::<u16>(data::REGIONAL_EFFECT_MODE)? as u32,
                value1,
                0,
            ],
        )?;
        if cut != 0 {
            self.create_forward_cut(0, model, 10, (cut.wrapping_sub(1)) as i16)?;
        }
        Ok(())
    }

    pub(super) fn joint_fire(&mut self, task: u32, advance: bool) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let frame = frame_base;
            this.init_effect_frame(frame)?;
            let flags: u32 = (u32::from(advance))
                | (if (this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) != 0 {
                    2
                } else {
                    0
                });
            this.request(
                op::StepJointFire,
                [
                    task,
                    frame,
                    flags,
                    this.ram.read::<u32>(data::RENDER_FRAME)?,
                ],
            )?;
            Ok(())
        })
    }

    pub(super) fn create_burning_manager(&mut self) -> Result<u32> {
        self.request(op::BurningManager, [call::BURNING_LIST, 0, 0, 0])
    }

    pub(super) fn start_burning(&mut self, model: u32) -> Result<u32> {
        self.request(op::StartJointFire, [data::FIRE_CALLBACKS, model, 0, 0])
    }

    pub(super) fn ofuda(&mut self, task: u32, advance: bool, operation: u32) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let frame = frame_base;
            this.init_effect_frame(frame)?;
            let flags: u32 = (u32::from(advance))
                | (if (this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) != 0 {
                    2
                } else {
                    0
                });
            let work: u32 = this.ram.read::<u32>(data::SPRITE_BUFFER)?;
            if (this.request(operation, [task, frame, flags, work + 1656])?) != 0 {
                this.put(
                    data::EFFECT_VIEW_INDEX,
                    this.ram.read::<u32>(frame + 4)? as i32,
                )?;
            }
            Ok(())
        })
    }

    pub(super) fn create_death_aura(&mut self, model: u32) -> Result<u32> {
        self.request(op::StartDeathAura, [model, data::OFUDA_CALLBACKS, 0, 0])
    }

    pub(super) fn create_vanish(&mut self, model: u32) -> Result<u32> {
        self.request(op::StartVanish, [model, 0, 0, 0])
    }

    pub(super) fn create_dark_spout(&mut self, point: u32) -> Result<()> {
        self.request(op::DarkSpout, [point, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn create_k_warp(&mut self, model: u32) -> Result<u32> {
        self.request(
            op::StartJointFire,
            [data::FIRE_CALLBACKS, model, data::OFUDA_CALLBACKS, 0],
        )
    }

    pub(super) fn create_ofuda(&mut self, point: u32, direction: u32, mode: i16) -> Result<u32> {
        self.request(
            op::FlyingOfuda,
            [data::OFUDA_CALLBACKS, point, direction, mode as u32],
        )
    }

    pub(super) fn counter_body(&mut self, data: u32, advance: bool) -> Result<()> {
        let body: u32 = data;
        let result: u32 = self.request(
            op::StepCounterBody,
            [
                data,
                u32::from(advance),
                u32::from(!((self.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) == 0)),
                0,
            ],
        )?;
        if (result & 1) != 0 {
            self.register_actor(body)?;
        }
        if (result & 2) != 0 {
            self.unregister_actor(body)?;
        }
        if (result & 4) != 0 {
            self.destroy_task(body)?;
        }
        Ok(())
    }

    pub(super) fn create_charm_counter(&mut self, actor: u32) -> Result<u32> {
        self.request(
            op::CounterBody,
            [actor, data::GUARD_CALLBACKS, data::OFUDA_CALLBACKS, 0],
        )
    }

    pub(super) fn setup_impacts(&mut self) -> Result<()> {
        self.put(data::FIRE_CALLBACKS, [call::TICK_FIRE, call::DRAW_FIRE])?;
        self.put(
            data::OFUDA_CALLBACKS,
            [
                call::TICK_OFUDA,
                call::DRAW_OFUDA,
                call::TICK_FLIGHT,
                call::DRAW_FLIGHT,
                call::TICK_SPHERE,
                call::DRAW_SPHERE,
            ],
        )?;
        self.put(
            data::GUARD_CALLBACKS,
            [
                call::UPDATE_CHARM_CIRCLE,
                call::POSITION_CHARM_CIRCLE,
                call::UPDATE_CHARM_COUNTER,
                call::PAUSE_CHARM_COUNTER,
            ],
        )?;
        Ok(())
    }
}
