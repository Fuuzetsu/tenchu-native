//! Stage four, seventeen and prologue portals share the same trail generator
//! as the story orb. Drawing a visible inner ring also advances the game RNG.
use super::{Scene, orb::Bolt};
use crate::{
    effects::{Point, View, arc, tag, windows::spot},
    graphics::packet::argb,
    host::{Host, Memory, op},
    math::{self, transform, wrap},
    random::Random,
    tasks::{Spec, Tasks, callback},
};
use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
use glam::Vec3;
use std::{f32::consts::TAU, mem::offset_of};
use tenchu_assets::Result;

type Vector = [f32; 4];
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Ring {
    vertices: [Vec3; 6],
    scale: f32,
    alpha: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Portal {
    position: Vector,
    heading: f32,
    radius: f32,
    angle: [f32; 3],
    center: [Vector; 3],
    corners: [Vector; 6],
    color: u32,
    visible: i16,
    pad: i16,
    rings: [[Ring; 9]; 3],
    trails: [Bolt; 4],
    light: u32,
}
pub(crate) const VISIBLE: u32 = 32 + offset_of!(Portal, visible) as u32;
const COLOR: u32 = 32 + offset_of!(Portal, color) as u32;
const LIGHT: u32 = 32 + offset_of!(Portal, light) as u32;
const RADIUS: u32 = 32 + offset_of!(Portal, radius) as u32;
const _: () = assert!(VISIBLE == 216 && size_of::<Portal>() + 32 <= 4484);

fn schedule<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    service: u32,
    size: u32,
    label: [u8; 4],
) -> Result<u32> {
    host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback: callback(service),
            alternate: if service == op::StepPortal {
                callback(op::DrawPortal)
            } else {
                0
            },
            group: 17,
            priority: 23000,
            size,
            label,
        },
    )
}
pub(crate) fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    position: Vector,
    heading: f32,
) -> Result<u32> {
    let current = ram.read::<u32>(host.cues.portal)?;
    if current != 0 {
        return Ok(current);
    }
    let id = schedule(host, ram, op::StepPortal, 4484, *b"Port")?;
    let mut portal = Portal {
        position,
        heading,
        radius: 20.,
        color: 0x73c3,
        visible: 1,
        ..Portal::zeroed()
    };
    for i in 0..3 {
        let a = wrap(i as f32 / 3. * TAU);
        portal.angle[i] = a;
        portal.center[i] = position;
        portal.center[i][0] += a.sin() * portal.radius;
        portal.center[i][1] += a.cos() * portal.radius;
        for (j, ring) in portal.rings[i].iter_mut().enumerate() {
            ring.scale = j as f32 / 3.;
            ring.alpha = ((1. - ring.scale) * 50.) as i32 as u8 as u32;
        }
    }
    let x = 70. * 1.732 * heading.sin();
    let z = 70. * 1.732 * heading.cos();
    portal.corners = [
        [0., -140., 0., 0.],
        [-x, -70., -z, 0.],
        [-x, 70., -z, 0.],
        [0., 140., 0., 0.],
        [x, 70., z, 0.],
        [x, -70., z, 0.],
    ];
    let mut to = position;
    to[0] += heading.cos() * 100.;
    to[2] += heading.sin() * 100.;
    portal.light = spot::start(
        host,
        ram,
        spot::Light {
            from: position,
            to,
            radii: [140.; 2],
            color: portal.color | 0x06000000,
        },
    )?;
    spot::spin(ram, portal.light, 0.03)?;
    ram.write(id + 32, bytes_of(&portal))?;
    ram.write(host.cues.portal, bytes_of(&id))?;
    Ok(id)
}

fn reflect([x, y, z]: [f32; 3]) -> Vec3 {
    Vec3::new(x, -y, z)
}

