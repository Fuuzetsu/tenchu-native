use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn scene_actor_load(&mut self, data: u32, action: u32) -> Result<()> {
        let actor: u32 = data;
        let mut resume: u32 = 0;
        loop {
            resume = self.request(
                op::LoadSceneActor,
                [data, call::UPDATE_SCENE_ACTOR, action, resume],
            )?;
            match resume {
                0 => {
                    return Ok(());
                }
                1 => {
                    if (self.load_actor_model(
                        actor + 160,
                        (self
                            .ram
                            .read::<u8>(self.ram.read::<u32>(actor + 816)? + 1)?)
                            as i32,
                        0,
                    )?) == 0
                    {
                        return Ok(());
                    }
                }
                2 => {
                    self.init_model_animation(
                        actor + 160,
                        (self
                            .ram
                            .read::<u16>(self.ram.read::<u32>(actor + 1172)? + 2)?)
                            as i32,
                        (self.ram.read::<u16>(self.ram.read::<u32>(actor + 1172)?)?) as i32,
                    )?;
                }
                _ => {
                    return Err(self.failure(text::INVALID_SCENE_MODEL_REQUEST, resume));
                }
            }
        }
    }

    pub(super) fn scene_actor_release(&mut self, data: u32, joint: bool) -> Result<()> {
        let actor: u32 = data;
        let mut resume: u32 = 0;
        loop {
            resume = self.request(op::ReleaseSceneActor, [data, u32::from(joint), resume, 0])?;
            match resume {
                0 => {
                    return Ok(());
                }
                1 => {
                    self.free_attachment(self.ram.read::<u32>(actor + 876)?)?;
                }
                2 => {
                    self.release_actor_model(actor + 160)?;
                }
                _ => {
                    return Err(self.failure(text::INVALID_SCENE_RELEASE_REQUEST, resume));
                }
            }
        }
    }

    pub(super) fn draw_scene_actor(&mut self, data: u32) -> Result<()> {
        self.draw_actor_model(data + 160, 2)?;
        Ok(())
    }

    pub(super) fn update_scene_actor(&mut self, data: u32) -> Result<()> {
        let actor: u32 = data;
        self.callback(self.ram.read::<u32>(actor + 780)?, actor)?;
        self.update_actor_animation(actor)?;
        self.draw_scene_actor(data)?;
        self.update_player_camera(0, actor + 272, self.ram.read::<f32>(actor + 288 + 4)?, 0)?;
        Ok(())
    }
}
