use super::{Sprite, schedule};
use crate::{
    effects::{Frame, Material, Vertex, View},
    host::{Host, Memory, op},
    random::Random,
    tasks::Tasks,
    terrain::normalize,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use tenchu_assets::{ReadAt, Result};

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Shimmer {
    cut: i16,
    pad: i16,
    dust: [Sprite; 20],
}
#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Ring {
    height: f32,
    cut: i16,
    pad: i16,
    dust: [Sprite; 40],
}
#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Rock {
    velocity: f32,
    phase: i16,
    pad: i16,
    dust: [Sprite; 8],
}
pub(crate) fn shimmer<S>(host: &mut Host<S>, ram: &mut Memory<'_>) -> Result<()> {
    let id = schedule(host, ram, *b"shim", 868, op::StepShimmer, op::DrawShimmer)?;
    let cloud = Shimmer {
        cut: ram.read(host.sky_data.cut)?,
        ..Shimmer::zeroed()
    };
    ram.write(id + 32, bytes_of(&cloud))
}

pub(crate) fn ring<S>(host: &mut Host<S>, ram: &mut Memory<'_>, height: f32) -> Result<()> {
    let id = schedule(host, ram, *b"RDus", 1780, op::StepDebris, op::DrawDebris)?;
    let cloud = Ring {
        height,
        cut: ram.read(host.sky_data.cut)?,
        ..Ring::zeroed()
    };
    ram.write(id + 32, bytes_of(&cloud))
}

const ROCKS: [[f32; 3]; 7] = [
    [1450., -1500., -2100.],
    [1570., -2000., -1930.],
    [1550., -2400., -2050.],
    [1400., -5000., -2250.],
    [1520., -3000., -1900.],
    [1580., -3500., -2150.],
    [1450., -3200., -2000.],
];

pub(crate) fn rubble<S: ReadAt>(host: &mut Host<S>, ram: &mut Memory<'_>) -> Result<()> {
    for (i, [x, y, z]) in ROCKS.into_iter().enumerate() {
        let id = schedule(host, ram, *b"Rubb", 808, op::StepRubble, op::DrawRubble)?;
        host.load_prop(ram, id + 32, 441 + i as u32, 1)?;
        ram.write(id + 32 + 112, bytes_of(&[x, y, z, 1.]))?;
        ram.write(id + 440, bytes_of(&Rock::zeroed()))?;
    }
    Ok(())
}

pub(super) fn step<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    task: u32,
    service: u32,
    frame: Frame,
    end: bool,
) -> Result<()> {
    let stopped = end || ram.read::<u32>(host.layout.mission_flags)? & 1 == 0;
    let cut = ram.read::<i16>(host.sky_data.cut)?;
    let wind = frame.wind(ram)?;
    match service {
        op::StepShimmer | op::DrawShimmer => {
            let mut cloud = ram.read::<Shimmer>(task + 32)?;
            if service == op::StepShimmer {
                if stopped || cloud.cut != cut {
                    return Tasks::destroy(ram, task);
                }
                let camera = frame.camera(ram, 0)?;
                let center = camera.eye + normalize(camera.target - camera.eye) * 30.;
                for p in &mut cloud.dust {
                    p.shimmer(&mut host.rng, center, wind);
                }
                ram.write(task + 32, bytes_of(&cloud))?;
            }
            frame.primary(ram, |view| {
                for p in &cloud.dust {
                    let r = p.size;
                    view.capture_card(
                        p.point,
                        [[-r, -r], [r, -r], [-r, r], [r, r]],
                        0x80ffffff,
                        &mut host.rng,
                        crate::effects::Capture::Shimmer,
                    );
                }
            })
        }
        op::StepDebris | op::DrawDebris => {
            let mut cloud = ram.read::<Ring>(task + 32)?;
            if service == op::StepDebris {
                if stopped || cloud.cut != cut {
                    return Tasks::destroy(ram, task);
                }
                for p in &mut cloud.dust {
                    p.drift(
                        &mut host.rng,
                        Vec3::new(11950., -3568., -6640.),
                        wind,
                        Some(cloud.height),
                    );
                }
                ram.write(task + 32, bytes_of(&cloud))?;
            }
            frame.primary(ram, |view| draw(&cloud.dust, view, 0x383830))
        }
        _ => {
            let mut cloud = ram.read::<Rock>(task + 440)?;
            let model = task + 32;
            if service == op::StepRubble {
                if stopped && cloud.phase == 0 {
                    cloud.phase = 100;
                }
                let mut point = ram.read::<Vec3>(model + 112)?;
                if point.y < -1000. {
                    if cloud.velocity < 20. {
                        cloud.velocity += 0.4;
                    }
                    point.y += cloud.velocity;
                    ram.write(model + 112, bytes_of(&point))?;
                }
                if cloud.phase == 101 {
                    host.release_prop(ram, model)?;
                    return Tasks::destroy(ram, task);
                }
                if cloud.phase == 100 {
                    cloud.phase = 101;
                }
                for p in &mut cloud.dust {
                    p.drift(&mut host.rng, point, wind, None);
                }
                ram.write(task + 440, bytes_of(&cloud))?;
            }
            if cloud.phase == 0 {
                host.draw_prop(ram, model, 2)?;
            }
            frame.primary(ram, |view| draw(&cloud.dust, view, 0x282820))
        }
    }
}

