//! Easy mode keeps the live mission and reattaches the player before
//! switching back to the idle action. Only then can the camera follow.
use super::*;
use crate::{
    actors::{actions, effects},
    model::motion,
    results::Stats,
};

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(super) struct Recovery {
    health_before: u32,
    health_after: u32,
    player_bodies: u32,
    models: [u32; 2],
    events: u32,
    status: u32,
    pub(super) lock: u32,
    effects: u32,
    stats: u32,
}

pub(crate) fn control_lock(
    ram: &mut Memory<'_>,
    locks: u32,
    player: u32,
    locked: bool,
) -> Result<u32> {
    bits(ram, locks, 9, if locked { 9 } else { 0 })?;
    let state = ram.read::<u8>(player)?;
    ram.write(player, &[(state & !1) | u8::from(locked)])?;
    Ok(0)
}

impl<S: ReadAt> Mission<'_, '_, S> {
    pub(super) fn revive(&mut self) -> Result<()> {
        let a = self.flow.player;
        let w = self.w.recovery;
        let ram = &mut *self.ram;
        let player = u32::from(ram.read::<u8>(a + 915)?);
        if player >= 2 {
            return Err("Invalid RFD continue player".into());
        }
        let after = w.health_after + 4 * player;
        let previous = ram.read::<f32>(after)?;
        ram.write(a + 84, bytes_of(&previous))?;
        for dest in [after, a + 72, w.health_before + 4 * player] {
            ram.write(dest, bytes_of(&100f32))?;
        }
        bits(ram, a + 240, 32, 0)?;
        if actions::attach(ram, a, true)? == 1 {
            ram.write(w.player_bodies + player * 4, bytes_of(&a))?;
            self.host.bodies.set_player(player, a);
        }
        ram.write(a + 134, &[0, 0, 2])?;
        motion::play_action(ram, &self.host.files.rig, w.models, a, 0, 0)?;
        actions::set(ram, a, 0)?;
        bits(ram, a + 240, 1, 0)?;
        bits(ram, a + 1228, 0x40, 0)?;
        bits(ram, a + 796, 0x2000, 0)?;
        let event = ram.read::<u16>(w.events)?;
        ram.write(w.events, bytes_of(&(event & !4)))?;
        ram.write(a + 933, &[0])?;
        bits(ram, a + 1228, 0x10000000, 0)?;
        bits(ram, a + 800, 0x8000, 0)?;
        bits(ram, a + 796, 0x40000, 0)?;
        bits(ram, a + 1228, 0x1000, 0)?;
        bits(ram, a + 236, 0x80, 0)?;
        let changes = ram.read::<u16>(a + 1408)?;
        ram.write(a + 1408, bytes_of(&(changes & !4)))?;
        bits(ram, a + 372, 0x400, 0)?;
        ram.write(a + 1414, &[0; 2])?;
        effects::clear(ram, a, w.status)?;
        ram.write(a + 906, &[0; 2])?;
        control_lock(ram, self.w.locks, w.lock, false)?;
        bits(ram, w.effects, 0x78000000, 0)
    }

    pub(super) fn restore(&mut self) -> Result<bool> {
        let player = u32::from(self.ram.read::<u8>(self.flow.player + 915)?);
        let stats = self.w.recovery.stats + size_of::<Stats>() as u32 * player;
        self.ram
            .write(stats + offset_of!(Stats, stealth_gauge) as u32, &[0; 4])?;
        let actor = self.ram.read::<u32>(self.w.players)?;
        if self.split()? || actor == 0 {
            return Ok(false);
        }
        self.host.maps.restore(self.ram, actor)?;
        Ok(true)
    }
}
