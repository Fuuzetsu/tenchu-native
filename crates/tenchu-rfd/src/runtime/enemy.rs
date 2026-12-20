use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn stage2_enemy_layer(&mut self, p: u32, layer: i32) -> Result<i32> {
        Ok((self.request(op::EnemyLayer, [2, p, layer as u32, 0])?) as i32)
    }

    pub(super) fn stage9_enemy_layer(&mut self, p: u32, layer: i32) -> Result<i32> {
        Ok((self.request(op::EnemyLayer, [9, p, layer as u32, 0])?) as i32)
    }

    pub(super) fn register_fallen_actor(&mut self, actor: u32) -> Result<i32> {
        Ok(self.request(op::AddFallen, [actor, 0, 0, 0])? as i32)
    }

    pub(super) fn unregister_fallen_actor(&mut self, actor: u32) -> Result<()> {
        self.request(op::RemoveFallen, [actor, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn reset_fallen_actors(&mut self) -> Result<()> {
        self.request(op::ClearFallen, [0, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn update_enemy_area(&mut self, actor: u32) -> Result<i32> {
        self.with_frame(16, |this, frame_base| {
            let active: i32 = (this.area_is_active(actor + 600, actor + 1348)?) as i32;
            let area = frame_base;
            this.put(
                area,
                [
                    this.ram.read::<u32>(actor + 796)?,
                    this.ram.read::<u32>(actor + 1228)?,
                ],
            )?;
            this.put(
                area + 8,
                [
                    this.ram.read::<i16>(actor + 132)?,
                    this.ram.read::<i16>(actor + 1422)?,
                ],
            )?;
            this.put(area + 12, [this.ram.read::<u16>(actor + 1224)?, 0])?;
            let action: u32 = this.request(op::EnemyArea, [area, active as u32, 0, 0])?;
            this.put(actor + 1422, this.ram.read::<i16>(area + 10)?)?;
            match action & 7 {
                1 => {
                    this.register_actor(actor)?;
                }
                2 => {
                    this.unregister_actor(actor)?;
                }
                3 => {
                    this.register_fallen_actor(actor)?;
                }
                4 => {
                    this.unregister_fallen_actor(actor)?;
                }
                _ => {}
            }
            this.put(actor + 796, this.ram.read::<u32>(area)?)?;
            this.put(actor + 1228, this.ram.read::<u32>(area + 4)?)?;
            if (action & 8) != 0 {
                this.exit_enemy_action(actor)?;
            }
            Ok(this.ram.read::<u16>(area + 14)? as i32)
        })
    }

    pub(super) fn choose_enemy_input(&mut self, actor: u32) -> Result<u32> {
        let second: u32 = if (self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000) != 0 {
            self.ram.read::<u32>(data::PLAYER_ACTORS + 4)?
        } else {
            0
        };
        let choice: u32 = self.request(
            op::EnemyChoice,
            [
                actor,
                self.ram.read::<u32>(data::MISSION_FLAGS)?,
                self.ram.read::<u32>(data::PLAYER_ACTORS)?,
                second,
            ],
        )?;
        match choice {
            7 => self.return_to_route_point(actor),
            8 => self.investigate_fallen(actor),
            9 => self.investigate_object(actor),
            10 => self.follow_enemy_target(actor),
            11 => self.react_to_item_effect(actor),
            12 => self.react_to_light(actor),
            13 => self.play_enemy_script(actor),
            14 => self.retreat_from_target(actor),
            _ => self.enemy_response(actor, choice),
        }
    }

    pub(super) fn update_enemy_input(&mut self, actor: u32) -> Result<()> {
        let value1 = self.choose_enemy_input(actor)?;
        self.put(actor + 824, value1)?;
        Ok(())
    }

    pub(super) fn advance_enemy(&mut self, actor: u32) -> Result<()> {
        self.put(actor + 824, 1u32)?;
        Ok(())
    }

    pub(super) fn hold_enemy(&mut self, actor: u32) -> Result<()> {
        self.put(actor + 824, 0u32)?;
        Ok(())
    }

    pub(super) fn choose_enemy_clash_input(&mut self, actor: u32) -> Result<()> {
        self.with_frame(32, |this, frame_base| {
            let clash = frame_base;
            this.put(
                clash,
                [
                    this.ram.read::<i16>(actor + 762)? as u16,
                    this.ram.read::<u16>(actor + 1278)?,
                    this.ram.read::<u16>(actor + 1276)?,
                    this.ram
                        .read::<u16>(this.ram.read::<u32>(actor + 816)? + 6)?,
                    this.ram
                        .read::<u16>(this.ram.read::<u32>(actor + 816)? + 8)?,
                ],
            )?;
            this.put(
                clash + 10,
                [
                    this.ram
                        .read::<i16>(this.ram.read::<u32>(actor + 816)? + 10)?,
                    this.ram.read::<i32>(actor + 256)? as i16,
                    0,
                ],
            )?;
            this.put(clash + 16, this.ram.read::<i32>(actor + 1748)?)?;
            this.put(clash + 20, this.ram.read::<u32>(actor + 824)?)?;
            this.request(op::EnemyClash, [clash, 0, 0, 0])?;
            this.put(actor + 1278, this.ram.read::<u16>(clash + 2)?)?;
            this.put(actor + 1276, this.ram.read::<u16>(clash + 4)?)?;
            this.put(actor + 1748, this.ram.read::<i32>(clash + 16)?)?;
            this.put(actor + 824, this.ram.read::<u32>(clash + 20)?)?;
            Ok(())
        })
    }

    pub(super) fn gero_action(&mut self, a: u32) -> Result<()> {
        self.with_frame(32, |this, frame_base| {
            let pose = frame_base;
            this.put(
                pose,
                [
                    this.ram.read::<i16>(a + 762)?,
                    this.ram.read::<i16>(a + 764)?,
                ],
            )?;
            this.put(pose + 4, this.ram.read::<i32>(a + 256)?)?;
            this.put(
                pose + 8,
                [
                    this.ram.read::<u32>(a + 796)?,
                    this.ram.read::<u32>(a + 800)?,
                    this.ram.read::<u32>(a + 1228)?,
                    this.ram.read::<u32>(a + 372)?,
                ],
            )?;
            let calls: u32 = this.request(op::ActorPoison, [pose, 0, 0, 0])?;
            this.put(a + 762, this.ram.read::<i16>(pose)?)?;
            this.put(a + 764, this.ram.read::<i16>(pose + 2)?)?;
            this.put(a + 796, this.ram.read::<u32>(pose + 8)?)?;
            this.put(a + 800, this.ram.read::<u32>(pose + 12)?)?;
            this.put(a + 1228, this.ram.read::<u32>(pose + 16)?)?;
            this.put(a + 372, this.ram.read::<u32>(pose + 20)?)?;
            if (calls & 1) != 0 {
                this.set_actor_anchors(a, 0)?;
                this.play_actor_animation(a, 117, 10)?;
            }
            if (calls & 2) != 0 {
                this.play_actor_animation(a, 118, 6)?;
            }
            if (calls & 4) != 0 {
                this.turn_toward_target(a)?;
            }
            if (calls & 8) != 0 {
                this.create_gero_contact(a, 8., 0)?;
            }
            if (calls & 16) != 0 {
                this.play_actor_animation(a, 119, 6)?;
            }
            if (calls & 32) != 0 {
                this.release_horizontal_anchors(a)?;
                this.finish_actor_action(a, 23)?;
            }
            Ok(())
        })
    }

    pub(super) fn retreat_from_target(&mut self, a: u32) -> Result<u32> {
        self.request(
            op::EnemyRetreat,
            [a, self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000, 0, 0],
        )
    }

    pub(super) fn exit_enemy_action(&mut self, actor: u32) -> Result<()> {
        self.with_frame(32, |this, frame_base| {
            let scene = frame_base;
            this.put(
                scene,
                [
                    this.ram.read::<u32>(data::ONI_AURAS)?,
                    this.ram.read::<u32>(data::ONI_AURAS + 4)?,
                ],
            )?;
            this.put(
                scene + 8,
                [
                    this.ram.read::<u32>(data::GATOTU_SLOTS)?,
                    this.ram.read::<u32>(data::GATOTU_SLOTS + 4)?,
                ],
            )?;
            this.put(
                scene + 16,
                [
                    this.ram.read::<u32>(data::FIRE_BREATHS)?,
                    data::CONTROL_LOCKS,
                ],
            )?;
            this.put(
                scene + 24,
                this.ram.read::<i8>(data::GAME_SAVE + 30)? as i32,
            )?;
            if (this.request(
                op::EnemyExit,
                [
                    actor,
                    (this.ram.read::<u8>(this.ram.read::<u32>(actor + 816)?)?) as u32,
                    scene,
                    0,
                ],
            )?) != 0
            {
                this.unregister_actor(actor + 952)?;
            }
            Ok(())
        })
    }

    pub(super) fn play_enemy_ambient(&mut self, actor: u32) -> Result<()> {
        let sound: u32 = self.request(
            op::EnemyAmbient,
            [actor, self.ram.read::<u32>(data::RENDER_FRAME)?, 0, 0],
        )?;
        if sound != 0 {
            self.play_actor_sound(sound as u16, actor)?;
        }
        Ok(())
    }

    pub(super) fn jump_into_combat(&mut self, a: u32) -> Result<u32> {
        let buttons: u32 = self.request(
            op::EnemyJumpCombat,
            [
                a,
                self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                self.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
                0,
            ],
        )?;
        if buttons != 0 {
            self.play_actor_sound(3461, a)?;
        }
        Ok(buttons)
    }

    pub(super) fn attempt(&mut self, a: u32, ops: u32) -> Result<i32> {
        let result: u32 = self.request(
            ops,
            [
                a,
                self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                data::STAGE_ACTORS + 512,
                0,
            ],
        )?;
        if (result & 2) != 0 {
            self.use_enemy_item(a)?;
            if (ops as i32) == (op::EnemyEngage as i32) {
                self.request(
                    ops,
                    [a, self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000, 0, 0],
                )?;
            }
        }
        Ok((result & 1) as i32)
    }

    pub(super) fn can_engage_target(&mut self, a: u32) -> Result<i32> {
        self.attempt(a, op::EnemyEngage)
    }

    pub(super) fn revive_enemy(&mut self, actor: u32) -> Result<()> {
        self.request(op::ReviveEnemy, [actor, 0, 0, 0])?;
        self.reattach_actor(actor)?;
        self.request(
            op::ReviveEnemy,
            [actor, data::MODEL_RESOURCES, data::MODEL_FILES, 1],
        )?;
        Ok(())
    }

    pub(super) fn play_defeat_response(&mut self, actor: u32, delay: i32) -> Result<i32> {
        self.with_frame(32, |this, frame_base| {
            let p: u32 = this.ram.read::<u32>(data::PLAYER_ACTORS)?;
            if this.request(op::DefeatShot, [p, actor, data::DEFEAT_SOURCE, 0])? != 0 {
                this.start_camera_shot(
                    this.ram.read::<u8>(p + 915)? as i32,
                    this.ram.read::<i32>(p + 772)?,
                    [actor + 32, p + 32, actor + 52, p + 52, actor + 272],
                )?;
            }
            let context = frame_base;
            this.put(
                context,
                [
                    data::MODEL_RESOURCES,
                    data::MODEL_FILES,
                    data::PROJECTION,
                    this.ram.read::<u32>(data::PLAYER_ACTORS)?,
                    data::PENDING_DEFEAT_SOURCE,
                ],
            )?;
            if (this.request(op::DefeatResponse, [actor, context, delay as u32, 0])?) != 0 {
                this.exit_enemy_action(actor)?;
            }
            Ok(0)
        })
    }
}
