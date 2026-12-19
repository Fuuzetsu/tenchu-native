//! Wrath of Heaven. Prayer symbols stay where each joint was sampled.
//! The dash samples ten joints but stretches every strip by the same delta.
mod bridge;
mod dash;
mod paths;
mod strike;
use super::{Material, Point, Vertex, View, arc, directed, skill};
use crate::{host::Memory, math, model, random::Random};
pub(crate) use bridge::{Wrath, request};
use glam::Vec3;
use std::f32::consts::TAU;
use tenchu_assets::Result;

fn square(size: f32, [left, top, right, bottom]: [f32; 4]) -> [Vertex; 4] {
    std::array::from_fn(|i| Vertex {
        x: [-size, size][i % 2],
        y: [-size, size][i / 2],
        u: [left, right][i / 2],
        v: [top, bottom][i % 2],
    })
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Spark {
    p: Vec3,
    radius: f32,
    speed: f32,
    angle: f32,
    axis: [f32; 4],
    size: f32,
    alpha: u8,
    moving: bool,
}

impl Spark {
    fn advance(&mut self, center: &mut [f32; 4], frame: u8, rng: &mut Random) {
        if self.moving {
            if self.radius >= self.speed {
                self.radius -= self.speed;
            } else {
                self.moving = false;
            }
            self.alpha = (100. - self.radius) as u8;
        } else {
            self.radius = rng.unit() * 100.;
            self.speed = f32::from(frame) * 0.05 + 2.;
            self.angle = (rng.unit() - 0.5) * TAU;
            self.axis = super::scatter(rng, TAU);
            self.size = f32::from(frame) * 0.05 + 1.5;
            self.alpha = 0;
            self.moving = true;
        }
        let offset = [
            self.angle.sin() * self.radius,
            0.,
            self.angle.cos() * self.radius,
            0.,
        ];
        self.p = Vec3::from_slice(&arc::orient(center, offset, directed(self.axis, 1.)));
    }

    fn draw(&self, view: &mut View) {
        // Charge is queued even behind the camera.
        let color = u32::from(self.alpha) << 24 | 0x404080;
        let vertices = square(self.size, [0.5, 128.5, 31.5, 159.5].map(|n| n / 256.));
        card(view, self.p, vertices, color, Material::Add(6), true);
    }
}

fn card(
    view: &mut View,
    p: Vec3,
    vertices: [Vertex; 4],
    color: u32,
    material: Material,
    sort: bool,
) {
    let mut world = view.facing(p);
    world[3][3] = 1.;
    let depth = if sort {
        math::transform(&view.camera, world[3])[2]
    } else {
        0.
    };
    let points = vertices.map(|v| Point {
        position: [v.x, v.y, 0.],
        uv: [v.u, v.v],
        color,
    });
    view.enqueue(depth, material, world, points);
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Mark {
    p: Vec3,
    remaining: u8,
    alpha: u8,
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Prayer {
    action: u32,
    initial: i32,
    ayame: bool,
}

impl Prayer {
    fn interrupted(&self, ram: &Memory<'_>) -> Result<bool> {
        Ok(ram.read::<i32>(self.action)? != self.initial)
    }

    fn advance(
        &self,
        ram: &Memory<'_>,
        model: u32,
        frame: u8,
        marks: &mut [Mark; 9],
    ) -> Result<()> {
        for (i, mark) in marks.iter_mut().enumerate() {
            // The threshold advances the phase. Capture follows one tick later.
            if frame == 32 + 8 * i as u8 {
                mark.p = model::joint(ram, model, if self.ayame { 4 } else { 6 })?;
                mark.remaining = 30;
                mark.alpha = if self.ayame { 60 } else { 120 };
            } else if mark.remaining != 0 {
                mark.alpha = mark.remaining * if self.ayame { 2 } else { 4 };
                mark.remaining -= 1;
            }
        }
        Ok(())
    }
}

impl Mark {
    fn draw(&self, view: &mut View, i: usize) {
        if self.remaining == 0 {
            return;
        }
        let uv = skill::gauge_region(i, true).map(|v| f32::from(v) / 4096.);
        let color = u32::from(self.alpha) << 25 | 0x603800;
        let texture = if i == 8 { 2 } else { 9 };
        view.billboard(self.p, square(10., uv), color, Material::Add(texture));
    }
}

#[test]
fn offscreen_charge_retains_its_queue_slot() {
    let mut view = View::new(math::IDENTITY, math::IDENTITY);
    let p = Vec3::new(0., 0., -1.);
    Spark {
        p,
        ..Spark::default()
    }
    .draw(&mut view);
    let mark = Mark {
        p,
        remaining: 20,
        alpha: 80,
    };
    mark.draw(&mut view, 0);
    assert_eq!(view.offsets.len(), 1);
    assert_eq!(view.words[2], (-1f32).to_bits());
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn glyph_captures_the_next_joint_pose_then_fades_in_place() -> Result<()> {
    let mut ram = Memory(&mut [0; 2048]);
    let prayer = Prayer {
        initial: 0,
        action: 0,
        ayame: true,
    };
    let mut marks = Default::default();
    for frame in 0..=33 {
        let pose = [f32::from(frame), 20., 30., 1.];
        ram.write(4 * 208 + 192, bytemuck::bytes_of(&pose))?;
        prayer.advance(&ram, 0, frame, &mut marks)?;
    }
    assert_eq!(marks[0].p, Vec3::new(32., 20., 30.));
    assert_eq!((marks[0].alpha, marks[0].remaining), (60, 29));
    assert_eq!(marks[1].remaining, 0);
    Ok(())
}
