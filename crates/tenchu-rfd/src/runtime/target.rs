use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn update_player_lock_on(&mut self, a: u32) -> Result<()> {
        self.request(
            op::UpdateLock,
            [
                a,
                self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                self.ram.read::<u16>(data::STAGE_ACTORS + 666)? as u32,
                0,
            ],
        )?;
        Ok(())
    }

    pub(super) fn try_air_stealth_attack(&mut self, a: u32) -> Result<u32> {
        if (self.request(
            op::AirAttack,
            [
                a,
                self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                self.ram.read::<i8>(data::GAME_SAVE + 100)? as u32,
                self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
            ],
        )?) == 0
        {
            return Ok(0);
        }
        self.try_stealth_attack(
            a,
            self.ram.read::<u32>(data::ACTOR_BODIES)?,
            self.ram.read::<i16>(data::ACTOR_BODY_COUNT)? as i32,
        )
    }

    pub(super) fn try_jump_attack(&mut self, a: u32) -> Result<i32> {
        Ok(i32::from(
            (self.is_player_actor(a)? != 0)
                && ((self.try_air_stealth_attack(a)? != 0)
                    || (self.request(op::ProneAttack, [a, 1, 0, 0])? != 0)),
        ))
    }

    pub(super) fn chain_input(&mut self, ops: u32, actor: u32) -> Result<i32> {
        Ok(self.request(ops, [actor, call::IDLE_ACTOR, 0, 0])? as i32)
    }

    pub(super) fn try_chain_action(&mut self, actor: u32) -> Result<i32> {
        self.chain_input(op::ChainAction, actor)
    }

    pub(super) fn try_chain_buttons(&mut self, actor: u32) -> Result<i32> {
        self.chain_input(op::ChainButtons, actor)
    }

    pub(super) fn choose_strike(
        &mut self,
        actor: u32,
        normal: u32,
        alternate: u32,
        fifth: u32,
        directional: u32,
        first: bool,
    ) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let actions = frame_base;
            this.put(actions, [normal, alternate, fifth, directional])?;
            if (this.request(
                op::SelectStrike,
                [
                    actor,
                    actions,
                    u32::from((this.ram.read::<u16>(data::RELEASE_LANGUAGE)? as i32) == 0),
                    u32::from(first),
                ],
            )?) != 0
            {
                this.callback(this.ram.read::<u32>(actor + 780)?, actor)?;
            }
            Ok(())
        })
    }

    pub(super) fn try_player_chain_action(&mut self, actor: u32) -> Result<i32> {
        self.chain_input(op::PlayerChainAction, actor)
    }
}
