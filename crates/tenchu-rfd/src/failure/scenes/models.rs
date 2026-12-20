use super::*;

impl<S: ReadAt> Tick<'_, '_, S> {
    fn prop(&mut self, model: u32, id: u32) -> Result<()> {
        let path = self.ram.read(self.frame.files + id * 4)?;
        self.host.request(
            self.ram,
            op::InitFileProp,
            [model, self.frame.device, path, 1],
        )?;
        Ok(())
    }
    pub(super) fn drop_model(&mut self, model: u32) -> Result<()> {
        self.host.request(
            self.ram,
            op::DropAppearance,
            [model, self.frame.cloth, 0, 0],
        )?;
        Ok(())
    }
    pub(super) fn advance(&mut self, model: u32) -> Result<()> {
        self.host
            .request(self.ram, op::AdvanceModel, [model, self.frame.motion, 0, 0])?;
        Ok(())
    }
    pub(super) fn draw(&mut self, model: u32, mode: u32, actor: bool) -> Result<()> {
        self.host.request(
            self.ram,
            op::DrawModel,
            [self.frame.world, model, mode, u32::from(actor)],
        )?;
        Ok(())
    }
    fn draw_prop(&mut self, model: u32, mode: u32) -> Result<()> {
        self.advance(model)?;
        self.host
            .request(self.ram, op::ModelBounds, [model, self.frame.bounds, 0, 0])?;
        self.draw(model, mode, false)
    }
    pub(super) fn backdrop(&mut self) -> Result<()> {
        let model = self.task + 64;
        if self.kind == 6 {
            return self.draw(model, 0, false);
        }
        let at = self.task + 32;
        let scene = self.ram.read::<u32>(self.task + 40)?;
        let step = self.ram.read::<u32>(at)?;
        match step {
            0 => {
                self.host.load_group(self.ram, "gameover1.con", true)?;
                self.prop(model, 489)?;
                self.ram.write(model + 128, bytes_of(&[0f32; 4]))?;
                self.ram.write(model + 112, bytes_of(&[0f32, 0., 0., 1.]))?;
                self.host
                    .request(self.ram, op::BaseMotion, [model, self.frame.motion, 0, 0])?;
            }
            1 => self
                .ram
                .write(self.task + 4, bytes_of(&self.callback(6)?))?,
            2 if self.ram.read::<u8>(scene + FINISHED)? == 0 => return self.draw_prop(model, 0),
            2 => {}
            3 => self.host.release_group(self.ram, "gameover_riki_E.con")?,
            4 => {
                self.host.release_group(self.ram, "gameover1_E.con")?;
                self.drop_model(model)?;
                return Tasks::destroy(self.ram, self.task);
            }
            _ => return Ok(()),
        }
        self.ram.write(at, bytes_of(&(step + 1)))
    }

    fn motion(&mut self, model: u32, bank: u32, track: u32) -> Result<()> {
        self.host.request(
            self.ram,
            op::ExternalMotion,
            [model, self.frame.motion, bank, track],
        )?;
        Ok(())
    }
    pub(super) fn bird(&mut self) -> Result<()> {
        let feather = self.kind == 8;
        let scene = self.ram.read::<u32>(self.task + 32)?;
        let (at, crow) = if feather {
            (self.task + 40, self.task + 64)
        } else {
            (self.task + 36, self.task + 48)
        };
        let model = crow + 408;
        let mut step = self.ram.read::<u32>(at)?;
        match step {
            0 => {
                if self.host.request(
                    self.ram,
                    op::BeginAppearance,
                    [crow, 80, self.frame.sources, 0],
                )? != 0
                {
                    step = 1;
                }
            }
            1 | 2 => {
                if step == 1 {
                    let bank = self.ram.read(scene + 76)?;
                    if feather {
                        self.prop(model, 492)?;
                        self.host
                            .request(self.ram, op::AttachModel, [model, crow, 5, 0])?;
                        self.motion(crow, bank, 7)?;
                        bits(self.ram, crow + 80, 0, 1)?;
                        self.motion(model, bank, 0)?;
                    } else {
                        let track = self.ram.read(self.task + 40)?;
                        self.motion(crow, bank, track)?;
                        bits(self.ram, crow + 80, 0, 1)?;
                        self.ram.write(
                            crow + 112,
                            bytes_of(&self.host.files.hud.defeat.crows[track as usize]),
                        )?;
                    }
                    step = 2;
                }
                if self.ram.read::<u8>(scene + FINISHED)? != 0
                    || self.ram.read::<u32>(crow + 80)? & 4 != 0
                {
                    step = 3;
                } else if feather {
                    if self.ram.read::<u32>(scene + 88)? != 0 {
                        let p = self.ram.read::<u32>(self.task + 36)?;
                        let position = self.ram.read::<[f32; 4]>(p)?;
                        self.ram.write(crow + 112, bytes_of(&position))?;
                        self.ram.write(self.task + 36, bytes_of(&(p + 16)))?;
                    }
                    // Only the attachment is visible on the sixth bird.
                    self.advance(crow)?;
                    self.draw_prop(model, 2)?;
                } else {
                    self.advance(crow)?;
                    self.draw(crow, 2, true)?;
                }
            }
            3 => {
                if feather {
                    self.drop_model(model)?;
                }
                self.drop_model(crow)?;
                if feather {
                    for offset in [48, 44] {
                        self.host.pool.release(self.ram.read(self.task + offset)?);
                    }
                }
                return Tasks::destroy(self.ram, self.task);
            }
            _ => {}
        }
        self.ram.write(at, bytes_of(&step))
    }
}
