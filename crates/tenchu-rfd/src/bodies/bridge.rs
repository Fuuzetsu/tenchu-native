//! Read poses from the remaining stage tasks and publish the sorted actor
//! list, source and contact IDs back to their consumers.
pub(crate) mod shot;
use super::flame::{Flame, Step};
use super::{Bodies, Body, COMPOUND, Contacts, Id, order};
use crate::{
    collision::Stage,
    host::{Memory, op},
};
use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
use glam::Vec3;
use std::collections::BTreeMap;
use tenchu_assets::Result;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Record {
    position: [f32; 4],
    rotation: [f32; 4],
    radius: f32,
    height: f32,
    health: f32,
    damage: f32,
    max_health: f32,
    previous_health: f32,
    impact_duration: i16,
    impact_time: i16,
    distance_squared: f32,
    start: [f32; 4],
    end: [f32; 4],
    segment_radius: f32,
    category: i16,
    flags: u16,
    solid: i8,
    shape: i8,
    kind: i8,
    impact: i8,
    contact: Id,
    source: Id,
    damage_flags: u32,
    serial: u16,
    modes: [u8; 6],
}

impl Record {
    fn init(&mut self, radius: f32, height: f32, category: i16) {
        self.radius = radius;
        self.height = height;
        self.category = category;
        self.flags = 0;
        self.solid = 2;
        self.shape = 0;
        self.source = 0;
        self.contact = 0;
        self.modes[..3].fill(0);
    }

    fn flame(&mut self) {
        self.rotation = [0.; 4];
        self.position = self.rotation;
        self.init(40., -80., 12000);
        self.solid = 0;
        self.shape = super::CYLINDER;
        self.damage_flags = 0xcf0002;
        self.damage = 5.;
        self.serial = 50000;
    }
}

pub(super) fn read(ram: &Memory<'_>, id: Id) -> Result<Body> {
    let record: Record = ram.read(id + 0x20)?;
    Ok(Body {
        position: Vec3::from_slice(&record.position),
        radius: record.radius,
        height: record.height,
        start: Vec3::from_slice(&record.start),
        end: Vec3::from_slice(&record.end),
        category: record.category,
        flags: record.flags,
        solid: record.solid,
        shape: record.shape,
        kind: record.kind,
        impact: record.impact,
        contact: record.contact,
        source: record.source,
        restricted: record.modes[0] & 1 != 0,
        special: record.modes[2] != 0,
        parts: [0; 4],
    })
}

fn publish(ram: &mut Memory<'_>, addr: u32, list: &[Id]) -> Result<()> {
    ram.write(addr, cast_slice(list))?;
    ram.write(addr + size_of_val(list) as u32, &[0; 4])
}

pub(crate) fn stagger(
    ram: &mut Memory<'_>,
    id: Id,
    counter: u32,
    solid: i8,
    shape: i8,
) -> Result<u32> {
    let next = ram.read::<u8>(counter)?.wrapping_add(1);
    let phase = next & 3;
    ram.write(counter, &[next])?;
    let pair = if phase == 0 {
        [solid as u8, shape as u8]
    } else {
        [0, 0]
    };
    ram.write(id + 0x88, &pair)?;
    Ok(phase.into())
}

impl Contacts {
    pub(crate) fn set_player(&mut self, player: u32, actor: u32) {
        self.players[player as usize] = actor;
    }

    pub(crate) fn init_body(
        ram: &mut Memory<'_>,
        address: u32,
        radius: f32,
        height: f32,
        category: i16,
    ) -> Result<()> {
        let mut body = ram.read::<Record>(address + 32)?;
        body.init(radius, height, category);
        ram.write(address + 32, bytes_of(&body))?;
        ram.write(address + 26, &[16])
    }

    pub(crate) fn start_poison(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut crate::pool::Pool,
        tasks: &mut crate::tasks::Tasks,
        [callback, owner, emitter, fields]: [u32; 4],
    ) -> Result<u32> {
        let [rotation, damage, flags] = ram.read::<[u32; 3]>(fields)?;
        let id = tasks.schedule(
            ram,
            pool,
            crate::tasks::Spec {
                callback,
                priority: 23000,
                size: 176,
                label: *b"ge_h",
                alternate: 0,
                group: 16,
            },
        )?;
        let mut body = Record::zeroed();
        body.init(40., 20., 13001);
        body.rotation = ram.read(rotation)?;
        body.damage = f32::from_bits(damage);
        body.damage_flags = flags;
        body.impact_time = 160;
        body.modes[0] = 1;
        ram.write(id + 0x20, bytes_of(&body))?;
        // Damage credit and special contacts still read owner and set stop.
        ram.write(id + 0xa0, bytes_of(&owner))?;
        self.poison.insert(id, super::poison::Contact::new(emitter));
        Ok(id)
    }