impl Sprite {
    fn shimmer(&mut self, rng: &mut Random, center: Vec3, wind: Option<Vec3>) {
        if self.phase == 0 {
            self.point = center + Vec3::from_slice(&crate::effects::scatter(rng, 100.));
            self.velocity = Vec3::X * (rng.unit() * 0.2 + 0.9);
            self.size = rng.unit() * 16. + 16.;
            self.life = rng.below(30) as u8;
            self.phase = 1;
        } else {
            self.velocity.y -= 0.1;
            self.point += self.velocity;
            if let Some(w) = wind {
                self.point += w * 0.1;
            }
            if self.life != 0 {
                self.life -= 1;
            } else {
                self.phase = 0;
            }
        }
    }

    fn drift(&mut self, rng: &mut Random, center: Vec3, wind: Option<Vec3>, ring: Option<f32>) {
        if self.phase == 0 {
            let (d, vertical, spread, minimum) = if let Some(height) = ring {
                (
                    Vec3::new(
                        (rng.unit() - 0.5) * 100.,
                        (rng.unit() - 1.) * height,
                        (rng.unit() - 0.5) * 500.,
                    ),
                    if height > 100. { 0.5 } else { 2. },
                    80.,
                    30.,
                )
            } else {
                (
                    Vec3::from_slice(&crate::effects::scatter(rng, 60.)),
                    2.,
                    30.,
                    20.,
                )
            };
            self.point = center + d;
            self.velocity =
                Vec3::new(rng.unit() - 0.5, rng.unit() - vertical, rng.unit() - 0.5) * 2.;
            self.tile = rng.below(4) as u8;
            self.size = rng.unit() * spread + minimum;
            self.alpha = 0;
            self.life = rng.below(60) as u8;
            self.phase = 1;
        } else {
            if ring.is_none_or(|h| h > 100.) {
                self.velocity.y += 0.02;
            }
            self.velocity *= 0.98;
            self.point += self.velocity;
            if let Some(w) = wind {
                self.point += w * 0.2;
            }
            self.size += 0.05;
            self.alpha = (self.alpha + 1).min(self.life);
            if self.life != 0 {
                self.life -= 1;
            } else {
                self.phase = 0;
            }
        }
    }
}

fn draw(dust: &[Sprite], view: &mut View, rgb: u32) {
    for p in dust {
        if p.phase == 0 || p.life == 0 {
            continue;
        }
        let u = f32::from(p.tile) * 32. + 0.5;
        let face = Vertex::square(p.size, [u, 0.5, u + 31., 31.5].map(|v| v / 256.));
        view.billboard(
            p.point,
            face,
            rgb | (u32::from(p.alpha) << 24),
            Material::Alpha(6),
        );
    }
}
