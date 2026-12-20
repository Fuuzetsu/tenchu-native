//! Kagura's wolf attack. The mist follows the scene's origin, but the
//! two rotating layers hold the victim's joint position at frame 181.
use super::{Frame, Material, Point, Vertex, View, tag};
use crate::{
    host::Memory,
    math::{self, IDENTITY, wrap},
    model,
    random::Random,
    tasks::Tasks,
};
use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
use glam::Vec3;
use tenchu_assets::{Result, darkness::lighting::flares::Flares};

const COUNT: usize = 56;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Mist {
    scene: u32,
    frame: i32,
    position: [[f32; 4]; COUNT],
    life: [u8; COUNT],
    tile: [u8; COUNT],
    glow_time: i32,
    glow: [f32; 4],
    angles: [f32; 2],
    fading: u8,
    padding: [u8; 3],
    color: [u8; 4],
}

impl Mist {
    fn place(&mut self, i: usize, rng: &mut Random, mut p: [f32; 4]) {
        p[0] += rng.below(70) as f32 * 10. - 350.;
        p[2] += rng.below(70) as f32 * 10. - 350.;
        self.position[i] = p;
        self.tile[i] = 2;
    }

    fn victim_joint(&self, ram: &Memory<'_>) -> Result<[f32; 4]> {
        let actor = ram.read::<u32>(self.scene + 68)?;
        model::joint_point(ram, actor + 160, 8)
    }

    fn step(&mut self, ram: &Memory<'_>, rng: &mut Random) -> Result<()> {
        self.frame += 1;
        let origin = ram.read(self.scene + 32)?;
        for i in 0..COUNT {
            if self.life[i] == 0 {
                self.place(i, rng, origin);
                self.life[i] = 90;
            } else {
                self.position[i][2] -= 4.;
                self.life[i] -= 1;
            }
        }
        if self.frame > 180 {
            if self.glow_time == 0 {
                self.glow = self.victim_joint(ram)?;
                self.glow[1] -= 300.;
            }
            self.glow_time += 1;
            self.angles[0] = wrap(self.angles[0] + 0.0052359877);
            self.angles[1] = wrap(self.angles[1] + 0.0034906585);
            let alpha = &mut self.color[3];
            if self.fading == 0 {
                if *alpha < 94 {
                    *alpha += 2;
                } else {
                    self.fading = 1;
                }
            } else if *alpha > 34 {
                *alpha -= 2;
            } else {
                self.fading = 0;
            }
        }
        Ok(())
    }

    fn draw_glow(&self, view: &mut View) {
        let [x, y, z, _] = self.glow;
        let mut world = IDENTITY;
        world[3] = [x, -y, z, 1.];
        let layer =
            |view: &mut View, depth, texture, color, uv: [f32; 4], positions: [[f32; 2]; 4]| {
                let start = view.header(depth, tag::OVERLAY_ADD, Some(texture), world);
                let points: [Point; 4] = std::array::from_fn(|i| Point {
                    position: [positions[i][0], 0., positions[i][1]],
                    color,
                    uv: [uv[i % 2] / 256., uv[2 + i / 2] / 256.],
                });
                view.words.extend_from_slice(cast_slice(&points));
                view.words[start] = (view.words.len() - start) as u32;
            };
        let [r, g, b, a] = self.color;
        layer(
            view,
            0.,
            6,
            u32::from_le_bytes([b, g, r, a >> 2]),
            [225.5, 255.5, 65.5, 95.5],
            [[-87.5, -87.5], [87.5, -87.5], [-87.5, 87.5], [87.5, 87.5]],
        );
        for yaw in self.angles {
            let s = yaw.sin() * 128. / 256. * 280.;
            let c = yaw.cos() * 128. / 256. * 280.;
            let (x, z) = (s - c, c + s);
            layer(
                view,
                1.,
                8,
                0x20404080,
                [192.5, 255.5, 128.5, 191.5],
                [[x, z], [-z, x], [z, -x], [-x, -z]],
            );
        }
    }

