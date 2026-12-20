use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn init_players(&mut self, object_ptr: u32) -> Result<()> {
        self.zero_memory(object_ptr, 32)?;
        self.put(object_ptr + 32, 0u32)?;
        self.put(
            object_ptr + 36,
            self.ram.read::<i16>(data::CURRENT_STAGE)? as i32,
        )?;
        let mut i: i32 = 0;
        while i < 2 {
            let actor: u32 = self.ram.read::<u32>(data::PLAYER_ACTORS + (i as u32) * 4)?;
            if actor != 0 {
                self.put(
                    object_ptr + 32,
                    self.ram.read::<u32>(object_ptr + 32)? | ((1 << i) as u32),
                )?;
                self.memcpy(
                    object_ptr + (i as u32) * 16,
                    actor + 32,
                    3u32.wrapping_mul(4),
                )?;
                self.put(
                    object_ptr + (i as u32) * 16 + 12,
                    self.ram.read::<f32>(actor + 288 + 4)?,
                )?;
            }
            i += 1;
        }
        Ok(())
    }

    pub(super) fn update_audio(&mut self) -> Result<()> {
        self.with_frame(48, |this, frame_base| {
            let players = frame_base;
            this.init_players(players)?;
            this.request(op::UpdateAudio, [players, 0, 0, 0])?;
            Ok(())
        })
    }

    pub(super) fn play_actor_sound_at(&mut self, id: u16, body: u32, position: u32) -> Result<()> {
        self.with_frame(48, |this, frame_base| {
            let players = frame_base;
            this.init_players(players)?;
            this.request(
                op::ActorEffect,
                [
                    id as u32,
                    position,
                    u32::from(
                        ((this.ram.read::<i16>(body + 132)? as i32) <= 4)
                            && (this.ram.read::<u32>(data::PLAYER_ACTORS)? != body),
                    ),
                    players,
                ],
            )?;
            Ok(())
        })
    }

    pub(super) fn play_actor_sound(&mut self, id: u16, body: u32) -> Result<()> {
        self.play_actor_sound_at(id, body, body + 32)?;
        Ok(())
    }

    pub(super) fn start_position_sound(
        &mut self,
        id: u16,
        point: u32,
        looping: bool,
    ) -> Result<()> {
        self.with_frame(48, |this, frame_base| {
            let players = frame_base;
            this.init_players(players)?;
            this.request(
                op::PositionEffect,
                [id as u32, point, players, u32::from(looping)],
            )?;
            Ok(())
        })
    }

    pub(super) fn play_position_sound(&mut self, id: u16, point: u32) -> Result<()> {
        self.start_position_sound(id, point, false)?;
        Ok(())
    }

    pub(super) fn play_effect(&mut self, id: u16, source: u8) -> Result<i32> {
        self.play_stereo_effect(id, 16383, 16383, source)
    }

    pub(super) fn play_stereo_effect(
        &mut self,
        id: u16,
        left: u16,
        right: u16,
        _source: u8,
    ) -> Result<i32> {
        Ok((self.request(
            op::StereoEffect,
            [id as u32, !0, (left as u32) | ((right as u32) << 16), 0],
        )?) as i32)
    }

    pub(super) fn play_channel_effect(
        &mut self,
        id: u16,
        channel: u8,
        left: u16,
        right: u16,
    ) -> Result<i32> {
        Ok((self.request(
            op::StereoEffect,
            [
                id as u32,
                channel as u32,
                (left as u32) | ((right as u32) << 16),
                0,
            ],
        )?) as i32)
    }

    pub(super) fn reset_effects(&mut self) -> Result<()> {
        self.with_frame(48, |this, frame_base| {
            let players = frame_base;
            this.init_players(players)?;
            this.request(op::ResetEffects, [0, players, 0, 0])?;
            Ok(())
        })
    }

    pub(super) fn check_effect_volumes(
        &mut self,
        left: u16,
        right: u16,
        other: u16,
    ) -> Result<i32> {
        self.with_frame(48, |this, frame_base| {
            let players = frame_base;
            this.init_players(players)?;
            Ok((this.request(
                op::CheckVolumes,
                [
                    (((left as i32) + (right as i32)) + (other as i32)) as u32,
                    players,
                    0,
                    0,
                ],
            )?) as i32)
        })
    }

    pub(super) fn init_ambient_frame(&mut self, object_ptr: u32) -> Result<()> {
        self.init_players(object_ptr)?;
        let value1 = self.get_game_mode()? as i32;
        self.put(object_ptr + 40, value1)?;
        let value2 = self.get_timer(1)?;
        self.put(object_ptr + 44, value2)?;
        self.put(
            object_ptr + 48,
            self.ram.read::<u16>(data::STAGE_ACTORS + 666)? as u32,
        )?;
        self.put(
            object_ptr + 52,
            self.ram.read::<u32>(data::STAGE_ACTORS + 656)?,
        )?;
        self.put(object_ptr + 56, 0u32)?;
        self.put(object_ptr + 60, 0u32)?;
        self.put(object_ptr + 64, 0u32)?;
        self.zero_memory(object_ptr + 68, 12)?;
        self.zero_memory(object_ptr + 80, 12)?;
        self.zero_memory(object_ptr + 92, 12)?;
        Ok(())
    }

    pub(super) fn update_ambient(&mut self, data: u32) -> Result<()> {
        self.with_frame(112, |this, frame_base| {
            let task: u32 = data;
            let frame = frame_base;
            this.init_ambient_frame(frame)?;
            if (this.ram.read::<u32>(task + 48)? == 1) && (this.ram.read::<i32>(frame + 40)? == 3) {
                let value1 = (this.area_is_active(task + 32, 0)?) as u32;
                this.put(frame + 56, value1)?;
            }
            if this.ram.read::<u32>(task + 48)? == 2 {
                this.put(frame + 60, this.ram.read::<u8>(task + 52)? as u32)?;
                let value2 = this.fade_complete()? as u32;
                this.put(frame + 64, value2)?;
                this.memcpy(frame + 92, task + 32, 12)?;
                if (this.ram.read::<u32>(data::CAMERA_CONTROLLERS)? != 0)
                    && ((this
                        .ram
                        .read::<u32>(this.ram.read::<u32>(data::CAMERA_CONTROLLERS)? + 604)?)
                        != 0)
                {
                    let camera: u32 = this
                        .ram
                        .read::<u32>(this.ram.read::<u32>(data::CAMERA_CONTROLLERS)? + 604)?;
                    this.memcpy(frame + 68, camera, 12)?;
                    this.memcpy(frame + 80, camera + 64, 12)?;
                }
            }
            match this.request(op::UpdateAmbient, [task, frame, 0, 0])? {
                1 => {
                    this.destroy_task(task)?;
                }
                2 => {
                    this.start_camera_event(0, 1, task + 52, task + 32, 1)?;
                    this.set_gameplay_suspension(1)?;
                }
                3 => {
                    this.start_fade(60, 0)?;
                    this.put(data::STAGE_ACTORS + 725, 0i8)?;
                }
                4 => {
                    this.set_gameplay_suspension(0)?;
                    this.end_camera_event(0)?;
                    this.start_fade(60, 1)?;
                    this.put(task + 48, 0u32)?;
                }
                _ => {}
            }
            Ok(())
        })
    }

    pub(super) fn start_ambient_sounds(&mut self) -> Result<()> {
        let value1 = self.get_timer(1)? as u32;
        self.request(
            op::StartAmbient,
            [
                self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                (self
                    .ram
                    .read::<i16>(self.ram.read::<u32>(data::PLAYER_ACTORS)? + 132)?)
                    as u32,
                value1,
                call::UPDATE_AMBIENT,
            ],
        )?;
        Ok(())
    }

    pub(super) fn stop_ambient_sounds(&mut self) -> Result<()> {
        self.request(op::StopAmbient, [0, 0, 0, 0])?;
        self.stop_stage_ambience()?;
        Ok(())
    }
}
