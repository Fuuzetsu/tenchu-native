use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn create_gun_fire(&mut self, model: u32, direction: u32) -> Result<()> {
        self.request(op::GunFire, [model, direction, 0, 0])?;
        Ok(())
    }

    pub(super) fn create_nak_spark(&mut self, model: u32) -> Result<u32> {
        self.request(op::NakSpark, [model, 0, 0, 0])
    }

    pub(super) fn create_ice_effect(&mut self, source: u32, direction: u32) -> Result<u32> {
        self.request(
            op::StartIce,
            [source, direction, call::UPDATE_ICE, call::DRAW_ICE],
        )
    }

    pub(super) fn shatter_ice(&mut self, ice: u32) -> Result<()> {
        self.request(op::ShatterIce, [ice, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn ice_model(&mut self, data: u32, advance: bool) -> Result<()> {
        self.with_frame(144, |this, frame_base| {
            let world = frame_base;
            this.init_draw_world(world)?;
            let motion = frame_base + 64;
            this.init_motion_scene(motion, data + 68, 0)?;
            let input = frame_base + 112;
            this.put(
                input,
                [
                    world,
                    motion,
                    this.ram.read::<u32>(world + 40)?,
                    data::ACTIVE_CLOTH,
                    this.ram.read::<u32>(data::GRAPHICS_DEVICE)?,
                    this.ram.read::<u32>(data::LEGACY_FILES + 268)?,
                ],
            )?;
            this.request(op::StepIce, [data, u32::from(advance), input, 0])?;
            Ok(())
        })
    }

    pub(super) fn create_wire_effect(
        &mut self,
        position: u32,
        axis: u32,
        model: u32,
    ) -> Result<u32> {
        self.request(op::StartWire, [position, axis, model, 0])
    }

    pub(super) fn create_blow_effect(&mut self, position: u32, model: u32) -> Result<u32> {
        self.request(op::StartBlow, [position, model + 128, 0, 0])
    }

    pub(super) fn create_tuba(&mut self, item: u32) -> Result<()> {
        self.request(op::StartTuba, [item, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn create_joint_flash(
        &mut self,
        model: u32,
        joint: i32,
        direction: u32,
        _arg3: i32,
    ) -> Result<()> {
        self.request(op::JointMcGun, [model, joint as u32, direction, 1])?;
        Ok(())
    }

    pub(super) fn create_joint_mc_gun_effect(
        &mut self,
        model: u32,
        joint: i32,
        vector: u32,
        _arg3: i32,
    ) -> Result<()> {
        self.request(op::JointMcGun, [model, joint as u32, vector, 0])?;
        Ok(())
    }

    pub(super) fn create_gun_hit(&mut self, point: u32) -> Result<()> {
        self.gunfire_create_gun_hit(point, false)?;
        Ok(())
    }

    pub(super) fn gunfire_create_gun_hit(&mut self, point: u32, body: bool) -> Result<()> {
        self.request(op::GunHit, [point, u32::from(body), 0, 0])?;
        Ok(())
    }

    pub(super) fn launch(
        &mut self,
        actor: u32,
        kind: u32,
        parameter: u32,
        position: u32,
        direction: u32,
    ) -> Result<u32> {
        self.with_frame(32, |this, frame_base| {
            let scene = frame_base;
            this.put(
                scene,
                [
                    data::PROJECTION,
                    u32::from(!((this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000) == 0)),
                    u32::from(!((this.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000) == 0)),
                    position,
                    direction,
                ],
            )?;
            let shot: u32 = this.request(op::FireShot, [actor, kind, parameter, scene])?;
            Ok(shot)
        })
    }

    pub(super) fn guard_blast(&mut self, actor: u32, kind: u32) -> Result<()> {
        let p: u32 = self.launch(actor, kind, 0, 0, 0)?;
        self.create_fire_burst(p + 32)?;
        self.start_explosion(p + 32)?;
        self.create_gust(p + 32, 10., 60., 10.)?;
        self.play_actor_sound(28, p)?;
        Ok(())
    }

    pub(super) fn create_guard_blast(&mut self, actor: u32) -> Result<()> {
        self.guard_blast(actor, self.ram.read::<u32>(data::BLAST)?)?;
        Ok(())
    }

    pub(super) fn create_large_guard_blast(&mut self, actor: u32) -> Result<()> {
        self.guard_blast(actor, self.ram.read::<u32>(data::LARGE)?)?;
        Ok(())
    }

    pub(super) fn fire_em11_shot(&mut self, actor: u32, joint: i32) -> Result<()> {
        self.launch(actor, self.ram.read::<u32>(data::EM11)?, joint as u32, 0, 0)?;
        Ok(())
    }

    pub(super) fn emit_fire_pulse(&mut self, actor: u32) -> Result<()> {
        self.launch(actor, self.ram.read::<u32>(data::FIRE)?, 10, 0, 0)?;
        Ok(())
    }

    pub(super) fn fire_em08_shot(&mut self, actor: u32, joint: i32) -> Result<()> {
        let p: u32 = self.launch(actor, self.ram.read::<u32>(data::EM08)?, joint as u32, 0, 0)?;
        self.play_actor_sound(3204, actor)?;
        self.create_joint_flash(actor + 160, joint, p + 160, (p + 184) as i32)?;
        Ok(())
    }

    pub(super) fn fire_em25_shot(&mut self, actor: u32, joint: i32) -> Result<()> {
        self.launch(actor, self.ram.read::<u32>(data::EM25)?, joint as u32, 0, 0)?;
        self.play_actor_sound(3124, actor)?;
        Ok(())
    }

    pub(super) fn fire_bs04_shot(&mut self, actor: u32, joint: i32) -> Result<()> {
        let p: u32 = self.launch(actor, self.ram.read::<u32>(data::BS04)?, joint as u32, 0, 0)?;
        self.create_joint_mc_gun_effect(actor + 160, joint, p + 160, (p + 184) as i32)?;
        Ok(())
    }

    pub(super) fn start_joint_discharge(&mut self, actor: u32, scale: f32) -> Result<()> {
        let p: u32 = self.launch(
            actor,
            self.ram.read::<u32>(data::DISCHARGE)?,
            scale.to_bits(),
            0,
            0,
        )?;
        self.create_gun_fire(actor + 160, p + 160)?;
        Ok(())
    }

    pub(super) fn fire_blank(&mut self, actor: u32) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let axis = frame_base;
            this.zero_memory(axis, 4)?;
            this.zero_memory(axis + 4, 4)?;
            this.zero_memory(axis + 8, 4)?;
            this.zero_memory(axis + 12, 4)?;
            this.create_gun_fire(actor + 160, axis)?;
            Ok(())
        })
    }

    pub(super) fn shoot_held_actor(&mut self, actor: u32) -> Result<()> {
        self.with_frame(176, |this, frame_base| {
            let scene = frame_base;
            this.init_damage_scene(scene)?;
            let enemy: u32 = this.request(op::ShootHeld, [actor, scene, 0, 0])?;
            let direction = frame_base + 104;
            this.put(direction, [0f32, -1., 0., 0.])?;
            this.create_cut_effect(enemy, enemy + 160, 1, direction, 0)?;
            let queue = frame_base + 120;
            this.init_native_health_queue(queue)?;
            this.request(op::HeldImpact, [actor, enemy, queue, 0])?;
            Ok(())
        })
    }

    pub(super) fn cast(
        &mut self,
        actor: u32,
        kind: u32,
        update: u32,
        parameter: f32,
    ) -> Result<()> {
        let mode: u32 = kind
            | ((if (self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000) != 0 {
                4
            } else {
                0
            }) as u32);
        let body: u32 =
            self.request(op::CreateHadou, [actor, mode, parameter.to_bits(), update])?;
        if kind == self.ram.read::<u32>(data::BS19)? {
            let value1 = self.create_enchant(body + 32)?;
            self.put(body + 180, value1)?;
        } else {
            let value2 = self.create_hadou(body + 32)?;
            self.put(body + 180, value2)?;
        }
        self.register_actor(body)?;
        Ok(())
    }

    pub(super) fn create_em10_hadou(&mut self, actor: u32) -> Result<()> {
        self.cast(
            actor,
            self.ram.read::<u32>(data::EM10)?,
            call::UPDATE_EM10_HADOU,
            0.,
        )?;
        Ok(())
    }

    pub(super) fn create_em23_hadou(&mut self, actor: u32) -> Result<()> {
        self.cast(
            actor,
            self.ram.read::<u32>(data::EM23)?,
            call::UPDATE_EM23_HADOU,
            0.,
        )?;
        Ok(())
    }

    pub(super) fn create_hadou_pulse(&mut self, actor: u32, parameter: f32) -> Result<()> {
        self.cast(
            actor,
            self.ram.read::<u32>(data::BS19)?,
            call::UPDATE_HADOU_PULSE,
            parameter,
        )?;
        Ok(())
    }

    pub(super) fn fly_hadou(&mut self, data: u32, kind: u32) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let body: u32 = data;
            let mode: u32 = (kind
                | ((if (this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000) != 0 {
                    4
                } else {
                    0
                }) as u32))
                | ((if (this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) != 0 {
                    8
                } else {
                    0
                }) as u32);
            let point = frame_base;

            let result: u32 = this.request(op::FlyHadou, [data, mode, point, 0])?;
            if (result & 8) != 0 {
                if kind == this.ram.read::<u32>(data::BS19)? {
                    this.end_enchant(point)?;
                }
                this.play_actor_sound(3128, body)?;
            }
            if (result & 1) != 0 {
                this.unregister_actor(body)?;
            }
            if (result & 32) != 0 {
                if kind == this.ram.read::<u32>(data::BS19)? {
                    this.change_enchant(this.ram.read::<u32>(body + 180)?, 2)?;
                } else {
                    this.release_hadou(this.ram.read::<u32>(body + 180)?)?;
                }
            }
            if (result & 2) != 0 {
                this.destroy_task(body)?;
            }
            Ok(())
        })
    }

    pub(super) fn create_hadou(&mut self, position: u32) -> Result<u32> {
        self.request(
            op::HadouOrb,
            [position, call::UPDATE_HADOU, call::DRAW_HADOU, 0],
        )
    }

    pub(super) fn release_hadou(&mut self, effect: u32) -> Result<()> {
        self.request(op::ReleaseHadou, [effect, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn update_hadou(&mut self, data: u32) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let frame = frame_base;
            this.init_effect_frame(frame)?;
            this.request(
                op::HadouFrame,
                [
                    data,
                    if (this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) != 0 {
                        0
                    } else {
                        frame
                    },
                    1,
                    0,
                ],
            )?;
            Ok(())
        })
    }

    pub(super) fn draw_hadou(&mut self, data: u32) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let frame = frame_base;
            this.init_effect_frame(frame)?;
            this.request(op::HadouFrame, [data, frame, 0, 0])?;
            Ok(())
        })
    }

    pub(super) fn cast_charm(
        &mut self,
        actor: u32,
        kind: i32,
        point: u32,
        direction: u32,
    ) -> Result<()> {
        self.with_frame(32, |this, frame_base| {
            let scene = frame_base;
            this.put(
                scene,
                [
                    this.ram
                        .read::<u32>(data::CHARM_SHOTS + (kind as u32) * 4)?,
                    u32::from(!((this.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000) == 0)),
                    u32::from(!((this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000) == 0)),
                    point,
                    direction,
                ],
            )?;
            let shot: u32 = this.request(op::CastCharm, [actor, kind as u32, scene, 0])?;
            if kind != 0 {
                this.register_actor(shot)?;
            }
            let value1 = this.create_ofuda(shot + 32, shot + 160, kind as i16)?;
            this.put(shot + 180, value1)?;
            Ok(())
        })
    }

    pub(super) fn shoot_charm(&mut self, actor: u32, kind: i32, heading: f32) -> Result<()> {
        self.cast_charm(actor, kind, 0, heading.to_bits())?;
        Ok(())
    }

    pub(super) fn launch_charm(
        &mut self,
        actor: u32,
        kind: i32,
        origin: u32,
        direction: u32,
    ) -> Result<()> {
        self.cast_charm(actor, kind, origin, direction)?;
        Ok(())
    }

    pub(super) fn step_charm(&mut self, data: u32, kind: u32) -> Result<()> {
        let p: u32 = data;
        let result: u32 = self.request(
            op::StepCharmShot,
            [
                p,
                kind,
                u32::from(!((self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000) == 0)),
                u32::from(!((self.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) == 0)),
            ],
        )?;
        if (result & 1) != 0 {
            self.register_actor(p)?;
        }
        if (result & 2) != 0 {
            self.play_actor_sound(3128, p)?;
        }
        if (result & 4) != 0 {
            self.unregister_actor(p)?;
        }
        if (result & 8) != 0 {
            self.destroy_task(p)?;
        }
        Ok(())
    }

    pub(super) fn spell(&mut self, kind: u32, actor: u32, current: u32, angle: f32) -> Result<()> {
        self.with_frame(48, |this, frame_base| {
            let scene = frame_base;
            this.put(
                scene,
                [
                    data::SPELL_CALLBACKS,
                    u32::from(!((this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000) == 0)),
                    u32::from(!((this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) == 0)),
                ],
            )?;
            this.zero_memory(scene + 12, 4)?;
            this.zero_memory(scene + 16, 4)?;
            this.zero_memory(scene + 20, 4)?;
            this.zero_memory(scene + 24, 4)?;
            this.zero_memory(scene + 28, 4)?;
            let mut result: u32;
            if actor != 0 {
                result = this.request(op::CastSpell, [actor, kind, angle.to_bits(), scene])?;
            } else {
                result = this.request(op::StepSpell, [current, kind, 0, scene])?;
                if (result & 768) != 0 {
                    if (result & 256) != 0 {
                        this.play_actor_sound(3460, current)?;
                    }
                    if (result & 512) != 0 {
                        this.play_actor_sound(3461, current)?;
                        this.shake_camera(-1, 1, 0, current + 32)?;
                    }
                    result = this.request(op::StepSpell, [current, kind, 1, scene])?;
                }
            }
            if (result & 4) != 0 {
                this.register_actor(this.ram.read::<u32>(scene + 12)?)?;
            }
            if (result & 8) != 0 {
                let initial = frame_base + 32;
                this.zero_memory(initial, 4)?;
                this.zero_memory(initial + 4, 4)?;
                this.zero_memory(initial + 8, 4)?;
                this.zero_memory(initial + 12, 4)?;
                let value1 =
                    this.create_ice_effect(this.ram.read::<u32>(scene + 12)? + 32, initial)?;
                this.put(this.ram.read::<u32>(scene + 12)? + 180, value1)?;
            }
            if (result & 16) != 0 {
                this.shatter_ice(this.ram.read::<u32>(current + 180)?)?;
            }
            if (result & 32) != 0 {
                this.create_rock(scene + 16)?;
            }
            if (result & 64) != 0 {
                this.create_magic_circle(scene + 16)?;
            }
            if (result & 128) != 0 {
                this.request(op::StartMagicSpark, [scene + 16, 0, 0, 0])?;
            }
            if (result & 1) != 0 {
                this.unregister_actor(current)?;
            }
            if (result & 2) != 0 {
                this.destroy_task(current)?;
            }
            Ok(())
        })
    }

    pub(super) fn cast_bs00_spell(&mut self, a: u32, kind: i32, heading: f32) -> Result<()> {
        self.spell(kind as u32, a, 0, heading)?;
        Ok(())
    }

    pub(super) fn create_thunder_ring(&mut self, a: u32) -> Result<()> {
        self.spell(3, a, 0, 0.)?;
        Ok(())
    }

    pub(super) fn create_curving_rocks(&mut self, a: u32, heading: f32) -> Result<()> {
        self.spell(5, a, 0, heading)?;
        Ok(())
    }

    pub(super) fn create_quake_pulse(&mut self, a: u32) -> Result<()> {
        self.spell(6, a, 0, 0.)?;
        Ok(())
    }

    pub(super) fn launch_poison(&mut self, a: u32) -> Result<()> {
        self.spell(7, a, 0, 0.)?;
        Ok(())
    }

    pub(super) fn spirit_frame(&mut self, data: u32, trail: bool, update: bool) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let frame = frame_base;
            this.init_effect_frame(frame)?;
            this.request(
                op::SpiritFrame,
                [
                    data,
                    frame,
                    u32::from(trail),
                    (if update {
                        1 | (if (this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) != 0 {
                            2
                        } else {
                            0
                        })
                    } else {
                        0
                    }) as u32,
                ],
            )?;
            Ok(())
        })
    }

    pub(super) fn create_rock(&mut self, position: u32) -> Result<u32> {
        self.request(op::StartRock, [position, 0, 0, 0])
    }

    pub(super) fn create_magic_spark(&mut self, model: u32) -> Result<u32> {
        self.request(op::StartMagicSpark, [model + 112, 0, 0, 0])
    }

    pub(super) fn create_magic_circle(&mut self, point: u32) -> Result<u32> {
        self.request(op::StartMagicCircle, [point, 0, 0, 0])
    }

    pub(super) fn create_fire_burst(&mut self, position: u32) -> Result<()> {
        self.request(op::StartFireBurst, [position, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn setup_gunfire(&mut self) -> Result<()> {
        self.put(data::EM08, 0u32)?;
        self.put(data::EM25, 1u32)?;
        self.put(data::BS04, 2u32)?;
        self.put(data::DISCHARGE, 3u32)?;
        self.put(data::FIRE, 4u32)?;
        self.put(data::EM11, 5u32)?;
        self.put(data::BLAST, 6u32)?;
        self.put(data::LARGE, 7u32)?;
        self.put(data::EM10, 0u32)?;
        self.put(data::EM23, 1u32)?;
        self.put(data::BS19, 2u32)?;
        self.put(
            data::CHARM_SHOTS,
            [
                call::UPDATE_SPREAD_CHARM,
                call::UPDATE_DELAYED_CHARM,
                call::UPDATE_DIVING_CHARM,
            ],
        )?;
        self.put(
            data::SPELL_CALLBACKS,
            [
                call::UPDATE_ICE_SHOT,
                call::UPDATE_THUNDER_STRIKE,
                call::UPDATE_ROCK_WAVE,
                call::UPDATE_THUNDER_RING,
                call::UPDATE_ROCK_STRIKE,
                call::UPDATE_CURVING_ROCKS,
                call::UPDATE_QUAKE_PULSE,
                call::UPDATE_POISON_PULSE,
            ],
        )?;
        Ok(())
    }
}
