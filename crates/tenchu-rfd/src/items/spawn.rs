//! Hand-held items reuse the slot's previous model coordinates until
//! the shared model is loaded. The revival animation has its own mesh.
use super::{aim, attachment, lifetime, manager, world::*};
use crate::{
    actors::flags,
    host::{Memory, op},
    model::{joint_point, submit::attach},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

const KEEP: u32 = 1;
const NO_SHADOW: u32 = 0x800;
const POINTS: u32 = 740;
const RICE: [[f32; 4]; 5] = [
    [44., 44., 44., 128.],
    [46., 27., 29., 128.],
    [6., 23., 33., 128.],
    [29., 37., 17., 128.],
    [48., 46., 27., 128.],
];

#[derive(Clone, Copy, Zeroable, Pod)]
#[repr(C)]
pub(crate) struct Factory {
    pub manager: u32,
    pub definitions: u32,
    empty: u32,
    setup: u32,
    revive: u32,
    blade: u32,
    drop: u32,
    update: u32,
    draw: u32,
    key: u32,
    pub(super) caltrops: u32,
    pub(super) equipment: u32,
}

impl Factory {
    fn allocate(&self, ram: &mut Memory<'_>, callback: u32, keep: bool) -> Result<u32> {
        let item = manager::allocate(
            ram,
            self.manager,
            callback,
            callback,
            if keep { KEEP } else { 0 },
        )?;
        if item != 0 {
            ram.write(item + POST, bytes_of(&self.empty))?;
        }
        Ok(item)
    }

    pub(crate) fn drop_held(
        &self,
        ram: &mut Memory<'_>,
        rng: &mut crate::random::Random,
        item: u32,
    ) -> Result<()> {
        attachment::drop_item(ram, rng, item, self.drop)
    }

    pub(crate) fn spawn(
        &self,
        ram: &mut Memory<'_>,
        owner: u32,
        code: i16,
        mode: i32,
    ) -> Result<u32> {
        let revival = code == 10022 && mode == 0;
        let keep = revival || matches!(code, 10000 | 10002 | 10017 | 10020 | 10049..=10052);
        let item = self.allocate(ram, if revival { self.revive } else { self.setup }, keep)?;
        if item == 0 {
            return Ok(0);
        }
        let mut p = ram.read::<[f32; 4]>(item + HEAD)?;
        p[3] = 1.;
        lifetime::init_at(ram, item, p, code, u32::from(keep))?;
        let action = if owner == 0 {
            -1
        } else {
            ram.read::<i32>(owner + 808)? as i16
        };
        ram.write(item + OWNER, bytes_of(&owner))?;
        ram.write(item + OWNER_ACTION, bytes_of(&action))?;
        ram.write(item + MODE, &[mode as u8])?;
        if code == 10000 {
            ram.write(item + POINTS, &[0; 2])?;
        }
        Ok(item)
    }

    fn pinwheel(&self, ram: &mut Memory<'_>, parent: u32) -> Result<u32> {
        let blade = self.allocate(ram, self.blade, true)?;
        if blade != 0 {
            ram.write(blade + VELOCITY, bytes_of(&parent))?;
            lifetime::init_at(ram, blade, ram.read(parent + HEAD)?, 10030, 0)?;
        }
        Ok(blade)
    }

    fn place(&self, ram: &mut Memory<'_>, item: u32, owner: u32) -> Result<u32> {
        let mode = ram.read::<i8>(item + MODE)?;
        let action = match mode {
            5 | 7 => {
                ram.write(item + ROTATION, &[0; 16])?;
                let mut p = joint_point(ram, owner + 160, 9)?;
                p[3] = 1.;
                ram.write(item + HEAD, bytes_of(&p))?;
                ram.write(item + POSITION, bytes_of(&p))?;
                self.drop
            }
            3 => {
                let (eye, _) = aim::camera(ram, owner)?;
                ram.write(item + POSITION, bytes_of(&eye))?;
                ram.write(item + HEAD, bytes_of(&eye))?;
                ram.write(item + HEAD + 12, bytes_of(&1f32))?;
                attach(ram, item + MODEL, 0, 0, 0)?;
                action_slot(ram, item, self.definitions, 1)?
            }
            10 => return action_slot(ram, item, self.definitions, 1),
            _ => action_slot(ram, item, self.definitions, 0)?,
        };
        let layer = ram.read::<i32>(owner + 1348)?;
        ram.write(item + LAYER, bytes_of(&layer))?;
        Ok(action)
    }

    fn finish(&self, ram: &mut Memory<'_>, item: u32, revival: bool) -> Result<()> {
        let owner = ram.read::<u32>(item + OWNER)?;
        let code = ram.read::<i16>(item + CATEGORY)?;
        let action = if revival {
            let rotation = ram.read::<[f32; 4]>(owner + 48)?;
            ram.write(item + ROTATION, bytes_of(&rotation))?;
            ram.write(item + 48, bytes_of(&rotation))?;
            action_slot(ram, item, self.definitions, 0)?
        } else {
            self.place(ram, item, owner)?
        };
        ram.write(item + ACTION, bytes_of(&action))?;
        if code == 10013 {
            let i = manager::next_rice_color(ram, self.manager)?;
            ram.write(item + MODEL + 160, bytes_of(&RICE[i]))?;
        }
        if code == 10030 {
            self.pinwheel(ram, item)?;
        }
        if matches!(code, 10008 | 10015 | 10022 | 10030) {
            flags(ram, item + FLAGS, 0, NO_SHADOW)?;
        }
        let draw = if code == 10049 { self.key } else { self.draw };
        ram.write(item, bytes_of(&[self.update, draw]))?;
        ram.write(item + MODEL + 380, &[128, 128])?;
        ram.write(item + POST, bytes_of(&self.empty))?;
        ram.write(item + PHASE, &[0; 2])
    }
}

pub(crate) fn release(ram: &mut Memory<'_>, item: u32, definitions: u32) -> Result<()> {
    attachment::detach(ram, item, ram.read::<i16>(item + JOINT)? as u32)?;
    schedule(ram, item, action_slot(ram, item, definitions, 1)?)?;
    flags(ram, item + FLAGS, ATTACHED, 0)
}

pub(crate) fn request(
    ram: &mut Memory<'_>,
    op: u32,
    [context, item, code, mode]: [u32; 4],
) -> Result<u32> {
    let factory: Factory = ram.read(context)?;
    match op {
        op::SpawnWorld => return factory.spawn(ram, item, code as i16, mode as i32),
        op::SpawnBlade => return factory.pinwheel(ram, item),
        op::FinishWorld => factory.finish(ram, item, code != 0)?,
        op::ReleaseHeld => release(ram, item, factory.definitions)?,
        _ => unreachable!(),
    }
    Ok(0)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    #[test]
    fn revival_depends_on_the_full_mode_before_truncation() -> Result<()> {
        let mut bytes = [0u8; 4096];
        let mut ram = Memory(&mut bytes);
        let factory = Factory {
            manager: 64,
            setup: 12,
            revive: 14,
            ..Factory::zeroed()
        };
        let slot = 256u32;
        ram.write(64 + 40, bytes_of(&slot))?;
        ram.write(slot + HEAD, bytes_of(&[3f32, 5., 7., 9.]))?;
        assert_eq!(factory.spawn(&mut ram, 0, 10022, 256)?, slot);
        assert_eq!(ram.read::<u32>(slot)?, 12);
        assert_eq!(ram.read::<u8>(slot + MODE)?, 0);
        assert_eq!(ram.read::<[f32; 4]>(slot + POSITION)?, [3., 5., 7., 1.]);
        manager::release(&mut ram, 64, slot)?;
        assert_eq!(factory.spawn(&mut ram, 0, 10022, 0)?, slot);
        assert_eq!(ram.read::<u32>(slot)?, 14);
        assert_eq!(ram.read::<u32>(slot + FLAGS)?, KEEP);
        Ok(())
    }
}
