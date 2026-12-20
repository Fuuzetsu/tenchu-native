//! Operands use the low 24 bits as a length or split them into
//! an 8-bit joint/slot index and a 16-bit resource ID.
use super::*;
use tenchu_assets::darkness::events::Placement;

impl<S: ReadAt> Performer<'_, '_, S> {
    fn take<T: Pod>(&mut self) -> Result<T> {
        let value = self.ram.read(self.t.script)?;
        self.t.script += size_of::<T>() as u32;
        Ok(value)
    }

    fn motion(&mut self, opcode: u32, bytes: u32) -> Result<u32> {
        self.ram.write(self.model + 80, bytes_of(&(opcode & 1)))?;
        let mut pos = self.take::<[f32; 3]>()?;
        let origin: [f32; 3] = self.ram.read(self.bindings.origin)?;
        let camera: [f32; 3] = self.ram.read(self.bindings.camera)?;
        for i in 0..3 {
            pos[i] += origin[i] + camera[i];
        }
        self.ram.write(self.model + 112, bytes_of(&pos))?;
        self.ram.write(self.model + 128, &[0; 12])?;
        let source = self.t.script;
        self.t.script += bytes & !3;
        self.t.flags |= READY | VISIBLE;
        Ok(self.call(4, source))
    }

    fn item(&mut self, index: u32, id: u16, placed: bool) -> Result<()> {
        let b = self.bindings;
        let prop = self
            .host
            .files
            .events
            .props(b.stage as usize, b.layout as usize)
            .get(usize::from(id))
            .ok_or("Invalid RFD actor prop")?;
        let callback = if placed {
            b.placed
        } else {
            match prop.placement {
                Placement::None => 0,
                Placement::Equipped => b.equipped,
                Placement::Attached => b.attached,
                Placement::Layered => b.layered,
                Placement::Actor => b.placed,
            }
        };
        let task = self.host.tasks.schedule(
            self.ram,
            &mut self.host.pool,
            Spec {
                callback,
                priority: if placed { 9390 } else { 9400 },
                size: 480,
                label: *b"EvtO",
                alternate: 0,
                group: if placed { 17 } else { 2 },
            },
        )?;
        self.ram.write(task + 32, &[0; 2])?;
        let joint = if placed { 99 } else { index };
        self.ram.write(task + 36, bytes_of(&[joint, prop.file]))?;
        self.ram
            .write(task + 48, bytes_of(&[prop.effect, self.actor]))?;
        if placed {
            self.ram.write(task + 44, bytes_of(&index))?;
            let mut xyz = self.take::<[f32; 4]>()?;
            *self
                .t
                .props
                .get_mut(index as usize)
                .ok_or("Invalid RFD actor prop slot")? = 0;
            let camera: [f32; 3] = self.ram.read(b.camera)?;
            for i in 0..3 {
                xyz[i] += camera[i];
            }
            self.ram.write(task + 56, bytes_of(&xyz))?;
        } else {
            self.ram.write(task + 34, &[0; 2])?;
            self.t.items[usize::from(self.t.items[0] != 0)] = task;
        }
        Ok(())
    }

    fn light(&mut self, id: u16) -> Result<()> {
        self.t.light = self.host.tasks.schedule(
            self.ram,
            &mut self.host.pool,
            Spec {
                callback: self.bindings.light,
                priority: 9400,
                size: 80,
                label: *b"BLHT",
                alternate: 0,
                group: 2,
            },
        )?;
        let [x, y, z, r, g, b, radius] = self.take::<[f32; 7]>()?;
        self.ram.write(self.t.light + 34, &[0; 2])?;
        self.ram.write(
            self.t.light + 36,
            bytes_of(&[u32::from(id >> 8), u32::from(id & 255), self.actor]),
        )?;
        self.ram
            .write(self.t.light + 48, bytes_of(&[x, y, z, 1., r, g, b, radius]))
    }

    fn place(&mut self, mode: u32) -> Result<()> {
        self.channel(1, 2, 0)?;
        for hand in 2..=3 {
            self.channel(hand, 0, 1)?;
        }
        submit::lights(self.ram, self.model, [0, 0, 1, 0, 0])?;
        if self.t.group == 1 {
            self.show_gear(true)?;
        }
        let placement = self.take::<[f32; 4]>()?;
        if mode == 3 {
            self.t.flags |= RESUME;
            self.ram
                .write(self.model + 112, bytes_of(&self.t.position))?;
            self.ram
                .write(self.model + 128, bytes_of(&self.t.rotation))?;
            let height = self.host.request(
                self.ram,
                op::EventFloor,
                [self.actor, self.actor + 1960, self.bindings.hit, 0],
            )?;
            self.ram.write(self.model + 116, bytes_of(&height))?;
        } else {
            let [x, y, z, yaw] = placement;
            let mut xyz = [x, y, z];
            self.ram
                .write(self.model + 132, bytes_of(&crate::math::wrap(yaw)))?;
            if mode == 0 || mode == 2 {
                self.t.flags |= RESUME;
                if mode == 2 {
                    self.t.flags |= STANDING;
                }
                let origin: [f32; 3] = self.ram.read(self.bindings.origin)?;
                for i in 0..3 {
                    xyz[i] += origin[i];
                }
                self.ram.write(self.model + 380, &[1])?;
            } else {
                self.t.flags &= !RESUME;
            }
            self.ram.write(self.model + 112, bytes_of(&xyz))?;
        }
        let callbacks = if self.mission & END_MISSION == 0 {
            [self.bindings.resume; 2]
        } else if mode == 0 {
            self.t.normal
        } else {
            [self.bindings.wait; 2]
        };
        self.ram.write(self.actor, bytes_of(&callbacks))
    }

