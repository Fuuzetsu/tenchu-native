use super::*;
use crate::{
    math::{IDENTITY, Matrix},
    terrain::Activity,
};
use std::f32::consts::FRAC_PI_4;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Barrier {
    center: Vector,
    stop: i16,
    duration: i16,
    frame: i16,
    unused: i16,
    inner: f32,
    outer: f32,
    radius: f32,
    rgb: [u8; 3],
    alpha: u8,
    emission: f32,
    brightness: [u8; 16],
    height: [f32; 16],
    position: [Vector; 16],
    angle: [f32; 16],
    spin: f32,
    scale: f32,
    phase: i8,
    next: u8,
    opacity: u8,
    pad: u8,
}

pub(super) fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    center: Vector,
    duration: i16,
) -> Result<u32> {
    let barrier = Barrier {
        center,
        duration,
        radius: 400.,
        rgb: [255; 3],
        ..Barrier::zeroed()
    };
    schedule(
        host,
        ram,
        *b"Kekk",
        [op::StepKekkai, op::DrawKekkai],
        &barrier,
    )
}

impl Barrier {
    fn advance(&mut self) {
        match self.phase {
            0 => {
                self.alpha = self.alpha.saturating_add(2);
                self.radius -= 10.;
                if self.radius < 0. {
                    self.radius = 0.;
                    self.phase = 1;
                }
            }
            1 => {
                self.radius += 40.;
                if self.radius > 200. {
                    self.radius = 200.;
                    self.phase = 2;
                }
            }
            _ => {
                self.inner = wrap(self.inner + 0.008726646);
                self.outer = wrap(self.outer - 0.008726646);
                self.emission = wrap(self.emission + 0.034906585);
                if self.frame % 4 == 0 {
                    let mut m = math::rotation_y(self.emission);
                    m[3][..3].copy_from_slice(&self.center[..3]);
                    for offset in [200., -200.] {
                        let i = usize::from(self.next);
                        self.position[i] = math::transform(&m, [0., -25., offset, 1.]);
                        self.brightness[i] = 255;
                        self.height[i] = 300.;
                        self.angle[i] = self.emission;
                        self.next = (self.next + 1) & 15;
                    }
                }
                for i in 0..16 {
                    if self.brightness[i] != 0 {
                        self.height[i] -= 5.;
                        self.brightness[i] = self.brightness[i].saturating_sub(8);
                    }
                }
                self.spin = wrap(self.spin + 0.17453292);
                self.scale = (self.scale + 0.03).min(1.);
                self.opacity = (self.opacity + 1).min(128);
            }
        }
    }
    fn base(&self, view: &mut View) {
        let [x, y, z, _] = self.center;
        let mut world = IDENTITY;
        world[3] = [x, -(y - 25.), z, 1.];
        let alpha = u32::from(self.alpha) << 24;
        let mut tile = |xz: [(f32, f32); 4], uv, color, texture| {
            let points = xz.map(|(x, z)| Vec3::new(x, 0., z));
            submit(view, world, points, uv, color, texture, true);
        };
        let extent = self.radius * 2. * 128. / 112.;
        tile(
            [
                (-extent, extent),
                (extent, extent),
                (-extent, -extent),
                (extent, -extent),
            ],
            [225.5, 65.5, 255.5, 95.5],
            alpha | 0x402000,
            6,
        );
        let core = extent / 128. * 56.;
        for z in [-core, core] {
            for x in [-core, core] {
                tile(
                    [(x, z), (0., z), (x, 0.), (0., 0.)],
                    [96.5, 64.5, 127.5, 95.5],
                    alpha | 0xff8000,
                    2,
                );
            }
        }
        for angle in [self.inner, self.outer] {
            let (x, z) = offset(angle, core);
            tile(
                [(x, z), (-z, x), (z, -x), (-x, -z)],
                [0.5, 128.5, 111.5, 239.5],
                alpha | 0xffffff,
                8,
            );
        }
    }

