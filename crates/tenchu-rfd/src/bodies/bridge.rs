//! Read poses from the remaining stage tasks and publish the sorted actor
//! list, source and contact IDs back to their consumers.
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
    history: [u32; 4],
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

fn read(ram: &Memory<'_>, id: Id) -> Result<Body> {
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

impl Contacts {
    fn pass(
        &mut self,
        stage: &mut Stage,
        ram: &mut Memory<'_>,
        [list, workspace, demo, locks]: [u32; 4],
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
            self.detect(&mut bodies, |player, origin, delta| {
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

    pub(crate) fn request(
        &mut self,
        stage: &mut Stage,
        lists: &crate::flames::Lists,
        ram: &mut Memory<'_>,
        op: u32,
        args: [u32; 4],
    ) -> Result<u32> {
        let [a, b, c, d] = args;
        match op {
            op::InitBody => {
                let mut body = ram.read::<Record>(a + 0x20)?;
                body.init(f32::from_bits(b), f32::from_bits(c), d as i16);
                ram.write(a + 0x20, bytes_of(&body))?;
                ram.write(a + 0x1a, &[16])?;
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
            op::BodyLists => {
                *self = Self {
                    stage: a,
                    ..Default::default()
                };
                self.ranges(0., 0.);
            }
            op::BodyRanges => self.ranges(f32::from_bits(a), f32::from_bits(b)),
            op::BodyPlayer => self.players[a as usize] = b,
            op::BodyActor | op::BodySecondary => {
                let list = if op == op::BodyActor {
                    &mut self.actors
                } else {
                    &mut self.secondary
                };
                if b != 0 {
                    list.push(a);
                } else if let Some(i) = list.iter().position(|&id| id == a) {
                    list.remove(i);
                }
                if op == op::BodyActor {
                    if b == 0 {
                        self.flames.remove(&a);
                    }
                    publish(ram, c, list)?;
                } else if b != 0 {
                    let mut z = BTreeMap::new();
                    for &id in list.iter() {
                        z.insert(id, ram.read::<f32>(id + 0x28)?);
                    }
                    order(list, |key| z[&key]);
                }
                return Ok(list.len() as u32);
            }
            op::BodyFind => {
                if c < 2 {
                    if let Some((id, category)) = self.find(a, c == 1, |id| read(ram, id))? {
                        ram.write(b, bytes_of(&category))?;
                        return Ok(id);
                    }
                } else if d & 0x200000 == 0 {
                    let player = self.players[(c - 2) as usize];
                    let mut category = 0;
                    if player != 0 {
                        let body = read(ram, player)?;
                        if read(ram, a)?.overlaps(&body) {
                            category = body.category;
                        }
                    }
                    ram.write(b, bytes_of(&category))?;
                    if category != 0 {
                        return Ok(player);
                    }
                }
            }
            op::BodyPass => self.pass(stage, ram, args)?,
            _ => unreachable!(),
        }
        Ok(0)
    }
}
