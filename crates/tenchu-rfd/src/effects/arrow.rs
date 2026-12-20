//! A burning arrow follows the skeleton. The two clouds share an origin,
//! but advance and draw independently, including during a pause.
use super::{Point, View, tag};
use crate::{
    host::{Memory, op},
    model,
    pool::Pool,
    random::Random,
    tasks::{Spec, Tasks, callback, pair},
};
use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
use tenchu_assets::Result;

const HEADER: u32 = 32;
const SLOTS: usize = 10;

#[repr(C)]
#[derive(Clone, Copy, Zeroable, Pod)]
struct Fire {
    flames: u32,
    smoke: u32,
    model: u32,
    position: [f32; 4],
    side: i16,
    timer: i16,
    phase: i16,
    padding: i16,
}

#[repr(C)]
#[derive(Clone, Copy, Zeroable, Pod)]
struct Cloud {
    origin: u32,
    position: [[f32; 4]; SLOTS],
    velocity: [[f32; 4]; SLOTS],
    size: [f32; SLOTS],
    alpha: [u8; SLOTS],
    tile: [i16; SLOTS],
    phase: [i16; SLOTS],
    life: [i16; SLOTS],
    stop: i16,
}

pub(crate) fn start(
    ram: &mut Memory<'_>,
    pool: &mut Pool,
    tasks: &mut Tasks,
    [model, duration, side, _]: [u32; 4],
) -> Result<u32> {
    let id = tasks.schedule(
        ram,
        pool,
        Spec {
            callback: callback(op::StepBurningArrow),
            alternate: 0,
            priority: 22999,
            group: 17,
            size: HEADER + size_of::<Fire>() as u32,
            label: *b"back",
        },
    )?;
    let seconds = f32::from_bits(duration);
    let fire = Fire {
        model,
        side: side as i16,
        timer: (seconds * if side & 0x10000 != 0 { 50. } else { 60. }) as i32 as i16,
        ..Fire::zeroed()
    };
    ram.write(id + HEADER, bytes_of(&fire))?;
    Ok(id)
}

pub(crate) fn update(
    ram: &mut Memory<'_>,
    pool: &mut Pool,
    tasks: &mut Tasks,
    id: u32,
    ending: bool,
) -> Result<()> {
    let mut fire: Fire = ram.read(id + HEADER)?;
    if ending || fire.timer == 0 || ram.read::<u32>(fire.model + 212)? & 0x400 != 0 {
        for cloud in [fire.flames, fire.smoke] {
            if cloud != 0 {
                ram.write(
                    cloud + HEADER + std::mem::offset_of!(Cloud, stop) as u32,
                    bytes_of(&1i16),
                )?;
            }
        }
        return Tasks::destroy(ram, id);
    }
    match fire.phase {
        0 => fire.phase = 1,
        1 => {
            fire.position = model::joint_point(ram, fire.model, 9)?;
            let [smoke, flames] = [
                pair(op::StepArrowSmoke, op::DrawArrowSmoke),
                pair(op::StepArrowFlames, op::DrawArrowFlames),
            ];
            let mut create = |[callback, alternate]: [u32; 2], label| -> Result<u32> {
                let cloud = tasks.schedule(
                    ram,
                    pool,
                    Spec {
                        callback,
                        alternate,
                        label,
                        priority: 23000,
                        group: 17,
                        size: HEADER + size_of::<Cloud>() as u32,
                    },
                )?;
                let origin = id + HEADER + std::mem::offset_of!(Fire, position) as u32;
                ram.write(cloud + HEADER, bytes_of(&origin))?;
                Ok(cloud)
            };
            fire.smoke = create(smoke, *b"FAsm")?;
            fire.flames = create(flames, *b"FAfi")?;
            fire.phase = 2;
        }
        2 if matches!(fire.side, 0 | 1) => {
            let (joint, offset) = if fire.side == 0 { (9, 20.) } else { (8, -20.) };
            fire.position = model::joint_point(ram, fire.model, joint)?;
            let yaw = ram.read::<f32>(fire.model + 132)?;
            fire.position[0] += yaw.sin() * offset;
            fire.position[2] += yaw.cos() * offset;
        }
        _ => {}
    }
    fire.timer = fire.timer.wrapping_sub(1);
    ram.write(id + HEADER, bytes_of(&fire))
}

