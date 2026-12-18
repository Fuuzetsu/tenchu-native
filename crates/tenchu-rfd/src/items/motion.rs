//! A thrown item first slides against the stage mesh. The height map then
//! clips X and Z independently, using the corrected X for the Z pass.
use super::world::{FLAGS, POSITION};
use crate::{
    collision::Stage,
    host::Memory,
    terrain::{Push, Terrain, normalize},
};
use bytemuck::bytes_of;
use glam::Vec3;
use tenchu_assets::Result;

pub(crate) const WALL: u32 = 1;
pub(crate) const FLOOR: u32 = 2;
pub(crate) const CEILING: u32 = 4;
pub(super) const SPECIAL_FLOOR: u32 = 0x20000;
pub(super) const SPECIAL_WALL: u32 = 0x40000;

pub(crate) struct Motion<'a> {
    pub stage: &'a mut Stage,
    pub terrain: &'a Terrain,
    pub spacing: f32,
    pub index: u32,
}

struct Sweep {
    origin: Vec3,
    step: Vec3,
    output: Vec3,
    radius: f32,
    offset: f32,
    flags: u32,
    hit: u32,
    sum: Vec3,
    has_normal: bool,
}

impl Sweep {
    fn faces(&mut self, stage: &mut Stage) -> Option<u32> {
        let reach = (self.step.x * self.step.x + self.step.z * self.step.z).sqrt() + self.radius;
        let mut push = Push::default();
        let mut index = None;
        for face in stage.wall_contacts(self.origin, self.step, self.radius, 0x60000, false) {
            let direct = face.index.is_some();
            if direct {
                index = face.index;
            } else if self.radius <= face.distance {
                continue;
            }
            let n = face.normal;
            let special = face.flags & 0x400000 != 0;
            if face.flags & 0x20000 != 0 {
                if special {
                    self.flags |= SPECIAL_FLOOR;
                }
                self.output.y = face.point.y - self.offset;
                self.step.y = 0.;
                self.hit |= FLOOR;
                if n.y > -0.7 {
                    self.sum += n;
                    self.has_normal = true;
                    if direct {
                        break;
                    }
                }
            } else {
                if special {
                    self.flags |= SPECIAL_WALL;
                }
                if n.y > 0.1 && (direct || self.step.y < 0.) {
                    self.step.y = if direct { 0. } else { 1. };
                    self.sum.y += 1.;
                    self.hit |= CEILING;
                } else {
                    self.sum += n;
                    self.has_normal = true;
                    let depth = reach - face.distance;
                    push.add(n.x * depth, n.z * depth);
                    let against = |v: f32, n: f32| v > 0. && n < 0. || v < 0. && n > 0.;
                    if direct || against(self.step.x, n.x) || against(self.step.z, n.z) {
                        self.hit |= WALL;
                    }
                }
            }
        }
        if self.hit & (WALL | CEILING) != 0 {
            let [x, z] = push.sum();
            self.step.x += x;
            self.step.z += z;
        }
        index
    }

    fn axis(&mut self, terrain: &Terrain, spacing: f32, mut p: Vec3, axis: usize) {
        let (along, across) = if axis == 0 { (1, 2) } else { (2, 1) };
        let cross = 2 - axis;
        let start = self.origin[axis];
        let negative = self.step[axis] < 0.;
        let side = if negative { -self.radius } else { self.radius };
        p[axis] = start - side;
        let end = start + side + self.step[axis];
        let past = |a: f32, b: f32| if negative { a < b } else { a > b };
        let mut last = false;
        loop {
            if let Some((mask, edge, normal)) = terrain.item_edges(p, spacing) {
                let facing = if negative {
                    normal[axis] >= 0.
                } else {
                    normal[axis] <= 0.
                };
                let distance = edge[axis] - start;
                let inside = mask & (along << 2) != 0;
                if inside && !facing {
                    if past(distance + side, self.step[axis]) {
                        self.step[axis] = distance + side;
                    }
                    break;
                }
                if mask & along != 0 {
                    if facing {
                        if inside || !past(edge[axis], end) {
                            self.step[axis] = distance - side;
                            self.sum[axis] += normal[axis];
                            self.has_normal = true;
                            self.hit |= WALL;
                        }
                        break;
                    }
                } else if mask & (across << 2) != 0 {
                    self.step[axis] = 0.;
                    self.sum[axis] += if negative { 1. } else { -1. };
                    self.sum[cross] += normal[cross];
                    self.has_normal = true;
                    // The same corner is a floor contact during the Z sweep.
                    self.hit |= if axis == 0 { WALL } else { FLOOR };
                    break;
                }
            }
            if last {
                break;
            }
            let next = p[axis] + if negative { -spacing } else { spacing };
            if past(next, end) || next == p[axis] || !end.is_finite() {
                last = true;
                p[axis] = end;
            } else {
                p[axis] = next;
            }
        }
    }