fn capture(view: &View, rng: &mut Random, p: Vec3) -> [f32; 2] {
    let point = transform(&view.camera, p.extend(1.).to_array());
    let [mut x, mut y, _, w] = transform(&view.projection, point);
    if w != 0. {
        x /= w;
        y /= w;
    }
    let [width, height] = view.capture;
    x = width / 4. * x + width / 4.;
    y = -(height / 2.) * y + height / 2.;
    [
        ((rng.below(20) - 10) as f32 + x).clamp(0., width),
        ((rng.below(20) - 10) as f32 + y).clamp(0., height),
    ]
}
impl Ring {
    fn advance(&mut self, i: usize, center: Vec3, corners: &[Vector; 6]) {
        self.scale += [0.03, 0.004, 0.012][i / 3];
        // Subtract only once, even for an initial scale above two.
        if self.scale >= 1. {
            self.scale -= 1.;
        }
        self.alpha = ((1. - self.scale) * 100.) as i32 as u8 as u32;
        for (v, c) in self.vertices.iter_mut().zip(corners) {
            *v = center + Vec3::from_slice(c) * self.scale;
        }
    }
    fn draw(&self, view: &mut View, rng: &mut Random, i: usize, center: Vec3, tint: u32) {
        let (color, uv) = match i {
            0..3 => (((self.alpha + 20) << 24) | 0xffffff, [[0.; 2]; 3]),
            3..6 => (
                ((self.alpha >> 3) << 24) | tint,
                [[240., 127.5], [224.5, 64.5], [255.5, 64.5]],
            ),
            _ => (tint, [[176., 80.5], [170.5, 64.5], [181.5, 64.5]]),
        };
        let (tag, texture) = if i < 3 {
            (tag::CAPTURE_FAN, None)
        } else {
            (tag::FAN_ADD, Some(2))
        };
        for j in 0..6 {
            let points = [center, self.vertices[j], self.vertices[(j + 1) % 6]]
                .map(|v| reflect(v.to_array()));
            let [a, b, c] = points;
            let (depth, out) = view.test_point(((a + b + c) / 3.).extend(1.).to_array());
            if out {
                continue;
            }
            let start = view.header(depth, tag, texture, math::IDENTITY);
            let tri = [0, 1, 2].map(|k| Point {
                position: points[k].to_array(),
                color,
                uv: if i < 3 {
                    capture(view, rng, points[k])
                } else {
                    uv[k].map(|x| x / 256.)
                },
            });
            view.words.extend_from_slice(cast_slice(&tri));
            view.words.push(3);
            view.words[start] = (view.words.len() - start) as u32;
        }
    }
}
impl Portal {
    fn advance(&mut self, rng: &mut Random) {
        for ((a, center), rings) in self
            .angle
            .iter_mut()
            .zip(&mut self.center)
            .zip(&mut self.rings)
        {
            *a = wrap(*a + 0.1);
            *center = self.position;
            center[0] += a.sin() * self.radius * self.heading.sin();
            center[2] += a.sin() * self.radius * self.heading.cos();
            center[1] += a.cos() * self.radius;
            for (i, ring) in rings.iter_mut().enumerate() {
                ring.advance(i, Vec3::from_slice(center), &self.corners);
            }
        }
        for bolt in &mut self.trails {
            bolt.advance(rng, self.position, 160.);
        }
    }
    fn draw(&self, view: &mut View, rng: &mut Random) {
        for (rings, c) in self.rings.iter().zip(self.center) {
            for (i, ring) in rings.iter().enumerate().rev() {
                ring.draw(view, rng, i, Vec3::from_slice(&c), argb(self.color));
            }
        }
        let active = self.trails.iter().filter(|b| b.phase != 0);
        for bolt in active.clone() {
            arc::strip(
                view,
                &bolt.points,
                &bolt.width,
                0,
                0x301400,
                6,
                arc::Stroke::Portal,
            );
        }
        for bolt in active {
            arc::glints(
                view,
                &bolt.points,
                16.,
                0x02c37300,
                [224.5, 64.5],
                arc::Stroke::Portal,
            );
        }
    }
}

