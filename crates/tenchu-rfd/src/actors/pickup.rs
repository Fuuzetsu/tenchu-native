//! Frame-driven pickups share contact and collection with the retrieving
//! hook. Crouching instead uses two independent post-increment delays.
use super::{actions, flags};
use crate::{
    host::{Memory, op},
    items::{manager, pickup, world},
    model::{Rig, motion},
    random::Random,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

const PHASE: u32 = 762;
const FLAGS: u32 = 796;
const STATE: u32 = 800;
const ITEM: u32 = 804;
const BUTTONS: u32 = 824;
const DELAY: u32 = 1212;
const LOW: u32 = 0x20000000;
const ENDED: u32 = 8;
const SOUND: u32 = 1;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Scene {
    bank: [u32; 2],
    standing: u32,
    low: u32,
    manager: u32,
    extras: u32,
    stats: u32,
    definitions: u32,
}

struct Action<'a, 'm> {
    ram: &'a mut Memory<'m>,
    rig: &'a Rig,
    actor: u32,
    scene: Scene,
}

impl Action<'_, '_> {
    fn play(&mut self, clip: u32, frames: u32) -> Result<()> {
        motion::play_action(
            self.ram,
            self.rig,
            self.scene.bank,
            self.actor,
            clip,
            frames,
        )
    }

    fn finish(&mut self, blend: u8) -> Result<()> {
        let [clip, frames, next] = actions::rest_blend(self.ram, self.actor, Some(blend))?;
        self.play(clip, frames)?;
        actions::set(self.ram, self.actor, next)
    }

    fn phase(&mut self, phase: i16) -> Result<()> {
        self.ram.write(self.actor + PHASE, bytes_of(&phase))
    }

    fn collect(&mut self, low: bool) -> Result<()> {
        let actor = self.actor;
        let item = self.ram.read::<u32>(actor + ITEM)?;
        pickup::collect(self.ram, actor, item, self.scene.extras, self.scene.stats)?;
        let code = self.ram.read::<i16>(item + 132)?;
        if matches!(code, 10032 | 10047) {
            if low {
                manager::remove_code(self.ram, self.scene.manager, i32::from(code))?;
            }
            let status = self.ram.read::<u8>(actor + 914)?;
            self.ram.write(actor + 914, &[status | 0x80])?;
        }
        world::retire_held(self.ram, actor)?;
        self.phase(2)
    }

    fn standing(&mut self, phase: i16, after_sound: bool) -> Result<u32> {
        let a = self.actor;
        match phase {
            0 => {
                flags(self.ram, a + FLAGS, 0, 32)?;
                actions::behavior(self.ram, a, 5)?;
                let blend = if self.ram.read::<u32>(a + STATE)? & 2 != 0 {
                    8
                } else {
                    0
                };
                self.play(50, blend)?;
                self.phase(1)?;
                return Ok(0);
            }
            1 if after_sound => self.collect(false)?,
            1 if self.ram.read::<i32>(a + 256)? >= 28 => return Ok(SOUND),
            1 | 2 => {}
            _ => return Ok(0),
        }
        if self.ram.read::<u32>(a + FLAGS)? & ENDED != 0 {
            flags(self.ram, a + FLAGS, 32, 0)?;
            if self.ram.read::<u32>(a + BUTTONS)? & 0x4000 != 0 {
                self.play(135, 4)?;
                actions::set(self.ram, a, 16)?;
            } else {
                self.finish(45)?;
            }
        }
        Ok(0)
    }

    fn low(&mut self, phase: i16, after_sound: bool) -> Result<u32> {
        let a = self.actor;
        match phase {
            0 => {
                self.ram.write(a + DELAY, &[0; 2])?;
                self.phase(1)?;
            }
            1 if after_sound => {
                self.collect(true)?;
                self.ram.write(a + DELAY, &[0; 2])?;
            }
            1 | 2 => {
                let t = self.ram.read::<i16>(a + DELAY)?;
                self.ram.write(a + DELAY, bytes_of(&t.wrapping_add(1)))?;
                if t >= 28 {
                    if phase == 1 {
                        return Ok(SOUND);
                    }
                    actions::set(self.ram, a, 8)?;
                    self.ram.write(a + 768, bytes_of(&9i32))?;
                    self.ram.write(a + STATE, bytes_of(&LOW))?;
                    self.phase(13)?;
                }
            }
            _ => {}
        }
        Ok(0)
    }

    fn eat(&mut self, rng: &mut Random, mut phase: i16, applied: bool) -> Result<u32> {
        let a = self.actor;
        if phase == 0 {
            flags(self.ram, a + FLAGS, 0, 32)?;
            self.ram.write(a + STATE, bytes_of(&0x40000u32))?;
            actions::behavior(self.ram, a, 8)?;
            self.play(52, 0)?;
            self.ram.write(a + 768, &[0; 4])?;
            self.phase(1)?;
            return Ok(0);
        }
        let frame = self.ram.read::<i32>(a + 256)?;
        if phase == 1 && frame >= 60 {
            let item = self.ram.read::<u32>(a + ITEM)?;
            world::give(self.ram, item, a, self.scene.definitions)?;
            phase = 2;
            self.phase(phase)?;
        }
        if matches!(phase, 1 | 2) && frame >= 218 {
            if !applied {
                world::retire_held(self.ram, a)?;
                if !(3000..5100).contains(&self.ram.read::<i16>(a + 132)?) {
                    return Ok(if rng.below(3) == 1 { 4 } else { 17 });
                }
            }
            self.ram.write(a + 1346, &[1])?;
            self.phase(phase + 1)?;
        }
        if (1..=3).contains(&phase)
            && (self.ram.read::<u32>(a + FLAGS)? & ENDED != 0
                || (self.ram.read::<u8>(a + 915)? >= 2
                    && self.ram.read::<u32>(a + BUTTONS)? & 0x200 != 0))
        {
            flags(self.ram, a + FLAGS, 32, 0)?;
            flags(self.ram, a + STATE, 0x40000, 0)?;
            self.finish(46)?;
        }
        Ok(0)
    }
}

pub(crate) fn step(
    ram: &mut Memory<'_>,
    rig: &Rig,
    rng: &mut Random,
    op: u32,
    [actor, scene, resume, _]: [u32; 4],
) -> Result<u32> {
    let scene: Scene = ram.read(scene)?;
    let phase = ram.read::<i16>(actor + PHASE)?;
    let low = match op {
        op::SelectPickup => {
            let low = ram.read::<u32>(actor + STATE)? & LOW != 0;
            let callback = if low { scene.low } else { scene.standing };
            ram.write(actor + 780, bytes_of(&callback))?;
            low
        }
        op::LowPickup => true,
        op::StandingPickup | op::EatBait => false,
        _ => unreachable!(),
    };
    let mut action = Action {
        ram,
        rig,
        actor,
        scene,
    };
    if op == op::EatBait {
        action.eat(rng, phase, resume != 0)
    } else if low {
        action.low(phase, resume != 0)
    } else {
        action.standing(phase, resume != 0)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn crouched_equipment_collection_clears_matching_drops_and_delays_recovery() -> Result<()> {
        let mut ram = Memory(&mut [0; 6144]);
        let actor = 64;
        let manager = 2100;
        let pickup = 2304u32;
        let other = 3200u32;
        let spare = 4100u32;
        ram.write(actor + ITEM, bytes_of(&pickup))?;
        ram.write(actor + STATE, bytes_of(&LOW))?;
        ram.write(manager + 36, bytes_of(&spare))?;
        ram.write(spare + 12, bytes_of(&other))?;
        ram.write(other + 12, bytes_of(&pickup))?;
        for (item, code) in [(pickup, 10032i16), (other, 10033), (spare, 10032)] {
            ram.write(item + 132, bytes_of(&code))?;
        }
        let kind = 5400u32;
        ram.write(actor + 816, bytes_of(&kind))?;
        ram.write(kind + 20, bytes_of(&5500u32))?;
        let rig = Rig::default();
        let mut action = Action {
            ram: &mut ram,
            rig: &rig,
            actor,
            scene: Scene {
                manager,
                extras: 5100,
                ..Scene::zeroed()
            },
        };
        action.low(0, false)?;
        for _ in 0..28 {
            assert_eq!(action.low(1, false)?, 0);
        }
        assert_eq!(action.low(1, false)?, SOUND);
        action.low(1, true)?;
        assert_eq!(action.ram.read::<u32>(actor + ITEM)?, 0);
        assert_eq!(action.ram.read::<u8>(actor + 914)?, 0x80);
        for (item, want) in [(pickup, world::RETIRE), (spare, world::RETIRE), (other, 0)] {
            assert_eq!(action.ram.read::<u32>(item + world::FLAGS)?, want);
        }
        for _ in 0..28 {
            action.low(2, false)?;
        }
        assert_eq!(action.ram.read::<i16>(actor + PHASE)?, 2);
        action.low(2, false)?;
        assert_eq!(action.ram.read::<u32>(actor + 808)?, 8);
        assert_eq!(action.ram.read::<i16>(actor + PHASE)?, 13);
        Ok(())
    }
}
