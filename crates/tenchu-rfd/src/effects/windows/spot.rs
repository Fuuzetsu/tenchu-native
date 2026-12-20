use super::*;
use crate::{
    effects::{arc, tag},
    graphics::packet::argb,
    math::{IDENTITY, Matrix, transform, wrap},
    terrain::normalize,
};
use std::f32::consts::TAU;

type Vector = [f32; 4];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(in crate::effects) struct Light {
    pub(in crate::effects) from: Vector,
    pub(in crate::effects) to: Vector,
    pub(in crate::effects) radii: [f32; 2],
    pub(in crate::effects) color: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Spot {
    origin: Vector,
    axis: Vector,
    radii: [f32; 2],
    color: u32,
    stop: u16,
    padding: u16,
    near: [Vector; 6],
    far: [Vector; 6],
    ready: u32,
    rings: [f32; 10],
    ring_scale: f32,
    ring_alpha: u32,
    scale: f32,
    alpha: u32,
    distance: [f32; 20],
    radius: [f32; 20],
    angle: [f32; 20],
    reserved: u32,
    drift: f32,
    spin: f32,
}

pub(in crate::effects) fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    light: Light,
) -> Result<u32> {
    let spot = Spot {
        origin: light.from,
        axis: arc::difference(light.to, light.from),
        radii: light.radii,
        color: light.color,
        spin: 0.01,
        ..Spot::zeroed()
    };
    let task = schedule(host, ram, SPOT, 584)?;
    ram.write(task + 32, bytes_of(&spot))?;
    Ok(task)
}

