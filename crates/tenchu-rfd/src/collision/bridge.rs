//! Convert face references and returned records for the remaining actor
//! tasks. Untouched result fields retain the caller's previous values.
use super::{
    Arc, Group, Stage, Triangle, Vector,
    trace::{Search, Trace},
    xyz,
};
use crate::host::{Memory, op};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Face {
    a: Vector,
    b: Vector,
    c: Vector,
    normal: Vector,
    stored: Vector,
    flags: u32,
    reserved: [u32; 3],
}

impl Face {
    fn set(&mut self, t: &Triangle) {
        self.a = t.a;
        self.b = t.b;
        self.c = t.c;
        self.normal = t.face_normal().extend(0.0).to_array();
        self.stored = t.normal;
        self.flags = t.flags();
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct ResultRecord {
    normal_point: Vector,
    point: Vector,
    index: u32,
    distance: f32,
    normal_distance: f32,
    count: i16,
    normal_count: i16,
    normal_face: Face,
    face: Face,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Query {
    origin: Vector,
    delta: Vector,
    radius: f32,
    mask: u32,
    exclude: u32,
    mode: u32,
    strict: i32,
    capacity: i32,
    count: u32,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct ListEntry {
    point: Vector,
    address: u32,
    distance: f32,
    index: u32,
}

impl super::trace::Contacts<'_> {
    pub(super) fn store(
        &self,
        ram: &mut Memory<'_>,
        address: u32,
        index: u32,
        publish: bool,
    ) -> Result<()> {
        // The nearest-line variant leaves the index in the shared
        // packet workspace unchanged, even when the triangle changes.
        if publish && let Some(hit) = self.line {
            ram.write(index, bytes_of(&(hit.index as u32)))?;
        }
        if address != 0 {
            let mut result: ResultRecord = ram.read(address)?;
            result.count = i16::from(self.line.is_some());
            result.normal_count = i16::from(self.normal.is_some());
            if let Some(hit) = self.line {
                result.point = hit.point;
                result.distance = hit.distance;
                result.index = ram.read(index)?;
                result.face.set(hit.triangle);
            }
            if let Some(hit) = self.normal {
                result.normal_point = hit.point;
                result.normal_distance = hit.distance;
                result.normal_face.set(hit.triangle);
            }
            ram.write(address, bytes_of(&result))?;
        }
        Ok(())
    }
}

impl Stage {
    pub(crate) fn set_group_disabled(
        &mut self,
        ram: &mut Memory<'_>,
        geometry: u32,
        disabled: bool,
    ) -> Result<()> {
        let flags = ram.read::<u8>(geometry + 2)?;
        ram.write(
            geometry + 2,
            &[if disabled { flags | 16 } else { flags & !16 }],
        )?;
        self.disable_group(geometry, disabled)
    }

    fn disable_group(&mut self, address: u32, disabled: bool) -> Result<()> {
        let group = self.group(address)?;
        if group.disabled != disabled {
            group.disabled = disabled;
            self.revision = self.revision.wrapping_add(1);
        }
        Ok(())
    }

    fn group(&mut self, address: u32) -> Result<&mut Group> {
        let offset = address.wrapping_sub(self.base);
        Arc::make_mut(&mut self.scene)
            .groups
            .iter_mut()
            .find(|group| group.offset == offset)
            .ok_or_else(|| format!("Unknown RFD collision group {offset:#x}"))
    }

    pub(crate) fn arrow_hit(
        &mut self,
        ram: &mut Memory<'_>,
        index: u32,
        origin: glam::Vec3,
        delta: glam::Vec3,
        radius: f32,
    ) -> Result<bool> {
        let trace = Trace {
            origin,
            delta,
            radius,
            mask: 0x60000,
            exclude: 0,
            mode: Search::Both,
            strict: false,
            capacity: 0,
        };
        let hits = self.scene.trace(&trace, &mut self.projection_w);
        hits.store(ram, 0, index, true)?;
        Ok(hits.count != 0)
    }

    fn trace(&mut self, ram: &mut Memory<'_>, [a, b, c, d]: [u32; 4]) -> Result<u32> {
        let mut q: Query = ram.read(a)?;
        let trace = Trace {
            origin: xyz(q.origin),
            delta: xyz(q.delta),
            radius: q.radius,
            mask: q.mask,
            exclude: q.exclude,
            mode: match q.mode {
                0 | 4 => Search::Both,
                1 => Search::Nearest,
                2 => Search::First,
                3 => Search::Collect,
                _ => return Err("Invalid RFD stage trace".into()),
            },
            strict: q.strict != 0,
            capacity: q.capacity.max(0) as usize,
        };
        let hits = self.scene.trace(&trace, &mut self.projection_w);
        hits.store(ram, b, d, trace.mode != Search::Nearest)?;
        if trace.mode == Search::Collect {
            for (i, hit) in hits.list.iter().enumerate() {
                let entry = ListEntry {
                    point: hit.point,
                    address: self.base + hit.offset,
                    distance: hit.distance,
                    index: hit.index as u32,
                };
                ram.write(c + 32 * i as u32, bytes_of(&entry))?;
            }
            q.count = hits.list.len() as u32;
            ram.write(a, bytes_of(&q))?;
        }
        if q.mode == 4 && hits.count != 0 {
            return Ok(u32::from(hits.line.is_some()) | u32::from(hits.normal.is_some()) << 1);
        }
        Ok(hits.count)
    }

    pub(crate) fn request(&mut self, ram: &mut Memory<'_>, op: u32, args: [u32; 4]) -> Result<u32> {
        let [a, b, c, d] = args;
        match op {
            op::ReleaseCollision => {
                self.scene = Default::default();
                self.loading = Default::default();
                self.base = 0;
            }
            op::LoadCollision => return self.load_step(ram, args),
            op::ActorSight => {
                return Ok(u32::from(self.actor_sight(ram, a, b, c, d)?));
            }
            op::DisableGroup => self.disable_group(a, b != 0)?,
            op::SetSurface => {
                let mut changed = false;
                for (i, t) in self.group(a)?.triangles.iter_mut().enumerate() {
                    let old = t.flags();
                    t.a[3] = f32::from_bits(if c == 0 {
                        t.flags() | b
                    } else {
                        t.flags() & !b
                    });
                    changed |= old != t.flags();
                    // Door tasks also pass the original faces to prop scripts.
                    ram.write(a + 80 * (1 + i as u32) + 12, bytes_of(&t.a[3]))?;
                }
                if changed {
                    self.revision = self.revision.wrapping_add(1);
                }
            }
            op::ReadFace => {
                let mut face: Face = ram.read(a)?;
                face.set(&ram.read(b)?);
                ram.write(a, bytes_of(&face))?;
            }
            op::StageTrace => return self.trace(ram, args),
            op::BodyRadius => {
                let [radius, body, mask, exclude] = ram.read::<[u32; 4]>(b)?;
                let push = self.scene.push(
                    ram.read(a)?,
                    f32::from_bits(radius),
                    f32::from_bits(body),
                    mask,
                    exclude,
                );
                if let Some(hit) = push.last {
                    ram.write(a, bytes_of(&hit.point))?;
                    write_radius(ram, c, d, hit, push.contacts)?;
                }
                return Ok(push.groups);
            }
            _ => unreachable!(),
        }
        Ok(0)
    }
}

pub(super) fn write_radius(
    ram: &mut Memory<'_>,
    address: u32,
    destination: u32,
    hit: super::Hit<'_>,
    contacts: i16,
) -> Result<()> {
    let mut result: ResultRecord = ram.read(address)?;
    result.count = contacts;
    result.point = hit.point;
    result.distance = hit.distance;
    result.index = hit.index as u32;
    result.face.set(hit.triangle);
    if address != destination {
        ram.write(destination, bytes_of(&result))?;
    }
    ram.write(address, bytes_of(&result))
}
