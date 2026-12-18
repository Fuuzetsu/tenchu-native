//! Ledge positions belong to the hands. A few character types keep
//! their model origin above the lip even after alignment.
use super::*;

mod action;
mod face;
mod grab;
mod slide;
const LEDGE: u32 = 1744;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Ledge {
    position: [f32; 4],
    heading: f32,
    turn_step: f32,
    turned: f32,
    turn_total: f32,
    axial: i16,
    aligned: i16,
    drop_phase: i16,
    drop_time: i16,
    wall: i16,
    corner: i16,
    target_heading: f32,
    slide_heading: f32,
    can_release: i32,
    release_delay: i16,
    at_end: i8,
    blocked: i8,
    reserved: u32,
    small: i16,
    terrain: i16,
}

pub(super) fn height_offset(ram: &Memory<'_>, actor: u32) -> Result<f32> {
    let kind = ram.read::<u32>(actor + 816)?;
    Ok(match ram.read::<u8>(kind)? {
        95 | 103 => -60.,
        _ => 0.,
    })
}