pub(super) fn place<S>(host: &mut Host<S>, ram: &mut Memory<'_>, stage: u32) -> Result<()> {
    match stage {
        3 => {
            let scenery = &host.files.regions.scenery;
            let axes = scenery.spot_axes;
            for (i, radii) in scenery.spot_radii.into_iter().enumerate() {
                let light = Light {
                    from: axes[i * 2],
                    to: axes[i * 2 + 1],
                    radii,
                    color: 0x20303030,
                };
                start(host, ram, light)?;
            }
        }
        6 => {
            for (a, b) in [(-1901., -1876.), (-2036., -2052.)] {
                let light = Light {
                    from: [2485., -6181., a, 1.],
                    to: [2634., -6088., b, 1.],
                    radii: [12., 36.],
                    color: 0x10202080,
                };
                start(host, ram, light)?;
            }
        }
        26 => {
            for (from, to, r, color) in [
                (
                    [8623.5, -919., -9678., 1.],
                    [8623.5, -55., -9939.5, 1.],
                    213.5,
                    0x20808080,
                ),
                (
                    [8420.5, -906., -7286.5, 1.],
                    [8420.5, -83., -7652.5, 1.],
                    139.5,
                    0x20808080,
                ),
                (
                    [7400., -250., -7300., 1.],
                    [7450., -70., -7200., 1.],
                    6.,
                    0x1c808080,
                ),
                (
                    [7370., -250., -7350., 1.],
                    [7410., -60., -7250., 1.],
                    10.,
                    0x20808080,
                ),
                (
                    [7335., -250., -7300., 1.],
                    [7350., -40., -7200., 1.],
                    4.,
                    0x1c808080,
                ),
            ] {
                start(
                    host,
                    ram,
                    Light {
                        from,
                        to,
                        radii: [r, r],
                        color,
                    },
                )?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn circle(mut point: Vector, axis: Vector, r: f32, theta: f32) -> Vector {
    let direction = normalize(Vec3::from_slice(&axis)).extend(0.).to_array();
    arc::orient(
        &mut point,
        [theta.sin() * r, 0., theta.cos() * r, 0.],
        direction,
    )
}

fn depth(view: &View, world: &Matrix, points: [Vec3; 4]) -> Option<f32> {
    let center = (points[0] + points[1] + points[2] + points[3]) / 4.;
    let test = |p: Vec3| view.test_point(transform(world, p.extend(1.).to_array()));
    let (depth, outside) = test(center);
    (!outside || points.into_iter().any(|p| !test(p).1)).then_some(depth)
}

impl Spot {
    fn advance(&mut self) {
        let [near, far] = self.radii;
        if self.ready == 0 {
            let end = std::array::from_fn(|i| self.origin[i] + self.axis[i]);
            for i in 0..6 {
                let theta = wrap(i as f32 / 6. * TAU);
                self.near[i] = circle(self.origin, self.axis, near, theta);
                self.far[i] = circle(end, self.axis, far, theta);
            }
            self.origin[3] = 0.;
            self.rings = std::array::from_fn(|i| i as f32 / 10.);
            self.ring_scale = far / near;
            self.ring_alpha = self.color >> 24;
            self.distance = std::array::from_fn(|i| i as f32 / 20.);
            self.angle = std::array::from_fn(|i| wrap(i as f32 / 5. * TAU));
            self.scale = far / near;
            self.alpha = self.color >> 24;
            self.ready = 1;
        }
        for d in &mut self.rings {
            *d += self.drift;
            if *d >= 1. {
                *d -= 1.;
            }
        }
        for i in 0..20 {
            self.angle[i] = wrap(self.angle[i] + self.spin);
            self.radius[i] = near * 2. + near * self.scale * self.distance[i] * 0.2;
        }
    }

    fn cone(&self, view: &mut View) {
        let rgb = argb(self.color & 0xffffff);
        let bright = rgb | ((self.color >> 1) & 0xff000000);
        for i in 0..6 {
            let j = (i + 1) % 6;
            let points = [self.near[i], self.near[j], self.far[i], self.far[j]]
                .map(|[x, y, z, _]| Vec3::new(x, -y, z));
            let Some(z) = depth(view, &IDENTITY, points) else {
                continue;
            };
            let start = view.solid_header(tag::FACE_ADD, z);
            for (p, c) in points.into_iter().zip([bright, bright, rgb, rgb]) {
                view.words.extend(p.to_array().map(f32::to_bits));
                view.words.push(c);
            }
            view.words[start] = (view.words.len() - start) as u32;
        }
    }

    fn sprites(&self, view: &mut View, spiral: bool) {
        let (distances, u, v, alpha) = if spiral {
            (
                self.distance.as_slice(),
                32.5 / 256.,
                0.5 / 256.,
                self.alpha,
            )
        } else {
            (
                self.rings.as_slice(),
                224.5 / 256.,
                64.5 / 256.,
                self.ring_alpha,
            )
        };
        let mut world = view.inverse_camera();
        for (i, &d) in distances.iter().enumerate() {
            let color = argb((((alpha as f32 * (1. - d)) as u32) << 24) | (self.color & 0xffffff));
            let mut at = std::array::from_fn(|k| self.axis[k] * d + self.origin[k]);
            let r = if spiral {
                at = circle(at, self.axis, self.radius[i], self.angle[i]);
                self.radius[i]
            } else {
                self.radii[0] * 2.5 + self.radii[0] * self.ring_scale * d
            };
            world[3] = [at[0], -at[1], at[2], 1.];
            let corners = [[-r, r], [r, r], [-r, -r], [r, -r]].map(|[x, y]| Vec3::new(x, y, 0.));
            let Some(z) = depth(view, &world, corners) else {
                continue;
            };
            let points = std::array::from_fn(|j| Point {
                position: corners[j].to_array(),
                color,
                uv: [[u, u + 31. / 256.][j % 2], [v, v + 31. / 256.][j / 2]],
            });
            view.enqueue(z, Material::Add(6), world, points);
        }
    }
}

impl Input {
    pub(super) fn spot(
        &self,
        host: &Host<impl ReadAt>,
        ram: &mut Memory<'_>,
        task: u32,
        advance: bool,
    ) -> Result<u32> {
        let mut light: Spot = ram.read(task + 32)?;
        if advance && light.stop != 0 {
            Tasks::destroy(ram, task)?;
            return Ok(0);
        }
        let origin = Vec3::from_slice(&light.origin);
        if !self.visible(host, origin)
            || origin.distance_squared(self.frame.camera(ram, 0)?.target) > 9_000_000.
        {
            return Ok(0);
        }
        if self.area.stage == 26
            && self.mission & 1 != 0
            && (!advance || self.event == 1 && self.cut >= 1)
        {
            return Ok(0);
        }
        if advance {
            light.advance();
            ram.write(task + 32, bytes_of(&light))?;
        }
        if light.ready != 0 {
            let mut view = self.frame.view(ram, 0)?;
            light.cone(&mut view);
            light.sprites(&mut view, false);
            light.sprites(&mut view, true);
            self.frame.append(ram, &view)?;
        }
        Ok(0)
    }
}
pub(in crate::effects) fn color(ram: &mut Memory<'_>, id: u32, v: u32) -> Result<()> {
    ram.write(
        id + 32 + std::mem::offset_of!(Spot, color) as u32,
        bytes_of(&v),
    )
}
pub(in crate::effects) fn spin(ram: &mut Memory<'_>, id: u32, v: f32) -> Result<()> {
    ram.write(
        id + 32 + std::mem::offset_of!(Spot, spin) as u32,
        bytes_of(&v),
    )
}
pub(in crate::effects) fn axis(ram: &mut Memory<'_>, id: u32, v: Vector) -> Result<()> {
    ram.write(
        id + 32 + std::mem::offset_of!(Spot, axis) as u32,
        bytes_of(&v),
    )
}
pub(in crate::effects) fn stop(ram: &mut Memory<'_>, id: u32) -> Result<()> {
    ram.write(
        id + 32 + std::mem::offset_of!(Spot, stop) as u32,
        bytes_of(&1u16),
    )
}
