//! Each eye follows joint eleven. The trail is sorted using an average
//! of segment midpoints, then the two glows share one draw command.
use super::{Frame, Material, Point, Vertex, View, tag};
use crate::{
    host::{Host, Memory, op},
    math, model,
    tasks::{Spec, Tasks},
    terrain::normalize,
};
use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
use glam::Vec3;
use tenchu_assets::Result;

type Vector = [f32; 4];

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Eyes {
    history: [[Vector; 4]; 2],
    model: u32,
    intensity: i16,
    phase: i16,
    alpha: [u8; 4],
    step: i16,
    stop: i16,
    health: u32,
}

impl Eyes {
    fn advance<S>(
        &mut self,
        host: &Host<S>,
        ram: &Memory<'_>,
        display: u32,
        id: u16,
    ) -> Result<bool> {
        let tables = &host.files.rig.tables;
        let head = model::attachment(ram, self.model, 11, display, tables.axes)?;
        let offsets = match id {
            42 => 1,
            53 => 2,
            18 => 3,
            31 => 4,
            _ => 0,
        };
        for (trail, [x, y, z, _]) in self.history.iter_mut().zip(tables.eyes[offsets]) {
            let mut shift = math::IDENTITY;
            shift[3] = [x, y, z, 1.];
            let eye = math::multiply(shift, head);
            let point = math::transform(&eye, [0., 0., 0., 1.]);
            if self.phase == 0 {
                trail.fill(point);
            } else {
                trail.copy_within(..3, 1);
                trail[0] = point;
            }
        }
        if self.phase == 0 {
            self.alpha = [40, 30, 20, 10];
            self.intensity = 0;
            self.step = 1;
            self.phase = 1;
            return Ok(false);
        }
        self.alpha = [40, 30, 20, 10].map(|a| (a * self.intensity) as u8);
        self.intensity += self.step;
        if self.intensity >= 2 {
            self.step = -1;
        }
        if self.intensity <= 0 {
            self.step = 1;
        }
        Ok(true)
    }

    fn trails(&self, view: &mut View, tint: u32) -> f32 {
        let mut center = Vec3::ZERO;
        for trail in self.history {
            for i in 0..2 {
                center += (screen(trail[i]) + screen(trail[i + 1])) / 2.;
            }
        }
        let (depth, outside) = view.test_point((center / 4.).extend(1.).to_array());
        if !outside {
            let start = view.solid_header(tag::LINES_ADD, depth);
            for trail in self.history {
                for i in 0..2 {
                    for (point, alpha) in [
                        (trail[i], u32::from(self.alpha[i]) + 127),
                        (trail[i + 1], u32::from(self.alpha[i + 1]) * 2),
                    ] {
                        view.words
                            .extend(screen(point).to_array().map(f32::to_bits));
                        view.words.push((alpha << 24) | tint);
                    }
                }
            }
            view.words.push(4);
            view.words[start] = (view.words.len() - start) as u32;
        }
        depth
    }

    fn draw(&self, view: &mut View, eye: Vec3, id: u16) -> std::ops::Range<usize> {
        let tint = if id == 31 { 0xff0000 } else { 0xff6014 };
        let color = 0x20000000 | tint;
        let depth = self.trails(view, tint);
        let uv = [224.5, 64.5, 255.5, 95.5].map(|v| v / 256.);
        let mut world = view.inverse_camera();
        world[3][3] = 1.;
        let start = view.header(depth, tag::QUADS_ADD, Some(6), world);
        let mut count = 0;
        for trail in self.history {
            world[3] = screen(trail[0]).extend(1.).to_array();
            let center = math::transform(&world, [0., 0., 0., 1.]);
            if view.test_point(center).1 {
                continue;
            }
            let vertices = Vertex::square(1.5, uv);
            let quad = [0, 1, 3, 2].map(|i| {
                let v = vertices[i];
                Point {
                    position: [v.x, v.y, 0.],
                    color,
                    uv: [v.u, v.v],
                }
            });
            view.words.extend_from_slice(cast_slice(&quad));
            count += 1;
        }
        view.words.push(count);
        view.words[start] = (view.words.len() - start) as u32;
        // eye_draw.cpp copies the inverse view before changing its translation
        // for the visibility checks. These quads stay at the camera origin.
        let camera_relative = start..view.words.len();

        // The reference leaves the halo color unset if both eyes clip.
        // Its observed alpha in that case is zero.
        let color = if count == 0 { 0 } else { color };
        for trail in self.history {
            let [x, y, z, _] = trail[0];
            let center = Vec3::new(x, y, z);
            let towards = normalize(eye - center);
            for (i, factor) in [0.968, 0.866, 0.661].into_iter().enumerate() {
                let p = center + towards * (1.5 * 0.25 * (i + 1) as f32);
                view.billboard(p, Vertex::square(1.5 * factor, uv), color, Material::Add(6));
            }
        }
        camera_relative
    }
}

fn screen([x, y, z, _]: Vector) -> Vec3 {
    Vec3::new(x, -y, z)
}

pub(crate) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    service: u32,
    [a, b, c, d]: [u32; 4],
) -> Result<u32> {
    if service == op::CreateEyes {
        let task = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback: c,
                alternate: d,
                priority: 23000,
                group: 17,
                size: 32 + size_of::<Eyes>() as u32,
                label: *b"eyes",
            },
        )?;
        let eyes = Eyes {
            model: a,
            health: b,
            ..Eyes::zeroed()
        };
        ram.write(task + 32, bytes_of(&eyes))?;
        return Ok(task);
    }
    let mut eyes = ram.read::<Eyes>(a + 32)?;
    let id = ram.read::<u16>(eyes.model + 216)?;
    if c != 0 {
        if d != 0 || eyes.stop != 0 || ram.read::<u32>(eyes.model + 212)? & 0x400 != 0 {
            Tasks::destroy(ram, a)?;
            return Ok(0);
        }
        let draw = eyes.advance(host, ram, ram.read(b + size_of::<Frame>() as u32)?, id)?;
        ram.write(a + 32, bytes_of(&eyes))?;
        if !draw {
            return Ok(0);
        }
    }
    if eyes.phase == 0 || ram.read::<f32>(eyes.health)? < 1. {
        return Ok(0);
    }
    let frame = ram.read::<Frame>(b)?;
    for half in 0..=frame.split as usize {
        let mut view = frame.view(ram, half)?;
        let [x, y, z, _] = frame.eye(ram, half)?;
        let camera_relative = eyes.draw(&mut view, Vec3::new(x, y, z), id);
        let base = frame.cursors(ram)?[half];
        host.graphics.effects.push((
            base + camera_relative.start as u32 * 4..base + camera_relative.end as u32 * 4,
            crate::EffectLayer::CameraRelative,
        ));
        frame.append(ram, &view)?;
    }
    Ok(0)
}