    fn draw_mist(&self, ram: &Memory<'_>, view: &mut View, pal: bool) -> Result<()> {
        let mut center = Vec3::ZERO;
        for [x, y, z, _] in self.position {
            center += Vec3::new(x, -y, z);
        }
        center *= 1. / COUNT as f32;
        let mut world = view.inverse_camera();
        world[3] = center.extend(1.).to_array();
        let (depth, reject) = view.test_point(math::transform(&world, [0., 0., 0., 1.]));
        if reject {
            return Ok(());
        }
        let start = view.header(depth, tag::QUADS, Some(6), world);
        for i in 0..COUNT {
            let [x, y, z, _] = self.position[i];
            let offset = Vec3::new(x, -y, z) - center;
            let life = self.life[i];
            let alpha = if life > 60 { (90 - life) * 2 } else { life };
            let radius = f32::from(90 - life) * 2. + 50.;
            let u = f32::from(self.tile[i]) * 32.;
            let points = [0, 1, 3, 2].map(|j| Point {
                position: [
                    offset.x + [-radius, radius][j % 2],
                    offset.y + [-radius, radius][j / 2],
                    offset.z,
                ],
                color: (u32::from(alpha) << 24) | 0x101010,
                uv: [
                    (u + [0.5, 31.5][j % 2]) / 256.,
                    [224.5, 255.5][j / 2] / 256.,
                ],
            });
            view.words.extend_from_slice(cast_slice(&points));
        }
        view.words.push(COUNT as u32);
        view.words[start] = (view.words.len() - start) as u32;
        if self.frame < if pal { 460 } else { 552 } {
            let [x, _, z, _] = self.victim_joint(ram)?;
            let y = ram.read::<f32>(self.scene + 36)? - 5.;
            view.horizontal(
                Vec3::new(x, y, z),
                Vertex::square(100., [65., 97., 95., 127.].map(|v| v / 256.)),
                0x20404080,
                Material::Add(2),
            );
        }
        Ok(())
    }
}

pub(crate) fn start(
    ram: &mut Memory<'_>,
    rng: &mut Random,
    task: u32,
    origin: [f32; 4],
) -> Result<()> {
    let mut mist = Mist {
        scene: ram.read(task + 32)?,
        color: [0x60, 0x40, 0x80, 0],
        ..Mist::zeroed()
    };
    for i in 0..COUNT {
        mist.place(i, rng, origin);
        mist.life[i] = ((i + 1) as f32 * (90. / COUNT as f32)) as u8;
    }
    ram.write(task + 32, bytes_of(&mist))
}

pub(crate) fn run(
    ram: &mut Memory<'_>,
    rng: &mut Random,
    flares: &Flares,
    [task, context, update, flags]: [u32; 4],
) -> Result<u32> {
    let mut mist: Mist = ram.read(task + 32)?;
    if update != 0 {
        mist.step(ram, rng)?;
        ram.write(task + 32, bytes_of(&mist))?;
    }
    if flags & 1 == 0 {
        Tasks::destroy(ram, task)?;
        return Ok(0);
    }
    let frame: Frame = ram.read(context)?;
    let mut view = frame.view(ram, 0)?;
    if mist.glow_time != 0 {
        mist.draw_glow(&mut view);
    }
    mist.draw_mist(ram, &mut view, flags & 2 != 0)?;
    frame.append(ram, &view)?;
    if mist.glow_time != 0 {
        let strength = mist.glow_time.min(120) as f32 * (1. / 120.);
        let glow = task + 32 + std::mem::offset_of!(Mist, glow) as u32;
        Frame::flare(ram, flares, [context, 0x80000009, strength.to_bits(), glow])?;
    }
    Ok(0)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn a_particle_fades_out_before_it_respawns() -> Result<()> {
    let mut ram = Memory(&mut [0; 2048]);
    let task = 256;
    ram.write(task + 32, bytes_of(&64u32))?;
    let mut rng = Random(7);
    start(&mut ram, &mut rng, task, [0., 12., 0., 1.])?;
    let mut mist: Mist = ram.read(task + 32)?;
    let seed = rng.0;
    let z = mist.position[0][2];
    mist.step(&ram, &mut rng)?;
    assert_eq!(mist.life[0], 0);
    assert_eq!(mist.position[0][2], z - 4.);
    assert_eq!(rng.0, seed);
    mist.step(&ram, &mut rng)?;
    assert_eq!(mist.life[0], 90);
    assert_eq!(mist.life[55], 88);
    assert_ne!(rng.0, seed);
    Ok(())
}
