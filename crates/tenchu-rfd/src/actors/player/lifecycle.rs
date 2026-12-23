//! Actor allocation and the two-tick handoff from the mission to inventory.
use crate::{
    actors::{actions, flags},
    host::{Host, Memory, op},
    items, model,
    tasks::{Spec, Tasks},
};
use bytemuck::bytes_of;
use tenchu_assets::{ReadAt, Result};

const PLAYER: u32 = 915;
const PHASE: u32 = 762;
const MODEL: u32 = 160;
const FLAGS: u32 = 796;

fn activate(ram: &mut Memory<'_>, actor: u32) -> Result<u32> {
    if ram.read::<u32>(actor + FLAGS)? & 1 == 0 {
        return Ok(0);
    }
    flags(ram, actor + FLAGS, 0, 2)?;
    Ok(1)
}

fn restore(ram: &mut Memory<'_>, actor: u32, before: u32, after: u32) -> Result<()> {
    if actor != 0 {
        let health = ram.read::<f32>(actor + 72)?;
        if health >= 1. {
            let maximum = ram.read::<f32>(actor + 80)?;
            let index = u32::from(ram.read::<u8>(actor + PLAYER)?) * 4;
            ram.write(actor + 84, bytes_of(&health))?;
            ram.write(actor + 72, bytes_of(&maximum))?;
            ram.write(before + index, bytes_of(&health))?;
            ram.write(after + index, bytes_of(&maximum))?;
        }
    }
    Ok(())
}

impl<S: ReadAt> Host<S> {
    fn create_player(
        &mut self,
        ram: &mut Memory<'_>,
        player: u32,
        profile: u32,
        callback: u32,
    ) -> Result<u32> {
        let actor = self.tasks.schedule(
            ram,
            &mut self.pool,
            Spec {
                callback,
                priority: 100,
                size: 2008,
                label: *b"PLAY",
                alternate: 0,
                group: 2,
            },
        )?;
        ram.write(actor + 760, &[0; 6])?;
        ram.write(actor + PLAYER, &[player as u8])?;
        ram.write(actor + 816, bytes_of(&profile))?;
        let animations = ram.read::<u32>(profile + 28)?;
        let blends = ram.read::<u32>(profile + 16)?;
        ram.write(actor + 1172, bytes_of(&[animations, blends]))?;
        self.files.rig.styles[player as usize].start(actor);
        Ok(actor)
    }

    fn release_player(&mut self, ram: &mut Memory<'_>, actor: u32, scene: u32) -> Result<()> {
        let [players, cloth, inventory, loadouts] = ram.read::<[u32; 4]>(scene)?;
        let player = u32::from(ram.read::<u8>(actor + PLAYER)?);
        match ram.read::<i16>(actor + PHASE)? {
            0 => {
                if let Some(swap) = self.loading.movesets[player as usize] {
                    items::restore_weapon(ram, actor, swap)?;
                }
                items::return_equipment(ram, actor, player, inventory, loadouts)?;
                ram.write(actor + PHASE, bytes_of(&1i16))?;
            }
            1 => {
                flags(ram, actor + FLAGS, 0, 0x80000000)?;
                model::appearance::actor(
                    self,
                    ram,
                    op::DropAppearance,
                    [actor + MODEL, cloth, 0, 0],
                )?;
                Tasks::destroy(ram, actor)?;
                ram.write(players + player * 4, &[0; 4])?;
            }
            _ => {}
        }
        Ok(())
    }

    pub(crate) fn player_task(
        &mut self,
        ram: &mut Memory<'_>,
        service: u32,
        [a, b, c, d]: [u32; 4],
    ) -> Result<u32> {
        match service {
            op::CreatePlayer => {
                let profile = match self.loading.movesets[a as usize] {
                    Some(swap) => ram.read(d + u32::from(swap.fighter) * 4)?,
                    None => b,
                };
                return self.create_player(ram, a, profile, c);
            }
            op::ActivateActor => return activate(ram, a),
            op::RemovePlayer => {
                ram.write(a, bytes_of(&[b, b]))?;
                ram.write(a + PHASE, &[0; 2])?;
                let player = u32::from(ram.read::<u8>(a + PLAYER)?);
                self.files.rig.styles[player as usize].stop();
                if actions::attach(ram, a, false)? == 1 {
                    self.bodies.set_player(player, 0);
                    ram.write(c + 4 * player, &[0; 4])?;
                }
                let slot = d + 4 * player;
                let camera = ram.read::<u32>(slot)?;
                if camera != 0 {
                    Tasks::destroy(ram, camera)?;
                    ram.write(slot, &[0; 4])?;
                }
            }
            op::ReleasePlayer => self.release_player(ram, a, b)?,
            op::RestoreHealth => {
                // The original accepts index two, the adjacent death manager pointer.
                let actor = match a {
                    0 | 1 => ram.read(b + 4 * a)?,
                    2 => self.actors.death_manager,
                    3..=9 if self.tools.arena.is_some() => ram.read(b + 4 * a)?,
                    _ => 0,
                };
                restore(ram, actor, c, d)?;
            }
            op::ClearSkills => ram.write(a, &[0; 4])?,
            _ => unreachable!(),
        }
        Ok(0)
    }
}