    fn ground(&mut self, terrain: &Terrain, spacing: f32) {
        let mut p = self.origin;
        if self.hit & FLOOR != 0 {
            p.y = self.output.y;
        }
        self.axis(terrain, spacing, p, 0);
        p.x += self.step.x;
        self.axis(terrain, spacing, p, 2);
        if self.hit & FLOOR == 0 {
            self.step.y -= self.offset;
        }
        self.output += self.step;
        let mut sample = self.output;
        sample.y += self.offset;
        if let Some(y) = terrain.item_floor(sample, spacing) {
            self.output.y = y - self.offset;
            self.hit |= FLOOR;
        }
        if self.hit & FLOOR != 0 {
            self.flags &= !SPECIAL_WALL;
        }
    }
}

impl Motion<'_> {
    pub(crate) fn advance(
        &mut self,
        ram: &mut Memory<'_>,
        item: u32,
        step: Vec3,
        offset: f32,
        out: u32,
        normal: u32,
    ) -> Result<u32> {
        let (hit, contact) = self.sweep(ram, item, step, offset, out)?;
        if let Some(direction) = contact {
            ram.write(normal, bytes_of(&direction.to_array()))?;
        }
        Ok(hit)
    }

    pub(super) fn sweep(
        &mut self,
        ram: &mut Memory<'_>,
        item: u32,
        mut step: Vec3,
        offset: f32,
        out: u32,
    ) -> Result<(u32, Option<Vec3>)> {
        if self.spacing <= 0. {
            return Err("Invalid RFD item grid spacing".into());
        }
        let output = Vec3::from_array(ram.read(item + POSITION)?);
        let mut origin = output;
        origin.y -= 10.;
        ram.write(item + POSITION + 4, bytes_of(&origin.y))?;
        step.y += offset;
        // The original short store leaves both special-surface bits intact.
        let mut sweep = Sweep {
            origin,
            step,
            output,
            offset,
            radius: ram.read(item + 64)?,
            flags: ram.read(item + FLAGS)?,
            hit: 0,
            sum: Vec3::ZERO,
            has_normal: false,
        };
        if let Some(index) = sweep.faces(self.stage) {
            ram.write(self.index, bytes_of(&index))?;
        }
        sweep.ground(self.terrain, self.spacing);
        ram.write(item + FLAGS, bytes_of(&sweep.flags))?;
        ram.write(out, bytes_of(&sweep.output.extend(1.).to_array()))?;
        Ok((sweep.hit, sweep.has_normal.then(|| normalize(sweep.sum))))
    }
}

pub(crate) fn request(
    ram: &mut Memory<'_>,
    stage: &mut Stage,
    terrain: &Terrain,
    [item, address, index, spacing]: [u32; 4],
) -> Result<u32> {
    let [delta, out, normal, offset] = ram.read::<[u32; 4]>(address)?;
    let step = Vec3::from_array(ram.read(delta)?);
    Motion {
        stage,
        terrain,
        index,
        spacing: f32::from_bits(spacing),
    }
    .advance(ram, item, step, f32::from_bits(offset), out, normal)
}