impl Cloud {
    fn step(&mut self, rng: &mut Random, origin: [f32; 4], flames: bool) {
        let alpha = if flames { 6 } else { 3 };
        for i in 0..SLOTS {
            match self.phase[i] {
                0 => {
                    let (span, height, bias, speed) = if flames {
                        (10., 10., 1., 0.1)
                    } else {
                        (8., 2., 0.5, 0.2)
                    };
                    let delta = [
                        (rng.unit() - 0.5) * span,
                        (rng.unit() - bias) * height,
                        (rng.unit() - 0.5) * span,
                        0.,
                    ];
                    self.position[i] = std::array::from_fn(|j| origin[j] + delta[j]);
                    self.velocity[i] = delta.map(|v| v * speed);
                    self.life[i] = rng.below(30) as i16;
                    self.size[i] = 10.;
                    self.alpha[i] = self.life[i] as u8 * alpha;
                    self.tile[i] = rng.below(4) as i16;
                    self.phase[i] = 1;
                }
                1 => {
                    let v = &mut self.velocity[i];
                    for component in &mut v[..3] {
                        *component *= if flames { 0.95 } else { 0.9 };
                    }
                    v[1] -= if flames { 0.05 } else { 0.1 };
                    for (p, step) in self.position[i].iter_mut().zip(v) {
                        *p += *step;
                    }
                    if self.life[i] != 0 {
                        self.life[i] -= 1;
                    } else {
                        self.phase[i] = 0;
                    }
                    self.size[i] += if flames { -0.2 } else { 0.4 };
                    if self.alpha[i] >= alpha {
                        self.alpha[i] -= alpha;
                    }
                    if self.life[i] % 6 == 0 {
                        self.tile[i] = (self.tile[i] + 1) & 3;
                    }
                }
                _ => {}
            }
        }
    }

    fn draw(&self, view: &mut View, flames: bool) {
        let mut center = [0f32; 3];
        for [x, y, z, _] in self.position {
            center[0] += x;
            center[1] += -y;
            center[2] += z;
        }
        let [cx, cy, cz] = center.map(|v| v / 10.);
        let mut world = view.world;
        world[3] = [cx, cy, cz, 1.];
        let (depth, culled) = view.test_point(world[3]);
        if culled {
            return;
        }
        let (tag, v) = if flames {
            (tag::QUADS_ADD, 96.5 / 256.)
        } else {
            (tag::QUADS, 32.5 / 256.)
        };
        let start = view.header(depth, tag, Some(6), world);
        let mut drawn = 0;
        for i in 0..SLOTS {
            if self.phase[i] == 0 || self.life[i] == 0 {
                continue;
            }
            let [x, y, z, _] = self.position[i];
            let r = self.size[i];
            let u = f32::from(self.tile[i]) * 32.5 / 256.;
            let rgb = if !flames {
                0x101010
            } else if i % 3 == 0 {
                0x808080
            } else {
                0x606060
            };
            let color = (u32::from(self.alpha[i]) << 24) | rgb;
            let quad = [(false, false), (false, true), (true, true), (true, false)].map(
                |(right, bottom)| Point {
                    position: [
                        if right { x + r } else { x - r } - cx,
                        if bottom { -y + r } else { -y - r } - cy,
                        z - cz,
                    ],
                    color,
                    uv: [
                        if bottom { u + 31. / 256. } else { u },
                        if right { v + 31. / 256. } else { v },
                    ],
                },
            );
            view.words.extend_from_slice(cast_slice(&quad));
            drawn += 1;
        }
        view.words.push(drawn);
        view.words[start] = (view.words.len() - start) as u32;
    }
}

pub(crate) fn layer(
    ram: &mut Memory<'_>,
    rng: &mut Random,
    id: u32,
    scene: &super::story::Scene,
    flames: bool,
    update: bool,
) -> Result<()> {
    let mut cloud: Cloud = ram.read(id + HEADER)?;
    if update {
        if scene.end || cloud.stop != 0 {
            return Tasks::destroy(ram, id);
        }
        cloud.step(rng, ram.read(cloud.origin)?, flames);
        ram.write(id + HEADER, bytes_of(&cloud))?;
    }
    scene.frame.draw_views(ram, |view| cloud.draw(view, flames))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spent_particle_waits_two_updates_before_its_next_random_draw() {
        let mut rng = Random(31);
        let mut cloud = Cloud {
            phase: [1; SLOTS],
            life: [1; SLOTS],
            tile: [3; SLOTS],
            alpha: [6; SLOTS],
            ..Cloud::zeroed()
        };
        let origin = [12., 15., 32., 1.];
        cloud.step(&mut rng, origin, true);
        assert_eq!(
            (cloud.life[0], cloud.phase[0], cloud.tile[0], cloud.alpha[0]),
            (0, 1, 0, 0)
        );
        cloud.step(&mut rng, origin, true);
        assert_eq!((cloud.phase[0], cloud.tile[0]), (0, 1));
        assert_eq!(rng.0, 31);
        cloud.step(&mut rng, origin, true);
        let mut reference = Random(31);
        for _ in 0..50 {
            reference.next();
        }
        assert_eq!(rng.0, reference.0);
        assert_eq!(cloud.position[0][3], 1.);
    }
}
