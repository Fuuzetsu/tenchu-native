//! Equipment has one group of twenty drops. A single timer controls
//! when the item stops emitting, even if a later drop was just launched.
use super::{Material, Random, Vec3, View, normalize};
use crate::{
    effects::{Frame, Point},
    host::Memory,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

const EMITTING: u32 = 0x2000000;
const ACTIVE: u32 = 0x4000000;

// This is the field in EquipmentAttachment initialized by replaceAttachment.
#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Blade {
    positions: [[f32; 4]; 20],
    velocities: [[f32; 4]; 20],
    tile: [i16; 20],
    size: [f32; 20],
    alpha: [u16; 20],
    timer: [i16; 20],
    phase: [i16; 20],
}

impl Blade {
    fn tick(&mut self, trail: [[f32; 4]; 2], rng: &mut Random) {
        let start = Vec3::from_slice(&trail[0]);
        let delta = Vec3::from_slice(&trail[1]) - start;
        for i in 0..20 {
            match self.phase[i] {
                0 => {
                    let position = start + delta * (rng.unit() * 0.3 + 0.7);
                    self.positions[i] = position
                        .extend(trail[0][3] + (trail[1][3] - trail[0][3]))
                        .to_array();
                    self.velocities[i] = (normalize(delta) * 4.).extend(0.).to_array();
                    self.tile[i] = rng.below(4) as i16;
                    self.size[i] = rng.unit() * 8. + 4.;
                    self.alpha[i] = 0;
                    self.timer[i] = if i == 0 {
                        15
                    } else {
                        rng.below(i32::from(self.timer[0])) as i16
                    };
                    self.phase[i] = 1;
                }
                1 => {
                    self.velocities[i][1] += 0.5;
                    for (point, v) in self.positions[i].iter_mut().zip(self.velocities[i]) {
                        *point += v;
                    }
                    if self.timer[i] % 4 == 0 && self.tile[i] < 3 {
                        self.tile[i] += 1;
                    }
                    self.size[i] += 3.;
                    self.alpha[i] = (self.timer[i] * 10) as u16;
                    if self.timer[i] != 0 {
                        self.timer[i] -= 1;
                    } else {
                        self.phase[i] = 0;
                    }
                }
                _ => {}
            }
        }
    }

    fn draw(&self, view: &mut View) {
        for i in 0..20 {
            if self.phase[i] == 0 || self.timer[i] == 0 || self.timer[i] >= 40 {
                continue;
            }
            let world = view.facing(Vec3::from_slice(&self.positions[i]));
            let (depth, outside) = view.test_point(world[3]);
            if outside {
                continue;
            }
            let size = self.size[i];
            let positions = [
                [size, 0., 0.],
                [0., size, 0.],
                [0., -size, 0.],
                [-size, 0., 0.],
            ];
            let u = (f32::from(self.tile[i]) * 32. + 0.5) / 256.;
            let points = std::array::from_fn(|j| Point {
                position: positions[j],
                color: (u32::from(self.alpha[i]) << 24) | 0x400000,
                uv: [
                    if j & 1 == 0 { u } else { u + 31. / 256. },
                    if j < 2 { 0.5 / 256. } else { 31.5 / 256. },
                ],
            });
            view.enqueue(depth, Material::Alpha(2), world, points);
        }
    }
}

pub(crate) fn run(
    ram: &mut Memory<'_>,
    frame: Frame,
    [_, address, model, args]: [u32; 4],
    rng: &mut Random,
) -> Result<()> {
    let [advance, end, trail] = ram.read::<[u32; 3]>(args)?;
    let mut flags = ram.read::<u32>(model + 212)?;
    let mut blade = ram.read::<Blade>(address)?;
    if advance == 0 {
        if flags & EMITTING != 0 {
            frame.draw_views(ram, |view| blade.draw(view))?;
        }
        return Ok(());
    }
    if end != 0 || flags & EMITTING == 0 {
        flags &= !ACTIVE;
        blade.phase.fill(0);
    } else {
        blade.tick(ram.read(trail)?, rng);
        frame.draw_views(ram, |view| blade.draw(view))?;
        if blade.timer[0] == 0 {
            flags &= !(ACTIVE | EMITTING);
            blade.phase.fill(0);
        }
    }
    ram.write(model + 212, bytes_of(&flags))?;
    ram.write(address, bytes_of(&blade))
}
