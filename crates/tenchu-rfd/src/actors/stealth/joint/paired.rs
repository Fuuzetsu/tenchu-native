//! An enemy attack can borrow a second actor, or play both roles with
//! the same boss. Only the victim resumes with a damage reaction.
use super::{Actors, Controls, Memory, Pool, Sequence, Tasks};
use crate::{actors::actions, bodies::Contacts};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Setup {
    stage: i32,
    helper: u32,
    controls: Controls,
    idle: u32,
    wolf: u32,
    boss: u32,
}

fn origin(stage: i32, [x, y, z, _]: [f32; 4]) -> [f32; 4] {
    match stage {
        0 => [2250., 566., -9250., 1.],
        4 => [14573., -3549., -6038., 1.],
        18 => [x, y - 10000., z, 1.],
        30 => [0., 8000., 0., 1.],
        _ => [0., 0., 0., 1.],
    }
}

impl Actors {
    pub(crate) fn start_enemy_pair(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        tasks: &mut Tasks,
        [lead, victim, address, _]: [u32; 4],
    ) -> Result<u32> {
        let setup: Setup = ram.read(address)?;
        // The source sets this before checking the helper, even on refusal.
        ram.write(setup.controls.active, &[1])?;
        let (helper, shot, events) = match ram.read::<u16>(lead + 376)? {
            50 => (setup.helper, 41, setup.wolf),
            20 => (lead, 43, setup.boss),
            _ => return Ok(0),
        };
        if helper == 0 || ram.read::<f32>(helper + 72)? < 1. {
            return Ok(0);
        }
        let sequence = Sequence {
            position: origin(setup.stage, ram.read(lead + 600)?),
            original: [lead, helper, victim],
            shots: [shot, 0],
            action: 12,
            events,
            ..Sequence::zeroed()
        };
        self.begin_sequence(ram, pool, tasks, setup.controls, sequence, Some(setup.idle))?;
        Ok(1)
    }
}

impl Sequence {
    pub(super) fn enemy_body(&self, ram: &mut Memory<'_>, actor: u32, original: u32) -> Result<()> {
        ram.write(actor + 796, &[0; 4])?;
        ram.write(actor + 760, &[0; 6])?;
        if !crate::arena::is_player(ram.read::<u8>(actor + 915)?) {
            ram.write(actor + 915, &[0])?;
        }
        let owner = ram.read::<u32>(original + 1268)?;
        ram.write(actor + 1268, bytes_of(&owner))?;
        let rotation = ram.read::<[f32; 4]>(original + 288)?;
        let [radius, height] = ram.read::<[f32; 2]>(original + 64)?;
        ram.write(actor + 48, bytes_of(&rotation))?;
        Contacts::init_body(ram, actor, radius, height, 9000)?;
        ram.write(actor + 32, bytes_of(&self.position))
    }

    pub(super) fn hit_victim(&self, ram: &mut Memory<'_>) -> Result<()> {
        let [lead, _, victim] = self.original;
        ram.write(victim + 288, &[0; 4])?;
        ram.write(victim + 1780, &[1])?;
        ram.write(victim + 948, &[0; 4])?;
        ram.write(victim + 1416, bytes_of(&lead))?;
        let category = ram.read::<i16>(lead + 132)?;
        ram.write(victim + 1420, bytes_of(&category))?;
        actions::set(ram, victim, 85)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn dying_helper_blocks_the_attack_after_the_scene_flag_is_set() -> Result<()> {
        let mut ram = Memory(&mut [0; 2048]);
        let mut actors = Actors::default();
        let lead = 256;
        let helper = 1024;
        let target = 1120;
        let setup = Setup {
            stage: 4,
            helper,
            controls: Controls {
                active: 64,
                locks: 68,
                timer: 72,
                ..Controls::zeroed()
            },
            ..Setup::zeroed()
        };
        ram.write(128, bytes_of(&setup))?;
        ram.write(lead + 376, bytes_of(&50u16))?;
        ram.write(helper + 72, bytes_of(&0.99f32))?;
        assert_eq!(
            actors.start_enemy_pair(
                &mut ram,
                &mut Pool::default(),
                &mut Tasks::default(),
                [lead, target, 128, 0]
            )?,
            0
        );
        assert_eq!(ram.read::<[u32; 3]>(64)?, [1, 0, 0]);
        assert!(!actors.events_blocked());
        Ok(())
    }

    #[test]
    fn versus_keeps_the_attacker_horizontal_position() {
        assert_eq!(origin(18, [6., -23., -14., 0.]), [6., -10023., -14., 1.]);
    }
}
