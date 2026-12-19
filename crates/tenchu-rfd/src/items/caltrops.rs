//! Four independently moving caltrops share a collision cylinder once
//! they settle. The cylinder is rebuilt when a piece disappears.
use super::{
    manager,
    spawn::{self, Factory},
    world::*,
};
use crate::{
    actors::Actors,
    bodies::{self, Contacts},
    host::{Memory, op},
    random::Random,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

const PARTS: u32 = 192;
const SERIAL: u32 = 152;
const SCATTER: u32 = 712;
const COMPOUND: u32 = 716;
const SETTLED: u32 = 720;
const PART: u32 = 724;
const REGISTER: u32 = 1;
const RETIRE_GROUP: u32 = 2;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Group {
    parts: [u32; 4],
    owner: u32,
    model: u32,
    mode: i32,
    released: i32,
    angle: f32,
    next: i32,
    expected: i32,
    registered: i32,
}

impl Factory {
    pub(crate) fn caltrops(
        &self,
        ram: &mut Memory<'_>,
        actors: &mut Actors,
        owner: u32,
        model: u32,
        mode: i32,
        released: bool,
    ) -> Result<u32> {
        let group = manager::allocate(ram, self.manager, self.caltrops, self.caltrops, 1)?;
        if group != 0 {
            ram.write(group + SERIAL, bytes_of(&actors.serial()))?;
            ram.write(
                group + PARTS,
                bytes_of(&[0, 0, 0, 0, owner, model, mode as u32, released as u32]),
            )?;
        }
        Ok(group)
    }
}

impl Group {
    fn pieces(&self) -> impl Iterator<Item = u32> + '_ {
        self.parts.iter().copied().filter(|&part| part != 0)
    }

    fn add(
        &mut self,
        ram: &mut Memory<'_>,
        actors: &mut Actors,
        factory: &Factory,
        id: u32,
    ) -> Result<()> {
        let part = factory.spawn(ram, self.owner, 10008, self.mode)?;
        let slot = self
            .parts
            .get_mut(self.next as usize)
            .ok_or("Invalid RFD caltrop slot")?;
        *slot = part;
        if part != 0 {
            ram.write(part + PART, bytes_of(&[self.next as i16, self.mode as i16]))?;
            ram.write(part + SCATTER, bytes_of(&self.angle))?;
            ram.write(part + SETTLED, &[0; 4])?;
            ram.write(part + COMPOUND, bytes_of(&id))?;
            ram.write(part + SERIAL, bytes_of(&actors.serial()))?;
        }
        // A failed allocation still counts toward the settlement threshold.
        self.next += 1;
        Ok(())
    }

    fn enclose(&mut self, ram: &mut Memory<'_>, id: u32) -> Result<u32> {
        let mut low = [1_000_000f32; 3];
        let mut high = [-1_000_000f32; 3];
        let mut total = 0;
        for part in self.pieces() {
            let position = ram.read::<[f32; 3]>(part + POSITION)?;
            for i in 0..3 {
                if low[i] > position[i] {
                    low[i] = position[i];
                }
                if position[i] > high[i] {
                    high[i] = position[i];
                }
            }
            total += 1;
        }
        if total != 0 {
            self.expected = total;
            let dx = high[0] - low[0];
            let dz = high[2] - low[2];
            let midpoint = [low[0] + dx * 0.5, high[1], low[2] + dz * 0.5, 1.];
            ram.write(id + POSITION, bytes_of(&[midpoint, [0., 0., 0., 1.]]))?;
            let radius = (dx * dx + dz * dz).sqrt() * 0.5;
            Contacts::init_body(ram, id, radius, low[1] - high[1] - 10., 10008)?;
        }
        ram.write(id + 136, &[0, 2])?;
        let flags = ram.read::<u16>(id + 134)?;
        ram.write(id + 134, bytes_of(&(flags | 4)))?;
        ram.write(id + 148, bytes_of(&0x50000u32))?;
        ram.write(id + 76, bytes_of(&3f32))?;
        if self.registered != 0 {
            return Ok(0);
        }
        self.registered = 1;
        Ok(REGISTER)
    }

    fn advance(
        &mut self,
        ram: &mut Memory<'_>,
        actors: &mut Actors,
        rng: &mut Random,
        factory: &Factory,
        id: u32,
    ) -> Result<u32> {
        let mut phase = ram.read::<i16>(id + PHASE)?;
        let mut result = 0;
        match phase {
            0..=6 => {
                if phase == 0 {
                    self.angle = match rng.below(3) {
                        1 => 0.34906587,
                        2 => -0.34906587,
                        _ => 0.,
                    };
                    self.registered = 0;
                    self.next = 0;
                }
                if phase & 1 == 0 {
                    self.add(ram, actors, factory, id)?;
                }
                phase += 1;
            }
            7 if self.released == 0 => return Ok(0),
            7 | 8 => {
                for part in self.pieces() {
                    spawn::release(ram, part, factory.definitions)?;
                }
                self.expected = self.next;
                self.next = 0;
                phase = 9;
            }
            9 | 10 => {
                if phase == 9 {
                    let mut settled = 0;
                    for part in self.pieces() {
                        settled += i32::from(ram.read::<i32>(part + SETTLED)? != 0);
                    }
                    if settled != self.expected {
                        return Ok(0);
                    }
                }
                result = self.enclose(ram, id)?;
                phase = 11;
            }
            11 => {
                bodies::stagger(ram, id, factory.manager + manager::CONTACT_INDEX, 0, 2)?;
                let remaining = self.pieces().count() as i32;
                if remaining == 0 {
                    return Ok(RETIRE_GROUP);
                }
                if self.expected != remaining {
                    phase = 10;
                }
            }
            _ => return Ok(0),
        }
        ram.write(id + PHASE, bytes_of(&phase))?;
        Ok(result)
    }
}

