//! Project once on the item tick. Both views use the queued references,
//! including the last projection when an alternate draw reuses a shadow.
use super::world::*;
use crate::{
    collision::Stage,
    effects::{Frame, Material, View},
    host::Memory,
    pool::Pool,
    tasks::{Spec, Tasks},
    terrain::Terrain,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use tenchu_assets::Result;

const CAPACITY: usize = 24;
const ENTRIES: u32 = 32;
const COUNT: u32 = ENTRIES + CAPACITY as u32 * 4;
const NO_SHADOW: u32 = 0x800;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Shadow {
    center: [f32; 4],
    rise_x: f32,
    rise_z: f32,
    scale: f32,
    ready: i16,
    padding: u16,
}

pub(crate) fn create(
    ram: &mut Memory<'_>,
    pool: &mut Pool,
    tasks: &mut Tasks,
    callback: u32,
) -> Result<u32> {
    tasks.schedule(
        ram,
        pool,
        Spec {
            callback,
            priority: 22000,
            size: COUNT + 4,
            label: *b"I-sd",
            alternate: callback,
            group: 2,
        },
    )
}

fn rise([a, b, c]: [Vec3; 3], axis: usize) -> f32 {
    let (mut lo, mut hi) = (a, a);
    if b[axis] < lo[axis] {
        lo = b;
    } else if b[axis] > hi[axis] {
        hi = b;
    }
    // The original can replace the maximum with a smaller third vertex.
    if c[axis] < lo[axis] {
        lo = c;
    } else if c[axis] < hi[axis] {
        hi = c;
    }
    let span = hi[axis] - lo[axis];
    if span == 0. {
        0.
    } else {
        5. * (hi.y - lo.y) / span
    }
}

impl Shadow {
    fn project(&mut self, stage: &mut Stage, terrain: &Terrain, p: Vec3, radius: f32) -> bool {
        let (center, vertices) = if let Some(hit) = stage.item_ground(p, radius) {
            hit
        } else {
            let height = terrain.height(p, false).0;
            if p.y - height < -300. {
                return false;
            }
            (
                Vec3::new(p.x, height, p.z),
                terrain.triangle_at(p).unwrap_or([Vec3::ZERO; 3]),
            )
        };
        self.center = center.extend(1.).to_array();
        self.rise_x = rise(vertices, 0);
        self.rise_z = rise(vertices, 2);
        true
    }

    fn draw(self, view: &mut View) {
        let [x, y, z, _] = self.center;
        // Both rows alternate the sum of the rises by column.
        let slope = self.rise_x + self.rise_z;
        let y = -(y - 6.);
        let corners = [
            Vec3::new(x - 5., y + slope, z - 5.),
            Vec3::new(x + 5., y - slope, z - 5.),
            Vec3::new(x - 5., y + slope, z + 5.),
            Vec3::new(x + 5., y - slope, z + 5.),
        ];
        let uv = [[128.5, 32.5], [143.5, 32.5], [128.5, 47.5], [143.5, 47.5]]
            .map(|pair| pair.map(|v| v / 256.));
        view.centered_quad(corners, uv, 0xff000000, Material::Alpha(2));
    }
}

pub(crate) fn enqueue(
    ram: &mut Memory<'_>,
    stage: &mut Stage,
    terrain: &Terrain,
    item: u32,
    queue: u32,
    project: bool,
) -> Result<u32> {
    if queue == 0 {
        return Ok(0);
    }
    let count = ram.read::<i16>(queue + COUNT)?;
    if !(0..CAPACITY as i16).contains(&count)
        || ram.read::<u32>(item + FLAGS)? & (CULLED | NO_SHADOW) != 0
        || ram.read::<f32>(item + MODEL + 100)? < 1500.
    {
        return Ok(0);
    }
    let address = item + SHADOW;
    let mut shadow = ram.read::<Shadow>(address)?;
    if project {
        let p = Vec3::from_array(ram.read(item + POSITION)?);
        if !shadow.project(stage, terrain, p, ram.read(item + 64)?) {
            return Ok(0);
        }
    }
    let steep = shadow.rise_x.abs() > 20. || shadow.rise_z.abs() > 20.;
    if project {
        if !steep {
            shadow.ready = 1;
        }
        ram.write(address, bytes_of(&shadow))?;
    }
    if steep {
        return Ok(0);
    }
    ram.write(queue + ENTRIES + 4 * count as u32, bytes_of(&address))?;
    ram.write(queue + COUNT, bytes_of(&(count + 1)))?;
    Ok(1)
}

pub(crate) fn draw(ram: &mut Memory<'_>, [queue, frame, end, _]: [u32; 4]) -> Result<u32> {
    if end != 0 {
        Tasks::destroy(ram, queue)?;
        return Ok(1);
    }
    let count = ram.read::<i16>(queue + COUNT)?;
    if count == 0 {
        return Ok(0);
    }
    let mut shadows = [Shadow::zeroed(); CAPACITY];
    let entries = &mut shadows[..count.clamp(0, CAPACITY as i16) as usize];
    for (i, entry) in entries.iter_mut().enumerate() {
        *entry = ram.read(ram.read(queue + ENTRIES + 4 * i as u32)?)?;
    }
    ram.read::<Frame>(frame)?.draw_views(ram, |view| {
        for shadow in entries.iter() {
            shadow.draw(view);
        }
    })?;
    ram.write(queue + COUNT, bytes_of(&0i16))?;
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn third_vertex_can_shorten_but_never_extend_the_high_end() {
        let a = Vec3::new(2., 1., 4.);
        let b = Vec3::new(12., 3., 6.);
        let c = Vec3::new(4., 7., 9.);
        assert_eq!(rise([a, b, c], 0), 15.);
        assert_eq!(rise([a, b, c], 2), 5.);
        assert_eq!(rise([a, b, Vec3::new(2., 7., 9.)], 0), 0.);
    }
}
