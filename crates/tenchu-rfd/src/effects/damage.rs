//! Lightning on damaged characters and in cutscenes.
use super::{
    Frame, Material, Point, Vertex, View,
    arc::{difference, orbit},
    impact::add,
    scatter,
};
use crate::{
    host::{Host, Memory, op},
    math, model,
    random::Random,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use tenchu_assets::Result;

type Vector = [f32; 4];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Lightning {
    model: u32,
    scale: i16,
    pad: i16,
    color: u32,
    alpha: u8,
    gap: u8,
    joint: [i16; 3],
    center: [Vector; 3],
    previous: [Vector; 3],
    points: [[Vector; 10]; 3],
    width: [[f32; 10]; 3],
    life: [i16; 3],
    phase: [i16; 3],
    delay: [i16; 3],
    time: i16,
}

impl Lightning {
    fn advance(&mut self, ram: &Memory<'_>, rng: &mut Random) -> Result<()> {
        let scale = f32::from(self.scale);
        for i in 0..3 {
            let center = &mut self.center[i];
            *center = model::joint_point(ram, self.model, self.joint[i] as u32)?;
            match self.phase[i] {
                0 if self.delay[i] != 0 => self.delay[i] -= 1,
                0 => {
                    // The next joint is sampled a tick after this discharge starts.
                    self.joint[i] = rng.below(22) as i16 + 8;
                    orbit(rng, center, scale * 2. + 20., &mut self.points[i]);
                    self.width[i][0] = 0.1;
                    for w in &mut self.width[i][1..] {
                        *w = rng.unit() * 2. + 0.2 + scale * 0.5;
                    }
                    self.life[i] = rng.below(5) as i16 + 2;
                    self.phase[i] = 1;
                }
                1 => {
                    let delta = difference(*center, self.previous[i]);
                    for p in &mut self.points[i] {
                        *p = add(add(*p, scatter(rng, 8.)), delta);
                    }
                    if self.life[i] != 0 {
                        self.life[i] -= 1;
                    } else {
                        self.phase[i] = 0;
                        self.delay[i] = rng.below(60) as i16;
                    }
                }
                _ => {}
            }
            self.previous[i] = *center;
        }
        self.time = self.time.wrapping_sub(1);
        Ok(())
    }

    fn arcs(&self, view: &mut View, slot: usize, rgb: u32) {
        let points = &self.points[slot];
        let mut center = Vec3::ZERO;
        // Only the nine segment starts contribute to the translation.
        for &[x, y, z, _] in &points[..9] {
            center += Vec3::new(x, -y, z);
        }
        center *= 1. / 9.;
        let mut world = view.inverse_camera();
        world[3] = center.extend(1.).to_array();
        for j in 0..9 {
            let face = [0, 1, 2, 3].map(|corner| {
                let k = j + corner / 2;
                let [x, y, z, _] = points[k];
                let w = self.width[slot][k];
                Point {
                    position: [
                        -center.x + x,
                        -center.y + -y + [-w, w][corner % 2],
                        -center.z + z,
                    ],
                    color: rgb | (((10 - k) as u32 * 20) << 24),
                    uv: [
                        [64.5, 95.5][corner % 2] / 256.,
                        [144.5, 159.5][corner / 2] / 256.,
                    ],
                }
            });
            let [a, b, c, d] = face.map(|p| Vec3::from_array(p.position));
            let test = ((a + b + c + d) * 0.25).extend(1.).to_array();
            let (depth, outside) = view.test_point(math::transform(&world, test));
            if !outside {
                view.enqueue(depth, Material::Add(6), world, face);
            }
        }
    }

    fn draw(&self, view: &mut View) {
        let rgb = self.color.swap_bytes() >> 8;
        let visible = |i: &usize| self.phase[*i] != 0 && self.life[*i] != 0;
        for i in (0..3).filter(visible) {
            self.arcs(view, i, rgb);
        }
        let size = f32::from(self.scale) * 10. + 20.;
        let tile = Vertex::square(size, [224.5, 64.5, 255.5, 96.5].map(|v| v / 256.));
        let color = rgb | (u32::from(self.alpha) << 24);
        for i in (0..3).filter(visible) {
            for point in &self.points[i] {
                view.billboard(Vec3::from_slice(point), tile, color, Material::Add(6));
            }
        }
    }
}

pub(super) fn create<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    model: u32,
    scale: u32,
    duration: u32,
    [callback, alternate, monitor, cut, kind]: [u32; 5],
) -> Result<u32> {
    let parent = if kind >= 2 {
        let id = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback: monitor,
                alternate: 0,
                priority: 23000,
                group: 17,
                size: 40,
                label: if kind == 2 { *b"into" } else { *b"cSpD" },
            },
        )?;
        ram.write(id + 32, bytes_of(&(cut as i16)))?;
        Some(id)
    } else {
        None
    };
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback,
            alternate,
            priority: 23000,
            group: 17,
            size: 768,
            label: *b"SPdm",
        },
    )?;
    let effect = Lightning {
        model,
        scale: scale as i16,
        time: duration as i16,
        color: match kind {
            1 => 0x4e3214,
            3 => 0x4b5a9b,
            _ => 0xb2806e,
        },
        alpha: 4,
        joint: [20; 3],
        ..Lightning::zeroed()
    };
    ram.write(id + 32, bytes_of(&effect))?;
    if let Some(parent) = parent {
        ram.write(parent + 36, bytes_of(&id))?;
        return Ok(parent);
    }
    Ok(id)
}

pub(crate) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    service: u32,
    args: [u32; 4],
) -> Result<u32> {
    let [task, b, c, d] = args;
    match service {
        op::DamageEffect => return create(host, ram, task, b, c, ram.read(d)?),
        op::StepCutLightning => {
            if c != 0 || ram.read::<i16>(task + 32)? != b as i16 {
                let id = ram.read::<u32>(task + 36)?;
                ram.write(
                    id + 32 + std::mem::offset_of!(Lightning, time) as u32,
                    &[0; 2],
                )?;
                Tasks::destroy(ram, task)?;
            }
        }
        op::StepDamageEffect => {
            let mut effect = ram.read::<Lightning>(task + 32)?;
            if c != 0 {
                if d != 0 || effect.time == 0 || ram.read::<u32>(effect.model + 212)? & 0x400 != 0 {
                    Tasks::destroy(ram, task)?;
                    return Ok(0);
                }
                effect.advance(ram, &mut host.rng)?;
                ram.write(task + 32, bytes_of(&effect))?;
            }
            ram.read::<Frame>(b)?
                .draw_views(ram, |view| effect.draw(view))?;
        }
        _ => unreachable!(),
    }
    Ok(0)
}