pub(crate) fn release_group(ram: &mut Memory<'_>, group: u32) -> Result<()> {
    ram.write(
        group + PARTS + std::mem::offset_of!(Group, released) as u32,
        bytes_of(&1i32),
    )
}

pub(crate) fn request(
    ram: &mut Memory<'_>,
    actors: &mut Actors,
    rng: &mut Random,
    op: u32,
    [context, id, c, d]: [u32; 4],
) -> Result<u32> {
    let factory: Factory = ram.read(context)?;
    if op == op::CreateCaltrops {
        return factory.caltrops(ram, actors, id, c, d as i32, false);
    }
    let mut group: Group = ram.read(id + PARTS)?;
    if c != 0 {
        for part in group.pieces() {
            ram.write(part + COMPOUND, &[0; 4])?;
        }
        return Ok(RETIRE_GROUP);
    }
    let result = group.advance(ram, actors, rng, &factory, id)?;
    ram.write(id + PARTS, bytes_of(&group))?;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn removing_a_piece_resizes_the_body_without_registering_it_again() -> Result<()> {
        let mut ram = Memory(&mut [0; 4096]);
        let mut group = Group {
            parts: [1024, 2048, 0, 0],
            ..Group::zeroed()
        };
        ram.write(1024 + POSITION, bytes_of(&[-6f32, -5., 3.]))?;
        ram.write(2048 + POSITION, bytes_of(&[0f32, 20., -5.]))?;
        assert_eq!(group.enclose(&mut ram, 64)?, REGISTER);
        assert_eq!(ram.read::<[f32; 3]>(64 + POSITION)?, [-3., 20., -1.]);
        assert_eq!(ram.read::<[f32; 2]>(64 + 64)?, [5., -35.]);
        group.parts[1] = 0;
        assert_eq!(group.enclose(&mut ram, 64)?, 0);
        assert_eq!(ram.read::<[f32; 2]>(64 + 64)?, [0., -10.]);
        Ok(())
    }
}
