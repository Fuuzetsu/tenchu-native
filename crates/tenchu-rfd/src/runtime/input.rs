use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn remap_buttons(&mut self, buttons: u32, player: i32) -> Result<u32> {
        self.request(
            op::RemapButtons,
            [
                buttons,
                data::GAME_SAVE
                    + 32
                    + ((self
                        .ram
                        .read::<i32>(data::PLAYER_PORT + (player as u32) * 4)?)
                        as u32)
                        * 16,
                0,
                0,
            ],
        )
    }

    pub(super) fn vibration_enabled(&mut self, player: i32) -> Result<bool> {
        Ok((((player as u32) < 2)
            && (((self
                .ram
                .read::<i32>(data::PLAYER_PORT + (player as u32) * 4)?) as u32)
                < 4))
            && ((self.ram.read::<i8>(
                data::GAME_SAVE
                    + 96
                    + (self
                        .ram
                        .read::<i32>(data::PLAYER_PORT + (player as u32) * 4)?)
                        as u32,
            )?) != 0))
    }

    pub(super) fn vibrate_attacker(&mut self, source: u32) -> Result<()> {
        let value1 = u32::from(self.vibration_enabled(0)?);
        let value2 = u32::from(
            ((self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000) != 0)
                && self.vibration_enabled(1)?,
        );
        self.request(
            op::HitVibration,
            [source, data::PLAYER_ACTORS, value1, value2],
        )?;
        Ok(())
    }

    pub(super) fn vibrate(
        &mut self,
        source: i32,
        player: i32,
        _arg2: i16,
        large: i16,
        frames: i32,
    ) -> Result<()> {
        if self.vibration_enabled(player)? {
            self.request(
                op::Vibrate,
                [player as u32, large as u32, frames as u32, source as u32],
            )?;
        }
        Ok(())
    }

    pub(super) fn stop_vibration(&mut self, player: i32) -> Result<()> {
        if (player as u32) >= 2 {
            return Ok(());
        }
        self.request(op::StopVibration, [player as u32, 0, 0, 0])?;
        self.put(data::RIGHT_MOTOR + (player as u32) * 4, 0f32)?;
        self.put(
            data::LEFT_MOTOR + (player as u32) * 4,
            self.ram
                .read::<f32>(data::RIGHT_MOTOR + (player as u32) * 4)?,
        )?;
        Ok(())
    }
}
