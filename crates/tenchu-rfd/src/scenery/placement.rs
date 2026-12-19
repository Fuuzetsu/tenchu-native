use super::*;

impl<S: ReadAt> Props<'_, '_, S> {
    pub(super) fn task(
        &mut self,
        label: [u8; 4],
        size: u32,
        callback: u32,
        alternate: u32,
        group: u8,
    ) -> Result<u32> {
        self.host.tasks.schedule(
            self.ram,
            &mut self.host.pool,
            Spec {
                callback,
                alternate,
                priority: 7000,
                size,
                label,
                group,
            },
        )
    }
    pub(super) fn file(&self, file: u32) -> Result<u32> {
        if file >= 543 {
            return Err(format!("Invalid RFD scenery file {file}"));
        }
        self.ram.read(self.s.files + 4 * file)
    }
    fn load_path(&mut self, id: u32, path: u32) -> Result<()> {
        self.host
            .request(self.ram, op::InitFileProp, [id, self.s.device, path, 1])?;
        Ok(())
    }
    pub(super) fn load(&mut self, id: u32, file: u32) -> Result<()> {
        self.load_path(id, self.file(file)?)
    }
    fn fixed(&mut self, label: [u8; 4], m: Model, path: u32) -> Result<()> {
        let t = self.task(label, 460, self.s.update, self.s.update, 17)?;
        self.phase(t + 32, 0)?;
        if label == *b"MITM" || label == *b"LOCK" {
            self.ram.write(t + 44, bytes_of(&m.mask))?;
        }
        let id = t + PROP;
        self.load_path(id, path)?;
        let values = if label == *b"DOOR" { 3 } else { 4 };
        self.ram
            .write(id + POSITION, bytemuck::cast_slice(&m.at[..values]))
    }
    fn row(&mut self, label: [u8; 4], models: impl IntoIterator<Item = Model>) -> Result<()> {
        for m in models {
            self.fixed(label, m, self.file(m.file)?)?;
        }
        Ok(())
    }
    fn gate(&mut self, kind: u32) -> Result<()> {
        let f = self.s;
        if kind == GATE && f.layout != 1 {
            return Ok(());
        }
        let props = &self.host.files.regions.scenery;
        let (a, b, files, positions) = if kind == GATE {
            (*b"JDOO", *b"JKEY", 333, [props.gates[0], props.gates[1]])
        } else {
            (*b"MDOO", *b"MDOO", 483, props.prison)
        };
        // Both constructors assign the second alternate to the first task.
        for (i, pos) in positions.into_iter().enumerate() {
            let t = if i == 0 {
                self.task(a, 460, f.update, f.alternate, 17)?
            } else {
                self.task(b, 460, f.alternate, 0, 2)?
            };
            self.ram.write(t + 32, &[0; 4])?;
            self.load(t + PROP, files + i as u32)?;
            self.ram.write(t + PROP + POSITION, bytes_of(&pos))?;
            self.ram.write(t + PROP + ROTATION_Y, &[0; 4])?;
        }
        Ok(())
    }
    pub(super) fn place(&mut self, kind: u32, input: u32, arg: u32) -> Result<()> {
        let props = &self.host.files.regions.scenery;
        let f = self.s;
        match kind {
            PORT => self.row(*b"DOOR", props.port)?,
            CASTLE => {
                let [a, b] = props.castle;
                self.row(*b"FDR0", [a])?;
                self.row(*b"FDR1", [b])?;
            }
            ORNAMENT => self.row(*b"POBJ", props.ornaments)?,
            SCREEN_SET => self.row(*b"MITM", props.screens)?,
            SCREEN_FILE => {
                let m = Model {
                    at: self.ram.read(input + 4)?,
                    mask: self.ram.read(input + 20)?,
                    ..Default::default()
                };
                self.fixed(*b"MITM", m, arg)?;
            }
            LOCK => self.row(
                *b"LOCK",
                [Model {
                    mask: 0x200,
                    ..props.lock
                }],
            )?,
            GRASS => self.row(*b"GRAS", props.grass)?,
            FENCE => {
                let fences = props.fences;
                let t = self.task(*b"FENS", 1264, f.update, f.update, 17)?;
                for (i, m) in fences.into_iter().enumerate() {
                    let id = t + GROUP + SIZE * i as u32;
                    self.load(id, m.file)?;
                    self.ram.write(id + POSITION, bytes_of(&m.at))?;
                }
                self.phase(t + 32, 0)?;
                self.phase(t + 38, 3)?;
            }
            BOSS_DOOR => match self.ram.read::<u16>(input + 4)? {
                0 => self
                    .host
                    .collision
                    .set_group_disabled(self.ram, input, true)?,
                1 => self.row(
                    *b"BDOR",
                    [Model {
                        file: 432,
                        at: [1500., -1300., -2450., 1.],
                        mask: 0,
                    }],
                )?,
                _ => {}
            },
            GATE | PRISON => self.gate(kind)?,
            SHUTTER => {
                let Some(&door) = props.shutters.get(arg as usize) else {
                    return self
                        .host
                        .collision
                        .set_group_disabled(self.ram, input, true);
                };
                let t = self.task(*b"EvDr", 600, f.update, f.alternate, 16)?;
                self.ram.write(t + GEOMETRY, bytes_of(&input))?;
                self.ram.write(t + AREA, &[door.area, 3])?;
                self.ram.write(t + 160, bytes_of(&[0u16, arg as u16 + 1]))?;
                self.load(t + MECHANISM, door.model.file)?;
                self.ram
                    .write(t + MECHANISM + POSITION, bytes_of(&door.model.at))?;
            }
            STONE => {
                let slot = self.ram.read::<u16>(input + 4)?;
                for pos in props.stone {
                    let t = self.task(*b"MDOO", 600, f.update, f.update, 16)?;
                    self.ram.write(t + 160, bytes_of(&[0u16, 0, 0, slot]))?;
                    self.ram.write(t + GEOMETRY, bytes_of(&input))?;
                    self.load(t + MECHANISM, 466)?;
                    self.ram.write(t + MECHANISM + POSITION, bytes_of(&pos))?;
                    self.ram.write(t + MECHANISM + ROTATION_Y, &[0; 4])?;
                }
            }
            _ => unreachable!(),
        }
        Ok(())
    }
}
