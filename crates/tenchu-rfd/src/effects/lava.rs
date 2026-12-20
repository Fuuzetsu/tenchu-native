//! Stage seven runs three independent vent clocks. A distant vent skips
//! the emission rolls but still chooses the delay until its next attempt.
mod particles;
use super::{Material, View, story::Scene};
use crate::{
    host::{Host, Memory, op},
    tasks::{Spec, Tasks, callback},
    terrain::Activity,
};
use bytemuck::{Pod, bytes_of};
use glam::Vec3;
use particles::{Smoke, Spray, Steam};
use tenchu_assets::Result;

type Vector = [f32; 4];
type Doors = [[Vector; 4]; 10];

fn emit<S, T: Pod>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    label: [u8; 4],
    update: u32,
    draw: u32,
    data: &T,
) -> Result<()> {
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            label,
            priority: if update == op::LavaDoor { 20000 } else { 23000 },
            group: 17,
            callback: callback(update),
            alternate: callback(draw),
            size: 32 + size_of::<T>() as u32,
        },
    )?;
    ram.write(id + 32, bytes_of(data))
}

pub(crate) fn start<S>(host: &mut Host<S>, ram: &mut Memory<'_>) -> Result<()> {
    for (service, label) in [
        (op::ChannelSteam, *b"Mizo"),
        (op::PipeSteam, *b"Pipe"),
        (op::LavaVent, *b"MLav"),
    ] {
        let id = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                label,
                priority: 0,
                group: 17,
                callback: callback(service),
                alternate: 0,
                size: 36,
            },
        )?;
        ram.write(id + 32, bytes_of(&50i16))?;
    }
    emit(
        host,
        ram,
        *b"lava",
        op::StepLavaSmoke,
        op::DrawLavaSmoke,
        &Smoke::new(),
    )
}

pub(crate) fn doors<S>(host: &mut Host<S>, ram: &mut Memory<'_>) -> Result<()> {
    let corners: Doors = host.files.lava.doors.map(|[x, y, z, w]| {
        std::array::from_fn(|i| [x + [-90., 90.][i % 2], y + 147., z + [-90., 90.][i / 2], w])
    });
    emit(host, ram, *b"7doo", op::LavaDoor, op::LavaDoor, &corners)
}

fn draw_doors<S>(host: &Host<S>, area: &Activity, corners: &Doors, view: &mut View) {
    let uv = [[0., 0.125], [0.5, 0.125], [0., 0.625], [0.5, 0.625]];
    for (shadow, color, material) in [
        (false, 0xbc5f554b, Material::Add(4)),
        (true, 0x80808080, Material::Subtract(4)),
    ] {
        for (center, edges) in host.files.lava.doors.iter().zip(corners) {
            if !area.visible(Vec3::from_slice(center), &host.terrain, &host.files.regions) {
                continue;
            }
            let points = edges.map(|[x, y, z, _]| {
                if shadow {
                    Vec3::new(x - 2., -y - 1., z)
                } else {
                    Vec3::new(x, -y, z)
                }
            });
            if let Some(depth) = view.quad_depth(points) {
                view.world_quad(depth, material, points, uv, [color; 4]);
            }
        }
    }
}

fn timer<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    service: u32,
    eye: Vec3,
) -> Result<()> {
    let mut delay = ram.read::<i16>(id + 32)?;
    if delay != 0 {
        delay -= 1;
    } else {
        let sites = &host.files.lava;
        let list: &[Vector] = match service {
            op::ChannelSteam => &sites.channels,
            op::PipeSteam => &sites.pipes,
            _ => &sites.lava,
        };
        let center = list[host.rng.below(list.len() as i32) as usize];
        if eye.distance_squared(Vec3::from_slice(&center)) < 4_000_000. {
            if service == op::LavaVent {
                let spray = Spray::new(center, (host.rng.below(40) + 60) as i16);
                emit(
                    host,
                    ram,
                    *b"LvSp",
                    op::StepLavaSpray,
                    op::DrawLavaSpray,
                    &spray,
                )?;
            } else {
                let (step, dy, life) = if service == op::ChannelSteam {
                    (
                        op::StepWideSteam,
                        host.rng.unit() - 2.,
                        host.rng.below(60) + 140,
                    )
                } else {
                    (
                        op::StepSteam,
                        (host.rng.unit() + 1.) * 3.,
                        host.rng.below(40) + 80,
                    )
                };
                let steam = Steam::new(center, dy, life as i16);
                emit(host, ram, *b"Stea", step, op::DrawSteam, &steam)?;
            }
        }
        delay = host.rng.below(50) as i16;
    }
    ram.write(id + 32, bytes_of(&delay))
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Scene,
    service: u32,
) -> Result<()> {
    if scene.end
        && !matches!(
            service,
            op::DrawSteam | op::DrawLavaSmoke | op::DrawLavaSpray
        )
    {
        return Tasks::destroy(ram, id);
    }
    let frame = scene.frame;
    match service {
        op::ChannelSteam | op::PipeSteam | op::LavaVent => {
            let eye = Vec3::from_slice(&frame.eye(ram, 0)?);
            timer(host, ram, id, service, eye)
        }
        op::StepSteam | op::StepWideSteam | op::DrawSteam => {
            let mut steam = ram.read::<Steam>(id + 32)?;
            if service != op::DrawSteam {
                if steam.life == 0 {
                    return Tasks::destroy(ram, id);
                }
                steam.advance(
                    &mut host.rng,
                    frame.wind_vector(ram)?,
                    service == op::StepWideSteam,
                );
                ram.write(id + 32, bytes_of(&steam))?;
            }
            frame.draw_views(ram, |view| steam.draw(view))
        }
        op::StepLavaSmoke | op::DrawLavaSmoke => {
            let camera = frame.camera(ram, 0)?;
            if camera.target.y < -1250. {
                return Ok(());
            }
            let mut smoke = ram.read::<Smoke>(id + 32)?;
            if service == op::StepLavaSmoke {
                smoke.advance(&mut host.rng, camera.eye.z);
                ram.write(id + 32, bytes_of(&smoke))?;
            }
            frame.primary(ram, |view| smoke.draw(view, camera.eye.z))
        }
        op::StepLavaSpray | op::DrawLavaSpray => {
            let mut spray = ram.read::<Spray>(id + 32)?;
            if service == op::StepLavaSpray {
                if spray.life == 0 {
                    return Tasks::destroy(ram, id);
                }
                spray.advance(&mut host.rng);
                ram.write(id + 32, bytes_of(&spray))?;
            }
            frame.draw_views(ram, |view| spray.draw(view))
        }
        op::LavaDoor => {
            let area = Activity::sample(host, ram)?;
            let corners = ram.read::<Doors>(id + 32)?;
            frame.primary(ram, |view| draw_doors(host, &area, &corners, view))
        }
        _ => unreachable!(),
    }
}
