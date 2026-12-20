use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn dispatch_item_action(&mut self, actor: u32) -> Result<()> {
        self.request(op::BindItemAction, [actor, data::HANDLERS, 0, 0])?;
        self.callback(self.ram.read::<u32>(actor + 780)?, actor)?;
        Ok(())
    }

    pub(super) fn set_actor_action(&mut self, actor: u32, action: i32) -> Result<()> {
        self.request(op::SetAction, [actor, action as u32, 0, 0])?;
        Ok(())
    }

    pub(super) fn reset_actor_action(
        &mut self,
        actor: u32,
        rate: i32,
        alternate_rate: i32,
    ) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let next = frame_base;
            this.zero_memory(next, 12)?;
            this.request(
                op::RestAction,
                [actor, rate as u32, alternate_rate as u32, next],
            )?;
            this.play_actor_animation(
                actor,
                this.ram.read::<i32>(next)?,
                this.ram.read::<i32>(next + 4)?,
            )?;
            this.set_actor_action(actor, this.ram.read::<i32>(next + 8)?)?;
            Ok(())
        })
    }

    pub(super) fn finish_actor_action(&mut self, actor: u32, action: u16) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let blend = frame_base;
            this.copy(
                blend,
                this.ram.read::<u32>(actor + 1176)? + (action as u32) * 4,
                4,
            )?;
            this.reset_actor_action(
                actor,
                this.ram.read::<u16>(blend)? as i32,
                this.ram.read::<u16>(blend + 2)? as i32,
            )?;
            Ok(())
        })
    }

    pub(super) fn set_actor_anchors(&mut self, actor: u32, _arg1: i32) -> Result<()> {
        self.request(op::SetAnchors, [actor, data::PROJECTION, 0, 0])?;
        Ok(())
    }

    pub(super) fn release_horizontal_anchors(&mut self, actor: u32) -> Result<()> {
        self.request(op::ReleaseAnchors, [actor, 1, 0, 0])?;
        Ok(())
    }

    pub(super) fn detach_actor(&mut self, actor: u32) -> Result<()> {
        match self.request(op::ActorAttached, [actor, 0, 0, 0])? {
            1 => {
                self.unregister_player(self.ram.read::<u8>(actor + 915)? as i32)?;
            }
            2 => {
                self.unregister_actor(actor)?;
            }
            _ => {}
        }
        Ok(())
    }

    pub(super) fn reattach_actor(&mut self, actor: u32) -> Result<()> {
        match self.request(op::ActorAttached, [actor, 1, 0, 0])? {
            1 => {
                self.register_player(actor, self.ram.read::<u8>(actor + 915)? as i32)?;
            }
            2 => {
                self.register_actor(actor)?;
            }
            _ => {}
        }
        Ok(())
    }

    pub(super) fn init_native_health_queue(&mut self, object_ptr: u32) -> Result<()> {
        self.put(object_ptr, data::PENDING_HEALTH)?;
        self.put(object_ptr + 4, data::HEALTH_LISTS)?;
        self.put(object_ptr + 8, 0u32)?;
        self.put(object_ptr + 12, 0u32)?;
        self.put(object_ptr + 16, data::PLAYER_ACTORS)?;
        self.put(object_ptr + 20, data::STAGE_ACTORS)?;
        self.put(object_ptr + 24, 0u32)?;
        self.put(object_ptr + 28, 0u32)?;
        self.put(object_ptr + 32, data::HEALTH_BEFORE_CHANGE)?;
        self.put(object_ptr + 36, data::HEALTH_AFTER_CHANGE)?;
        self.put(object_ptr + 40, data::PLAYER_STATUS)?;
        Ok(())
    }

    pub(super) fn apply_hit_reaction(
        &mut self,
        actor: u32,
        source: u32,
        damage: u32,
    ) -> Result<()> {
        self.with_frame(48, |this, frame_base| {
            let queue = frame_base;
            this.init_native_health_queue(queue)?;
            this.request(op::ApplyHitReaction, [actor, source, damage, queue])?;
            Ok(())
        })
    }

    pub(super) fn health(
        &mut self,
        ops: u32,
        actor: u32,
        source: u32,
        extended: i32,
        flags: u32,
    ) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let queue = frame_base;
            this.init_native_health_queue(queue)?;
            let event = frame_base + 48;
            this.put(event, [extended as u32, flags])?;
            this.request(ops, [queue, actor, source, event])?;
            Ok(())
        })
    }

    pub(super) fn queue_health_display(
        &mut self,
        player: i32,
        actor: u32,
        extended: i32,
        flags: u32,
    ) -> Result<()> {
        self.health(op::QueueHealth, actor, player as u32, extended, flags)?;
        Ok(())
    }

    pub(super) fn display_actor_health(
        &mut self,
        actor: u32,
        source: u32,
        extended: i32,
        flags: u32,
    ) -> Result<()> {
        self.health(op::DisplayHealth, actor, source, extended, flags)?;
        Ok(())
    }

    pub(super) fn clear_attachment_highlight(&mut self, attachment: u32) -> Result<()> {
        self.request(op::ClearHighlight, [attachment, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn fall_map(&mut self) -> Result<u32> {
        if self.ram.read::<u32>(data::STAGE_FALL_ZONE)? == 0 {
            return Ok(0);
        }
        if self.ram.read::<u32>(data::STAGE_FALL_ZONE)? == call::STAGE1_FALL_ZONE {
            return Ok(1);
        }
        if self.ram.read::<u32>(data::STAGE_FALL_ZONE)? == call::STAGE2_FALL_ZONE {
            return Ok(2);
        }
        if self.ram.read::<u32>(data::STAGE_FALL_ZONE)? == call::STAGE4_FALL_ZONE {
            return Ok(4);
        }
        if self.ram.read::<u32>(data::STAGE_FALL_ZONE)? == call::STAGE6_FALL_ZONE {
            return Ok(6);
        }
        if self.ram.read::<u32>(data::STAGE_FALL_ZONE)? == call::STAGE7_FALL_ZONE {
            return Ok(7);
        }
        if self.ram.read::<u32>(data::STAGE_FALL_ZONE)? == call::STAGE8_FALL_ZONE {
            return Ok(8);
        }
        if self.ram.read::<u32>(data::STAGE_FALL_ZONE)? == call::STAGE9_FALL_ZONE {
            return Ok(9);
        }
        if self.ram.read::<u32>(data::STAGE_FALL_ZONE)? == call::STAGE30_FALL_ZONE {
            return Ok(30);
        }
        Err(self.failure(
            text::UNKNOWN_FALL_ZONE,
            self.ram.read::<u32>(data::STAGE_FALL_ZONE)?,
        ))
    }

    pub(super) fn enemy_layer_map(&mut self) -> Result<u32> {
        Ok(
            if self.ram.read::<u32>(data::SELECT_ENEMY_LAYER)? == call::STAGE2_ENEMY_LAYER {
                2
            } else {
                if self.ram.read::<u32>(data::SELECT_ENEMY_LAYER)? == call::STAGE9_ENEMY_LAYER {
                    9
                } else {
                    0
                }
            },
        )
    }

    pub(super) fn check_stage_response(&mut self, actor: u32) -> Result<i32> {
        self.with_frame(32, |this, frame_base| {
            let area = frame_base;
            let value1 = this.enemy_layer_map()?;
            this.put(area, value1)?;
            let value2 = this.fall_map()?;
            this.put(
                area + 4,
                [
                    value2,
                    u32::from(
                        this.ram.read::<u32>(data::STAGE_ACTOR_RESPONSE)?
                            == call::STAGE7_ACTOR_RESPONSE,
                    ),
                ],
            )?;
            this.put(area + 12, this.ram.read::<i8>(data::CURRENT_AREA)? as i32)?;
            this.put(
                area + 16,
                [data::STAGE7_ZONE_STATE, data::STAGE_EFFECT_FLAGS],
            )?;
            let result: u32 = this.request(op::CheckResponse, [actor, area, 0, 0])?;
            if (result & 4) != 0 {
                this.set_player_control_lock(1)?;
            }
            if (result & 8) != 0 {
                this.detach_actor(actor)?;
            }
            Ok((result & 1) as i32)
        })
    }

    pub(super) fn init_fall_scene(&mut self, object_ptr: u32) -> Result<()> {
        self.put(object_ptr, data::HEALTH_BEFORE_CHANGE)?;
        self.put(object_ptr + 4, data::HEALTH_AFTER_CHANGE)?;
        self.put(object_ptr + 8, data::STAGE_ACTORS + 706)?;
        self.put(object_ptr + 12, data::PENDING_HEALTH)?;
        self.put(
            object_ptr + 16,
            self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
        )?;
        Ok(())
    }

    pub(super) fn stage_defeat(&mut self, actor: u32, handler: u32) -> Result<()> {
        self.with_frame(48, |this, frame_base| {
            let scene = frame_base;
            this.init_fall_scene(scene)?;
            let bodies = frame_base + 24;
            this.put(
                bodies,
                [
                    data::PLAYER_BODIES,
                    this.ram.read::<u32>(data::ACTOR_BODIES)?,
                    data::ACTOR_BODY_COUNT,
                ],
            )?;
            this.request(op::StageDefeat, [actor, scene, bodies, handler])?;
            Ok(())
        })
    }

    pub(super) fn update_falling_actor(&mut self, actor: u32) -> Result<i32> {
        self.with_frame(32, |this, frame_base| {
            let scene = frame_base;
            this.init_fall_scene(scene)?;
            let mut resume: u32 = 0;
            loop {
                resume = this.request(op::FallingActor, [actor, scene, resume, 0])?;
                match resume {
                    0 | 1 => {
                        return Ok(resume as i32);
                    }
                    2 => {
                        this.play_actor_voice(actor, 12)?;
                    }
                    3 => {
                        this.create_death_aura(actor + 160)?;
                    }
                    _ => {
                        return Err(this.failure(text::INVALID_FALL_EVENT, resume));
                    }
                }
            }
        })
    }

    pub(super) fn setup_actions(&mut self) -> Result<()> {
        self.put(
            data::HANDLERS,
            [
                call::USE_GRAPPLE,
                call::USE_IRON_SPIKE,
                call::USE_RETRIEVING_HOOK,
                call::USE_HEALING_POTION,
                call::USE_ANTIDOTE,
                call::USE_SHURIKEN,
                call::USE_NEEDLE,
                call::USE_BLOWPIPE,
                call::USE_CALTROP,
                call::USE_GRENADE,
                call::USE_MINE,
                call::USE_SMOKE_BOMB,
                call::USE_POISONED_RICE,
                call::USE_COLORED_RICE,
                call::USE_STRENGTH_POTION,
                call::USE_KARYU_SCROLL,
                call::USE_CAMOUFLAGE_SCROLL,
                call::USE_FIRE_ARROW,
                call::USE_DISGUISE,
                call::USE_REVIVAL,
                call::USE_SPREAD_SHOT,
                call::USE_DOG_WHISTLE,
                call::USE_MAGAZINE,
                call::USE_BAMBOO_GUN,
                call::USE_SPREAD_SHOT,
                call::USE_DISGUISE,
                call::USE_PINWHEEL,
                call::USE_TRAP,
                call::USE_FIREWORKS,
                call::USE_CHARM,
                call::USE_EGG,
                call::USE_RICE_BALL,
                call::USE_POWDER_BOX,
                call::USE_SCROLL51,
                call::USE_LONGEVITY_POTION,
                call::USE_FLASH_BOMB,
            ],
        )?;
        Ok(())
    }
}
