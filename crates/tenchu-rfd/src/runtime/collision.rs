use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn begin_collision_load(&mut self, stage: i16) -> Result<()> {
        self.request(op::BeginCollision, [stage as u32, data::SPAN, 0, 0])?;
        Ok(())
    }

    pub(super) fn release_collision(&mut self) -> Result<()> {
        if self.ram.read::<u32>(data::COLLISION_DATA)? != 0 {
            self.pool_release(data::RESOURCE_POOL, data::COLLISION_DATA)?;
        }
        self.put(data::COLLISION_GROUPS, 0u32)?;
        self.put(
            data::COLLISION_DATA,
            self.ram.read::<u32>(data::COLLISION_GROUPS)?,
        )?;
        self.put(data::COLLISION_GROUP_COUNT, 0i16)?;
        self.request(op::ReleaseCollision, [0, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn load_collision(&mut self) -> Result<i32> {
        let result: i32 = (self.request(
            op::LoadCollision,
            [
                self.ram.read::<u32>(data::COLLISION_DATA)?,
                self.ram.read::<i8>(data::COLLISION_READY)? as u32,
                data::COLLISION_GROUPS,
                data::COLLISION_GROUP_COUNT,
            ],
        )?) as i32;
        if result == 1 {
            self.allocate(
                data::RESOURCE_POOL,
                data::COLLISION_DATA,
                self.ram.read::<i32>(data::SPAN + 4)? as u32,
            )?;
            self.read_resource(
                text::STG_BOH_BIN_1,
                self.ram.read::<u32>(data::COLLISION_DATA)?,
                self.ram.read::<i32>(data::SPAN)?,
                self.ram.read::<i32>(data::SPAN + 4)?,
                data::COLLISION_READY,
            )?;
        }
        Ok(i32::from(result == 2))
    }

    pub(super) fn hit_index(&mut self) -> Result<u32> {
        Ok(self.ram.read::<u32>(data::SPRITE_BUFFER)? + 1632 + 24)
    }

    pub(super) fn check_blade_clash(&mut self, actor: u32) -> Result<i32> {
        let value1 = self.hit_index()?;
        Ok((self.request(
            op::CheckBladeClash,
            [
                actor,
                self.ram.read::<u32>(data::ACTOR_BODIES)?,
                self.ram.read::<i16>(data::ACTOR_BODY_COUNT)? as u32,
                value1,
            ],
        )?) as i32)
    }

    pub(super) fn correct_actor_ceiling(
        &mut self,
        actor: u32,
        at: u32,
        movement_only: i16,
    ) -> Result<i32> {
        Ok((self.request(
            op::CorrectCeiling,
            [actor, at, movement_only as u32, data::BOUNDS_TRANSFORM],
        )?) as i32)
    }

    pub(super) fn advance_fall(&mut self, actor: u32) -> Result<()> {
        let value1 = self.hit_index()?;
        self.request(
            op::FallMotion,
            [
                actor,
                0,
                self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                value1,
            ],
        )?;
        Ok(())
    }

    pub(super) fn delay_fall(&mut self, actor: u32) -> Result<()> {
        let value1 = self.hit_index()?;
        self.request(
            op::FallMotion,
            [
                actor,
                1,
                self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                value1,
            ],
        )?;
        Ok(())
    }
}
