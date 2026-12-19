//! The SMP and BGH readers share a completion flag with CAM.BIN. The
//! selected heights have fixed capacities and are reused during teleports.
use super::Terrain;
use crate::files::MapRead;
use crate::{
    host::{Host, Memory, op},
    pool::Pool,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{
    ReadAt, Result,
    darkness::{
        areas::maps::Maps,
        collision::{Area, ground},
    },
};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Stream {
    phase: Phase,
    index: usize,
    layout: usize,
    heights: [u32; 8],
    areas: [u32; 16],
    replacing: bool,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
enum Phase {
    #[default]
    Start,
    Allocate,
    Read,
    Wait,
    Area,
    WaitArea,
    Done,
}

impl Stream {
    fn release(&mut self, pool: &mut Pool, height: bool) {
        if height {
            for address in self.heights.iter_mut().rev() {
                if *address != 0 {
                    pool.release(std::mem::take(address));
                }
            }
        } else {
            for address in &mut self.areas {
                if *address != 0 {
                    pool.release(std::mem::take(address));
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Input {
    stage: u32,
    layout: u32,
    split: u32,
    step: u32,
    camera_step: u32,
    ready: u32,
    spacing: u32,
}

impl Terrain {
    fn heights(&mut self, ram: &Memory<'_>, bytes: u32, revision: &mut u32) -> Result<()> {
        let slot = self.stream.index;
        let data = ram.bytes(self.stream.heights[slot], bytes as usize)?;
        self.maps[slot] = Some(ground(&data).map_err(|e| format!("Height map {slot}: {e}"))?);
        *revision = revision.wrapping_add(1);
        Ok(())
    }
}

fn load(host: &mut Host<impl ReadAt>, ram: &mut Memory<'_>, io: &Input) -> Result<bool> {
    let stream = &mut host.terrain.stream;
    let tables = &host.files.areas(io.stage)?.maps;
    if matches!(stream.phase, Phase::Start) {
        stream.index = 0;
        stream.layout = if io.split != 0 { 0 } else { io.layout as usize };
        ram.write(io.ready, &[0])?;
        let first = tables
            .grounds
            .get(stream.layout)
            .and_then(|set| set.first())
            .ok_or("Missing RFD ground layout")?;
        if first.capacity == 0 {
            ram.write(io.spacing, bytes_of(&50f32))?;
            stream.phase = Phase::Area;
            return Ok(false);
        }
        stream.phase = Phase::Allocate;
    }
    let index = stream.index;
    match stream.phase {
        Phase::Allocate => {
            let block = tables.grounds[stream.layout][index];
            stream.heights[index] = host.pool.buffer(ram, block.capacity)?;
            ram.write(io.ready, &[0])?;
            stream.phase = Phase::Read;
        }
        Phase::Read => {
            let block = tables.grounds[stream.layout][index];
            host.files.read_map(
                ram,
                io.stage,
                MapRead::Height,
                [block.offset, block.size],
                stream.heights[index],
                io.ready,
            )?;
            stream.phase = Phase::Wait;
        }
        Phase::Wait => {
            if ram.read::<u8>(io.ready)? == 0 {
                return Ok(false);
            }
            let set = &tables.grounds[stream.layout];
            host.terrain
                .heights(ram, set[index].size, &mut host.collision.revision)?;
            if index + 1 < set.len() {
                host.terrain.stream.index += 1;
                host.terrain.stream.phase = Phase::Allocate;
                return Ok(false);
            }
            let spacing = host.terrain.maps[0]
                .as_ref()
                .ok_or("Missing RFD primary height grid")?
                .cell_size;
            ram.write(io.spacing, bytes_of(&spacing))?;
            host.terrain.stream.index = 0;
            host.terrain.stream.phase = Phase::Area;
            return read_area(host, ram, io);
        }
        Phase::Area => return read_area(host, ram, io),
        Phase::WaitArea => {
            if ram.read::<u8>(io.ready)? == 0 {
                return Ok(false);
            }
            let addr = stream.areas[index];
            if addr != 0 {
                let block = tables.areas[index];
                let bytes = ram.bytes(addr, block.size as usize)?.into_owned();
                host.terrain.areas[index] =
                    Some(Area::parse(bytes).map_err(|e| format!("Area map {index}: {e}"))?);
                host.collision.revision = host.collision.revision.wrapping_add(1);
            }
            stream.index += 1;
            stream.phase = if stream.index < tables.areas.len() {
                Phase::Area
            } else {
                Phase::Done
            };
        }
        Phase::Done => return Ok(true),
        Phase::Start => unreachable!(),
    }
    Ok(false)
}

fn read_area(host: &mut Host<impl ReadAt>, ram: &mut Memory<'_>, io: &Input) -> Result<bool> {
    let stream = &mut host.terrain.stream;
    let set = &host.files.areas(io.stage)?.maps.areas;
    if set.is_empty() {
        stream.phase = Phase::Done;
    } else {
        let index = stream.index;
        if matches!(io.stage, 29 | 30) {
            // The two extra missions still spend a tick in the ready state.
            ram.write(io.ready, &[1])?;
        } else {
            let block = set[index];
            let address = host.pool.buffer(ram, block.size)?;
            stream.areas[index] = address;
            host.files.read_map(
                ram,
                io.stage,
                MapRead::Area,
                [block.offset, block.size],
                address,
                io.ready,
            )?;
        }
        stream.phase = Phase::WaitArea;
    }
    Ok(false)
}

const REPLACING: u32 = 0x2000;
const HEIGHTS: u32 = 0x4000;

fn swap(
    host: &mut Host<impl ReadAt>,
    ram: &mut Memory<'_>,
    [stage, change, ready, flags]: [u32; 4],
) -> Result<u32> {
    let mut mission = ram.read::<u32>(flags)?;
    let stream = &mut host.terrain.stream;
    if mission & REPLACING == 0 {
        mission |= REPLACING;
        ram.write(flags, bytes_of(&mission))?;
        stream.replacing = false;
        stream.index = 0;
    }
    let maps: &Maps = &host.files.areas(stage)?.maps;
    let list = maps
        .swaps
        .get(change as usize)
        .ok_or("Unknown RFD height replacement")?;
    let block = list
        .get(stream.index)
        .ok_or("Invalid RFD height replacement")?;
    let data = stream.heights[block.slot];
    if !stream.replacing {
        if data == 0
            || block.size
                > maps.grounds[stream.layout]
                    .get(block.slot)
                    .ok_or("Missing RFD height slot")?
                    .capacity
        {
            return Err("RFD height replacement exceeds slot".into());
        }
        host.files.read_map(
            ram,
            stage,
            MapRead::Height,
            [block.offset, block.size],
            data,
            ready,
        )?;
        stream.replacing = true;
    } else if ram.read::<u8>(ready)? != 0 {
        host.terrain.maps[block.slot] = Some(ground(&ram.bytes(data, block.size as usize)?)?);
        host.collision.revision = host.collision.revision.wrapping_add(1);
        stream.index += 1;
        stream.replacing = false;
        if stream.index == list.len() {
            ram.write(flags, bytes_of(&(mission & !(HEIGHTS | REPLACING))))?;
            return Ok(1);
        }
    }
    Ok(0)
}

pub(crate) fn request(
    host: &mut Host<impl ReadAt>,
    ram: &mut Memory<'_>,
    operation: u32,
    args: [u32; 4],
) -> Result<u32> {
    let [a, b, c, d] = args;
    match operation {
        op::ReadBindings => host
            .files
            .read_map(ram, a, MapRead::Bindings, [b, 256], c, d)?,
        op::ReleaseMaps => host.terrain.stream.release(&mut host.pool, a != 0),
        op::ReplaceHeights => return swap(host, ram, args),
        op::LoadStage => {
            let io: Input = ram.read(a)?;
            match ram.read::<u32>(io.step)? {
                0 => {
                    host.terrain.stream.phase = Phase::Start;
                    ram.write(io.camera_step, &[0])?;
                    ram.write(io.step, bytes_of(&1u32))?;
                    return Ok(2);
                }
                1 => {
                    if load(host, ram, &io)? {
                        ram.write(io.camera_step, &[0])?;
                        ram.write(io.step, bytes_of(&2u32))?;
                    }
                }
                2 => {
                    if crate::camera::load(host, ram, io.camera_step, io.ready, io.stage, b)? != 0 {
                        ram.write(io.step, bytes_of(&3u32))?;
                    }
                }
                3 | 200 => {
                    ram.write(io.step, bytes_of(&200u32))?;
                    ram.write(io.camera_step, &[0])?;
                    return Ok(3);
                }
                _ => return Ok(4),
            }
        }
        _ => unreachable!(),
    }
    Ok(0)
}
