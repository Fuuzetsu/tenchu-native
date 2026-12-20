use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn start_body_contacts(&mut self) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let value1 =
                this.create_task(call::UPDATE_BODY_CONTACTS, -32760, 4, text::E_HT_T_MAN)?;
            this.put(data::BODY_TASK, value1)?;
            this.put(data::PLAYER_BODIES + 4, 0u32)?;
            this.put(
                data::PLAYER_BODIES,
                this.ram.read::<u32>(data::PLAYER_BODIES + 4)?,
            )?;
            let origin = frame_base;
            this.put(origin, [0f32, 0., 0., 1.])?;
            this.init_body(data::STAGE_BODY, origin, origin, 10., 100., 25000)?;
            this.request(
                op::BodyLists,
                [
                    data::STAGE_BODY,
                    data::ACTOR_BODIES,
                    data::SECONDARY,
                    data::ACTOR_BODY_COUNT,
                ],
            )?;
            Ok(())
        })
    }

    pub(super) fn stop_body_contacts(&mut self) -> Result<()> {
        self.destroy_task(self.ram.read::<u32>(data::BODY_TASK)?)?;
        self.put(data::BODY_TASK, 0u32)?;
        self.request(op::BodyLists, [0, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn update_body_contacts(&mut self, _arg0: u32) -> Result<()> {
        let work: u32 = self.ram.read::<u32>(data::SPRITE_BUFFER)?;
        self.request(
            op::BodyPass,
            [
                self.ram.read::<u32>(data::ACTOR_BODIES)?,
                work + 1656,
                self.ram.read::<u32>(data::DEMO_FLAGS)?,
                self.ram.read::<u32>(data::CONTROL_LOCKS)?,
            ],
        )?;
        Ok(())
    }

    pub(super) fn set_player_body(&mut self, player: i32, body: u32) -> Result<()> {
        self.put(data::PLAYER_BODIES + (player as u32) * 4, body)?;
        self.request(op::BodyPlayer, [player as u32, body, 0, 0])?;
        Ok(())
    }

    pub(super) fn register_player(&mut self, actor: u32, player: i32) -> Result<()> {
        self.set_player_body(player, actor)?;
        Ok(())
    }

    pub(super) fn unregister_player(&mut self, player: i32) -> Result<()> {
        self.set_player_body(player, 0)?;
        Ok(())
    }

    pub(super) fn register_actor(&mut self, actor: u32) -> Result<i32> {
        self.request(op::BodyActor, [actor, 1, 0, 0])?;
        Ok(1)
    }

    pub(super) fn unregister_actor(&mut self, actor: u32) -> Result<()> {
        self.request(op::BodyActor, [actor, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn register_secondary_body(&mut self, body: u32) -> Result<i32> {
        self.request(op::BodySecondary, [body, 1, 0, 0])?;
        Ok(1)
    }

    pub(super) fn unregister_secondary_body(&mut self, body: u32) -> Result<()> {
        self.request(op::BodySecondary, [body, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn set_body_transform(
        &mut self,
        body: u32,
        position: u32,
        rotation: u32,
    ) -> Result<()> {
        self.copy(body + 32, position, 16)?;
        self.copy(body + 48, rotation, 16)?;
        Ok(())
    }

    pub(super) fn init_body(
        &mut self,
        body: u32,
        position: u32,
        rotation: u32,
        radius: f32,
        height: f32,
        category: i16,
    ) -> Result<()> {
        self.set_body_transform(body, position, rotation)?;
        self.request(
            op::InitBody,
            [body, radius.to_bits(), height.to_bits(), category as u32],
        )?;
        Ok(())
    }

    pub(super) fn stagger_item_contact(&mut self, body: u32, kind: i8, shape: i8) -> Result<i32> {
        Ok((self.request(
            op::BodyStagger,
            [
                body,
                self.ram.read::<u32>(data::ITEM_MANAGER)? + 54,
                kind as u32,
                shape as u32,
            ],
        )?) as i32)
    }

    pub(super) fn create_gero_contact(
        &mut self,
        actor: u32,
        damage: f32,
        flags: u32,
    ) -> Result<u32> {
        self.with_frame(16, |this, frame_base| {
            let spray: u32 = this.create_gero_spray(actor + 160)?;
            let fields = frame_base;
            this.put(fields, [actor + 288, damage.to_bits(), flags])?;
            this.request(
                op::StartPoisonBody,
                [call::UPDATE_GERO_CONTACT, actor, spray, fields],
            )
        })
    }

    pub(super) fn update_gero_contact(&mut self, data: u32) -> Result<()> {
        let body: u32 = data;
        match self.request(
            op::StepPoisonBody,
            [
                body,
                self.ram.read::<u32>(data::ITEM_MANAGER)? + 54,
                self.ram.read::<u32>(data::STAGE_SIGNALS)? & 1,
                0,
            ],
        )? {
            1 => {
                self.register_actor(body)?;
            }
            2 => {
                self.unregister_actor(body)?;
            }
            3 => {
                self.destroy_task(body)?;
            }
            _ => {}
        }
        Ok(())
    }

    pub(super) fn motion_request(
        &mut self,
        operation: u32,
        actor: u32,
        argument: u32,
    ) -> Result<u32> {
        self.with_frame(48, |this, frame_base| {
            let check = frame_base;
            this.put(
                check,
                this.ram.read::<u32>(data::SPRITE_BUFFER)? + 1632 + 24,
            )?;
            this.put(check + 4, this.ram.read::<f32>(data::HEIGHT_MAP_SPACING)?)?;
            this.put(
                check + 8,
                [
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                    call::IDLE_ACTOR,
                    data::ACTIVE_SKILLS,
                    this.ram.read::<u16>(data::STAGE_ACTORS + 666)? as u32,
                    data::MODEL_RESOURCES,
                    data::MODEL_FILES,
                    data::BOUNDS_TRANSFORM,
                    this.ram.read::<u32>(data::SPRITE_BUFFER)?,
                ],
            )?;
            this.request(
                operation,
                [
                    actor,
                    check,
                    this.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                    argument,
                ],
            )
        })
    }

    pub(super) fn hang_ledge_action(&mut self, actor: u32) -> Result<()> {
        self.with_frame(32, |this, frame_base| {
            let hooks = frame_base;
            this.put(
                hooks,
                [
                    0,
                    data::PROJECTION,
                    call::LEVEL_GRAPPLE_PITCH,
                    call::ADVANCE_FORWARD_OFFSET,
                    data::LEDGE_GRAB_EVENTS,
                    data::LEDGE_CLIMB_EVENTS,
                ],
            )?;
            loop {
                let value1 = this.motion_request(op::HangLedge, actor, hooks)?;
                this.put(hooks, value1)?;
                match this.ram.read::<u32>(hooks)? {
                    0 => {
                        return Ok(());
                    }
                    1 | 2 => {
                        this.play_actor_sound(14, actor)?;
                    }
                    3 => {
                        this.play_frame_events(actor, this.ram.read::<u32>(actor + 1216)?)?;
                    }
                    4 => {
                        this.play_frame_events(actor, data::LEDGE_CLIMB_EVENTS)?;
                    }
                    _ => {
                        return Err(
                            this.failure(text::INVALID_LEDGE_EVENT, this.ram.read::<u32>(hooks)?)
                        );
                    }
                }
            }
        })
    }

    pub(super) fn drop_ledge_action(&mut self, actor: u32) -> Result<()> {
        self.motion_request(op::DropLedge, actor, call::REVERSE_FORWARD_OFFSET)?;
        self.callback(
            self.ram.read::<u32>(
                self.ram
                    .read::<u32>(self.ram.read::<u32>(actor + 816)? + 20)?
                    + 112,
            )?,
            actor,
        )?;
        Ok(())
    }

    pub(super) fn pull_to_grapple(&mut self, actor: u32) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let hooks = frame_base;
            this.put(
                hooks,
                [
                    0,
                    data::PROJECTION,
                    call::LEVEL_GRAPPLE_PITCH,
                    call::ADVANCE_FORWARD_OFFSET,
                ],
            )?;
            if this.motion_request(op::PullGrapple, actor, hooks)? != 0 {
                this.play_actor_sound(64, actor)?;
                this.put(hooks, 1u32)?;
                this.motion_request(op::PullGrapple, actor, hooks)?;
            }
            Ok(())
        })
    }

    pub(super) fn clip_actor_step(&mut self, actor: u32, start: u32, delta: u32) -> Result<i32> {
        self.with_frame(16, |this, frame_base| {
            let step = frame_base;
            this.put(step, [start, delta])?;
            Ok(this.motion_request(op::ClipActorStep, actor, step)? as i32)
        })
    }

    pub(super) fn move_on_terrain(&mut self, actor: u32) -> Result<()> {
        self.motion_request(op::TerrainMove, actor, 0)?;
        Ok(())
    }

    pub(super) fn use_revival(&mut self, actor: u32) -> Result<()> {
        self.with_frame(32, |this, frame_base| {
            let hooks = frame_base;
            this.put(hooks, 0u32)?;
            this.put(
                hooks + 4,
                [call::UPDATE_REVIVING_PLAYER, call::REDRAW_REVIVING_PLAYER],
            )?;
            this.put(
                hooks + 12,
                [call::UPDATE_STAGE_PLAYER, call::REDRAW_STAGE_PLAYER],
            )?;
            this.put(
                hooks + 20,
                [data::HEALTH_BEFORE_CHANGE, data::HEALTH_AFTER_CHANGE],
            )?;
            loop {
                let value1 = this.motion_request(op::UseRevival, actor, hooks)?;
                this.put(hooks, value1)?;
                match this.ram.read::<u32>(hooks)? {
                    0 => {
                        return Ok(());
                    }
                    1 => {
                        let value2 = this.spawn_item(actor, 22, 0)?;
                        this.put(actor + 804, value2)?;
                    }
                    2 => {
                        this.start_timed_flash(0, 10)?;
                    }
                    3 => {
                        this.reattach_actor(actor)?;
                    }
                    4 => {
                        this.reset_action_state(actor)?;
                    }
                    _ => {
                        return Err(
                            this.failure(text::INVALID_REVIVAL_EVENT, this.ram.read::<u32>(hooks)?)
                        );
                    }
                }
            }
        })
    }
}
