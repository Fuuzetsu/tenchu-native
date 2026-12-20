use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn suspension(&mut self, changes: u32) -> Result<()> {
        if (changes & 4) != 0 {
            self.set_actor_suspension(1)?;
        }
        if (changes & 8) != 0 {
            self.set_actor_suspension(0)?;
        }
        Ok(())
    }

    pub(super) fn end_deaths(&mut self, task: u32) -> Result<()> {
        if (self.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) != 0 {
            self.request(op::DeathReset, [0, 0, 0, 0])?;
            self.destroy_task(task)?;
        }
        Ok(())
    }

    pub(super) fn update_deaths(&mut self, task: u32) -> Result<()> {
        if (self.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) != 0 {
            self.end_deaths(task)?;
        } else {
            self.request(op::DeathAdvance, [0, 0, 0, 0])?;
        }
        Ok(())
    }

    pub(super) fn create_death_manager(&mut self) -> Result<u32> {
        let task: u32 = self.create_task(call::UPDATE_DEATHS, 150, 100, text::DEAD_M)?;
        self.request(op::DeathReset, [task, 0, 0, 0])?;
        if task != 0 {
            self.put(task + 4, call::END_DEATHS)?;
        }
        Ok(task)
    }

    pub(super) fn viewport(&mut self, player: i32) -> Result<u32> {
        Ok((player
            | (if (self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000) != 0 {
                2
            } else {
                0
            })) as u32)
    }

    pub(super) fn ramp(&mut self, task: u32, changes: u32, actor: u32) -> Result<()> {
        match changes & 3 {
            1 | 2 => {
                self.put(task + 32, actor)?;
                self.enable_ramp(self.ram.read::<i16>(task + 36)? as i32)?;
                if (changes & 3) == 2 {
                    self.put(task + 26, 17u8)?;
                }
            }
            3 => {
                self.disable_ramp(self.ram.read::<i16>(task + 36)? as i32)?;
                self.put(task + 32, 0u32)?;
                self.put(task + 26, 3u8)?;
            }
            _ => {}
        }
        self.suspension(changes)?;
        Ok(())
    }

    pub(super) fn start_negative(&mut self, actor: u32, pause: u16, frames: i32) -> Result<()> {
        let player: i32 = i32::from((self.ram.read::<u8>(actor + 915)? as i32) == 1);
        let task: u32 = self
            .ram
            .read::<u32>(data::NEGATIVE_TASKS + (player as u32) * 4)?;
        if task != 0 {
            let value1 = self.viewport(player)?;
            let value2 = self.request(
                op::NegativeStart,
                [
                    value1,
                    self.ram.read::<i32>(actor + 808)? as u32,
                    frames as u32,
                    pause as u32,
                ],
            )?;
            self.ramp(task, value2, actor)?;
        }
        Ok(())
    }

    pub(super) fn stop_negative(&mut self, player: i32) -> Result<()> {
        let task: u32 = self
            .ram
            .read::<u32>(data::NEGATIVE_TASKS + (player as u32) * 4)?;
        if task != 0 {
            let value1 = self.viewport(player)?;
            let value2 = self.request(op::NegativeStop, [value1, 0, 0, 0])?;
            self.ramp(task, value2, 0)?;
        } else {
            self.disable_ramp(player)?;
        }
        Ok(())
    }

    pub(super) fn end_negative(&mut self, data: u32) -> Result<()> {
        if (self.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) != 0 {
            let task: u32 = data;
            let player: i32 = self.ram.read::<i16>(task + 36)? as i32;
            self.stop_negative(player)?;
            self.destroy_task(task)?;
            self.put(data::NEGATIVE_TASKS + (player as u32) * 4, 0u32)?;
        }
        Ok(())
    }

    pub(super) fn update_negative(&mut self, data: u32) -> Result<()> {
        let task: u32 = data;
        if (self.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) != 0 {
            self.end_negative(data)?;
        } else {
            if self.ram.read::<u32>(task + 32)? != 0 {
                let value1 = self.viewport(self.ram.read::<i16>(task + 36)? as i32)?;
                let value2 = self.request(
                    op::NegativeUpdate,
                    [
                        value1,
                        (self
                            .ram
                            .read::<i32>(self.ram.read::<u32>(task + 32)? + 808)?)
                            as u32,
                        0,
                        0,
                    ],
                )?;
                self.ramp(task, value2, 0)?;
            }
        }
        Ok(())
    }

    pub(super) fn create_negative(&mut self, player: i32) -> Result<u32> {
        let task: u32 = self.create_task(call::UPDATE_NEGATIVE, 150, 4, text::NEGATE)?;
        self.put(data::NEGATIVE_TASKS + (player as u32) * 4, task)?;
        self.request(op::NegativeReset, [player as u32, 0, 0, 0])?;
        if task != 0 {
            self.put(task + 26, 3u8)?;
            self.put(task + 4, call::END_NEGATIVE)?;
            self.put(task + 32, 0u32)?;
            self.put(task + 36, player as i16)?;
        }
        Ok(task)
    }
}
