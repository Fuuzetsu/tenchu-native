//! Authored pickups, inventory bundles and the scattered loadout. The
//! loader occupies one slot itself and submits at most one entry per update.
use super::{BASE, CAPACITY, lifetime, manager, read_bag, stock::Inventory, world::*};
use crate::{
    actors::{Actors, flags},
    host::{Memory, op},
    random::Random,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{Result, darkness::layout::mission::Missions};

const CONTENTS: u32 = 714;
const QUANTITY: u32 = 716;
const FROM_LOADOUT: u32 = 0x100000;
const BUNDLE: u16 = 10053;

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct Stage {
    manager: u32,
    stage: u32,
    hero: u32,
    layout: u32,
    end: u32,
    split: u32,
    stock: u32,
    bag: u32,
    setup: u32,
    empty: u32,
}

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct Placement {
    index: i32,
    ready: i32,
    fixed: u32,
    bundles: u32,
}

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct Scattered {
    codes: [i32; CAPACITY],
    counts: [i32; CAPACITY],
    size: i32,
    index: i32,
}

const LOCATIONS: [[f32; 4]; CAPACITY] = [
    [10460., -3692., -9714., 1.],
    [11191., -3702., -10987., 1.],
    [10209., -3689., -11790., 1.],
    [9642., -3702., -11826., 1.],
    [9561., -3715., -12013., 1.],
    [12249., -3512., -10551., 1.],
    [12253., -3477., -10406., 1.],
];

// Stage 10 to 28 only occur in the first list. Later layouts pack the
// remaining twelve stages contiguously, including 29 and 30 at the end.
pub(crate) fn list(stage: u32, hero: u32, layout: u32) -> u32 {
    let hero = if hero <= 2 { hero } else { 0 };
    let layout = if layout <= 2 { layout } else { 0 };
    if (10..=28).contains(&stage) || hero == 0 && layout == 0 {
        return stage;
    }
    31 + 12 * (hero * 3 + layout - 1) + if stage >= 29 { stage - 19 } else { stage }
}

pub(crate) fn carried(ram: &Memory<'_>, address: u32, id: i16) -> Result<u8> {
    let bag = read_bag(ram, address)?;
    Ok(bag.find(id).map_or(0, |i| bag.slots[i].count))
}

impl Stage {
    fn spawn(&self, ram: &mut Memory<'_>, position: [f32; 4], code: u16) -> Result<u32> {
        let keep = u32::from(matches!(code, 10049..=10052));
        let item = manager::allocate(ram, self.manager, self.setup, self.setup, keep)?;
        if item != 0 {
            lifetime::init_at(ram, item, position, code as i16, keep)?;
            ram.write(item + POST, bytes_of(&self.empty))?;
            ram.write(item + OWNER_ACTION, &[0; 2])?;
        }
        Ok(item)
    }

    fn bundle(
        &self,
        ram: &mut Memory<'_>,
        rng: &mut Random,
        missions: &Missions,
        position: [f32; 4],
        mut code: u16,
        mut count: u16,
    ) -> Result<u32> {
        let item = self.spawn(ram, position, BUNDLE)?;
        if item != 0 {
            if code == BUNDLE {
                let late = self.split == 0 && self.stage >= 28;
                let stage = if late { self.stage - 28 } else { self.stage };
                let hero =
                    if self.split != 0 || self.hero > 2 || crate::campaign::multiplayer(self.stage)
                    {
                        0
                    } else {
                        self.hero as usize
                    };
                let choices = missions.bundle(hero, stage, late)?;
                code = choices[rng.below(5) as usize];
                count = count.wrapping_add(rng.below(2) as u16);
            }
            ram.write(item + CONTENTS, bytes_of(&[code, count]))?;
        }
        Ok(item)
    }

    fn owned(&self, ram: &Memory<'_>, code: u16) -> Result<bool> {
        if !matches!(code, 10035 | 10036 | 10038 | 10039 | 10045) {
            return Ok(false);
        }
        let index = code as usize - BASE as usize;
        Ok(ram.read::<Inventory>(self.stock)?.entries[index].count != 0
            || carried(ram, self.bag, index as i16)? != 0)
    }

    fn load(
        &self,
        ram: &mut Memory<'_>,
        rng: &mut Random,
        item: u32,
        missions: &Missions,
        challenge: Option<&crate::challenge::Active>,
    ) -> Result<()> {
        let mut phase = ram.read::<i16>(item + PHASE)?;
        if self.end != 0 || phase == 6 {
            return manager::release(ram, self.manager, item);
        }
        let mut p = ram.read::<Placement>(item + MODEL)?;
        let layout = list(self.stage, self.hero, self.layout);
        if phase == 2 {
            p.bundles = layout;
            p.index = 0;
            phase = 3;
        }
        match phase {
            0 => {
                p.fixed = layout;
                p.index = 0;
                phase = 1;
            }
            1 | 3 => {
                let table = if phase == 1 { p.fixed } else { p.bundles };
                let items = missions
                    .items
                    .get(table as usize)
                    .ok_or("Invalid RFD item layout")?;
                let rows = if phase == 1 {
                    &items.pickups
                } else {
                    &items.bundles
                };
                if let Some(entry) = rows.get(p.index as usize) {
                    if phase == 1 {
                        let code =
                            challenge.map_or(entry.code, |a| a.rules.pickup(p.index, entry.code));
                        self.spawn(ram, entry.position, code)?;
                    } else if !self.owned(ram, entry.code)? {
                        self.bundle(ram, rng, missions, entry.position, entry.code, entry.count)?;
                    }
                    p.index += 1;
                } else {
                    phase += 1;
                }
            }
            4 | 5 => {
                p.ready = 1;
                phase = 6;
            }
            _ => return Ok(()),
        }
        ram.write(item + MODEL, bytes_of(&p))?;
        ram.write(item + PHASE, bytes_of(&phase))
    }

    fn scatter(&self, ram: &mut Memory<'_>, callback: u32, bag: u32) -> Result<u32> {
        let item = manager::allocate(ram, self.manager, callback, callback, 3)?;
        if item != 0 {
            let mut group: Scattered = ram.read(item + MODEL)?;
            group.size = 0;
            group.index = 0;
            let bag_data = read_bag(ram, bag)?;
            for id in 1..=59 {
                if let Some(i) = bag_data.find(id) {
                    let count = bag_data.slots[i].count;
                    if count != 0 {
                        group.codes[group.size as usize] = BASE + i32::from(id);
                        group.counts[group.size as usize] = i32::from(count);
                        group.size += 1;
                        if group.size == CAPACITY as i32 {
                            break;
                        }
                    }
                }
            }
            ram.write(bag, &[1])?;
            ram.write(item + MODEL, bytes_of(&group))?;
        }
        Ok(item)
    }

    fn drop_next(
        &self,
        ram: &mut Memory<'_>,
        rng: &mut Random,
        item: u32,
        missions: &Missions,
    ) -> Result<()> {
        let mut group: Scattered = ram.read(item + MODEL)?;
        if self.end != 0 || group.size <= group.index {
            return manager::release(ram, self.manager, item);
        }
        let i = group.index as usize;
        let bundle = self.bundle(
            ram,
            rng,
            missions,
            LOCATIONS[i],
            group.codes[i] as u16,
            group.counts[i] as u16,
        )?;
        if bundle != 0 {
            flags(ram, bundle + FLAGS, 0, FROM_LOADOUT)?;
        }
        group.index += 1;
        ram.write(item + MODEL, bytes_of(&group))
    }
}

pub(crate) fn equip_enemy(
    ram: &mut Memory<'_>,
    rng: &mut Random,
    actor: u32,
    items: [u16; 4],
    initial: bool,
) -> Result<()> {
    let mut bag = super::Bag::zeroed();
    let mut total = 0i32;
    for code in items {
        match code {
            10056 | 10057 => total = total.wrapping_add(funds(rng, code)),
            10000..=10033 | 10051 => {
                bag.add((i32::from(code) - BASE) as i16, 1);
            }
            10048 if initial => {
                bag.add(48, 1);
            }
            _ => {}
        }
    }
    ram.write(actor + 1404, bytes_of(&total))?;
    ram.write(actor + 1840, bytes_of(&bag))
}

fn funds(rng: &mut Random, code: u16) -> i32 {
    match (code, rng.below(100)) {
        (10056, 40..70) => 5,
        (10056, 70..90) => 10,
        (10056, 90..) => 30,
        (10057, ..50) => 100,
        (10057, 50..80) => 150,
        (10057, 80..95) => 200,
        (10057, _) => 300,
        _ => 0,
    }
}

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct Actions {
    placed: u32,
    mine: u32,
    trap: u32,
    key: u32,
    empty: u32,
    update: u32,
    draw: u32,
    draw_key: u32,
}

pub(crate) fn placed_action(code: u16) -> bool {
    matches!(code,10000|10002..=10007|10009|10011..=10014|10017..=10027|10029|10030|10043..=10046|10048|10050|10051|10053|10056..=10059)
}

fn setup(
    ram: &mut Memory<'_>,
    actors: &mut Actors,
    rng: &mut Random,
    item: u32,
    manager: u32,
    actions: Actions,
) -> Result<u32> {
    let code = ram.read::<u16>(item + CATEGORY)?;
    let mut register = false;
    match ram.read::<i16>(item + PHASE)? {
        0 => {
            let action = match code {
                10010 => actions.mine,
                10041 => actions.trap,
                10049 | 10052 => actions.key,
                _ if placed_action(code) => {
                    register = lifetime::register(ram, actors, item, true)?;
                    lifetime::activate(ram, item)?;
                    actions.placed
                }
                _ => {
                    manager::release(ram, manager, item)?;
                    return Ok(0);
                }
            };
            ram.write(item + ACTION, bytes_of(&action))?;
            ram.write(item + PHASE, bytes_of(&1i16))?;
        }
        2 => {
            let p: [f32; 4] = ram.read(item + POSITION)?;
            ram.write(item + HEAD, bytes_of(&p))?;
            ram.write(item + SHADOW, bytes_of(&p))?;
            match code {
                10023 | 10027 | 10030 => {
                    ram.write(item + ROTATION, bytes_of(&std::f32::consts::FRAC_PI_2))?
                }
                10056 | 10057 => {
                    let amount = funds(rng, code) as i16;
                    ram.write(item + QUANTITY, bytes_of(&amount))?;
                    if amount == 0 {
                        retire(ram, item)?;
                    }
                }
                _ => {}
            }
            ram.write(item + POST, bytes_of(&actions.empty))?;
            let draw = if code == 10049 {
                actions.draw_key
            } else {
                actions.draw
            };
            ram.write(item, bytes_of(&[actions.update, draw]))?;
            ram.write(item + PHASE, &[0; 2])?;
            if code == 10030 {
                return Ok(2);
            }
        }
        _ => {}
    }
    Ok(register.into())
}

pub(crate) fn request(
    ram: &mut Memory<'_>,
    missions: &Missions,
    actors: &mut Actors,
    rng: &mut Random,
    challenge: Option<&crate::challenge::Active>,
    op: u32,
    [a, b, c, _]: [u32; 4],
) -> Result<u32> {
    match op {
        op::SetupPickup => return setup(ram, actors, rng, a, b, ram.read(c)?),
        op::StartStageItems => {
            if c != 0 {
                return Ok(0);
            }
            let loader = manager::allocate(ram, a, b, b, 3)?;
            if loader != 0 {
                ram.write(loader + MODEL + 4, &[0; 4])?;
            }
            return Ok(loader);
        }
        _ => {
            let stage: Stage = ram.read(a)?;
            match op {
                op::LoadStageItems => stage.load(ram, rng, b, missions, challenge)?,
                op::SpawnPickup => return stage.spawn(ram, ram.read(b)?, c as u16),
                op::ScatterLoadout => return stage.scatter(ram, b, c),
                op::DropLoadout => stage.drop_next(ram, rng, b, missions)?,
                _ => unreachable!(),
            }
        }
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shared_and_extra_stages_fill_the_packed_table() {
        let mut ids = std::collections::BTreeSet::new();
        for hero in 0..3 {
            for layout in 0..3 {
                for stage in 0..=30 {
                    let id = list(stage, hero, layout);
                    if (10..=28).contains(&stage) {
                        assert_eq!(id, stage);
                    }
                    ids.insert(id);
                }
            }
        }
        assert_eq!(ids, (0..127).collect());
        assert_eq!(
            (
                list(30, 0, 1),
                list(0, 0, 2),
                list(29, 1, 0),
                list(30, 2, 2)
            ),
            (42, 43, 65, 126)
        );
    }
}
