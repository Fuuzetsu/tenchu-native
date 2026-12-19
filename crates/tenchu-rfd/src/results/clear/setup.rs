//! The objective task keeps its layout when the stage changes areas.
//! Only its alternate draw callback is scheduled while paused.
use super::*;
use crate::tasks::{Spec, Tasks};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Hooks {
    update: u32,
    solo: u32,
    cooperative: u32,
    guest: u32,
    versus: u32,
    clock: u32,
    versus_clock: u32,
    stopwatch: u32,
    score: u32,
    collection: u32,
    zone: u32,
    limit: u32,
    locks: u32,
}

fn zone(ram: &mut Memory<'_>, address: u32, stage: u32, layout: u32) -> Result<u32> {
    let (bounds, action): ([f32; 6], i16) = match (stage, layout) {
        (0, 0) => ([13300., 13800., 0., 0., -7500., -7300.], 2),
        (3, 0) => ([15805., 15865., -494., -484., -2974., -2718.], 0),
        (4, 2) => ([12700., 12900., -4322., -4010., -6628., -6170.], 2),
        (5, 2) => ([5355., 5855., -1695., -1195., -4100., -2200.], 0),
        _ => return Ok(0),
    };
    ram.write(address, bytes_of(&bounds))?;
    ram.write(address + 24, bytes_of(&action))?;
    Ok(address)
}

pub(super) fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [stage, layout, guest, hooks]: [u32; 4],
) -> Result<u32> {
    let h = ram.read::<Hooks>(hooks)?;
    let versus = matches!(stage, 10..=15);
    let callback = match (stage, layout) {
        (1 | 7..=9, 2) => 0,
        (0..=9 | 16 | 17 | 26 | 28..=30, _) => h.solo,
        (10..=15, _) => h.versus,
        (20..=25, _) if guest != 0 => h.guest,
        (20..=25, _) => h.cooperative,
        _ => 0,
    };
    let alternate = match (stage, layout) {
        (7, 1) => h.clock,
        (10..=15, _) => h.versus_clock,
        (20, _) => h.stopwatch,
        (22, _) => h.score,
        (23, _) => h.collection,
        _ => 0,
    };
    let task = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback: h.update,
            priority: 150,
            group: if versus { 3 } else { 2 },
            size: 80,
            label: *b"CLRE",
            alternate,
        },
    )?;
    host.active_objective = [stage, layout];
    ram.write(h.limit, &[0; 4])?;
    let mut event = Event::zeroed();
    event.status.done = ram.read(task + 60)?;
    event.zone = zone(ram, h.zone, stage, layout)?;
    ram.write(task + 32, bytes_of(&callback))?;
    ram.write(task + 36, bytes_of(&event))?;
    if versus {
        flags(ram, h.locks, 0, 7)?;
    }
    Ok(task)
}

pub(super) fn end(ram: &mut Memory<'_>, task: u32, split: u32, locks: u32) -> Result<u32> {
    if split != 0 {
        flags(ram, locks, 7, 0)?;
    }
    Tasks::destroy(ram, task)?;
    Ok(0)
}