    fn columns(&self, view: &mut View, near: bool) {
        for pass in 0..=u8::from(near) {
            for i in 0..16 {
                if self.brightness[i] == 0 {
                    continue;
                }
                let [x, y, z, _] = self.position[i];
                let tint = u32::from(self.brightness[i]) << 24 | 0x402000;
                if pass == 0 {
                    let mut world = math::rotation_y(self.angle[i]);
                    world[3] = [x, -y, z, 1.];
                    let positions = std::array::from_fn(|j| {
                        Vec3::new([-16., 16.][j % 2], [self.height[i], 0.][j / 2], 0.)
                    });
                    submit(view, world, positions, STRIP, tint, 2, false);
                } else {
                    let mut world = view.inverse_camera();
                    world[3] = [x, -(y - 10.), z, 1.];
                    let positions = Vertex::square(20., [0.; 4]).map(|v| Vec3::new(v.x, v.y, 0.));
                    submit(
                        view,
                        world,
                        positions,
                        [224.5, 64.5, 255.5, 95.5],
                        tint,
                        6,
                        false,
                    );
                }
            }
        }
    }

    fn spiral(&self, view: &mut View) {
        let mut scale = IDENTITY;
        for (axis, row) in scale.iter_mut().take(3).enumerate() {
            row[axis] = self.scale;
        }
        let mut world = math::multiply(math::rotation_y(self.spin), scale);
        let [x, y, z, _] = self.center;
        world[3] = [x, -y, z, 1.];
        let mut angle = 0.;
        let mut height = 80.;
        let mut points = [[Vec3::ZERO; 3]; 13];
        for (i, row) in points.iter_mut().enumerate() {
            let (x, z) = offset(angle, i.min(12 - i) as f32 * (7. / 6.));
            *row = [height - 200., height - 100., height].map(|y| Vec3::new(x, -y, z));
            height -= 10.;
            angle = wrap(angle - FRAC_PI_4);
        }
        let color = u32::from(self.opacity) << 24 | 0xff8000;
        for pair in points.windows(2) {
            // The first half's clipping branch skips both halves.
            for edge in [0, 2] {
                let vertices = [pair[0][edge], pair[1][edge], pair[0][1], pair[1][1]];
                if !submit(view, world, vertices, STRIP, color, 2, false) {
                    break;
                }
            }
        }
    }
}

const STRIP: [f32; 4] = [192.5, 64.5, 223.5, 127.5];
pub(in crate::effects) fn offset(angle: f32, size: f32) -> (f32, f32) {
    let (s, c) = (angle.sin() * size, angle.cos() * size);
    (s - c, c + s)
}

pub(in crate::effects) fn submit(
    view: &mut View,
    world: Matrix,
    points: [Vec3; 4],
    uv: [f32; 4],
    color: u32,
    texture: u32,
    base: bool,
) -> bool {
    let mut clipped = true;
    let mut depth = 0.;
    let center = points.into_iter().sum::<Vec3>() * 0.25;
    for p in points.into_iter().chain(base.then_some(center)) {
        let (z, reject) = view.test_point(math::transform(&world, p.extend(1.).to_array()));
        depth = z;
        clipped &= reject;
    }
    if !clipped {
        let coords = Vertex::square(0., uv.map(|v| v / 256.));
        let vertices = std::array::from_fn(|i| Point {
            position: points[i].to_array(),
            color,
            uv: [coords[i].u, coords[i].v],
        });
        view.enqueue(depth, Material::Add(texture), world, vertices);
    }
    !clipped
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    scene: &Scene,
    update: bool,
) -> Result<bool> {
    let mut barrier = ram.read::<Barrier>(id + 32)?;
    if update {
        if scene.end || barrier.stop != 0 {
            Tasks::destroy(ram, id)?;
            return Ok(false);
        }
        barrier.frame = barrier.frame.wrapping_add(1);
        if barrier.duration > 0 && barrier.frame > barrier.duration {
            barrier.stop = 1;
            ram.write(id + 32, bytes_of(&barrier))?;
            return Ok(false);
        }
        barrier.advance();
        ram.write(id + 32, bytes_of(&barrier))?;
    }
    let center = Vec3::from_slice(&barrier.center);
    if Activity::sample(host, ram)?.visible(center, &host.terrain, &host.files.regions) {
        let active = ram.read::<u32>(host.cues.roles.active_view)?;
        let [x, _, z] = ram.read::<[f32; 3]>(active + 32)?;
        let dx = center.x - x;
        let dz = center.z - z;
        let distance = dx * dx + dz * dz;
        if distance <= 16000000. {
            scene.frame.primary(ram, |view| {
                for _ in 0..=scene.frame.split {
                    barrier.base(view);
                    barrier.columns(view, distance < 2250000.);
                    barrier.spiral(view);
                }
            })?;
        }
    }
    Ok(false)
}
