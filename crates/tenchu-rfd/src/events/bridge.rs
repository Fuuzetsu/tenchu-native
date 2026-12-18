use super::{Context, Director, door, loader::Action, triggers};
use crate::host::{Memory, op};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{
    Result,
    darkness::events::{Door, Events},
};

#[derive(Copy, Clone, Pod, Zeroable)]
#[repr(C)]
struct Transfer {
    offset: u32,
    bytes: u32,
    count: u32,
    captions: u32,
    path: [u8; 64],
}

impl Transfer {
    fn set_path(&mut self, path: &str) -> Result<()> {
        if path.len() >= self.path.len() {
            return Err("Oversize RFD cutscene path".into());
        }
        self.path[..path.len()].copy_from_slice(path.as_bytes());
        Ok(())
    }
}

impl Director {
    pub(crate) fn request(
        &mut self,
        tables: &Events,
        ram: &mut Memory<'_>,
        op: u32,
        [a, b, c, d]: [u32; 4],
    ) -> Result<u32> {
        match op {
            op::EventStart => Ok(u32::from(self.start(
                tables,
                a as usize,
                b as usize,
                c as u8,
                [d as u16, (d >> 16) as u16],
            )?)),
            op::EventLoad => {
                let mut transfer = Transfer::zeroed();
                let action = self.load(tables, b as usize, c & 1 != 0, c & 2 != 0, c & 4 != 0)?;
                let status = match action {
                    Action::Wait => return Ok(0),
                    Action::Prepare {
                        capacity,
                        count,
                        bytes,
                    } => {
                        transfer.offset = capacity;
                        transfer.count = count.into();
                        transfer.bytes = bytes;
                        1
                    }
                    Action::Captions {
                        path,
                        offset,
                        bytes,
                    } => {
                        transfer.set_path(&path)?;
                        transfer.offset = offset;
                        transfer.bytes = bytes;
                        2
                    }
                    Action::Scene {
                        path,
                        bytes,
                        captions,
                    } => {
                        transfer.set_path(&path)?;
                        transfer.bytes = bytes;
                        transfer.captions = u32::from(captions);
                        3
                    }
                    Action::Loaded { cancel } => return Ok(if cancel { 5 } else { 4 }),
                };
                ram.write(a, bytes_of(&transfer))?;
                Ok(status)
            }
            op::EventTrigger => {
                let mut context: Context = ram.read(a)?;
                let trigger = context.trigger(&tables.triggers);
                ram.write(a, bytes_of(&context))?;
                Ok(trigger as u32)
            }
            op::EventResolve => {
                let mut requests: u16 = ram.read(c)?;
                let action = self.resolve(tables, a, b, &mut requests)?;
                ram.write(c, bytes_of(&requests))?;
                Ok(action as u32)
            }
            op::BonusRoom => {
                Ok(super::bonus::area(a as u16, b as u16, c as i8, ram.read(d)?) as u32)
            }
            op::EventGate => Ok(u32::from(triggers::gate(a as u16, b as i32))),
            op::DoorApproach | op::DoorInside => {
                let [axis, max_x, min_z, min_x, max_z, margin] = ram.read::<[u32; 6]>(a)?;
                let zone = Door {
                    axis,
                    max_x: f32::from_bits(max_x),
                    min_z: f32::from_bits(min_z),
                    min_x: f32::from_bits(min_x),
                    max_z: f32::from_bits(max_z),
                    margin: f32::from_bits(margin),
                };
                let p = ram.read(b)?;
                Ok(u32::from(if op == op::DoorApproach {
                    door::approach(zone, p, ram.read(c)?, d != 0)
                } else {
                    door::inside(zone, p, d != 0)
                }))
            }
            _ => unreachable!(),
        }
    }
}
