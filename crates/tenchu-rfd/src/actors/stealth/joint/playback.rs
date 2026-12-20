//! The three temporary actors share the lead's animation table. Each
//! player has a camera shot in co-op. Enemy attacks use one shot and
//! wait for all three animations before restoring control.
use super::{Actors, Memory, Pool, Sequence, Spec, Tasks, flags};
use crate::{
    actors::{actions, scene},
    bodies::Contacts,
    effects::Frame,
    model::motion::{self, Rig},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

const ATTACH: u32 = 1;
const HEALTH: u32 = 2;
const BUTTON_B: u32 = 0x200;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct World {
    size: u32,
    load: u32,
    release: u32,
    playing: u32,
    stage: u32,
    active: u32,
    locks: u32,
    timer: u32,
    stats: u32,
    cameras: [u32; 2],
    models: [u32; 2],
    buttons: u32,
    mist: u32,
    redraw: u32,
    mist_size: u32,
    frame: Frame,
}

pub(crate) enum Cast<'a> {
    Players(&'a mut crate::effects::joint::Overlays),
    Enemies(&'a mut crate::random::Random),
}

impl Sequence {
    fn spawn(
        &mut self,
        ram: &mut Memory<'_>,
        tasks: &mut Tasks,
        pool: &mut Pool,
        world: &World,
        enemy: bool,
    ) -> Result<()> {
        let i = self.index as usize;
        let original = self.original[i];
        let actor = tasks.schedule(
            ram,
            pool,
            Spec {
                callback: world.load,
                alternate: 0,
                priority: 9100,
                size: world.size,
                group: 2,
                label: if enemy { *b"EFAK" } else { *b"FAKE" },
            },
        )?;
        self.actors[i] = actor;
        scene::copy_character(ram, actor, original)?;
        if enemy {
            self.enemy_body(ram, actor, original)?;
        } else {
            for field in [72, 84] {
                let health = ram.read::<f32>(original + field)?;
                ram.write(actor + field, bytes_of(&health))?;
            }
            let serial = ram.read::<u16>(original + 1220)?;
            ram.write(actor + 1220, bytes_of(&serial))?;
            ram.write(actor + 32, bytes_of(&self.position))?;
            Contacts::init_body(ram, actor, 0., 0., 9000)?;
        }
        ram.write(actor + 26, &[128])?;
        self.index += 1;
        if self.index == 3 {
            self.index = 0;
            self.phase = 1;
            if !enemy {
                ram.write(world.playing, bytes_of(&1i32))?;
            }
        }
        Ok(())
    }

    fn activate(&self, ram: &mut Memory<'_>, world: &World, enemy: bool) -> Result<()> {
        let lead = self.original[0];
        let kind = ram.read::<u32>(lead + 816)?;
        let clips = ram.read::<u32>(kind + 28)?;
        let [first, second, victim] = self.actors;
        for (i, actor) in self.actors.into_iter().enumerate() {
            flags(ram, actor + 796, 0, 2)?;
            let (target, partner) = if i == 1 {
                (second, first)
            } else {
                (first, second)
            };
            ram.write(actor + 1160, bytes_of(&[victim, target]))?;
            ram.write(actor + 1180, bytes_of(&partner))?;
            if i != 0 {
                ram.write(actor + 820, bytes_of(&clips))?;
            }
            if !enemy || i != 0 {
                let action = self.action as u32 + i as u32;
                let callback = actions::handler(ram, lead, 20, action)?;
                ram.write(actor + 780, bytes_of(&callback))?;
                ram.write(actor + 808, bytes_of(&action))?;
            }
            if enemy {
                let render = ram.read::<u32>(self.original[i] + 372)?;
                flags(ram, actor + 372, 0, render & 0x1000)?;
            } else {
                ram.write(actor + 1268, bytes_of(&self.original[i]))?;
            }
            if i == 2 {
                ram.write(actor + 1216, bytes_of(&self.events))?;
                if enemy {
                    ram.write(actor + 1268, bytes_of(&first))?;
                }
            } else {
                if !enemy || i == 0 {
                    ram.write(actor + 772, bytes_of(&self.shots[i]))?;
                }
                ram.write(self.original[i] + 906, &[0; 2])?;
            }
        }
        if enemy {
            return Ok(());
        }
        let counter = if world.frame.split != 0 { 24 } else { 8 };
        for player in 0..2 {
            let at = world.stats + player * 28 + counter;
            let kills = ram.read::<u16>(at)?.wrapping_add(1);
            ram.write(at, bytes_of(&kills))?;
        }
        ram.write(world.stage, &[0; 4])
    }

    fn restore(
        &self,
        ram: &mut Memory<'_>,
        rig: &Rig,
        models: [u32; 2],
        enemy: bool,
    ) -> Result<()> {
        let [lead, partner, victim] = self.original;
        for player in [lead, partner] {
            let [clip, frames, next] = actions::rest(ram, player, 0, 0)?;
            motion::play_action(ram, rig, models, player, clip, frames)?;
            actions::set(ram, player, next)?;
        }
        if enemy {
            return self.hit_victim(ram);
        }
        actions::set(ram, victim, 24)?;
        motion::play_action(ram, rig, models, victim, 41, 0)
    }

    fn requested(&self, ram: &Memory<'_>) -> Result<bool> {
        for actor in self.actors {
            if ram.read::<u16>(actor + 760)? == 0 {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn ready(&self, ram: &Memory<'_>) -> Result<bool> {
        for actor in self.actors {
            if ram.read::<u32>(actor + 796)? & 1 == 0 {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

impl Actors {
    pub(crate) fn joint_scene(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        tasks: &mut Tasks,
        rig: &Rig,
        cast: Cast<'_>,
        [task, context, resume, _]: [u32; 4],
    ) -> Result<u32> {
        let enemy = matches!(cast, Cast::Enemies(_));
        let world: World = ram.read(context)?;
        let mut sequence: Sequence = ram.read(task + 32)?;
        let mut result = 0;
        let phase = sequence.phase;
        match sequence.phase {
            0 => sequence.spawn(ram, tasks, pool, &world, enemy)?,
            1 if resume != ATTACH => return Ok(ATTACH),
            1 => {
                sequence.index += 1;
                if sequence.index >= 3 {
                    sequence.phase = 2;
                }
            }
            2 => {
                if sequence.ready(ram)? {
                    sequence.phase = 3;
                }
            }
            3 => {
                sequence.activate(ram, &world, enemy)?;
                if !enemy || sequence.shots[0] == 41 {
                    let effect = tasks.schedule(
                        ram,
                        pool,
                        Spec {
                            callback: world.mist,
                            alternate: world.redraw,
                            priority: 23000,
                            size: world.mist_size,
                            group: 3,
                            label: *b"Effe",
                        },
                    )?;
                    ram.write(effect + 32, bytes_of(&task))?;
                    match cast {
                        Cast::Players(overlays) => overlays.start(effect),
                        Cast::Enemies(rng) => {
                            crate::effects::kagura::start(ram, rng, effect, sequence.position)?
                        }
                    }
                }
                sequence.phase = 4;
            }
            4 | 5 => {
                if enemy && phase == 4 {
                    actions::set(ram, sequence.actors[0], sequence.action as u32)?;
                    sequence.phase = 5;
                }
                if sequence.requested(ram)? || (!enemy && world.buttons & BUTTON_B != 0) {
                    sequence.phase = 100;
                }
            }
            100 => {
                if !enemy {
                    for camera in world.cameras {
                        ram.write(camera + 44, bytes_of(&-1i32))?;
                    }
                }
                for actor in sequence.actors {
                    if actor != 0 {
                        scene::remove(ram, actor, world.release)?;
                    }
                }
                self.allow_events();
                tasks.suspend_gameplay(0);
                if !enemy {
                    ram.write(world.stage, bytes_of(&1i32))?;
                }
                sequence.phase = 101;
            }
            101 => {
                sequence.restore(ram, rig, world.models, enemy)?;
                if !enemy {
                    result = HEALTH;
                }
                sequence.phase = 102;
                sequence.index = 4;
                sequence.reserved[0] = 0;
            }
            102 | 103 => {
                if sequence.phase == 102 {
                    sequence.index = sequence.index.wrapping_sub(1);
                    if sequence.index <= 0 {
                        if !enemy {
                            ram.write(world.playing, &[0; 4])?;
                        }
                        sequence.phase = 103;
                    }
                }
                if sequence.phase == 103 {
                    flags(ram, world.locks, 7, 0)?;
                    if enemy {
                        if world.cameras[0] != 0 {
                            ram.write(world.cameras[0] + 44, bytes_of(&-1i32))?;
                        }
                    } else {
                        ram.write(world.active, &[0])?;
                    }
                    sequence.phase = 104;
                }
            }
            104 => {
                if enemy {
                    ram.write(world.active, &[0])?;
                }
                flags(ram, world.timer, 1, 0)?;
                Tasks::destroy(ram, task)?;
                return Ok(0);
            }
            _ => {}
        }
        ram.write(task + 32, bytes_of(&sequence))?;
        if matches!(phase, 0..=3) || (phase == 102 && sequence.index > 0) {
            world
                .frame
                .primary(ram, |view| view.screen_quad(0xffffff, 0xff808080, true))?;
        }
        Ok(result)
    }
}

pub(crate) fn action(
    ram: &mut Memory<'_>,
    rig: &Rig,
    [actor, clip, context, _]: [u32; 4],
) -> Result<u32> {
    let victim = matches!(clip, 11 | 14 | 22 | 112 | 166);
    let phase = ram.read::<i16>(actor + 762)?;
    if phase == 0 {
        let [resources, files, projection, draw] = ram.read::<[u32; 4]>(context)?;
        if clip < 164 {
            ram.write(actor + 4, bytes_of(&draw))?;
        }
        actions::anchor(ram, actor, projection)?;
        let shared = !matches!(clip, 9 | 12 | 20 | 110 | 164);
        motion::play_clip(ram, rig, [resources, files], actor, clip, 0, shared)?;
        flags(ram, actor + 160 + 80, 0, 1)?;
        ram.write(actor + 762, bytes_of(&1i16))?;
    } else if phase == 1 && ram.read::<u32>(actor + 796)? & 8 != 0 {
        ram.write(actor + 760, bytes_of(&[1i16, 2]))?;
    }
    Ok(if victim {
        2
    } else {
        u32::from(phase == 0 && clip != 165)
    })
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn returning_control_precedes_the_mission_timer_by_one_tick() -> Result<()> {
        let mut ram = Memory(&mut [0; 2048]);
        let mut actors = Actors::default();
        let mut tasks = Tasks::default();
        let mut pool = Pool::default();
        let rig = Rig::default();
        let mut overlays = Default::default();
        let task = 128;
        let context = 384;
        let world = World {
            playing: 64,
            active: 68,
            locks: 72,
            timer: 76,
            ..World::zeroed()
        };
        ram.write(context, bytes_of(&world))?;
        ram.write(64, bytes_of(&[1u32, 1, 0x87, 5]))?;
        ram.write(task + 10, bytes_of(&0x8000u16))?;
        ram.write(
            task + 32,
            bytes_of(&Sequence {
                phase: 102,
                index: 1,
                ..Sequence::zeroed()
            }),
        )?;
        let args = [task, context, 0, 0];
        actors.joint_scene(
            &mut ram,
            &mut pool,
            &mut tasks,
            &rig,
            Cast::Players(&mut overlays),
            args,
        )?;
        assert_eq!(ram.read::<[u32; 4]>(64)?, [0, 0, 0x80, 5]);
        assert_eq!(ram.read::<u16>(task + 10)?, 0x8000);
        actors.joint_scene(
            &mut ram,
            &mut pool,
            &mut tasks,
            &rig,
            Cast::Players(&mut overlays),
            args,
        )?;
        assert_eq!(ram.read::<[u32; 4]>(64)?, [0, 0, 0x80, 4]);
        assert_eq!(ram.read::<u16>(task + 10)?, 0);
        Ok(())
    }
}