fn sound<S>(host: &mut Host<S>, ram: &Memory<'_>, stage: i16, position: Vector) -> Result<()> {
    if host.portal_delay != 0 {
        host.portal_delay -= 1;
    } else {
        host.portal_delay = 10;
        if stage == 17 {
            let players = host.layout.players;
            let actor = ram.read::<u32>(players)?;
            if actor != 0
                && ram.read::<f32>(actor + 600)? > 2900.
                && ram.read::<f32>(actor + 608)? < -7500.
            {
                let [x, y, z, _] = position;
                host.audio
                    .position_sound(ram, players, stage, 3878, [x, y, z])?;
            }
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Beam {
    from: Vector,
    to: Vector,
    ratio: f32,
    light: u32,
}
pub(crate) fn beam<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    from: Vector,
    to: Vector,
    cut: i16,
) -> Result<()> {
    let id = schedule(host, ram, op::StepPortalBeam, 80, *b"From")?;
    let light = spot::start(
        host,
        ram,
        spot::Light {
            from,
            to: arc::scale(arc::difference(to, from), 0.),
            radii: [100., 200.],
            color: 0x080073c3,
        },
    )?;
    ram.write(id + 32, bytes_of(&cut))?;
    ram.write(
        id + 36,
        bytes_of(&Beam {
            from,
            to,
            light,
            ratio: 0.,
        }),
    )
}

pub(crate) fn tint<S>(host: &mut Host<S>, ram: &mut Memory<'_>, mode: i16) -> Result<()> {
    let id = schedule(host, ram, op::StepPortalColor, 48, *b"ChgP")?;
    let cut = ram.read::<i16>(host.sky_data.cut)?;
    ram.write(id + 32, bytes_of(&[cut, mode, -1]))
}
pub(crate) fn release<S>(host: &mut Host<S>, ram: &mut Memory<'_>) -> Result<()> {
    let id = schedule(host, ram, op::StepPortalRelease, 36, *b"Port")?;
    let cut = ram.read::<i16>(host.sky_data.cut)?;
    ram.write(id + 32, bytes_of(&cut))
}
fn change(ram: &mut Memory<'_>, id: u32, portal: u32) -> Result<()> {
    let [mode, frame] = ram.read::<[i16; 2]>(id + 34)?;
    if frame < 0 {
        return ram.write(id + 36, &[0; 2]);
    }
    // The first transition keeps overriding the spotlight after frame 40.
    let n = (frame as u32 + 1).min(40);
    let (rgb, alpha, time) = match mode {
        0 => (
            0x73a3 + (((n * 4) << 16) | ((n / 2) << 8) | (n * 2)),
            8 + n / 4,
            n,
        ),
        1 if frame < 40 => (
            0xa087f3 - (((n * 4) << 16) | ((n * 2) << 8) | (n * 4)),
            8 - n / 10,
            n,
        ),
        2 if frame < 60 => {
            let n = frame as u32 + 1;
            (((n * 2) << 16) + 0x3753 - ((n / 2) << 8) - n, 8, n)
        }
        _ => return Ok(()),
    };
    ram.write(id + 36, bytes_of(&(time as i16)))?;
    ram.write(portal + COLOR, bytes_of(&rgb))?;
    let light = ram.read(portal + LIGHT)?;
    spot::color(ram, light, (alpha << 24) | rgb)
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Scene,
    service: u32,
) -> Result<()> {
    if matches!(service, op::StepPortal | op::DrawPortal) {
        let mut portal = ram.read::<Portal>(id + 32)?;
        if service == op::StepPortal {
            let stage = ram.read::<i16>(host.layout.stage)?;
            if scene.end || stage == 26 && !scene.running {
                spot::stop(ram, portal.light)?;
                ram.write(host.cues.portal, &[0; 4])?;
                return Tasks::destroy(ram, id);
            }
            sound(host, ram, stage, portal.position)?;
            let color = if portal.visible != 0 {
                portal.color | 0x06000000
            } else {
                0
            };
            spot::color(ram, portal.light, color)?;
            portal.advance(&mut host.rng);
            ram.write(id + 32, bytes_of(&portal))?;
        }
        if portal.visible != 0 {
            scene
                .frame
                .primary(ram, |view| portal.draw(view, &mut host.rng))?;
        }
        return Ok(());
    }
    let end = scene.end || !scene.running || ram.read::<i16>(id + 32)? != scene.cut;
    if service == op::StepPortalBeam {
        let mut beam = ram.read::<Beam>(id + 36)?;
        if end {
            spot::stop(ram, beam.light)?;
            return Tasks::destroy(ram, id);
        }
        beam.ratio += 0.01;
        spot::axis(
            ram,
            beam.light,
            arc::scale(arc::difference(beam.to, beam.from), beam.ratio),
        )?;
        return ram.write(id + 36, bytes_of(&beam));
    }
    let portal = ram.read::<u32>(host.cues.portal)?;
    if end || portal == 0 {
        if service == op::StepPortalRelease && portal != 0 {
            ram.write(portal + RADIUS, &[0; 4])?;
        }
        return Tasks::destroy(ram, id);
    }
    if service == op::StepPortalRelease {
        let radius = ram.read::<f32>(portal + RADIUS)?;
        if radius > 0. {
            ram.write(portal + RADIUS, bytes_of(&(radius - 0.5)))?;
        }
        Ok(())
    } else {
        change(ram, id, portal)
    }
}
