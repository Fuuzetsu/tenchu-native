//! Joint stealth attacks select both camera shots from the lead character.
//! Positive and negative sides use different event scripts on the disc.
use super::{attempt::equipment, flags};
use crate::{
    actors::Actors,
    collision::Stage,
    host::Memory,
    math::wrap,
    pool::Pool,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use std::f32::consts::PI;
use tenchu_assets::{Result, darkness::motions::frame_events};

struct Scene {
    action: i32,
    shots: [i32; 2],
    events: Vec<u8>,
}

pub(crate) struct Scripts(Vec<[Scene; 2]>);

impl Scripts {
    pub fn read(exe: &[u8]) -> Result<Self> {
        let mut scripts = Vec::new();
        for (action, addresses, shots) in [
            (2, [0x4a48b8, 0x4a49e8], [[14, 14], [17, 17]]), // Rikimaru, Ayame
            (2, [0x4a4b20, 0x4a4bc8], [[18, 18], [19, 19]]), // Ayame, Rikimaru
            (9, [0x4a4cb0, 0x4a4d98], [[21, 21], [22, 22]]), // Ayame, Tesshu
            (9, [0x4a4f10, 0x4a5028], [[20, 20], [15, 15]]), // Tesshu, Ayame
            (9, [0x4a51a8, 0x4a5290], [[15, 14], [20, 17]]), // Rikimaru, Tesshu
            (2, [0x4a5368, 0x4a5440], [[18, 21], [19, 22]]), // Tesshu, Rikimaru
        ] {
            let [positive, negative] = addresses.map(|address| frame_events(exe, address, 32));
            scripts.push([
                Scene {
                    action,
                    shots: shots[0],
                    events: positive?.to_vec(),
                },
                Scene {
                    action: if action == 2 { 94 } else { 97 },
                    shots: shots[1],
                    events: negative?.to_vec(),
                },
            ]);
        }
        Ok(Self(scripts))
    }

    fn scene(&self, lead: u8, partner: u8, negative: bool) -> Option<&Scene> {
        let pair = match (lead, partner) {
            (0, 2) => 4,
            (0, _) => 0,
            (1, 2) => 2,
            (1, _) => 1,
            (2, 1) => 3,
            (2, _) => 5,
            _ => return None,
        };
        Some(&self.0[pair][usize::from(negative)])
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Setup {
    stage: i32,
    players: [u32; 2],
    leader: u32,
    index: u32,
    controls: Controls,
    events: u32,
    capacity: u32,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Controls {
    active: u32,
    locks: u32,
    timer: u32,
    callback: u32,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Sequence {
    position: [f32; 4],
    original: [u32; 3],
    actors: [u32; 3],
    phase: i16,
    index: i16,
    reserved: [u32; 3],
    shots: [i32; 2],
    action: i32,
    events: u32,
}

fn character(ram: &Memory<'_>, actor: u32) -> Result<u8> {
    ram.read(ram.read::<u32>(actor + 816)?)
}

fn within_range(lead: Vec3, partner: Vec3) -> bool {
    let delta = lead - partner;
    if delta.y.abs() < 200. {
        let distance = delta.x * delta.x + delta.y * delta.y + delta.z * delta.z;
        if distance > 160000. {
            return false;
        }
        return true;
    }
    false
}

fn eligible(ram: &Memory<'_>, partner: u32, victim: u32) -> Result<bool> {
    if ram.read::<f32>(partner + 72)? < 1. {
        return Ok(false);
    }
    let weapon = equipment(ram, partner)?;
    if matches!(weapon, 17 | 21) {
        return Ok(false);
    }
    if matches!(ram.read::<i16>(victim + 132)?, 3000..=5099) && !matches!(weapon, 4 | 6) {
        return Ok(false);
    }
    Ok(matches!(ram.read::<i32>(partner + 808)?, 0 | 5 | 12 | 16))
}

impl Actors {
    pub(crate) fn try_joint(
        &mut self,
        ram: &mut Memory<'_>,
        stage: &mut Stage,
        pool: &mut Pool,
        tasks: &mut Tasks,
        scripts: &Scripts,
        [attacker, victim, address, _]: [u32; 4],
    ) -> Result<u32> {
        let setup: Setup = ram.read(address)?;
        if !matches!(setup.stage, 20..=25) {
            return Ok(0);
        }
        let leader = usize::from(attacker != setup.players[0]);
        ram.write(setup.leader, bytes_of(&(leader as i32)))?;
        let lead = setup.players[leader];
        let partner = setup.players[leader ^ 1];
        if partner == 0 || !eligible(ram, partner, victim)? {
            return Ok(0);
        }
        let a = Vec3::from_array(ram.read(lead + 600)?);
        let b = Vec3::from_array(ram.read(partner + 600)?);
        if !within_range(a, b) || stage.actor_sight(ram, partner, victim, 0, setup.index)? {
            return Ok(0);
        }
        let mut position = ram.read::<[f32; 4]>(attacker + 600)?;
        position[1] -= 10000.;
        let delta =
            Vec3::from_array(ram.read(lead + 32)?) - Vec3::from_array(ram.read(victim + 32)?);
        let heading = ram.read::<f32>(victim + 52)? + PI;
        let negative = wrap(delta.x.atan2(delta.z) - heading) < 0.;
        let Some(scene) = scripts.scene(character(ram, lead)?, character(ram, partner)?, negative)
        else {
            return Ok(0);
        };
        if scene.events.len() > setup.capacity as usize {
            return Err("RFD joint event buffer is too small".into());
        }
        ram.write(setup.events, &scene.events)?;
        let sequence = Sequence {
            position,
            original: [lead, partner, victim],
            shots: scene.shots,
            action: scene.action,
            events: setup.events,
            ..Sequence::zeroed()
        };
        self.begin_sequence(ram, pool, tasks, setup.controls, sequence, None)
    }

    fn begin_sequence(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        tasks: &mut Tasks,
        setup: Controls,
        sequence: Sequence,
        idle: Option<u32>,
    ) -> Result<u32> {
        let id = tasks.schedule(
            ram,
            pool,
            Spec {
                callback: setup.callback,
                alternate: 0,
                priority: 150,
                size: 32 + size_of::<Sequence>() as u32,
                label: *b"JNT_",
                group: 128,
            },
        )?;
        if let Some(idle) = idle {
            ram.write(sequence.original[2] + 776, bytes_of(&[idle; 3]))?;
        } else {
            ram.write(setup.active, &[1])?;
        }
        ram.write(id + 32, bytes_of(&sequence))?;
        tasks.suspend_gameplay(1);
        self.blockers = self.blockers.wrapping_add(1);
        flags(ram, setup.locks, 0, 7)?;
        flags(ram, setup.timer, 0, 1)?;
        Ok(id)
    }
}

pub(crate) fn find(ram: &Memory<'_>, scene: u32, player: Option<u32>) -> Result<u32> {
    let scene: Sequence = ram.read(scene + 32)?;
    for actor in scene.actors {
        let index = u32::from(ram.read::<u8>(actor + 915)?);
        if player.map_or(index >= 2, |p| index == p) {
            return Ok(actor);
        }
    }
    Ok(0)
}

mod paired;
pub(crate) mod playback;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn distance_includes_the_boundary_but_height_excludes_it() {
        assert!(within_range(Vec3::ZERO, Vec3::new(240., 0., 320.)));
        assert!(!within_range(
            Vec3::ZERO,
            Vec3::new(400f32.next_up(), 0., 0.)
        ));
        assert!(!within_range(Vec3::ZERO, Vec3::new(400., 1., 0.)));
        for sign in [-1., 1.] {
            assert!(within_range(
                Vec3::ZERO,
                Vec3::new(0., sign * 200f32.next_down(), 0.)
            ));
            assert!(!within_range(Vec3::ZERO, Vec3::new(0., sign * 200., 0.)));
        }
    }

    #[test]
    fn partner_needs_a_free_action_and_a_weapon_for_the_target() -> Result<()> {
        let mut ram = Memory(&mut [0; 2048]);
        let (partner, target, item) = (64, 1024, 1400u32);
        ram.write(partner + 72, bytes_of(&1f32))?;
        ram.write(partner + 876, bytes_of(&item))?;
        for action in [0, 5, 12, 16] {
            ram.write(partner + 808, bytes_of(&action))?;
            assert!(eligible(&ram, partner, target)?);
        }
        ram.write(partner + 808, bytes_of(&15i32))?;
        assert!(!eligible(&ram, partner, target)?);
        ram.write(partner + 808, bytes_of(&0i32))?;
        for (category, weapon, allowed) in [
            (2999i16, 17u16, false),
            (2999, 21, false),
            (2999, 3, true),
            (3000, 3, false),
            (3000, 4, true),
            (5099, 6, true),
            (5099, 5, false),
            (5100, 5, true),
        ] {
            ram.write(target + 132, bytes_of(&category))?;
            ram.write(item + 164, bytes_of(&weapon))?;
            assert_eq!(eligible(&ram, partner, target)?, allowed);
        }
        ram.write(partner + 72, bytes_of(&1f32.next_down()))?;
        assert!(!eligible(&ram, partner, target)?);
        Ok(())
    }
}
