//! A knockdown schedules a few losses in advance. Defeat instead
//! drains each code in order, dropping at most one item per tick.
use super::{BAG, BASE, Bag, read_bag, spawn::Factory, take_item, world::HEADING};
use crate::{
    actors::Actors,
    host::{Memory, op},
    math::wrap,
    pool::Pool,
    random::Random,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use std::f32::consts::PI;
use tenchu_assets::Result;

const HEADER: u32 = 32;
const COLLECTED: u32 = 1400;
const FUNDS: u32 = 1404;
const DROPS: u32 = 1744;
const VARIANT: u32 = 716;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Lost {
    actor: u32,
    phase: i16,
    count: i16,
    next: i16,
    delay: i16,
    codes: [u16; 4],
    scores: [u16; 4],
}

impl Lost {
    fn choose(&mut self, bag: &Bag, rng: &mut Random) {
        let capacity = rng.below(3) + 1;
        for id in 3..=59 {
            let priority = match id {
                3 | 9..=11 => 100,
                7 | 18 | 21 | 22 | 31..=40 | 44 | 45 | 47 | 49 | 50 | 52..=59 => continue,
                _ => 50,
            };
            if !bag.find(id).is_some_and(|i| bag.slots[i].count != 0) {
                continue;
            }
            let i = if i32::from(self.count) < capacity {
                self.count += 1;
                self.count as usize - 1
            } else {
                rng.below(capacity) as usize
            };
            let score = rng.below(priority) as u16;
            if self.codes[i] == 0 || self.scores[i] < score {
                self.codes[i] = (BASE + i32::from(id)) as u16;
                self.scores[i] = score;
            }
        }
    }

    fn tick(
        &mut self,
        ram: &mut Memory<'_>,
        rng: &mut Random,
        actors: &mut Actors,
        factory: &Factory,
    ) -> Result<bool> {
        if self.phase == 0 {
            self.next = 0;
            self.phase = 1;
        }
        if self.phase == 1 {
            self.delay = rng.below(5) as i16;
            self.phase = 2;
        }
        if self.phase == 2 {
            self.delay = self.delay.wrapping_sub(1);
            if self.delay > 0 {
                return Ok(false);
            }
            self.phase = 3;
        }
        if self.phase != 3 {
            return Ok(self.phase == 100);
        }
        if self.next >= self.count {
            return Ok(true);
        }
        let code = *self
            .codes
            .get(self.next as usize)
            .ok_or("Invalid RFD lost item slot")? as i16;
        if !take_item(ram, self.actor + BAG, code - BASE as i16)? {
            return Ok(true);
        }
        if code == 10008 {
            factory.scatter(ram, actors, self.actor)?;
        } else {
            let item = factory.spawn(ram, self.actor, code, 7)?;
            if item == 0 {
                return Err("No RFD item slot for a knockdown loss".into());
            }
            let heading = wrap(rng.unit() * 2. * PI - PI);
            ram.write(item + HEADING, bytes_of(&heading))?;
        }
        self.next += 1;
        self.phase = 1;
        Ok(false)
    }
}

pub(crate) fn select(
    ram: &mut Memory<'_>,
    rng: &mut Random,
    tasks: &mut Tasks,
    pool: &mut Pool,
    [actor, callback, alternate, _]: [u32; 4],
) -> Result<u32> {
    if !crate::arena::is_player(ram.read::<u8>(actor + 915)?)
        || ram.read::<u8>(ram.read(actor + 816)?)? == 100
        || rng.below(320) > 10
    {
        return Ok(0);
    }
    let mut lost = Lost {
        actor,
        ..Lost::zeroed()
    };
    lost.choose(&read_bag(ram, actor + BAG)?, rng);
    if lost.count != 0 {
        let task = tasks.schedule(
            ram,
            pool,
            Spec {
                callback,
                priority: 9350,
                size: HEADER + size_of::<Lost>() as u32,
                label: *b"drop",
                alternate,
                group: 2,
            },
        )?;
        ram.write(task + HEADER, bytes_of(&lost))?;
    }
    Ok(1)
}

impl Factory {
    fn scatter(&self, ram: &mut Memory<'_>, actors: &mut Actors, owner: u32) -> Result<()> {
        if self.caltrops(ram, actors, owner, owner + 160, 7, true)? == 0 {
            return Err("No RFD item slot for lost caltrops".into());
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Drops {
    code: i32,
    heading: f32,
    direction: f32,
    phase: i32,
}

impl Drops {
    fn emit(
        &mut self,
        ram: &mut Memory<'_>,
        factory: &Factory,
        actor: u32,
        code: i16,
        value: Option<i16>,
    ) -> Result<()> {
        let item = factory.spawn(ram, actor, code, 5)?;
        if item == 0 {
            return Err("No RFD item slot for a defeated actor's inventory".into());
        }
        if let Some(amount) = value {
            ram.write(item + VARIANT, bytes_of(&amount))?;
        }
        // The sign chosen at the start is stored but never used by the turn.
        self.heading = wrap(self.heading + 0.69813174);
        ram.write(item + HEADING, bytes_of(&self.heading))
    }

    fn tick(
        &mut self,
        ram: &mut Memory<'_>,
        rng: &mut Random,
        actors: &mut Actors,
        factory: &Factory,
        actor: u32,
    ) -> Result<bool> {
        if self.phase == 0 {
            if crate::arena::is_player(ram.read::<u8>(actor + 915)?) {
                return Ok(true);
            }
            self.code = BASE + 2;
            self.heading = rng.unit() * 2. * PI - PI;
            self.direction = if rng.below(2) != 0 { 1. } else { -1. };
            self.phase = 1;
        }
        while matches!(self.phase, 1 | 2) {
            let source = actor + if self.phase == 1 { COLLECTED } else { FUNDS };
            let amount = ram.read::<i32>(source)?;
            if amount > 0 {
                // Even the second pile tests the first balance (already cleared).
                let code = if ram.read::<i32>(actor + COLLECTED)? >= 100 {
                    10057
                } else {
                    10056
                };
                self.emit(ram, factory, actor, code, Some(amount as i16))?;
                ram.write(source, &[0; 4])?;
                return Ok(false);
            }
            self.phase += 1;
        }
        if self.phase == 3 {
            loop {
                let id = (self.code - BASE) as i16;
                if take_item(ram, actor + BAG, id)? {
                    if id == 8 {
                        factory.scatter(ram, actors, actor)?;
                    } else {
                        self.emit(ram, factory, actor, self.code as i16, None)?;
                    }
                    return Ok(false);
                }
                self.code += 1;
                if self.code > BASE + 53 {
                    break;
                }
            }
            self.phase += 1;
        }
        Ok(true)
    }
}

pub(crate) fn defeated(
    ram: &mut Memory<'_>,
    rng: &mut Random,
    actors: &mut Actors,
    factory: &Factory,
    actor: u32,
) -> Result<bool> {
    let mut drops = ram.read::<Drops>(actor + DROPS)?;
    let done = drops.tick(ram, rng, actors, factory, actor)?;
    ram.write(actor + DROPS, bytes_of(&drops))?;
    Ok(done)
}

pub(crate) fn release(
    ram: &mut Memory<'_>,
    rng: &mut Random,
    actors: &mut Actors,
    service: u32,
    [context, id, end, _]: [u32; 4],
) -> Result<u32> {
    let factory = ram.read::<Factory>(context)?;
    if service == op::DropInventory {
        return Ok(defeated(ram, rng, actors, &factory, id)?.into());
    }
    let mut lost = ram.read::<Lost>(id + HEADER)?;
    if end != 0 {
        lost.phase = 100;
    }
    if lost.tick(ram, rng, actors, &factory)? {
        Tasks::destroy(ram, id)?;
    }
    ram.write(id + HEADER, bytes_of(&lost))?;
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn losing_the_first_item_before_the_task_runs_spares_the_following_items() -> Result<()> {
        let mut ram = Memory(&mut [0; 2048]);
        let actor = 64;
        let mut bag = Bag::zeroed();
        bag.add(5, 2);
        ram.write(actor + BAG, bytes_of(&bag))?;
        let mut task = Lost {
            actor,
            count: 2,
            codes: [10003, 10005, 0, 0],
            phase: 3,
            ..Lost::zeroed()
        };
        let mut rng = Random(0);
        assert!(task.tick(
            &mut ram,
            &mut rng,
            &mut Actors::default(),
            &Factory::zeroed()
        )?);
        assert_eq!(rng.0, 0);
        assert_eq!(read_bag(&ram, actor + BAG)?.held(), bag.held());
        Ok(())
    }
}
