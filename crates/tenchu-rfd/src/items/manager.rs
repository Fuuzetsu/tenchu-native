//! The 64 stage slots stay linked while older effects and projectiles
//! still refer to them. Allocation pushes at the front, updates walk
//! from the back, and a released slot retains its previous link.
use super::world::{FLAGS, OWNER, PHASE, RESERVED, RETIRE};
use crate::{
    actors::flags,
    host::{Memory, op},
    pool::Pool,
    random::Random,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

pub(super) const PREV: u32 = 12;
pub(super) const NEXT: u32 = 16;
const HEADER: u32 = 32;
pub(super) const CONTACT_INDEX: u32 = HEADER + std::mem::offset_of!(Manager, contact) as u32;
pub(super) const FLOOR_CHECKED: u32 = HEADER + std::mem::offset_of!(Manager, floor) as u32;
const SLOTS: u32 = 64;
const STRIDE: u32 = 744;
const TRAILS: u32 = SLOTS + STRIDE * 64;
const TRAIL_SIZE: u32 = crate::effects::trail::SIZE;
const RING: u32 = TRAILS + TRAIL_SIZE * 16;
const DELAYS: u32 = RING + 4 * 16;
const SIZE: u32 = DELAYS + 16;
const KEEP: u32 = 1;
const TRACKED: u32 = 0x2000;
const ALERT: u16 = 0x8000;
const COMPOUND: u32 = 716;
const PARTS: u32 = 192;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Manager {
    first: u32,
    last: u32,
    available: u32,
    count: i16,
    ring: i16,
    phase: u16,
    rice: i16,
    uses: i8,
    frame: u8,
    contact: u8,
    floor: u8,
    source: u32,
    time: i16,
    flags: u16,
}

pub(crate) fn alert_active(ram: &Memory<'_>, manager: u32) -> Result<bool> {
    Ok(manager != 0
        && ram.read::<u16>(manager + HEADER + std::mem::offset_of!(Manager, flags) as u32)? & ALERT
            != 0)
}

pub(crate) fn effect_active(ram: &Memory<'_>, manager: u32) -> Result<bool> {
    Ok(manager != 0
        && ram.read::<i16>(manager + HEADER + std::mem::offset_of!(Manager, time) as u32)? != 0)
}

pub(super) fn next_rice_color(ram: &mut Memory<'_>, manager: u32) -> Result<usize> {
    let at = manager + HEADER + std::mem::offset_of!(Manager, rice) as u32;
    let next = ram.read::<i16>(at)?.wrapping_add(1);
    let next = if next > 99 { 0 } else { next };
    ram.write(at, bytes_of(&next))?;
    Ok(next.rem_euclid(5) as usize)
}

pub(super) fn last(ram: &Memory<'_>, manager: u32) -> Result<u32> {
    Ok(ram.read::<Manager>(manager + HEADER)?.last)
}

pub(crate) fn remove_code(ram: &mut Memory<'_>, manager: u32, code: i32) -> Result<()> {
    let mut item = last(ram, manager)?;
    while item != 0 {
        if i32::from(ram.read::<i16>(item + super::world::CATEGORY)?) == code {
            super::world::retire(ram, item)?;
        }
        item = ram.read(item + PREV)?;
    }
    Ok(())
}

pub(super) fn first(ram: &Memory<'_>, manager: u32) -> Result<(u32, i16)> {
    let state = ram.read::<Manager>(manager + HEADER)?;
    Ok((state.first, state.count))
}

pub(crate) fn create(
    ram: &mut Memory<'_>,
    pool: &mut Pool,
    tasks: &mut Tasks,
    [callback, alternate, definition, region]: [u32; 4],
) -> Result<u32> {
    let task = tasks.schedule(
        ram,
        pool,
        Spec {
            callback,
            priority: 10000,
            size: SIZE,
            label: *b"Item",
            alternate,
            group: 17,
        },
    )?;
    let mut slot = task + SLOTS;
    let manager = Manager {
        available: slot,
        ..Manager::zeroed()
    };
    ram.write(task + HEADER, bytes_of(&manager))?;
    ram.write(task + RING, &[0; 80])?;
    for _ in 0..63 {
        ram.write(slot + NEXT, bytes_of(&(slot + STRIDE)))?;
        slot += STRIDE;
    }
    ram.write(slot + NEXT, &[0; 4])?;
    let offset = if crate::save::default_layout(region) {
        0xdf20u32
    } else {
        0x4be0
    };
    ram.write(definition, bytes_of(&offset))?;
    Ok(task)
}

fn mark_oldest(ram: &mut Memory<'_>, mut item: u32) -> Result<()> {
    for _ in 0..64 {
        if item == 0 {
            break;
        }
        let state = ram.read::<u32>(item + FLAGS)?;
        if state & (KEEP | RETIRE | RESERVED) == 0 {
            if ram.read::<i16>(item + 132)? == 10008 {
                let parent = ram.read::<u32>(item + COMPOUND)?;
                if parent != 0 {
                    let mut parts = ram.read::<[u32; 4]>(parent + PARTS)?;
                    for part in &mut parts {
                        if *part == item {
                            *part = 0;
                        }
                    }
                    ram.write(parent + PARTS, bytes_of(&parts))?;
                }
            }
            ram.write(item + FLAGS, bytes_of(&(state | RETIRE)))?;
            break;
        }
        item = ram.read(item + PREV)?;
    }
    Ok(())
}

impl Manager {
    fn allocate(
        &mut self,
        ram: &mut Memory<'_>,
        update: u32,
        draw: u32,
        state: u32,
    ) -> Result<u32> {
        // The victim stays allocated until its shutdown callback.
        if self.count >= 60 {
            mark_oldest(ram, self.last)?;
        }
        let item = self.available;
        if item == 0 {
            return Ok(0);
        }
        self.available = ram.read(item + NEXT)?;
        ram.write(item + PREV, bytes_of(&[0, self.first]))?;
        if self.first != 0 {
            ram.write(self.first + PREV, bytes_of(&item))?;
        } else {
            self.last = item;
        }
        self.first = item;
        ram.write(item, bytes_of(&[update, draw]))?;
        ram.write(item + PHASE, &[0; 2])?;
        ram.write(item + OWNER, &[0; 4])?;
        ram.write(item + FLAGS, bytes_of(&(state & 0xffff)))?;
        self.count = self.count.wrapping_add(1);
        Ok(item)
    }

    fn release(&mut self, ram: &mut Memory<'_>, item: u32) -> Result<()> {
        if item == 0 {
            return Ok(());
        }
        let [prev, next] = ram.read::<[u32; 2]>(item + PREV)?;
        if prev != 0 {
            ram.write(prev + NEXT, bytes_of(&next))?;
        } else {
            self.first = next;
        }
        if next != 0 {
            ram.write(next + PREV, bytes_of(&prev))?;
        } else {
            self.last = prev;
        }
        ram.write(item + NEXT, bytes_of(&self.available))?;
        self.available = item;
        self.count = self.count.wrapping_sub(1);
        Ok(())
    }

    fn track(&mut self, ram: &mut Memory<'_>, manager: u32, item: u32) -> Result<u32> {
        self.ring = (self.ring + 1) & 15;
        let index = self.ring as u32;
        let slot = manager + RING + 4 * index;
        let previous = ram.read::<u32>(slot)?;
        if previous != 0 {
            flags(ram, previous + FLAGS, TRACKED, 0)?;
        }
        ram.write(slot, bytes_of(&item))?;
        flags(ram, item + FLAGS, 0, TRACKED)?;
        Ok(index)
    }

    fn begin(&mut self, ram: &mut Memory<'_>, manager: u32, alert: u32) -> Result<()> {
        let mut delays = ram.read::<[i16; 8]>(manager + DELAYS)?;
        for delay in &mut delays {
            if *delay > 0 {
                *delay -= 1;
            }
        }
        ram.write(manager + DELAYS, bytes_of(&delays))?;
        if self.time > 0 {
            self.time -= 1;
        }
        if alert != 2 {
            self.flags &= !ALERT;
        }
        self.frame = self.frame.wrapping_add(1);
        self.contact = self.frame;
        self.floor = 0;
        Ok(())
    }
}

pub(super) fn trail(ram: &mut Memory<'_>, task: u32, item: u32, slot: u32) -> Result<()> {
    let mut manager: Manager = ram.read(task + HEADER)?;
    let index = manager.track(ram, task, item)?;
    ram.write(task + HEADER, bytes_of(&manager))?;
    ram.write(item + slot, bytes_of(&(index as i16)))?;
    let trail = task + TRAILS + index * TRAIL_SIZE;
    crate::effects::trail::start(
        ram,
        trail,
        [[-2., 0., 0., 1.], [2., 0., 0., 1.]],
        [[32., 32., 32., 128.], [32., 32., 32., 0.]],
    )
}

pub(super) fn untrack(ram: &mut Memory<'_>, manager: u32, item: u32, index: i16) -> Result<()> {
    if ram.read::<u32>(item + FLAGS)? & TRACKED != 0 {
        flags(ram, item + FLAGS, TRACKED, 0)?;
        let slot = (manager + RING).wrapping_add_signed(4 * i32::from(index));
        ram.write(slot, &[0; 4])?;
    }
    Ok(())
}

pub(super) fn allocate(
    ram: &mut Memory<'_>,
    task: u32,
    update: u32,
    draw: u32,
    state: u32,
) -> Result<u32> {
    if task == 0 {
        return Ok(0);
    }
    let mut manager: Manager = ram.read(task + HEADER)?;
    let item = manager.allocate(ram, update, draw, state)?;
    ram.write(task + HEADER, bytes_of(&manager))?;
    Ok(item)
}

pub(super) fn release(ram: &mut Memory<'_>, task: u32, item: u32) -> Result<()> {
    if task == 0 {
        return Ok(());
    }
    let mut manager: Manager = ram.read(task + HEADER)?;
    manager.release(ram, item)?;
    ram.write(task + HEADER, bytes_of(&manager))
}

pub(crate) fn request(
    ram: &mut Memory<'_>,
    rng: &mut Random,
    op: u32,
    [task, b, c, d]: [u32; 4],
) -> Result<u32> {
    if task == 0 {
        return Ok(0);
    }
    match op {
        op::AllocateItem => return allocate(ram, task, b, c, d),
        op::ReleaseItem => {
            if c != 0 {
                ram.write(b + PHASE, bytes_of(&3i16))?;
            }
            release(ram, task, b)?;
            return Ok(0);
        }
        _ => {}
    }
    let mut manager: Manager = ram.read(task + HEADER)?;
    let mut result = 0;
    match op {
        op::BeginItems => {
            manager.begin(ram, task, b)?;
            result = manager.last;
        }
        op::FinishItems => {
            manager.uses = 0;
            if manager.phase == 0 && b != 0 {
                manager.phase = 1;
            }
            if manager.phase == 1 && manager.count == 0 {
                Tasks::destroy(ram, task)?;
                result = 1;
            }
        }
        op::TrackItem => result = manager.track(ram, task, b)?,
        op::UntrackItem => untrack(ram, task, b, c as i16)?,
        op::SetItemEffect => {
            manager.time = b as i16;
            manager.source = c;
        }
        op::ItemEffect => return Ok(manager.time as u32),
        op::ItemAlertActive => return Ok(u32::from(manager.flags & ALERT)),
        op::ItemSound | op::ItemAlert => {
            let channel = if op == op::ItemAlert {
                4 + u32::from(b != 0)
            } else {
                b
            };
            if channel >= 8 || ram.read::<i16>(task + DELAYS + 2 * channel)? != 0 {
                return Ok(0);
            }
            if op == op::ItemSound {
                return Ok(1);
            }
            let sound = rng.below(3) as u16;
            manager.flags = sound;
            let delay = if sound == 0 { 40 } else { 100 };
            result = (delay << 16) | (0xd8f + u32::from(sound));
        }
        op::FinishItemSound => {
            let channel = b & 7;
            let delay = i32::from(c as i16);
            let ticks = if d != 0 { delay * 50 / 60 } else { delay };
            ram.write(task + DELAYS + 2 * channel, bytes_of(&(ticks as i16)))?;
            if b & u32::from(ALERT) != 0 {
                manager.flags |= ALERT;
            }
        }
        _ => unreachable!(),
    }
    ram.write(task + HEADER, bytes_of(&manager))?;
    Ok(result)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn full_pool_marks_an_eligible_item_but_waits_for_release_to_reuse_it() -> Result<()> {
        let mut ram = Memory(&mut [0; 4096]);
        let mut manager = Manager {
            count: 61,
            ..Manager::zeroed()
        };
        let mut push = |state| {
            manager.available = 128 + u32::from(manager.count as u16 - 61) * STRIDE;
            manager.allocate(&mut ram, 1, 2, state)
        };
        let oldest = push(KEEP)?;
        let victim = push(RESERVED)?;
        let newest = push(0)?;
        ram.write(victim + FLAGS, &[0; 4])?;
        assert_eq!(manager.allocate(&mut ram, 1, 2, 0)?, 0);
        assert_eq!(ram.read::<u32>(victim + FLAGS)?, RETIRE);
        assert_eq!(manager.last, oldest);
        assert_eq!(manager.count, 64);
        manager.release(&mut ram, victim)?;
        assert_eq!(ram.read::<u32>(oldest + PREV)?, newest);
        assert_eq!(ram.read::<u32>(victim + PREV)?, newest);
        assert_eq!(manager.allocate(&mut ram, 3, 4, 0)?, victim);
        assert_eq!(ram.read::<u32>(newest + FLAGS)?, RETIRE);
        assert_eq!(manager.first, victim);
        Ok(())
    }
}
