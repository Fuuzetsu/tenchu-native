//! A change drains the streaming queue once. Each entry can then replace
//! a different mesh and publish one or more draw slots.
use super::{Areas, EMPTY, loader::Load};
use crate::{
    files::Files,
    host::{Memory, op},
    math::wrap,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{ReadAt, Result, darkness::areas::Geometry};

const FADE: u32 = 0x1000;
const BUSY: u32 = 0x2000;
const REPLACE: u32 = 0x8000;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) enum Change {
    #[default]
    Drain,
    Start(usize),
    Loading(usize),
}

impl Areas {
    pub(crate) fn change(
        &mut self,
        ram: &mut Memory<'_>,
        list: &[Geometry],
        state: u32,
        result: u32,
    ) -> Result<u32> {
        let [flags, loaded]: [u32; 2] = ram.read(state)?;
        let mut mission = ram.read::<u32>(flags)?;
        if mission & BUSY == 0 {
            mission |= BUSY;
            ram.write(flags, bytes_of(&mission))?;
            self.change = Change::Drain;
        }
        if matches!(self.change, Change::Drain) {
            match result {
                0 => return Ok(2),
                1 => return Ok(0),
                _ => {}
            }
            ram.write(loaded, &[EMPTY; 8])?;
            self.change = Change::Start(0);
        }
        if let Change::Start(i) = self.change {
            self.load = Some(Load::new(*list.get(i).ok_or("Empty RFD area replacement")?));
            self.change = Change::Loading(i);
            return Ok(3);
        }
        if let Change::Loading(i) = self.change {
            match result {
                0 => return Ok(4),
                1 => return Ok(0),
                _ => {}
            }
            if i + 1 >= list.len() {
                ram.write(flags, bytes_of(&((mission & !BUSY) | FADE)))?;
                return Ok(1);
            }
            self.change = Change::Start(i + 1);
        }
        Ok(0)
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Target {
    camera: u32,
    stage: u32,
    yaw: u32,
    previous: u32,
    lighting: u32,
    position: u32,
    events: u32,
    mission: u32,
    pal: u32,
}

fn landing(flags: u16) -> usize {
    match flags {
        0x10 => 1,
        0x20 => 0,
        0x40 => 2,
        0x80 => 3,
        0x200 => 4,
        0x400 => 5,
        0x800 => 6,
        _ => 7,
    }
}

pub(crate) fn request(
    files: &Files<impl ReadAt>,
    ram: &mut Memory<'_>,
    operation: u32,
    [a, b, c, d]: [u32; 4],
) -> Result<u32> {
    match operation {
        op::EndTransition => {
            ram.write(a, bytes_of(&(ram.read::<u32>(a)? & !0x1800000)))?;
            if d == 0 {
                return Ok(0);
            }
            ram.write(b, bytes_of(&(ram.read::<u32>(b)? & !(FADE | REPLACE))))?;
            ram.write(c, bytes_of(&(ram.read::<u32>(c)? & !1)))?;
            Ok(1)
        }
        op::Relocate => {
            let target: Target = ram.read(c)?;
            let index = if a == 0 {
                landing(ram.read(target.events)?)
            } else {
                b as usize
            };
            let mut position = *files
                .areas(a)?
                .maps
                .arrivals
                .get(index)
                .ok_or("Invalid RFD arrival")?;
            let heading = wrap(position[3]);
            position[3] = 1.;
            ram.write(target.camera, bytes_of(&48u32))?;
            ram.write(target.stage, bytes_of(&position))?;
            ram.write(target.yaw, bytes_of(&heading))?;
            for address in [target.previous, target.lighting, target.position] {
                ram.write(address, bytes_of(&position))?;
            }
            ram.write(target.events, bytes_of(&0u16))?;
            if a == 0 {
                ram.write(
                    target.mission,
                    bytes_of(&(ram.read::<u32>(target.mission)? | FADE)),
                )?;
            }
            let fade = if a == 9 {
                0
            } else if target.pal != 0 {
                25
            } else {
                30
            };
            Ok(fade | if a == 0 { 0 } else { 0x100 })
        }
        _ => unreachable!(),
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn two_mesh_switch_keeps_old_bindings_until_drained_and_fades_after_both() -> Result<()> {
        let mut rooms = Areas::default();
        let meshes = [
            Geometry::default(),
            Geometry {
                slot: 2,
                mesh: 5,
                offset: 1024,
            },
        ];
        let mut bytes = [0; 32];
        let mut ram = Memory(&mut bytes);
        ram.write(0, bytes_of(&[8u32, 16]))?;
        ram.write(8, bytes_of(&0x8004u32))?;
        ram.write(16, &[0x83; 8])?;
        assert_eq!(rooms.change(&mut ram, &meshes, 0, 0)?, 2);
        assert_eq!(rooms.change(&mut ram, &meshes, 0, 1)?, 0);
        assert_eq!(ram.read::<[u8; 8]>(16)?, [0x83; 8]);
        assert_eq!(rooms.change(&mut ram, &meshes, 0, 2)?, 3);
        assert_eq!(ram.read::<[u8; 8]>(16)?, [EMPTY; 8]);
        assert_eq!(rooms.change(&mut ram, &meshes, 0, 2)?, 0);
        assert_eq!(ram.read::<u32>(8)?, 0xa004);
        assert_eq!(rooms.change(&mut ram, &meshes, 0, 0)?, 3);
        assert_eq!(rooms.change(&mut ram, &meshes, 0, 2)?, 1);
        assert_eq!(ram.read::<u32>(8)?, 0x9004);
        Ok(())
    }
}
