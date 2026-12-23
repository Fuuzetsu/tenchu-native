use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn trace_index(&mut self) -> Result<u32> {
        let work: u32 = self.ram.read::<u32>(data::SPRITE_BUFFER)?;
        Ok(work + 1656)
    }

    pub(super) fn reset_noticeable_items(&mut self) -> Result<()> {
        self.request(op::ClearNoticeable, [0, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn register_noticeable_item(&mut self, item: u32) -> Result<i32> {
        if self.request(op::AddNoticeable, [item, 0, 0, 0])? != 0 {
            self.register_actor(item)?;
        }
        Ok(-1)
    }

    pub(super) fn unregister_noticeable_item(&mut self, item: u32) -> Result<()> {
        self.request(op::RemoveNoticeable, [item, 0, 0, 0])?;
        self.unregister_actor(item)?;
        Ok(())
    }

    pub(super) fn point(&mut self, return_value: u32, v: u32) -> Result<()> {
        self.put(
            return_value,
            [
                self.ram.read::<f32>(v)?,
                self.ram.read::<f32>(v + 4)?,
                self.ram.read::<f32>(v + 8)?,
            ],
        )?;
        Ok(())
    }

    pub(super) fn can_see_actor(
        &mut self,
        distance: u32,
        a: u32,
        target: u32,
        previous: u32,
    ) -> Result<i32> {
        self.with_frame(112, |this, frame_base| {
            if ((this.ram.read::<i16>(data::SCREEN_FADE_ALPHA)? as i32) == 128)
                || (this.request(op::Undetected, [0, 0, 0, 0])? != 0)
            {
                return Ok(0);
            }
            let joint = frame_base;

            this.joint_position(joint, target + 160, 9)?;
            let kind: u32 = this.ram.read::<u32>(a + 816)?;
            let observation = frame_base + 16;
            this.point(observation, a + 600)?;
            this.point(observation + 12, joint)?;
            this.put(
                observation + 24,
                [
                    this.ram.read::<f32>(a + 68)?,
                    this.ram.read::<f32>(a + 52)?,
                    this.ram.read::<f32>(target + 288 + 4)?,
                    this.ram.read::<f32>(kind + 80)?,
                    this.ram.read::<f32>(kind + 88)?,
                    this.ram.read::<f32>(kind + 84)?,
                ],
            )?;
            this.put(
                observation + 48,
                [
                    this.ram.read::<u8>(kind)? as u32,
                    this.ram.read::<u16>(kind + 2)? as u32,
                    this.ram.read::<u32>(target + 800)?,
                    this.ram.read::<u32>(a + 1228)?,
                    this.ram.read::<u32>(target + 1228)?,
                    this.ram.read::<u16>(a + 1224)? as u32,
                    this.ram.read::<u16>(data::STAGE_ACTORS + 666)? as u32,
                ],
            )?;
            let value1 = this.defeat_state(target)? as u32;
            this.put(observation + 76, value1)?;
            let value2 = this.actor_effect_level(target)? as u32;
            this.put(
                observation + 80,
                [
                    value2,
                    this.ram.read::<u32>(data::MISSION_FLAGS)?,
                    previous,
                    this.ram.read::<u8>(target + 915)? as u32,
                ],
            )?;
            let value3 = this.trace_index()?;
            let result: u32 = this.request(op::EnemySight, [observation, a, distance, value3])?;
            if (result & 2) != 0 {
                this.put(a + 1228, this.ram.read::<u32>(a + 1228)? | 0x8000000)?;
            } else {
                this.put(a + 1228, this.ram.read::<u32>(a + 1228)? & (!0x8000000))?;
            }
            Ok((result & 1) as i32)
        })
    }

    pub(super) fn select_enemy_target(&mut self, a: u32) -> Result<()> {
        let frame = self.ram.read::<u32>(data::RENDER_FRAME)?;
        if self.host.story_target(&mut self.ram, a, frame)? {
            return Ok(());
        }
        self.with_frame(2656, |this, frame_base| {
            let selection = frame_base;
            this.point(selection, a + 32)?;
            this.zero_memory(selection + 12, 24)?;
            this.zero_memory(selection + 36, 4)?;
            this.zero_memory(selection + 40, 4)?;
            this.zero_memory(selection + 44, 4)?;
            this.put(
                selection + 48,
                [
                    this.ram.read::<f32>(a + 1304)?,
                    this.ram.read::<f32>(a + 1308)?,
                ],
            )?;
            this.put(
                selection + 56,
                [
                    this.ram.read::<u16>(a + 1220)? as u32,
                    this.ram.read::<u32>(data::RENDER_FRAME)?,
                    0,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
                ],
            )?;
            this.put(
                selection + 72,
                this.ram.read::<i16>(data::CURRENT_STAGE)? as i32,
            )?;
            this.put(
                selection + 76,
                [
                    this.ram.read::<u32>(a + 1228)?,
                    this.ram.read::<u16>(a + 1224)? as u32,
                ],
            )?;
            this.put(selection + 84, this.ram.read::<u16>(a + 376)? as i32)?;
            this.put(selection + 88, this.ram.read::<u8>(a + 156)? as u32)?;
            if ((this.ram.read::<u32>(selection + 68)? != 0)
                && ((this.ram.read::<u32>(a + 1228)? & 0x80000000) != 0))
                && ((this.ram.read::<u16>(a + 1224)? as i32) == 8)
            {
                this.put(
                    selection + 64,
                    (this.ram.read::<u8>(this.ram.read::<u32>(a + 1268)? + 915)?) as u32,
                )?;
                if (this.ram.read::<i16>(data::CURRENT_STAGE)? as i32) == 24 {
                    this.point(
                        selection + 36,
                        this.ram.read::<u32>(data::STAGE_ACTORS)? + 32,
                    )?;
                    let mut i: i32 = 0;
                    while i < 2 {
                        this.point(
                            selection + 12 + (i as u32) * 12,
                            this.ram.read::<u32>(data::PLAYER_ACTORS + (i as u32) * 4)? + 32,
                        )?;
                        i += 1;
                    }
                }
            }
            let which: u32 = this.request(op::EnemyTarget, [selection, 0, 0, 0])?;
            if which < 2 {
                this.put(
                    a + 1268,
                    this.ram.read::<u32>(data::PLAYER_ACTORS + which * 4)?,
                )?;
            }
            if which == 2 {
                this.put(a + 1268, this.ram.read::<u32>(data::STAGE_ACTORS)?)?;
            }
            if which == 3 {
                let candidates = frame_base + 96;
                this.zero_memory(candidates, 2560)?;
                let mut i_2: i32 = 0;
                while (i_2 < (this.ram.read::<i16>(data::STAGE_ACTORS + 704)? as i32))
                    && (i_2 < 128)
                {
                    let other: u32 = this
                        .ram
                        .read::<u32>(data::STAGE_ACTORS + (i_2 as u32) * 4)?;
                    if (other != 0) && (other != a) {
                        this.point(candidates + (i_2 as u32) * 20, other + 32)?;
                        this.put(
                            candidates + (i_2 as u32) * 20 + 12,
                            [
                                this.ram.read::<u32>(other + 796)?,
                                this.ram.read::<u32>(other + 800)?,
                            ],
                        )?;
                    }
                    i_2 += 1;
                }
                let slot: u32 = this.request(op::EnemyNearest, [selection, candidates, 0, 0])?;
                this.put(
                    a + 1268,
                    if slot < 128 {
                        this.ram.read::<u32>(data::STAGE_ACTORS + slot * 4)?
                    } else {
                        this.ram.read::<u32>(data::PLAYER_ACTORS)?
                    },
                )?;
            }
            Ok(())
        })
    }

    pub(super) fn threat(&mut self, actor: u32, ops: u32) -> Result<u32> {
        self.with_frame(48, |this, frame_base| {
            let voice = frame_base;
            this.put(voice, -1i32)?;
            let context = frame_base + 8;
            this.put(
                context,
                [
                    data::STAGE_ACTORS,
                    this.ram.read::<u32>(data::MISSION_FLAGS)?,
                    data::MISSION_STATS + 14,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                    this.ram.read::<u32>(data::ITEM_MANAGER)?,
                    data::MODEL_RESOURCES,
                    data::MODEL_FILES,
                    voice,
                ],
            )?;
            if (ops as i32) == (op::BossWatchTarget as i32) {
                this.play_actor_voice(actor, 0)?;
            }
            let input: u32 = this.request(ops, [actor, context, 0, 0])?;
            if this.ram.read::<i32>(voice)? >= 0 {
                this.play_actor_voice(actor, this.ram.read::<i32>(voice)?)?;
            }
            Ok(input)
        })
    }

    pub(super) fn patrol_input(&mut self, actor: u32, service: u32, civilian: bool) -> Result<u32> {
        self.with_frame(80, |this, frame_base| {
            let sound = frame_base;
            this.put(sound, 0u32)?;
            let context = frame_base + 8;
            this.put(
                context,
                [
                    this.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                    this.ram.read::<u32>(data::ACTIVE_ENEMY_VOLUMES)?,
                    this.ram.read::<u32>(data::ITEM_MANAGER)?,
                    this.ram.read::<u32>(data::RENDER_FRAME)?,
                ],
            )?;
            let value1 = this.trace_index()?;
            this.put(
                context + 16,
                [
                    value1,
                    data::STAGE_ACTORS,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                    data::MODEL_RESOURCES,
                    data::MODEL_FILES,
                    sound,
                ],
            )?;
            let value2 = this.enemy_layer_map()?;
            this.put(context + 40, value2)?;
            let value3 = this.fall_map()?;
            this.put(
                context + 44,
                [
                    value3,
                    this.ram.read::<u32>(data::MISSION_FLAGS)?,
                    this.ram.read::<u32>(data::PLAYER_ACTORS)?,
                    this.ram.read::<i32>(data::FRAME_TIMERS + 12)? as u32,
                ],
            )?;
            let input: u32 = this.request(service, [actor, context, u32::from(civilian), 0])?;
            if this.ram.read::<u32>(sound)? != 0 {
                if civilian {
                    this.play_actor_voice(actor, 0)?;
                } else {
                    this.play_actor_sound(this.ram.read::<u32>(sound)? as u16, actor)?;
                }
            }
            Ok(input)
        })
    }

    pub(super) fn play_enemy_script(&mut self, actor: u32) -> Result<u32> {
        self.patrol_input(actor, op::EnemyScript, false)
    }

    pub(super) fn dialogue(&mut self, actor: u32, service: u32, interrupt: bool) -> Result<u32> {
        self.with_frame(48, |this, frame_base| {
            let context = frame_base;
            this.put(
                context,
                [
                    this.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                    this.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
                    this.ram.read::<i8>(data::STAGE_EVENT_INDEX)? as u32,
                    data::STAGE_ACTORS,
                    this.ram.read::<u32>(data::RENDER_FRAME)?,
                ],
            )?;
            let value1 = this.trace_index()?;
            this.put(
                context + 20,
                [
                    value1,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                    data::MODEL_RESOURCES,
                    data::MODEL_FILES,
                ],
            )?;
            let sound: u32 = this.request(service, [actor, context, u32::from(interrupt), 0])?;
            if sound != 0 {
                this.play_actor_sound(sound as u16, actor)?;
            }
            Ok(0)
        })
    }

    pub(super) fn investigate(&mut self, actor: u32, reason: u32) -> Result<u32> {
        self.with_frame(16, |this, frame_base| {
            let context = frame_base;
            this.put(
                context,
                [
                    this.ram.read::<u16>(data::STAGE_ACTORS + 666)? as u32,
                    this.ram.read::<u32>(data::RENDER_FRAME)?,
                ],
            )?;
            let value1 = this.trace_index()?;
            this.put(
                context + 8,
                [value1, this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000],
            )?;
            this.request(op::EnemyInvestigate, [actor, reason, context, 0])
        })
    }

    pub(super) fn investigate_object(&mut self, actor: u32) -> Result<u32> {
        self.investigate(actor, 0x800000)
    }

    pub(super) fn return_to_route_point(&mut self, actor: u32) -> Result<u32> {
        self.investigate(actor, 0x200000)
    }

    pub(super) fn investigate_fallen(&mut self, actor: u32) -> Result<u32> {
        self.investigate(actor, 0x400000)
    }

    pub(super) fn follow_enemy_target(&mut self, actor: u32) -> Result<u32> {
        self.investigate(actor, 32)
    }

    pub(super) fn reaction(&mut self, a: u32, reason: u32) -> Result<u32> {
        self.with_frame(32, |this, frame_base| {
            let context = frame_base;
            this.put(
                context,
                [
                    this.ram.read::<u16>(data::STAGE_ACTORS + 666)? as u32,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                    this.ram.read::<u32>(data::ITEM_MANAGER)?,
                    data::MODEL_RESOURCES,
                    data::MODEL_FILES,
                ],
            )?;
            this.request(op::EnemyReaction, [a, reason, context, 0])
        })
    }

    pub(super) fn react_to_item_effect(&mut self, a: u32) -> Result<u32> {
        self.reaction(a, 16)
    }

    pub(super) fn react_to_light(&mut self, a: u32) -> Result<u32> {
        self.reaction(a, 4)
    }

    pub(super) fn pursue(
        &mut self,
        a: u32,
        boss: bool,
        allow_jump: i32,
        range: f32,
    ) -> Result<u32> {
        self.with_frame(16, |this, frame_base| {
            let context = frame_base;
            this.put(
                context,
                [
                    u32::from(boss),
                    allow_jump as u32,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                ],
            )?;
            let input: u32 = this.request(op::EnemyPursuit, [a, range.to_bits(), context, 0])?;
            if input == 0x10000 {
                this.use_enemy_item(a)?;
                return this.request(op::EnemyPursuit, [a, 0, 0, 1]);
            }
            if input == 0x20000 {
                let visible: bool =
                    (this.can_see_actor(a + 1264, a, this.ram.read::<u32>(a + 1268)?, 0)?) != 0;
                return this.request(
                    op::EnemyPursuit,
                    [a, 0, 0, (2 + (i32::from(visible))) as u32],
                );
            }
            Ok(input)
        })
    }

    pub(super) fn fight_guard(&mut self, actor: u32) -> Result<u32> {
        self.with_frame(64, |this, frame_base| {
            let call = frame_base;
            this.put(
                call,
                [
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                    data::HELD_BUTTONS,
                    3,
                    this.ram.read::<i32>(data::FRAME_TIMERS + 12)? as u32,
                    this.ram.read::<u32>(data::MISSION_FLAGS)? & 1,
                    call::STAND_BY_ACTION,
                    this.ram.read::<u32>(data::MISSION_FLAGS)?,
                    this.ram.read::<i16>(data::STAGE_ACTORS + 714)? as u32,
                ],
            )?;
            this.zero_memory(call + 32, 4)?;
            this.zero_memory(call + 36, 4)?;
            this.zero_memory(call + 40, 4)?;
            this.zero_memory(call + 44, 4)?;
            this.zero_memory(call + 48, 4)?;
            this.zero_memory(call + 52, 4)?;
            let id: u32 = this.ram.read::<u16>(actor + 1222)? as u32;
            if (id == 45) && (this.request(op::GuardFight, [actor, id, call, 2])? != 0) {
                return Ok(0);
            }
            let value1 = this.can_engage_target(actor)? as u32;
            let buttons: u32 = this.request(op::GuardFight, [actor, id, call, value1])?;
            if this.ram.read::<u32>(call + 52)? != 0 {
                this.use_watchman_shuriken(actor, this.ram.read::<u32>(call + 12)?)?;
            }
            if this.ram.read::<u32>(call + 32)? != 0 {
                this.play_actor_sound(this.ram.read::<u32>(call + 32)? as u16, actor)?;
            }
            if this.ram.read::<u32>(call + 36)? != 0 {
                this.play_actor_voice(actor, this.ram.read::<u32>(call + 36)? as i32)?;
            }
            if this.ram.read::<f32>(call + 40)? != 0. {
                return this.pursue(
                    actor,
                    this.ram.read::<u32>(call + 48)? != 0,
                    this.ram.read::<u32>(call + 44)? as i32,
                    this.ram.read::<f32>(call + 40)?,
                );
            }
            Ok(buttons)
        })
    }

    pub(super) fn fight_boss(&mut self, actor: u32) -> Result<u32> {
        self.with_frame(80, |this, frame_base| {
            let call = frame_base;
            this.put(
                call,
                [
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                    data::HELD_BUTTONS,
                    3,
                    this.ram.read::<i32>(data::FRAME_TIMERS + 12)? as u32,
                    this.ram.read::<u32>(data::MISSION_FLAGS)? & 1,
                    call::STAND_BY_ACTION,
                    this.ram.read::<u32>(data::MISSION_FLAGS)?,
                    this.ram.read::<i16>(data::STAGE_ACTORS + 714)? as u32,
                    0,
                    0,
                ],
            )?;
            this.put(call + 40, 0f32)?;
            this.put(
                call + 44,
                [
                    0,
                    1,
                    0,
                    this.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
                    data::PENDING_DEFEAT_SOURCE,
                ],
            )?;
            let id: u32 = this.ram.read::<u16>(actor + 1222)? as u32;
            let check: u32 = this.request(op::BossFight, [actor, id, call, 0])?;
            if (check == 0) || ((check == 1) && (this.can_engage_target(actor)? == 0)) {
                return Ok(0);
            }
            let buttons: u32 = this.request(op::BossFight, [actor, id, call, 1])?;
            if this.ram.read::<u32>(call + 36)? != 0 {
                this.play_actor_voice(actor, this.ram.read::<u32>(call + 36)? as i32)?;
            }
            if this.ram.read::<f32>(call + 40)? != 0. {
                return this.pursue(
                    actor,
                    true,
                    this.ram.read::<u32>(call + 44)? as i32,
                    this.ram.read::<f32>(call + 40)?,
                );
            }
            if this.ram.read::<u32>(call + 52)? != 0 {
                if (this.ram.read::<u32>(call + 52)? & 256) != 0 {
                    this.finish_actor_action(actor, 69)?;
                }
                this.request(op::BossFight, [actor, id, call, 2])?;
                this.use_enemy_item(actor)?;
                this.request(op::BossFight, [actor, id, call, 3])?;
            }
            Ok(buttons)
        })
    }

    pub(super) fn civilian_input(&mut self, a: u32, service: u32) -> Result<u32> {
        self.with_frame(32, |this, frame_base| {
            let response = frame_base;
            this.zero_memory(response, 12)?;
            let context = frame_base + 16;
            this.put(
                context,
                [
                    data::STAGE_ACTORS,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                ],
            )?;
            let input: u32 = this.request(service, [a, context, response, 0])?;
            let mut i: i32 = 0;
            while i < 2 {
                if (this.ram.read::<u32>(response + (i as u32) * 4)?) != 0xffff {
                    this.play_actor_cue(a, this.ram.read::<u32>(response + (i as u32) * 4)?)?;
                }
                i += 1;
            }
            if this.ram.read::<u32>(response + 8)? != 0 {
                let visible: bool =
                    (this.can_see_actor(a + 1264, a, this.ram.read::<u32>(a + 1268)?, 0)?) != 0;
                this.request(service, [a, 0, 0, (1 + (i32::from(visible))) as u32])?;
            }
            Ok(input)
        })
    }

    pub(super) fn enemy_response(&mut self, actor: u32, action: u32) -> Result<u32> {
        let service: u32 = action & 0xffff;
        let alternate: bool = (action & 0x10000) != 0;
        match service {
            op::EnemyPatrol => self.patrol_input(actor, service, alternate),
            op::GuardStartSearch
            | op::GuardAssessThreat
            | op::GuardWatchTarget
            | op::GuardSearchArea
            | op::PatrolBoss
            | op::BossStartSearch
            | op::BossWatchTarget
            | op::BossAssessThreat
            | op::BossSearchArea => self.threat(actor, service),
            op::GuardDialogue | op::SceneryDialogue | op::IdleStageGuard => {
                self.dialogue(actor, service, alternate)
            }
            op::CivilianStart
            | op::CivilianWatch
            | op::CivilianSearch
            | op::CivilianThreat
            | op::CivilianFlee => self.civilian_input(actor, service),
            op::GuardFight => self.fight_guard(actor),
            op::BossFight => self.fight_boss(actor),
            op::EnemyJumpCombat => self.jump_into_combat(actor),
            op::EscortRoute => self.follow_civilian_route(actor),
            _ => Ok(action),
        }
    }
}
