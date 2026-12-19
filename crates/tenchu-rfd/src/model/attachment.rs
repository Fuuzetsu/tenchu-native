//! Weapons can reuse the existing model task. Empty and paired
//! attachments instead leave their old tasks alive for two updates.
use crate::{
    host::{Memory, op},
    pool::Pool,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

const PHASE: u32 = 160;
const ID: u32 = 164;
const ROTATION: u32 = 168 + 128;
const OWNER: u32 = 576;
const TRAIL: u32 = 584;
const SECONDARY: u32 = 592;
const SHORT: u32 = 660;
const BLOOD: u32 = 1180;
const FULL: u32 = 2064;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Bindings {
    local: [u32; 3],
    remote: [u32; 3],
    retire: u32,
    shutdown: u32,
    client: u32,
}

struct Weapons<'a, 'm> {
    ram: &'a mut Memory<'m>,
    tasks: &'a mut Tasks,
    pool: &'a mut Pool,
    bindings: Bindings,
}

fn mark(ram: &mut Memory<'_>, item: u32, retire: u32) -> Result<()> {
    ram.write(item, bytes_of(&[retire, 0]))?;
    ram.write(item + PHASE, bytes_of(&0u16))
}

fn mark_secondary(ram: &mut Memory<'_>, item: u32, retire: u32) -> Result<()> {
    let child = ram.read::<u32>(item + SECONDARY)?;
    if child != 0 {
        mark(ram, child, retire)?;
    }
    Ok(())
}

fn reset(ram: &mut Memory<'_>, item: u32, id: u16, mode: u16) -> Result<()> {
    ram.write(item + ID, bytes_of(&[id, 0]))?;
    ram.write(item + TRAIL, bytes_of(&[0, mode, 0, 0, 0, 0]))?;
    ram.write(item + ROTATION, &[0; 16])
}

impl Weapons<'_, '_> {
    fn pair(&mut self, item: u32, id: u16, mode: u16, owner: [u32; 2]) -> Result<u32> {
        let child = self.create(id, mode, owner)?;
        self.ram.write(item + SECONDARY, bytes_of(&child))?;
        Ok(child)
    }

    fn create(&mut self, id: u16, mode: u16, owner: [u32; 2]) -> Result<u32> {
        let small = matches!(id, 0 | 3 | 14 | 24);
        let item = self.tasks.schedule(
            self.ram,
            self.pool,
            Spec {
                callback: self.bindings.local[0],
                priority: 0x2454,
                size: if small { SHORT } else { FULL },
                label: *b"Weap",
                alternate: 0,
                group: 2,
            },
        )?;
        self.ram.write(item + PHASE, &[0; 4])?;
        self.ram.write(item + OWNER, bytes_of(&owner))?;
        reset(self.ram, item, id, mode)?;
        self.ram.write(self.bindings.shutdown, &[0; 4])?;
        if !small {
            self.ram
                .write(item + BLOOD, &[0; (FULL - BLOOD) as usize])?;
        }
        self.configure(item, id, mode, owner, false)?;
        let kind = match id {
            14 | 24 => 1,
            0 | 3 => 2,
            _ => 0,
        };
        let table = if self.bindings.client != 0 {
            self.bindings.remote
        } else {
            self.bindings.local
        };
        self.ram.write(item, bytes_of(&table[kind]))?;
        Ok(item)
    }

    fn configure(
        &mut self,
        item: u32,
        id: u16,
        mode: u16,
        owner: [u32; 2],
        reuse: bool,
    ) -> Result<()> {
        use std::f32::consts::PI;
        match id {
            24 => {
                self.ram.write(item + TRAIL + 2, bytes_of(&9u16))?;
                self.pair(item, 18, 5, owner)?;
            }
            18 => self.ram.write(item + TRAIL + 2, bytes_of(&4u16))?,
            6 | 7 | 19 | 20 | 28 if mode == 5 => {
                self.pair(item, id, 7, owner)?;
            }
            19 => self.ram.write(item + ROTATION + 4, bytes_of(&PI))?,
            // A reused off-hand blade rotates about Z instead of X and Y.
            6 | 7 | 20 | 28 if reuse => self.ram.write(item + ROTATION + 8, bytes_of(&PI))?,
            6 | 7 | 20 | 28 => self.ram.write(item + ROTATION, bytes_of(&[PI, PI]))?,
            14 => {
                let child = self.pair(item, 15, 7, owner)?;
                self.ram.write(child + ROTATION, bytes_of(&[PI, PI]))?;
            }
            34 => {
                self.pair(item, 35, 7, owner)?;
            }
            _ => {}
        }
        Ok(())
    }

    fn replace(&mut self, item: u32, id: u16, mode: u16) -> Result<u32> {
        let owner = self.ram.read(item + OWNER)?;
        let old = self.ram.read::<u16>(item + ID)?;
        self.ram.write(item + 4, &[0; 4])?;
        if !matches!(old, 0 | 3) {
            mark_secondary(self.ram, item, self.bindings.retire)?;
        }
        if matches!(old, 0 | 3 | 14 | 24 | 34) {
            mark(self.ram, item, self.bindings.retire)?;
            return self.create(id, mode, owner);
        }
        self.ram.write(item + PHASE, bytes_of(&100u16))?;
        reset(self.ram, item, id, mode)?;
        if matches!(id, 0 | 3 | 14 | 24 | 34) {
            mark(self.ram, item, self.bindings.retire)?;
            return self.create(id, mode, owner);
        }
        self.configure(item, id, mode, owner, true)?;
        Ok(item)
    }
}

impl<S> crate::host::Host<S> {
    pub(crate) fn equip_attachment(
        &mut self,
        ram: &mut Memory<'_>,
        a: u32,
        owner: u32,
        weapon: u32,
    ) -> Result<()> {
        let profile = ram.read::<u32>(a + 816)?;
        let id = ram.read::<u16>(profile + 4)?;
        let attachment = request(
            ram,
            &mut self.tasks,
            &mut self.pool,
            op::CreateAttachment,
            [owner, weapon, id.into(), 5],
        )?;
        ram.write(a + 876, bytes_of(&attachment))?;
        crate::actors::visibility(ram, a + 160, false, false)
    }
}

pub(crate) fn request(
    ram: &mut Memory<'_>,
    tasks: &mut Tasks,
    pool: &mut Pool,
    service: u32,
    [item, context, id, mode]: [u32; 4],
) -> Result<u32> {
    match service {
        op::RetireAttachment => match ram.read::<u16>(item + PHASE)? {
            0 => ram.write(item + PHASE, bytes_of(&1u16))?,
            1 => return Ok(1),
            _ => {}
        },
        op::FreeAttachment => {
            mark_secondary(ram, item, context)?;
            mark(ram, item, context)?;
        }
        op::CreateAttachment | op::ReplaceAttachment => {
            let bindings = ram.read(context)?;
            let mut weapons = Weapons {
                ram,
                tasks,
                pool,
                bindings,
            };
            return if service == op::CreateAttachment {
                let owner = weapons.ram.read(item)?;
                weapons.create(id as u16, mode as u16, owner)
            } else {
                weapons.replace(item, id as u16, mode as u16)
            };
        }
        _ => unreachable!(),
    }
    Ok(0)
}
