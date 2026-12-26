//! The initial roster excludes reinforcements. Removing a guard
//! leaves a hole, with the final model release two callbacks later.
mod activation;
mod patrols;
mod placement;
use crate::{
    actors::flags,
    host::{Host, Memory, op},
    items, model,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
pub(crate) use placement::Placement;
use tenchu_assets::{ReadAt, Result};

const PHASE: u32 = 762;
const MODEL: u32 = 160;
const FLAGS: u32 = 796;
const INDEX: u32 = 1220;
const COUNT: u32 = 704;
const ACTIVE: u32 = 706;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Setup {
    actors: u32,
    stage: u32,
    hero: u32,
    layout: u32,
    placements: u32,
    counts: u32,
    master: u32,
    idle: u32,
    update: u32,
    pending: u32,
    debug: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Cleanup {
    actors: u32,
    items: u32,
    bodies: u32,
    body_count: u32,
    cloth: u32,
    retire: u32,
    release: u32,
}

impl<S> Host<S> {
    fn init_roster(&mut self, ram: &mut Memory<'_>, setup: Setup) -> Result<()> {
        let actors = setup.actors;
        ram.write(actors, &[0; 732])?;
        if self.tools.arena.is_some() {
            for player in 3..crate::arena::SLOTS as u32 {
                ram.write(crate::runtime::arena_attackers(player), &[0; 12])?;
            }
        }
        ram.write(actors + 0x2d5, &[1; 3])?;
        ram.write(actors + 0x2a0, &[255; 8])?;
        let control = self.tasks.schedule(
            ram,
            &mut self.pool,
            Spec {
                callback: setup.master,
                priority: 9000,
                size: 36,
                label: *b"EneM",
                alternate: setup.idle,
                group: 2,
            },
        )?;
        ram.write(control + 32, &[0; 4])?;
        ram.write(setup.pending, &[0; 4])?;
        let rosters = &self.files.objectives.rosters;
        ram.write(setup.counts, cast_slice(&rosters.story))?;
        let count = if setup.stage == u32::from(crate::extra::STAGE) {
            self.extra
                .as_ref()
                .ok_or("Missing extra-stage roster")?
                .map
                .actors
                .len() as u32
        } else {
            rosters.count(setup.stage, setup.hero as u16, setup.layout as u16)?
        };
        if let Some(challenge) = &mut self.tools.challenge {
            challenge.apply(ram, setup.placements, count, setup.stage)?;
        }
        for i in 0..count {
            let actor = self.allocate_enemy(ram, setup.update, i, setup.debug)?;
            ram.write(actor + 766, &[0; 2])?;
            ram.write(actor + PHASE, &[0; 4])?;
            ram.write(actor + 1336, &[0; 4])?;
            ram.write(actor + 1300, &[0; 4])?;
            ram.write(actor + 1367, &[0; 2])?;
            ram.write(actor + 1224, &[0; 2])?;
            ram.write(actor + 816, &[0; 4])?;
            ram.write(actor + 1172, &[0; 8])?;
            ram.write(actors + 4 * i, bytes_of(&actor))?;
        }
        ram.write(actors + COUNT, bytes_of(&[count as i16; 2]))?;
        // Empty versus arenas need an opponent in single-player practice.
        // Use the guard profile already loaded by the other versus arenas.
        if count == 0
            && matches!(setup.stage, 10..=15)
            && ram.read::<u32>(self.layout.flags)? & 0x0400_0000 == 0
        {
            let [x, y, z, yaw] = self
                .files
                .objectives
                .starts
                .lookup(setup.stage, 0, true, 1)?;
            let actor = self.spawn_profile(ram, 46, 23, [x, y, z, 1.], yaw)?;
            self.tools.mark(ram, actor, true)?;
        }
        Ok(())
    }

    fn allocate_enemy(
        &mut self,
        ram: &mut Memory<'_>,
        callback: u32,
        index: u32,
        debug: u32,
    ) -> Result<u32> {
        self.tools.arrivals.remove(&(index as u16));
        let digits = b"0123456789abcdef";
        let mut name = *b"ENE00\0";
        name[3] = digits[(index >> 4) as usize];
        name[4] = digits[(index & 15) as usize];
        ram.write(debug, &name)?;
        let actor = self.tasks.schedule(
            ram,
            &mut self.pool,
            Spec {
                callback,
                priority: 9100,
                size: 2008,
                label: [b'E', b'N', b'E', name[3]],
                alternate: 0,
                group: 2,
            },
        )?;
        ram.write(actor + INDEX, bytes_of(&(index as u16)))?;
        let delay = self.rng.below(40) + 10;
        ram.write(actor + 1212, bytes_of(&(delay as i16)))?;
        ram.write(actor + FLAGS, &[0; 4])?;
        Ok(actor)
    }

    fn detach_enemy(&mut self, ram: &mut Memory<'_>, actor: u32, s: Cleanup) -> Result<()> {
        if ram.read::<u32>(actor + 1228)? & 0x4000 == 0 {
            if ram.read::<u32>(actor + FLAGS)? & 0x4000 == 0 {
                if s.bodies != 0 {
                    let count = self.bodies.unregister_actor(ram, actor, s.bodies)?;
                    ram.write(s.body_count, bytes_of(&(count as i16)))?;
                }
                flags(ram, actor + FLAGS, 0, 0x4000)?;
            } else if ram.read::<u16>(actor + 1224)? == 16 && ram.read::<i16>(actor + 132)? < 9000 {
                self.fallen.unregister(actor);
            }
        }
        Ok(())
    }

    fn remove_enemy(&mut self, ram: &mut Memory<'_>, actor: u32, s: Cleanup) -> Result<u32> {
        if actor == 0 {
            return Ok(0);
        }
        items::attachment::remove_attached(ram, s.items, actor + MODEL, false)?;
        if ram.read::<u32>(actor + FLAGS)? & 1 == 0 {
            return Ok(0);
        }
        if ram.read::<u16>(actor + 376)? == 71 {
            ram.write(s.actors + 0x2db, &[0])?;
        }
        let attachment = ram.read::<u32>(actor + 876)?;
        if attachment != 0 {
            model::attachment::request(
                ram,
                &mut self.tasks,
                &mut self.pool,
                op::FreeAttachment,
                [attachment, s.retire, 0, 0],
            )?;
        }
        flags(ram, actor + MODEL + 212, 0, 0x400)?;
        ram.write(actor + PHASE, &[0; 2])?;
        for id in [32, 33] {
            items::manager::remove_code(ram, s.items, items::BASE + id)?;
        }
        self.detach_enemy(ram, actor, s)?;
        if ram.read::<u8>(actor + 156)? != 0 {
            ram.write(s.actors + 0x2ce, &[0; 2])?;
        }
        ram.write(actor, bytes_of(&[s.release, 0]))?;
        let index = ram.read::<u16>(actor + INDEX)?;
        let players = if self.tools.arena.is_some() {
            crate::arena::SLOTS as u32
        } else {
            2
        };
        for side in (0..players).filter(|&s| s != 2) {
            let row = if side < 2 {
                s.actors + 0x200 + 12 * side
            } else {
                crate::runtime::arena_attackers(side)
            };
            for i in 0..3 {
                let slot = row + 4 * i;
                let other = ram.read::<u32>(slot)?;
                if other != 0 && index == ram.read::<u16>(other + INDEX)? {
                    ram.write(slot, &[0; 4])?;
                    break;
                }
            }
        }
        let end = ram.read::<i16>(s.actors + COUNT)?.max(1) as u32;
        for i in 0..end {
            let slot = s.actors + 4 * i;
            if ram.read::<u32>(slot)? == actor {
                ram.write(slot, &[0; 4])?;
                break;
            }
        }
        Ok(1)
    }
}

impl<S: ReadAt> Host<S> {
    pub(crate) fn roster(
        &mut self,
        ram: &mut Memory<'_>,
        op: u32,
        actor: u32,
        scene: u32,
    ) -> Result<u32> {
        if op == op::PlaceEnemy {
            return self.place_enemy(ram, actor, scene);
        }
        if op == op::EnemyRoster {
            self.init_roster(ram, ram.read(scene)?)?;
            return Ok(0);
        }
        let scene = ram.read::<Cleanup>(scene)?;
        if let Some(waves) = &mut self.tools.waves {
            waves.retire(actor);
        }
        if op == op::RemoveEnemy {
            return self.remove_enemy(ram, actor, scene);
        }
        if op == op::ReleaseEnemy {
            match ram.read::<i16>(actor + PHASE)? {
                0 => {
                    ram.write(actor + PHASE, bytes_of(&1i16))?;
                    return Ok(0);
                }
                1 => {}
                _ => return Ok(0),
            }
        }
        let index = ram.read::<u16>(actor + INDEX)?;
        self.detach_enemy(ram, actor, scene)?;
        model::appearance::actor(
            self,
            ram,
            op::DropAppearance,
            [actor + MODEL, scene.cloth, 0, 0],
        )?;
        Tasks::destroy(ram, actor)?;
        ram.write(scene.actors + 4 * u32::from(index), &[0; 4])?;
        let active = ram.read::<i16>(scene.actors + ACTIVE)?;
        ram.write(scene.actors + ACTIVE, bytes_of(&active.wrapping_sub(1)))?;
        Ok(0)
    }
}