    fn equip(&mut self, id: u32) -> Result<()> {
        let model = match id {
            32 => 17,
            33 => 18,
            35 => 4,
            38 => 6,
            _ => return Ok(()),
        };
        let bag = self.actor + 1840;
        let code = 10000 + id;
        self.ram.write(bag + 16, bytes_of(&code))?;
        self.host
            .request(self.ram, op::DiscardItem, [bag, code, 0, 0])?;
        let current = self.ram.read(self.actor + 876)?;
        let replacement = self.host.request(
            self.ram,
            op::ReplaceAttachment,
            [current, self.bindings.weapons, model, 5],
        )?;
        self.ram.write(self.actor + 876, bytes_of(&replacement))
    }

    pub(super) fn commands(&mut self) -> Result<u32> {
        loop {
            let code = self.take::<u32>()?;
            let opcode = code >> 24;
            let operand = code & 0xffffff;
            let index = operand >> 16;
            let id = code as u16;
            match opcode {
                0x98 => {
                    self.t.next = id.into();
                    break;
                }
                // A relative delay leaves the wake-up frame unchanged.
                0x99 => {
                    self.t.delay = id as i16;
                    break;
                }
                0x30 | 0x34 => self.voice(id),
                0x10 | 0x11 => return self.motion(opcode, operand),
                0x12 => self.t.flags &= !VISIBLE,
                0x13 => {
                    self.t.flags |= FREEZE;
                    return Ok(ANIMATE);
                }
                0x14 => self.t.flags &= !FREEZE,
                0x21..=0x24 => {
                    self.channel(opcode - 0x21, operand, if opcode >= 0x23 { 10 } else { 0 })?
                }
                0x17 | 0x45 => self.item(index, id, opcode == 0x45)?,
                0x18 | 0x19 => {
                    for item in self.t.items {
                        if item != 0 {
                            self.ram.write(
                                item + 34,
                                bytes_of(&if opcode == 0x19 { 1u16 } else { 2 }),
                            )?;
                        }
                    }
                    if opcode == 0x18 {
                        self.t.items = [0; 2];
                    }
                }
                0x40 => self.place(operand)?,
                0x46 | 0x47 => {
                    *self
                        .t
                        .props
                        .get_mut(usize::from(id))
                        .ok_or("Invalid RFD actor prop state")? = if opcode == 0x46 { 1 } else { 2 }
                }
                0x50 | 0x51 => {
                    self.t.equipment = (self.t.equipment & !1) | u16::from(opcode == 0x50);
                    self.show_gear(opcode == 0x50)?;
                }
                0x5d => self.ram.write(self.actor + 1846, bytes_of(&id))?,
                0x5b if self.t.group == 1 => self.equip(operand)?,
                0x15 | 0x16 | 0x78 => {
                    let [x, y, z] = if opcode == 0x15 {
                        [0.; 3]
                    } else {
                        self.take()?
                    };
                    let actor = if opcode == 0x16 { 0 } else { self.actor };
                    if crate::effects::story::trigger(
                        self.host,
                        self.ram,
                        actor,
                        self.bindings.stage,
                        code,
                        [x, y, z, 1.],
                    )? {
                        self.bindings.offset = [x, y, z, 1.];
                        return Ok(self.call(10, 0));
                    }
                }
                0x54 => {
                    let [a, b, c, d] = self.take::<[u16; 4]>()?;
                    submit::lights(self.ram, self.model, [a, b, c, d, id])?;
                }
                0x56 => self.ram.write(self.model + 382, bytes_of(&id))?,
                0x5c => {
                    self.t.flags = (self.t.flags | 0x200) & !0x400;
                    self.t.key = 0;
                    self.t.count = self.ram.read(self.t.script)?;
                    self.t.path = self.t.script + 4;
                    self.t.script += operand & !3;
                }
                0x5e if operand < 4 => self.ram.write(self.model + 380, &[0x80 | operand as u8])?,
                0x62 => self.ram.write(self.model + 222, bytes_of(&id))?,
                0x61 => match id {
                    0 => bits(self.ram, self.model + 76, 0x18000, 0)?,
                    1 | 2 => bits(self.ram, self.model + 76, 0, u32::from(id) << 15)?,
                    _ => {}
                },
                0x68 | 0x69 => {
                    self.t.equipment = (self.t.equipment & !2) | if opcode == 0x68 { 2 } else { 0 };
                    bits(
                        self.ram,
                        self.model + 212,
                        0x1000,
                        if opcode == 0x68 { 0x1000 } else { 0 },
                    )?;
                }
                0x6a => self.t.flags &= !NO_SHADOW,
                0x6b => self.t.flags |= NO_SHADOW,
                0x75 => self.light(id)?,
                0x76 | 0x77 if self.t.light != 0 => self.ram.write(
                    self.t.light + 34,
                    bytes_of(&if opcode == 0x76 { 1u16 } else { 2 }),
                )?,
                0x79..=0x7c => self.dialogue(opcode, operand)?,
                _ => {}
            }
        }
        Ok(0)
    }
}
