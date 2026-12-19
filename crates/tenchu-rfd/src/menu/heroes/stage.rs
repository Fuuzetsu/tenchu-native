use super::*;

pub(super) const ORIGIN: [f32; 4] = [0., 0., 0., 1.];

impl<S: ReadAt> Tick<'_, '_, S> {
    pub(super) fn edit(&mut self, id: u32, f: impl FnOnce(&mut Model)) -> Result<()> {
        let mut m: Model = self.ram.read(id)?;
        f(&mut m);
        self.ram.write(id, bytes_of(&m))
    }

    fn prop(&mut self, id: u32, file: u32, mode: u32) -> Result<()> {
        let path = self.ram.read(self.input.files + file * 4)?;
        self.host.request(
            self.ram,
            op::InitFileProp,
            [id, self.input.device, path, mode],
        )?;
        Ok(())
    }

    pub(super) fn release(&mut self, id: u32, phase: &mut u16) -> Result<bool> {
        if *phase == 1000 {
            *phase = 1001;
            return Ok(true);
        }
        self.host
            .request(self.ram, op::DropAppearance, [id, self.input.cloth, 0, 0])?;
        Ok(false)
    }

    pub(super) fn draw(&mut self, id: u32, mode: u32, actor: bool) -> Result<()> {
        self.host.request(
            self.ram,
            op::DrawModel,
            [self.input.world, id, mode, actor.into()],
        )?;
        Ok(())
    }

    pub(super) fn play(&mut self, id: u32, operation: u32, track: u32) -> Result<bool> {
        let bank = if matches!(operation, op::ExternalMotion | op::BlendExternal) {
            self.menu.motion
        } else {
            0
        };
        Ok(self
            .host
            .request(self.ram, operation, [id, self.input.motion, bank, track])?
            & 1
            != 0)
    }

    pub(super) fn set(
        &mut self,
        task: u32,
        phase: &mut u16,
        i: usize,
        redraw: bool,
    ) -> Result<bool> {
        let id = task + self.input.offsets[0];
        if redraw {
            self.draw(id, 0, false)?;
            return Ok(true);
        }
        let wide = self.menu.layout != 0;
        match *phase {
            0 => {
                self.prop(id, 493 + i as u32, 1)?;
                self.edit(id, |m| {
                    m.rotation = ORIGIN;
                    m.position = ORIGIN;
                    if wide && i < 4 {
                        m.position[0] = if i.is_multiple_of(2) { -60. } else { 60. };
                    }
                    m.ambient_index = 1;
                    m.nearest = [0, 0, 0, 1];
                })?;
                self.play(id, op::BaseMotion, 0)?;
                *phase = 1;
                return Ok(true);
            }
            1 => {
                self.ram.write(task + 4, bytes_of(&self.input.redraw))?;
                *phase = 2;
                return Ok(true);
            }
            2 | 3 => {
                if *phase == 2 {
                    self.edit(id, |m| {
                        m.light_scale[..3].fill(16.);
                        if !matches!(i, 2 | 3) {
                            m.light_scale[0] = 128.;
                        }
                    })?;
                    *phase = 3;
                }
                if self.menu.signals & SELECT != 0 {
                    *phase = 4;
                }
            }
            4 | 100 => {
                if *phase == 4 {
                    self.edit(id, |m| m.light_scale[..3].fill(128.))?;
                    *phase = 100;
                }
                if self.menu.closing {
                    *phase = 1000;
                } else {
                    if wide {
                        let dir = task + 32;
                        self.ram
                            .write(dir, bytes_of(&[-0.14835298f32, 3.1241393, 0., 1.]))?;
                        self.host.request(
                            self.ram,
                            op::Flare,
                            [self.input.effects, 0, 1f32.to_bits(), dir],
                        )?;
                    }
                    self.light(id, usize::from(!(2..=4).contains(&i)))?;
                }
            }
            _ => return self.release(id, phase),
        }
        self.play(id, op::AdvanceModel, 0)?;
        self.host
            .request(self.ram, op::ModelBounds, [id, self.input.bounds, 0, 0])?;
        if self.menu.visible & (1 << (i + 4)) != 0 {
            self.edit(id, |m| m.origin = m.position)?;
            self.draw(id, 2, false)?;
        }
        Ok(true)
    }

    pub(super) fn light(&mut self, id: u32, index: usize) -> Result<()> {
        let lights = self.menu.lights[index];
        self.edit(id, |m| {
            m.nearest.copy_from_slice(&lights[..4]);
            m.ambient_index = lights[4];
        })
    }

    pub(super) fn weapon(
        &mut self,
        task: u32,
        phase: &mut u16,
        hero: usize,
        parent: u32,
        joint: u32,
    ) -> Result<bool> {
        let id = task + self.input.offsets[2];
        if *phase >= 1000 {
            return self.release(id, phase);
        }
        if self.menu.closing {
            *phase = 1000;
            return Ok(true);
        }
        if *phase == 0 {
            self.prop(id, if hero == 0 { 71 } else { 73 }, 0)?;
            self.edit(id, |m| m.rotation = [0.; 4])?;
            self.play(id, op::BaseMotion, 0)?;
            self.edit(id, |m| {
                m.position = ORIGIN;
                m.nearest = [0, 0, 2, 3];
                m.detail = [128; 2];
            })?;
            self.host
                .request(self.ram, op::AttachModel, [id, parent, joint, 0])?;
            *phase = 2;
            return Ok(true);
        }
        let actor: Model = self.ram.read(parent)?;
        self.edit(id, |m| {
            m.nearest = actor.nearest;
            m.ambient_index = actor.ambient_index;
        })?;
        if self.menu.armed[hero] {
            self.play(id, op::AdvanceModel, 0)?;
            let model: Model = self.ram.read(id)?;
            self.ram
                .write(self.input.projection, bytes_of(&model.transform))?;
            self.edit(id, |m| m.origin = m.position)?;
            self.draw(id, 0x1002, false)?;
        }
        Ok(true)
    }
}
