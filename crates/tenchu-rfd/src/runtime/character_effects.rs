use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn actor_effects(&mut self, actor: u32, enemy: bool) -> Result<()> {
        self.with_frame(32, |this, frame_base| {
            let scene = frame_base;
            this.init_actor_effects_frame(scene)?;
            this.request(op::CharacterEffects, [actor, scene, u32::from(enemy), 0])?;
            let model: u32 = actor + 160;
            let hp: u32 = actor + 72;
            for entry in 0..3 {
                let job = this.ram.read::<u32>(scene + 12 + entry * 4)?;
                match job {
                    0 => {
                        return Ok(());
                    }
                    1 => {
                        this.create_oni_effects(model, hp)?;
                    }
                    2 => {
                        this.create_oni_aura(model)?;
                    }
                    3 => {
                        this.create_attachment_dust(
                            this.ram.read::<u32>(actor + 876)?,
                            actor + 796,
                            1.,
                        )?;
                    }
                    4 => {
                        this.create_eye_effect(model, hp)?;
                    }
                    5 => {
                        this.create_arm_effect(model, hp)?;
                    }
                    6 => {
                        this.create_second_aura(model, hp)?;
                    }
                    7 => {
                        this.create_skull_aura(model, hp)?;
                    }
                    8 => {
                        this.create_head_effect(model, hp)?;
                    }
                    _ => {
                        this.create_aura(model, hp, job)?;
                        this.create_aura_breath(model, hp, job)?;
                    }
                }
            }
            Ok(())
        })
    }

    pub(super) fn init_actor_effects_frame(&mut self, object_ptr: u32) -> Result<()> {
        self.put(
            object_ptr,
            self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
        )?;
        self.put(
            object_ptr + 4,
            self.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
        )?;
        self.put(
            object_ptr + 8,
            self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
        )?;
        Ok(())
    }

    pub(super) fn start_enemy_effects(&mut self, actor: u32) -> Result<()> {
        self.actor_effects(actor, true)?;
        Ok(())
    }

    pub(super) fn start_player_effects(&mut self, actor: u32) -> Result<()> {
        self.actor_effects(actor, false)?;
        Ok(())
    }

    pub(super) fn create_eye_effect(&mut self, model: u32, health: u32) -> Result<u32> {
        self.request(
            op::CreateEyes,
            [model, health, call::UPDATE_EYE_GLOW, call::DRAW_EYE_GLOW],
        )
    }

    pub(super) fn eye_glow(&mut self, data: u32, advance: bool) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let scene = frame_base;
            this.init_eye_glow_frame(scene)?;
            this.request(
                op::StepEyes,
                [
                    data,
                    scene,
                    u32::from(advance),
                    this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1,
                ],
            )?;
            Ok(())
        })
    }

    pub(super) fn init_eye_glow_frame(&mut self, object_ptr: u32) -> Result<()> {
        self.init_effect_frame(object_ptr)?;
        self.put(object_ptr + 60, self.ram.read::<u32>(data::DISPLAY_FLAGS)?)?;
        Ok(())
    }

    pub(super) fn create_arm_spark(&mut self, model: u32, target: u32) -> Result<u32> {
        self.request(
            op::ArmSpark,
            [model, target, call::UPDATE_ARM_SPARK, call::DRAW_ARM_SPARK],
        )
    }

    pub(super) fn create_arm_effect(&mut self, model: u32, health: u32) -> Result<u32> {
        self.request(
            op::ArmEffect,
            [
                model,
                health,
                call::UPDATE_ARM_EFFECT,
                call::DRAW_ARM_EFFECT,
            ],
        )
    }

    pub(super) fn arm(&mut self, ops: u32, data: u32, advance: bool) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let frame = frame_base;
            this.init_effect_frame(frame)?;
            if this.request(
                ops,
                [
                    data,
                    frame,
                    u32::from(advance),
                    this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1,
                ],
            )? != 0
            {
                this.put(
                    data::EFFECT_VIEW_INDEX,
                    this.ram.read::<u32>(frame + 4)? as i32,
                )?;
            }
            Ok(())
        })
    }

    pub(super) fn create_fuse(&mut self, model: u32, position: u32) -> Result<u32> {
        let fuse: u32 = self.request(
            op::Fuse,
            [model, position, call::UPDATE_FUSE, call::DRAW_FUSE],
        )?;
        Ok(fuse)
    }

    pub(super) fn fuse_frame(&mut self, fuse: u32, advance: bool) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let frame = frame_base;
            this.init_effect_frame(frame)?;
            let state: u32 = this.request(
                op::StepFuse,
                [
                    fuse,
                    frame,
                    u32::from(advance),
                    this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1,
                ],
            )?;
            if state != 0 {
                this.put(
                    data::EFFECT_VIEW_INDEX,
                    this.ram.read::<u32>(frame + 4)? as i32,
                )?;
            }
            Ok(())
        })
    }

    pub(super) fn damage_effect(
        &mut self,
        model: u32,
        scale: i16,
        duration: i16,
        variant: u32,
    ) -> Result<u32> {
        self.with_frame(32, |this, frame_base| {
            let scene = frame_base;
            this.put(
                scene,
                [
                    call::UPDATE_SPECIAL_DAMAGE,
                    call::DRAW_SPECIAL_DAMAGE,
                    0,
                    this.ram.read::<i16>(data::EVENT_CUT)? as u32,
                    variant,
                ],
            )?;
            this.request(
                op::DamageEffect,
                [model, scale as u32, duration as u32, scene],
            )
        })
    }

    pub(super) fn start_breath_hit_effect(&mut self, model: u32, duration: i16) -> Result<u32> {
        self.damage_effect(model, 1, duration, 1)
    }

    pub(super) fn draw_damage(&mut self, data: u32, advance: bool) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let frame = frame_base;
            this.init_effect_frame(frame)?;
            this.request(
                op::StepDamageEffect,
                [
                    data,
                    frame,
                    u32::from(advance),
                    this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1,
                ],
            )?;
            Ok(())
        })
    }

    pub(super) fn create_skull_aura(&mut self, model: u32, health: u32) -> Result<u32> {
        self.request(
            op::SkullAura,
            [
                model,
                health,
                call::UPDATE_SKULL_AURA,
                call::DRAW_SKULL_AURA,
            ],
        )
    }

    pub(super) fn create_head_effect(&mut self, model: u32, health: u32) -> Result<u32> {
        self.with_frame(16, |this, frame_base| {
            let callbacks = frame_base;
            this.put(
                callbacks,
                [call::UPDATE_HEAD_EFFECT, call::DRAW_HEAD_EFFECT],
            )?;
            this.request(op::HeadEffect, [model, health, callbacks, 0])
        })
    }

    pub(super) fn aura_frame(&mut self, service: u32, data: u32, advance: bool) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let frame = frame_base;
            this.init_effect_frame(frame)?;
            this.request(
                service,
                [
                    data,
                    frame,
                    this.ram.read::<u32>(data::RENDER_FRAME)?,
                    (u32::from(advance))
                        | (if (this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) != 0 {
                            2
                        } else {
                            0
                        }),
                ],
            )?;
            Ok(())
        })
    }

    pub(super) fn create_aura(&mut self, model: u32, health: u32, color: u32) -> Result<u32> {
        self.with_frame(16, |this, frame_base| {
            let callbacks = frame_base;
            this.put(callbacks, [call::UPDATE_AURA, call::DRAW_AURA])?;
            this.request(op::BodyAura, [model, health, color, callbacks])
        })
    }

    pub(super) fn body_aura(&mut self, data: u32, advance: bool) -> Result<()> {
        self.with_frame(80, |this, frame_base| {
            let frame = frame_base;
            this.init_effect_frame(frame)?;
            let scene = frame_base + 64;
            this.put(
                scene,
                [
                    this.ram.read::<u32>(data::RENDER_FRAME)?,
                    this.ram.read::<u32>(data::MISSION_FLAGS)?,
                    this.ram.read::<i16>(data::EVENT_CUT)? as u32,
                ],
            )?;
            if this.request(
                op::StepBodyAura,
                [
                    data,
                    frame,
                    scene,
                    (u32::from(advance))
                        | (if (this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) != 0 {
                            2
                        } else {
                            0
                        }),
                ],
            )? != 0
            {
                this.put(
                    data::EFFECT_VIEW_INDEX,
                    this.ram.read::<u32>(frame + 4)? as i32,
                )?;
            }
            Ok(())
        })
    }

    pub(super) fn create_second_aura(&mut self, model: u32, health: u32) -> Result<u32> {
        self.request(
            op::SecondAura,
            [
                model,
                health,
                call::UPDATE_SECOND_AURA,
                call::DRAW_SECOND_AURA,
            ],
        )
    }

    pub(super) fn create_aura_breath(
        &mut self,
        model: u32,
        health: u32,
        color: u32,
    ) -> Result<u32> {
        self.with_frame(16, |this, frame_base| {
            let callbacks = frame_base;
            this.put(
                callbacks,
                [call::UPDATE_AURA_BREATH, call::DRAW_AURA_BREATH],
            )?;
            this.request(op::AuraBreath, [model, health, color, callbacks])
        })
    }

    pub(super) fn heat(&mut self, data: u32, advance: bool) -> Result<()> {
        self.with_frame(96, |this, frame_base| {
            let frame = frame_base;
            this.init_effect_frame(frame)?;
            let scene = frame_base + 64;
            this.put(
                scene,
                [
                    this.ram.read::<u32>(data::RENDER_FRAME)?,
                    this.ram.read::<u16>(data::REGIONAL_EFFECT_MODE)? as u32,
                    this.ram.read::<i16>(data::EVENT_CUT)? as u32,
                    call::UPDATE_AURA_SMOKE,
                    call::DRAW_AURA_SMOKE,
                ],
            )?;
            this.request(
                op::StepSecondAura,
                [
                    data,
                    frame,
                    scene,
                    (u32::from(advance))
                        | (if (this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) != 0 {
                            2
                        } else {
                            0
                        }),
                ],
            )?;
            Ok(())
        })
    }

    pub(super) fn breath_aura(&mut self, data: u32, advance: bool) -> Result<()> {
        self.with_frame(80, |this, frame_base| {
            let frame = frame_base;
            this.init_effect_frame(frame)?;
            let scene = frame_base + 64;
            this.put(
                scene,
                [
                    this.ram.read::<u32>(data::RENDER_FRAME)?,
                    this.ram.read::<u32>(data::MISSION_FLAGS)?,
                    this.ram.read::<i16>(data::EVENT_CUT)? as u32,
                    this.ram.read::<u32>(data::DISPLAY_FLAGS)?,
                ],
            )?;
            this.request(
                op::StepAuraBreath,
                [
                    data,
                    frame,
                    scene,
                    (u32::from(advance))
                        | (if (this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) != 0 {
                            2
                        } else {
                            0
                        }),
                ],
            )?;
            Ok(())
        })
    }

    pub(super) fn create_sinm(&mut self, p: u32) -> Result<u32> {
        self.request(op::StartSinm, [p, 0, 0, 0])
    }

    pub(super) fn create_violet_sinm(&mut self, p: u32) -> Result<u32> {
        self.request(op::StartSinm, [p, 1, 0, 0])
    }

    pub(super) fn attach_sinm(
        &mut self,
        p: u32,
        model: u32,
        duration: i32,
        link: u32,
    ) -> Result<u32> {
        self.request(op::StartRedSinm, [p, model, duration as u32, link])
    }

    pub(super) fn attach_gold_sinm(
        &mut self,
        p: u32,
        model: u32,
        duration: i32,
        link: u32,
    ) -> Result<u32> {
        self.request(op::StartGoldSinm, [p, model, duration as u32, link])
    }

    pub(super) fn create_timed_aura(&mut self, model: u32, timer: u32) -> Result<u32> {
        self.request(op::StartTimedAura, [model, timer, 0, 0])
    }

    pub(super) fn create_poison(&mut self, model: u32, duration: i32) -> Result<u32> {
        self.request(op::StartPoisonCloud, [model, duration as u32, 0, 0])
    }

    pub(super) fn create_karyu(&mut self, p: u32) -> Result<u32> {
        self.request(op::StartKaryu, [p, 0, 0, 0])
    }

    pub(super) fn create_kekkai(&mut self, p: u32, duration: i16) -> Result<()> {
        self.request(op::StartKekkai, [p, duration as u32, 0, 0])?;
        Ok(())
    }
}
