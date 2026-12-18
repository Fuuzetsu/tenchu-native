//! The model loader supplies the mesh and initializes each draw node.
//! Stage scripts can replace the active slots between calls.
use super::{
    Areas, EMPTY, Geometry, Result, Stage,
    loader::{Action, Load},
};
use crate::{
    files::Files,
    host::{Memory, op},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::ReadAt;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Transfer {
    stage: u32,
    layout: u32,
    flags: u32,
    available: u32,
    step: u32,
    index: u32,
    player_x: f32,
    slots: u32,
    loaded: [u8; 8],
    modes: [u16; 8],
    phase: i32,
    pending: i32,
    slot: u32,
    offset: u32,
    draw: i32,
    checkpoint: u32,
    path: [u8; 64],
}

const WAIT: u32 = 0;
const DONE: u32 = 1;
const CLOSE_AND_OPEN: u32 = 2;
const OPEN: u32 = 3;
const READ: u32 = 4;

fn read_binding(ram: &Memory<'_>, slots: u32, slot: usize, index: usize) -> Result<[u8; 8]> {
    if index >= 32 {
        return Err("Too many RFD mesh bindings".into());
    }
    let address = ram.read::<u32>(slots + slot as u32 * 8 + 4)?;
    ram.read(address + index as u32 * 8)
}

fn replacement(ram: &Memory<'_>, address: u32) -> Result<Geometry> {
    let [slot, offset, _, mesh] = ram.read::<[u32; 4]>(address)?;
    if slot >= 8 || mesh > u8::MAX as u32 {
        return Err("Invalid RFD area replacement".into());
    }
    Ok(Geometry {
        slot: slot as usize,
        offset,
        mesh: mesh as u8,
    })
}

impl Areas {
    pub(crate) fn request(
        &mut self,
        files: &Files<impl ReadAt>,
        ram: &mut Memory<'_>,
        op: u32,
        args: [u32; 4],
    ) -> Result<u32> {
        let [a, b, c, d] = args;
        match op {
            op::ResetAreas => {
                *self = Self::default();
                self.loaded.fill(EMPTY);
                ram.write(a, &self.loaded)?;
                Ok(0)
            }
            op::AreaDirectory => {
                ram.fill(b, 64, |buffer| {
                    let bytes = files.areas(a)?.directory.as_bytes();
                    buffer[..bytes.len()].copy_from_slice(bytes);
                    buffer[bytes.len()] = 0;
                    Ok(())
                })?;
                Ok(0)
            }
            op::AreaEmpty => Ok(u32::from(self.queue.is_empty())),
            op::AreaTransition => {
                self.loaded = ram.read(c)?;
                let mut flags = ram.read(d)?;
                let fade = self.transition(files.areas(a)?, b as i8, &mut flags)?;
                ram.write(d, bytes_of(&flags))?;
                Ok(fade.map_or(0, |mode| mode as u32))
            }
            _ => {
                let mut io: Transfer = ram.read(a)?;
                self.loaded = io.loaded;
                self.modes = io.modes;
                self.step = io.step;
                self.index = io.index as usize;
                io.draw = -1;
                let action = self.tick(files.areas(io.stage)?, ram, op, args, &mut io)?;
                io.loaded = self.loaded;
                io.modes = self.modes;
                io.step = self.step;
                io.index = self.index as u32;
                io.pending = i32::from(self.pending.unwrap_or(-1));
                io.phase = self.load.as_ref().map_or(0, Load::phase);
                ram.write(a, bytes_of(&io))?;
                Ok(action)
            }
        }
    }

    fn tick(
        &mut self,
        stage: &Stage,
        ram: &Memory<'_>,
        op: u32,
        [_, b, c, d]: [u32; 4],
        io: &mut Transfer,
    ) -> Result<u32> {
        match op {
            op::AreaOpened => {
                self.opened()?;
                return Ok(WAIT);
            }
            op::InitialAreas => {
                if self.initial(stage, io.layout)? {
                    return Ok(DONE);
                }
                if self.step != 202 {
                    return Ok(WAIT);
                }
            }
            op::ReplaceArea => {
                if d == 0 {
                    self.load = Some(Load::new(replacement(ram, c)?));
                }
            }
            op::AreaRequest | op::AreaUpdate => {
                if op == op::AreaRequest {
                    self.schedule(stage, b as i8)?;
                }
                if self.pending.is_none() {
                    self.dequeue(stage, io.stage, io.layout, io.player_x, io.flags);
                    return Ok(WAIT);
                }
            }
            _ => unreachable!(),
        }
        let progress = self.transfer(io.stage, io.available != 0, |slot, index| {
            read_binding(ram, io.slots, slot, index)
        })?;
        match progress.action {
            Action::Wait => {}
            Action::Open { geometry, close } => {
                io.slot = geometry.slot as u32;
                let path = stage
                    .files
                    .get(geometry.mesh as usize)
                    .ok_or_else(|| format!("Missing stage {} mesh {}", io.stage, geometry.mesh))?;
                io.path[..path.len()].copy_from_slice(path.as_bytes());
                return Ok(if close { CLOSE_AND_OPEN } else { OPEN });
            }
            Action::Read(geometry) => {
                io.slot = geometry.slot as u32;
                io.offset = geometry.offset;
                return Ok(READ);
            }
            Action::Bind { mesh, draw } => {
                io.slot = mesh as u32;
                io.draw = draw as i32;
            }
        }
        if progress.complete {
            io.checkpoint = 1;
            if op == op::InitialAreas {
                let layout = stage
                    .layouts
                    .get(io.layout as usize)
                    .unwrap_or(&stage.layouts[0]);
                self.advance_slot(layout.flags.len());
            } else {
                return Ok(DONE);
            }
        }
        Ok(WAIT)
    }
}
