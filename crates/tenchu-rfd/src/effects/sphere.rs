//! Sphere copies the center at creation. Sphe2 follows a live source.
//! Both draw one base and three slices stepping toward the camera.
pub(crate) mod cut;
use super::{Material, Point, View, directed, impact::add};
use crate::{
    graphics::packet::argb,
    host::{Host, Memory, op},
    math,
    tasks::{Spec, Tasks, callback},
    terrain::Activity,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use tenchu_assets::Result;
type Vector = [f32; 4];
const HEADER: u32 = 32;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Sphere {
    center: Vector,
    radius: f32,
    color: u32,
    variant: i16,
    pad: i16,
    slice: [Vector; 3],
    extent: [f32; 3],
    alpha: u8,
    gap: u8,
    unused: i16,
    stop: i16,
    tail: i16,
}

pub(super) fn slices(center: Vector, eye: Vector, radius: f32) -> [Vector; 3] {
    let axis = directed(std::array::from_fn(|i| eye[i] - center[i]), radius * 0.25);
    let mut p = center;
    std::array::from_fn(|_| {
        p = add(p, axis);
        p
    })
}

pub(super) fn extent(radius: f32) -> [f32; 3] {
    [0.968, 0.866, 0.661].map(|scale| radius * scale)
}

fn quad(radius: f32, height: f32, color: u32) -> [Point; 4] {
    std::array::from_fn(|i| Point {
        position: [[-radius, radius][i % 2], [-height, height][i / 2], 0.],
        color,
        uv: [[224.5, 255.5][i % 2] / 256., [64.5, 95.5][i / 2] / 256.],
    })
}

impl Sphere {
    fn draw(&mut self, view: &mut View, eye: Vector) {
        self.slice = slices(self.center, eye, self.radius);
        let color = argb((u32::from(self.alpha) << 24) | (self.color & 0xffffff));
        let points = quad(self.radius, self.radius, color);
        let mut world = view.world;
        let [x, y, z, _] = self.center;
        world[3] = [x, -y, z, 1.];
        let (depth, culled) = view.test_point(world[3]);
        // A visible corner keeps the base even with its center off screen.
        if culled
            && points.iter().all(|p| {
                let [x, y, z] = p.position;
                view.test_point(math::transform(&world, [x, y, z, 1.])).1
            })
        {
            return;
        }
        view.enqueue(depth, Material::Add(6), world, points);
        for ([x, y, z, _], r) in self.slice.into_iter().zip(self.extent) {
            world[3] = [x, -y, z, 1.];
            let (depth, culled) = view.test_point(world[3]);
            if !culled {
                view.enqueue(depth, Material::Add(6), world, quad(r, -r, color));
            }
        }
    }
}

pub(super) fn create<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    source: u32,
    spec: Light,
) -> Result<u32> {
    let Light {
        center,
        radius,
        rgba,
        variant,
    } = spec;
    let moving = source != 0;
    let prefix = HEADER + 4 * u32::from(moving);
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback: callback(if moving {
                op::StepMovingSphere
            } else {
                op::StepFixedSphere
            }),
            alternate: callback(if moving {
                op::DrawMovingSphere
            } else {
                op::DrawFixedSphere
            }),
            group: 17,
            priority: 23000,
            label: *b"Sphe",
            size: prefix + size_of::<Sphere>() as u32,
        },
    )?;
    let sphere = Sphere {
        center,
        radius,
        color: rgba & 0xffffff,
        variant,
        extent: extent(radius),
        alpha: (rgba >> 24) as u8,
        ..Sphere::zeroed()
    };
    if moving {
        ram.write(id + HEADER, bytes_of(&source))?;
    }
    ram.write(id + prefix, bytes_of(&sphere))?;
    Ok(id)
}

pub(super) fn resize(ram: &mut Memory<'_>, id: u32, radius: f32) -> Result<()> {
    if id != 0 {
        ram.write(
            id + HEADER + 4 + std::mem::offset_of!(Sphere, radius) as u32,
            bytes_of(&radius),
        )?;
    }
    Ok(())
}

pub(super) fn stop(ram: &mut Memory<'_>, id: u32) -> Result<()> {
    stop_at(ram, id, 4)
}
pub(super) fn expand_fixed(ram: &mut Memory<'_>, id: u32, alpha: u8) -> Result<()> {
    let mut glow = ram.read::<Sphere>(id + HEADER)?;
    glow.radius += 20.;
    glow.alpha = alpha;
    ram.write(id + HEADER, bytes_of(&glow))
}

pub(super) fn stop_fixed(ram: &mut Memory<'_>, id: u32) -> Result<()> {
    stop_at(ram, id, 0)
}
fn stop_at(ram: &mut Memory<'_>, id: u32, offset: u32) -> Result<()> {
    if id != 0 {
        ram.write(
            id + HEADER + offset + std::mem::offset_of!(Sphere, stop) as u32,
            bytes_of(&1i16),
        )?;
    }
    Ok(())
}

pub(super) struct Light {
    pub center: Vector,
    pub radius: f32,
    pub rgba: u32,
    pub variant: i16,
}

pub(crate) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [point, radius, rgba, variant]: [u32; 4],
) -> Result<u32> {
    create(
        host,
        ram,
        0,
        Light {
            center: ram.read(point)?,
            radius: f32::from_bits(radius),
            rgba,
            variant: variant as i16,
        },
    )
}
pub(crate) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    service: u32,
) -> Result<()> {
    let frame = host.cues.effects(ram, host.layout.flags)?;
    let moving = matches!(service, op::StepMovingSphere | op::DrawMovingSphere);
    let update = matches!(service, op::StepMovingSphere | op::StepFixedSphere);
    let data = id + HEADER + 4 * u32::from(moving);
    let mut sphere: Sphere = ram.read(data)?;
    if update {
        if ram.read::<u32>(host.sky_data.signals)? & 1 != 0 || sphere.stop != 0 {
            Tasks::destroy(ram, id)?;
            return Ok(());
        }
        if moving {
            sphere.center = ram.read(ram.read(id + HEADER)?)?;
            ram.write(data, bytes_of(&sphere.center))?;
        }
    }
    let point = Vec3::from_slice(&sphere.center);
    if !Activity::sample(host, ram)?.visible(point, &host.terrain, &host.files.regions)
        || (frame.split == 0 && point.distance_squared(frame.camera(ram, 0)?.target) > 9_000_000.)
    {
        return Ok(());
    }
    if update {
        sphere.extent = extent(sphere.radius);
    }
    for half in 0..=frame.split as usize {
        let mut view = frame.view(ram, half)?;
        sphere.draw(&mut view, frame.eye(ram, half)?);
        frame.append(ram, &view)?;
    }
    ram.write(data, bytes_of(&sphere))?;
    Ok(())
}
