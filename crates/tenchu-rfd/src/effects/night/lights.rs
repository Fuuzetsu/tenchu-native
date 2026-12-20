//! The training glow uses the primary camera for selection and moves
//! each submitted light toward the corresponding split-screen eye.
use super::{
    Activity, Host, Material, Memory, Point, Scene, Tasks, Vec3, Vertex, View, math, op, schedule,
    wrap,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};
use tenchu_assets::{Result, darkness::night::Beam};

pub(crate) fn start<S>(host: &mut Host<S>, ram: &mut Memory<'_>) -> Result<()> {
    let id = schedule(host, ram, *b"LIGH", 64, op::StepLampGlow, op::StepLampGlow)?;
    ram.write(id + 36, bytes_of(&170f32))
}

pub(super) fn lamps<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Scene,
) -> Result<()> {
    if scene.end {
        return Tasks::destroy(ram, id);
    }
    let f = scene.frame;
    let camera = f.camera(ram, 0)?;
    let tables = &host.files.night;
    let (start, count) = match host.terrain.area(camera.eye.to_array(), 1) {
        1 => (0, tables.count[0]),
        2 | 5 => (4, tables.count[1]),
        _ => (5, tables.count[2]),
    };
    let frame = ram.read::<i16>(id + 60)?.wrapping_add(1) & 7;
    ram.write(id + 60, bytes_of(&frame))?;
    let player = ram.read::<u32>(host.layout.players)?;
    let [x, y, z] = ram.read::<[f32; 3]>(player + 600)?;
    if x > 11930. && y < -400. && z < -6250. && camera.eye.x > 11930. {
        return Ok(());
    }
    let mut visible = Vec::new();
    for (i, position) in tables.lamps[start..start + count].iter().enumerate() {
        let p = Vec3::from_slice(position);
        let distance = p.distance(camera.target);
        if distance > 2000. {
            continue;
        }
        let d = p - camera.eye;
        if (d.x * d.x + d.z * d.z).sqrt() < d.y.abs() {
            continue;
        }
        let mut alpha = ((2000. - distance) / 2000. * 27.) as u8;
        if frame > 3 {
            alpha = alpha * 9 / 10;
        }
        ram.write(id + 40 + i as u32, &[alpha])?;
        if alpha != 0 {
            visible.push((p, u32::from(alpha) << 24 | 0xe0bc44));
        }
    }
    let quad = Vertex::diamond(
        ram.read(id + 36)?,
        [0.5, 128.5, 63.5, 191.5].map(|v| v / 256.),
    );
    for half in 0..=f.split as usize {
        let eye = Vec3::from_slice(&f.eye(ram, half)?);
        let mut view = f.view(ram, half)?;
        for &(p, color) in &visible {
            let d = eye - p;
            // effectCameraPosition supplies a fourth component of one.
            let inverse = 1. / (d.x * d.x + d.y * d.y + d.z * d.z + 1.).sqrt();
            view.billboard(d * inverse * 60. + p, quad, color, Material::Add(4));
        }
        f.append(ram, &view)?;
    }
    Ok(())
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Angles {
    pad: u32,
    pitch: f32,
    yaw: f32,
    roll: f32,
    tail: [u32; 2],
}

type Rotations = [Angles; 18];

pub(crate) fn beams<S>(host: &mut Host<S>, ram: &mut Memory<'_>) -> Result<()> {
    let id = schedule(host, ram, *b"St17", 40, op::StepBeams, op::DrawBeams)?;
    host.pool
        .allocate(ram, id + 36, size_of::<Rotations>() as u32)?;
    let beams: Rotations = std::array::from_fn(|i| {
        let site = &host.files.night.beams[i];
        Angles {
            pitch: -FRAC_PI_2 + site.tilt,
            yaw: f32::from(site.heading) * FRAC_PI_4,
            ..Angles::zeroed()
        }
    });
    ram.write(ram.read(id + 36)?, bytes_of(&beams))
}

fn render(view: &mut View, site: &Beam, angles: Angles) {
    let mut world = math::rotation(Vec3::new(angles.pitch, angles.yaw, angles.roll));
    let [x, y, z, _] = site.position;
    world[3] = [x, -y, z, 1.];
    for (a, b) in [(0, 1), (1, 3), (3, 2), (2, 0)] {
        let points: [Point; 4] = std::array::from_fn(|i| {
            let corner = [a, b][i % 2];
            let size = if i < 2 { 100. } else { 50. };
            Point {
                position: [
                    [size, -size][corner % 2],
                    [-size, size][corner / 2],
                    if i < 2 { -3000. } else { 0. },
                ],
                uv: [[192.5, 223.5][i % 2] / 256., [64.5, 127.5][i / 2] / 256.],
                color: if i < 2 { 0x10800080 } else { 0x10808000 },
            }
        });
        let vertices = points
            .map(|p| math::transform(&world, Vec3::from_array(p.position).extend(1.).to_array()));
        if let Some(depth) = view.quad_depth4(vertices) {
            view.enqueue(depth, Material::Add(2), world, points);
        }
    }
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Scene,
    advance: bool,
) -> Result<()> {
    let addr = ram.read::<u32>(id + 36)?;
    let mut rotations = ram.read::<Rotations>(addr)?;
    let tables = &host.files.night;
    let area = Activity::sample(host, ram)?;
    let visible =
        |p: &[f32; 4]| area.visible(Vec3::from_slice(p), &host.terrain, &host.files.regions);
    let active = visible(&tables.beams[0].position);
    let [mut timer, mut phase] = ram.read::<[u8; 2]>(id + 32)?;
    if advance {
        timer = timer.wrapping_add(1);
        if timer > 60 {
            timer = 0;
            phase ^= 1;
        }
        ram.write(id + 32, &[timer, phase])?;
        if active {
            for (r, site) in rotations.iter_mut().zip(&tables.beams) {
                r.roll = wrap(r.roll + 0.0017453292);
                r.yaw = wrap(if site.reverse {
                    r.yaw - 0.008726646
                } else {
                    r.yaw + 0.008726646
                });
            }
            ram.write(addr, bytes_of(&rotations))?;
        }
    }
    if scene.end {
        host.pool.free(ram, id + 36)?;
        return Tasks::destroy(ram, id);
    }
    let mut view = scene.frame.view(ram, 0)?;
    let quad = Vertex::square(50., [160.5, 96.5, 191.5, 127.5].map(|n| n / 256.));
    for (point, blink) in &tables.blinking {
        if visible(point) {
            let alpha = if *blink == (phase == 0) {
                timer
            } else {
                60 - timer
            };
            view.billboard(
                Vec3::from_slice(point),
                quad,
                (u32::from(alpha) << 24) | 0x800000,
                Material::Add(2),
            );
        }
    }
    if active {
        for (r, site) in rotations.into_iter().zip(&tables.beams) {
            render(&mut view, site, r);
        }
    }
    scene.frame.append(ram, &view)
}