    pub(crate) fn step_poison(
        &mut self,
        ram: &mut Memory<'_>,
        actors: &mut crate::actors::Actors,
        blood: &crate::blood::Blood,
        [id, counter, end, _]: [u32; 4],
    ) -> Result<u32> {
        use super::poison::Step;
        let body = self.poison.get_mut(&id).ok_or("Missing RFD poison body")?;
        let stop = end != 0 || ram.read::<u8>(id + 0xa8)? != 0;
        let (life, position) = blood.projectile_slot(ram, body.emitter)?;
        let step = body.tick(stop, life);
        Ok(match step {
            Step::Register | Step::Track => {
                let fresh = step == Step::Register;
                if fresh {
                    ram.write(id + 0x98, bytes_of(&actors.serial()))?;
                    ram.write(id + 0xa9, &[1, 1, 0])?;
                }
                ram.write(id + 0x20, bytes_of(&position))?;
                stagger(ram, id, counter, 0, super::CYLINDER)?;
                u32::from(fresh)
            }
            Step::Remove => {
                ram.write(id + 0xa9, &[0; 3])?;
                2
            }
            Step::Destroy => {
                self.poison.remove(&id);
                3
            }
            Step::Wait => 0,
        })
    }
}

impl Contacts {
    fn pass(
        &mut self,
        stage: &mut Stage,
        ram: &mut Memory<'_>,
        [list, workspace, demo, locks]: [u32; 4],
        swings: Option<&mut [super::Swing]>,
    ) -> Result<()> {
        if demo & 1 != 0 {
            return Ok(());
        }
        let mut bodies = Bodies::new();
        for &id in self
            .players
            .iter()
            .chain(&self.actors)
            .chain(&self.secondary)
        {
            if id == 0 {
                continue;
            }
            let mut body = read(ram, id)?;
            if body.category == COMPOUND {
                body.parts = ram.read(id + 0xc0)?;
                for part in body.parts {
                    if part != 0 {
                        bodies.insert(part, read(ram, part)?);
                    }
                }
            }
            bodies.insert(id, body);
        }
        self.reset(&mut bodies);
        publish(ram, list, &self.actors)?;
        if locks & 8 == 0 {
            let mut probe = None;
            let mut index = None;
            let mut active = std::array::from_fn::<_, { crate::arena::SLOTS }, _>(|_| None);
            if let Some(swings) = swings {
                for ((swing, slot), id) in swings.iter_mut().zip(&mut active).zip(self.players) {
                    if id != 0
                        && bodies[&id].shape == super::SEGMENT
                        && swing.matches(id, ram.read(id + 152)?)
                        && ram.read::<u32>(id + 796)? & 0x1000 != 0
                    {
                        *slot = Some(swing);
                    }
                }
            }
            self.detect(&mut bodies, active, |player, origin, delta| {
                let hit = stage.segment(origin, delta, 0xffffff, delta.length());
                probe = Some((player, delta.length(), hit.map(|h| h.0)));
                if let Some((_, i)) = hit {
                    index = Some(i);
                }
                hit.is_some()
            });
            if let Some((player, radius, point)) = probe {
                let position = match point {
                    Some(p) => p,
                    None => ram.read(player + 0x60)?,
                };
                ram.write(self.stage + 0x20, bytes_of(&position))?;
                ram.write(self.stage + 0x40, bytes_of(&radius))?;
            }
            if let Some(i) = index {
                ram.write(workspace, bytes_of(&i))?;
            }
        }
        for (id, b) in bodies {
            ram.write(id + 0x8a, &[b.kind as u8, b.impact as u8])?;
            ram.write(id + 0x8c, bytes_of(&[b.contact, b.source]))?;
        }
        Ok(())
    }

    fn reserve_list(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut crate::pool::Pool,
        index: usize,
    ) -> Result<()> {
        let count = if index == 0 {
            self.actors.len()
        } else {
            self.secondary.len()
        };
        let size = &mut self.capacity[index];
        if *size as usize > count + 1 {
            return Ok(());
        }
        *size += 16;
        let handle = self.handles[index];
        pool.resize(ram, handle, *size * 4)?;
        let base = ram.read::<u32>(handle)?;
        ram.write(base + (*size - 16) * 4, &[0; 64])
    }

