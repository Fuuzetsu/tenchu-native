//! CAM.BIN is read through the ordinary eight-slot resource queue.
//! The stage and both players have independent sections. Shared shots
//! load before either player even in a one-player game.
use super::*;
use crate::pool::Pool;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Banks {
    pub(crate) view: Option<PlayerView>,
    event: u32,
    players: [u32; crate::arena::SLOTS],
    pub(super) shots: [Shots; crate::arena::SLOTS],
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Shots {
    pub entries: Vec<Sequence>,
    pub phases: Vec<Phase>,
    pub views: Vec<View>,
    pub paths: Vec<Path>,
    pub orbits: Vec<Orbit>,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, serde::Serialize, serde::Deserialize)]
pub(super) struct Sequence {
    pub count: u8,
    reserved: u8,
    pub first: u16,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, serde::Serialize, serde::Deserialize)]
pub(super) struct Phase {
    pub end: i16,
    pub count: u8,
    reserved: [u8; 3],
    pub first: u16,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, serde::Serialize, serde::Deserialize)]
pub(super) struct View {
    pub weight: u8,
    pub motion: u8,
    pub anchor: u8,
    pub flags: u8,
    pub pose: [[i16; 4]; 2],
    pub fov: f32,
    pub index: u16,
    reserved: u16,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, serde::Serialize, serde::Deserialize)]
pub(super) struct Path {
    pub duration: i16,
    pub motion: u8,
    reserved: u8,
    pub pose: [[i16; 4]; 2],
    pub rate: f32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, serde::Serialize, serde::Deserialize)]
pub(super) struct Orbit {
    pub duration: i16,
    pub mode: u8,
    reserved: u8,
    pub distance: f32,
    pub pitch: f32,
    pub yaw: f32,
}

fn section<T: Pod>(ram: &Memory<'_>, start: &mut u32, end: u32, count: u16) -> Result<Vec<T>> {
    let size = size_of::<T>();
    let len = size * usize::from(count);
    if len > (end - *start) as usize {
        return Err("RFD shot table exceeds camera bank".into());
    }
    let data = ram.bytes(*start, len)?;
    *start += len as u32;
    Ok(data
        .chunks_exact(size)
        .map(bytemuck::pod_read_unaligned)
        .collect())
}

impl Shots {
    fn read(ram: &Memory<'_>, buffer: u32, size: u32) -> Result<Self> {
        let [header, phases, views, paths, orbits, _]: [u16; 6] = ram.read(buffer)?;
        let start = &mut (buffer + 12);
        let end = buffer + size;
        let result = Self {
            entries: section(ram, start, end, header >> 8)?,
            phases: section(ram, start, end, phases)?,
            views: section(ram, start, end, views)?,
            paths: section(ram, start, end, paths)?,
            orbits: section(ram, start, end, orbits)?,
        };
        // The game can advance past a sequence's nominal phase count
        // while an actor is still playing. Keep global bank indices intact.
        for entry in &result.entries {
            if usize::from(entry.first) + usize::from(entry.count) > result.phases.len() {
                return Err("Invalid RFD shot phase range".into());
            }
        }
        for phase in &result.phases {
            if usize::from(phase.first) + usize::from(phase.count) > result.views.len() {
                return Err("Invalid RFD camera shot range".into());
            }
        }
        for view in &result.views {
            if view.motion == 1 && usize::from(view.index) >= result.paths.len()
                || view.motion == 2 && usize::from(view.index) >= result.orbits.len()
            {
                return Err("Invalid RFD camera motion".into());
            }
        }
        Ok(result)
    }
}

impl Banks {
    pub(super) fn events(&self, ram: &Memory<'_>) -> Result<(u32, u32, u32)> {
        let base = self.event;
        if base == 0 {
            return Err("Missing RFD event camera bank".into());
        }
        let count = u32::from(ram.read::<u16>(base)?);
        Ok((base + 4, count, base + ((4 + count * 4 + 15) & !15)))
    }
    pub(super) fn release(&mut self, pool: &mut Pool) {
        for buffer in std::iter::once(self.event).chain(self.players) {
            if buffer != 0 {
                pool.release(buffer);
            }
        }
        *self = Self::default();
    }
}

pub(crate) fn load(
    host: &mut Host<impl ReadAt>,
    ram: &mut Memory<'_>,
    step: u32,
    ready: u32,
    stage: u32,
    actors: u32,
) -> Result<u32> {
    let banks = &mut host.camera_banks;
    let current = ram.read::<u8>(step)?;
    let [first, second, split]: [u32; 3] = ram.read(actors)?;
    let second = host
        .tools
        .arena
        .as_ref()
        .map_or(second, |a| u32::from(a.config.fighters[1]));
    let hero = |i: u32| if i < 3 { i as usize } else { 0 };
    let data = &host.files.cameras;
    let (handle, offset, size) = match current {
        0..=2 => (
            &mut banks.event,
            if stage == u32::from(crate::extra::STAGE) {
                -1
            } else {
                *data
                    .events
                    .get(stage as usize)
                    .ok_or("RFD camera stage out of range")?
            },
            0x1800,
        ),
        3..=5 => (&mut banks.players[2], data.shots[3], 0x3000),
        6..=8 => (&mut banks.players[0], data.shots[hero(first)], 0x2000),
        9..=11 => (&mut banks.players[1], data.shots[hero(second)], 0x2000),
        12..=32 if host.tools.arena.is_some() => {
            let slot = 2 + usize::from((current - 12) / 3);
            let Some(&fighter) = host
                .tools
                .arena
                .as_ref()
                .and_then(|a| a.config.fighters.get(slot))
            else {
                return Ok(0);
            };
            (
                &mut banks.players[crate::arena::id(slot)],
                data.shots[hero(u32::from(fighter))],
                0x2000,
            )
        }
        _ => return Ok(0),
    };
    if current % 3 == 0 {
        if offset < 0 {
            ram.write(ready, &[1])?;
            ram.write(step, &[current + 2])?;
        } else {
            *handle = host.pool.buffer(ram, size)?;
            ram.write(ready, &[0])?;
            ram.write(step, &[current + 1])?;
        }
        return Ok(0);
    }
    if current % 3 == 1 {
        host.files
            .read_camera(ram, offset as u32, *handle, size, ready)?;
        ram.write(step, &[current + 1])?;
    }
    if ram.read::<u8>(ready)? == 0 {
        return Ok(0);
    }
    let last = host
        .tools
        .arena
        .as_ref()
        .map_or(11, |a| 11 + (a.config.fighters.len() as u8 - 2) * 3);
    if current == last {
        for (i, &base) in banks.players.iter().enumerate() {
            if base != 0 {
                banks.shots[i] = Shots::read(ram, base, if i == 2 { 0x3000 } else { 0x2000 })?;
            }
        }
        return Ok(1);
    }
    let next = if current == 8 && split == 0 && host.tools.arena.is_none() {
        11
    } else {
        current + 1
    };
    ram.write(step, &[next])?;
    Ok(0)
}