    pub(crate) fn lists(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut crate::pool::Pool,
        service: u32,
        [id, b, c, d]: [u32; 4],
    ) -> Result<u32> {
        match service {
            op::BodyLists => {
                if id == 0 {
                    for handle in self.handles.into_iter().rev() {
                        if handle != 0 {
                            pool.free(ram, handle)?;
                        }
                    }
                }
                *self = Self {
                    stage: id,
                    handles: [b, c],
                    count_addr: d,
                    ..Default::default()
                };
                self.ranges(0., 0.);
                if id != 0 {
                    ram.write(d, &[0; 2])?;
                    self.reserve_list(ram, pool, 0)?;
                    self.reserve_list(ram, pool, 1)?;
                }
            }
            op::BodyActor => {
                if b != 0 {
                    self.reserve_list(ram, pool, 0)?;
                    self.actors.push(id);
                    publish(ram, ram.read(self.handles[0])?, &self.actors)?;
                } else if self.handles[0] != 0 {
                    self.unregister_actor(ram, id, ram.read(self.handles[0])?)?;
                }
                if self.count_addr != 0 {
                    ram.write(self.count_addr, bytes_of(&(self.actors.len() as i16)))?;
                }
            }
            op::BodySecondary => {
                if b != 0 {
                    self.reserve_list(ram, pool, 1)?;
                    self.secondary.push(id);
                    let mut z = BTreeMap::new();
                    for &key in &self.secondary {
                        z.insert(key, ram.read::<f32>(key + 0x28)?);
                    }
                    order(&mut self.secondary, |key| z[&key]);
                } else if let Some(i) = self.secondary.iter().position(|&key| key == id) {
                    self.secondary.remove(i);
                }
            }
            _ => unreachable!(),
        }
        Ok(0)
    }

    pub(crate) fn unregister_actor(
        &mut self,
        ram: &mut Memory<'_>,
        actor: Id,
        list: u32,
    ) -> Result<u32> {
        if let Some(i) = self.actors.iter().position(|&id| id == actor) {
            self.actors.remove(i);
        }
        self.flames.remove(&actor);
        publish(ram, list, &self.actors)?;
        Ok(self.actors.len() as u32)
    }

    pub(crate) fn request(
        &mut self,
        stage: &mut Stage,
        lists: &crate::flames::Lists,
        ram: &mut Memory<'_>,
        op: u32,
        args: [u32; 4],
        swings: Option<&mut [super::Swing]>,
    ) -> Result<u32> {
        let [a, b, c, d] = args;
        match op {
            op::InitBody => {
                Self::init_body(ram, a, f32::from_bits(b), f32::from_bits(c), d as i16)?;
            }
            op::BodyStartFlame => {
                let mut body: Record = ram.read(a + 0x20)?;
                body.flame();
                ram.write(a + 0x20, bytes_of(&body))?;
                self.flames.insert(a, Flame::new(b as i16, c != 0));
            }
            op::BodyStepFlame => {
                let fire = self.flames.get_mut(&a).ok_or("Missing RFD flame contact")?;
                match fire.step() {
                    Step::Wait => {}
                    Step::Disable => ram.write(a + 0x89, &[0])?,
                    Step::Move(index) => {
                        let list = if fire.torches {
                            &lists.groups[0]
                        } else {
                            &lists.contacts
                        };
                        let point = list.positions[index].extend(1.).to_array();
                        ram.write(a + 0x20, bytes_of(&point))?;
                    }
                }
            }
            op::BodyStagger => return stagger(ram, a, b, c as i8, d as i8),
            op::BodyRanges => self.ranges(f32::from_bits(a), f32::from_bits(b)),
            op::BodyPlayer => self.set_player(a, b),
            op::BodyFind => {
                if c < 2 {
                    if let Some((id, category)) = self.find(a, c == 1, |id| read(ram, id))? {
                        ram.write(b, bytes_of(&category))?;
                        return Ok(id);
                    }
                } else if d & 0x200000 == 0 {
                    let (player, category) = self
                        .player_contact(ram, a, (c - 2) as usize)?
                        .unwrap_or_default();
                    ram.write(b, bytes_of(&category))?;
                    return Ok(player);
                }
            }
            op::BodyPass => self.pass(stage, ram, args, swings)?,
            _ => unreachable!(),
        }
        Ok(0)
    }
}

#[test]
fn adding_the_sixteenth_body_moves_the_list_and_preserves_the_sentinel() -> Result<()> {
    let mut ram = Memory(&mut [0; 4096]);
    let mut pool = crate::pool::Pool::default();
    pool.request(&mut ram, op::InitPool, [256, 2048, 32, 8])?;
    let mut bodies = Contacts::default();
    bodies.lists(&mut ram, &mut pool, op::BodyLists, [128, 32, 36, 40])?;
    let old = ram.read::<u32>(32)?;
    for id in 1..=15 {
        bodies.lists(&mut ram, &mut pool, op::BodyActor, [id, 1, 0, 0])?;
    }
    assert_eq!(ram.read::<u32>(32)?, old);
    bodies.lists(&mut ram, &mut pool, op::BodyActor, [16, 1, 0, 0])?;
    let new = ram.read::<u32>(32)?;
    assert_ne!(new, old);
    assert_eq!(ram.read::<[u32; 3]>(new + 56)?, [15, 16, 0]);
    bodies.lists(&mut ram, &mut pool, op::BodyActor, [15, 0, 0, 0])?;
    assert_eq!(ram.read::<[u32; 3]>(new + 52)?, [14, 16, 0]);
    assert_eq!(ram.read::<i16>(40)?, 15);
    bodies.lists(&mut ram, &mut pool, op::BodyLists, [0; 4])?;
    assert_eq!(ram.read::<[u32; 2]>(32)?, [0, 0]);
    Ok(())
}
