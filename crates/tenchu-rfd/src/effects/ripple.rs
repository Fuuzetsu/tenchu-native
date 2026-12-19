//! Surface rings. Small ripples spend the first tick setting up their
//! edges. Wide ripples draw and count down immediately.
use super::{Frame, Material, Point, View};
use crate::{
    WaterContact,
    host::{Host, Memory, op},
    math::{self, IDENTITY},
    model,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use tenchu_assets::Result;

type Vector = [f32; 4];

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Ring {
    region: i16,
    padding: i16,
    center: Vector,
    edges: [Vector; 4],
    alpha: u8,
    crossfade: u8,
    life: i16,
    phase: i16,
    tail: i16,
}

pub(crate) fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    center: Vector,
    stage: u32,
    callbacks: u32,
    wide: bool,
) -> Result<u32> {
    let [callback, alternate] = ram.read::<[u32; 2]>(callbacks + 8 * u32::from(wide))?;
    let task = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback,
            alternate,
            priority: 23000,
            group: 17,
            size: 32 + size_of::<Ring>() as u32,
            label: *b"hamo",
        },
    )?;
    let p = task + 36;
    ram.write(p, bytes_of(&center))?;
    let region = host
        .terrain
        .water(ram, &host.files.regions.shallows, [p, p + 4, stage, 0])? as i16;
    ram.write(task + 32, bytes_of(&region))?;
    let life = if region <= 0 {
        0i16
    } else if wide {
        80
    } else {
        40
    };
    ram.write(task + 118, bytes_of(&[life, 0]))?;
    if life > 0 {
        let position = Vec3::from_array(ram.read(p)?);
        host.water_contacts
            .push(WaterContact::Ripple { position, wide });
    }
    Ok(task)
}

impl Ring {
    fn expand(&mut self, d: f32) {
        self.edges[0][0] += d;
        self.edges[1][2] += d;
        self.edges[2][2] -= d;
        self.edges[3][0] -= d;
    }

    fn advance(&mut self, wide: bool) -> bool {
        match self.phase {
            0 => {
                self.edges = [self.center; 4];
                self.expand(if wide { 60. } else { 16. });
                self.alpha = 80;
                if !wide {
                    self.crossfade = 0;
                }
                self.phase = 1;
                wide
            }
            1 if wide => {
                self.expand(5.);
                self.alpha = self
                    .alpha
                    .saturating_sub(if self.alpha >= 40 { 2 } else { 1 });
                true
            }
            1 => {
                self.expand(4.);
                let (delta, fade) = match self.life {
                    31..=i16::MAX => (-8, 6),
                    21..=30 => (4, -6),
                    11..=20 => (-4, 2),
                    _ => {
                        self.alpha = 0;
                        (0, -1)
                    }
                };
                self.alpha = self.alpha.wrapping_add_signed(delta);
                self.crossfade = self.crossfade.wrapping_add_signed(fade);
                true
            }
            _ => wide,
        }
    }

    fn layer(&self, view: &mut View, stage: u32, wide: bool, tile: u8, alpha: u8, add: bool) {
        let height = if add { 3.5 } else { 0.5 };
        let positions = self.edges.map(|[x, y, z, _]| Vec3::new(x, -y + height, z));
        let center = positions.into_iter().sum::<Vec3>() * 0.25;
        let mut world = IDENTITY;
        world[3] = center.extend(1.).to_array();
        let relative = positions.map(|p| p - center);
        let corners = relative.map(|p| math::transform(&world, p.extend(1.).to_array()));
        let Some(depth) = view.quad_depth4(corners) else {
            return;
        };
        let (u, v) = if wide && matches!(stage, 4 | 29) {
            (0.5, 0.)
        } else {
            let x = if wide || stage == 1 {
                64.
            } else {
                64. + 48. * f32::from(tile)
            };
            (x / 256., 208. / 256.)
        };
        let d = 48. / 256.;
        let uv = [[u, v], [u, v + d], [u + d, v], [u + d, v + d]];
        let rgb = match stage {
            0 | 16 if !wide => 0x808080,
            28 if !wide => 0x505050,
            _ => 0x202020,
        };
        let color = (u32::from(alpha.saturating_mul(2)) << 24) | rgb;
        let vertices = std::array::from_fn(|i| Point {
            position: relative[i].to_array(),
            color,
            uv: uv[i],
        });
        view.enqueue(
            depth,
            if add {
                Material::Add(4)
            } else {
                Material::Subtract(4)
            },
            world,
            vertices,
        );
    }

    fn draw(&self, view: &mut View, stage: u32, wide: bool) {
        if wide {
            for add in [true, false] {
                self.layer(view, stage, true, 0, self.alpha, add);
            }
            return;
        }
        if self.life > 10 {
            self.layer(
                view,
                stage,
                false,
                if self.life > 30 { 0 } else { 2 },
                self.alpha,
                true,
            );
        }
        self.layer(
            view,
            stage,
            false,
            if self.life > 20 { 1 } else { 3 },
            self.crossfade,
            true,
        );
        if self.life > 10 {
            let tile = if self.life > 30 {
                0
            } else if self.life > 20 {
                1
            } else {
                2
            };
            self.layer(view, stage, false, tile, 16, false);
        } else {
            // The final interval really does submit the additive layer twice.
            self.layer(view, stage, false, 3, self.crossfade, true);
        }
    }
}

pub(crate) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    op: u32,
    [a, b, c, d]: [u32; 4],
) -> Result<u32> {
    match op {
        op::RippleEmitter => {
            let task = host.tasks.schedule(
                ram,
                &mut host.pool,
                Spec {
                    callback: b,
                    alternate: 0,
                    priority: 23000,
                    group: 17,
                    size: 44,
                    label: *b"kosi",
                },
            )?;
            ram.write(task + 32, bytes_of(&a))?;
            ram.write(task + 40, &[0; 2])?;
            Ok(task)
        }
        op::StepRippleEmitter => {
            let model = ram.read::<u32>(a + 32)?;
            if d != 0 || ram.read::<u32>(model + 212)? & 0x400 != 0 {
                Tasks::destroy(ram, a)?;
                return Ok(0);
            }
            let mut timer = ram.read::<i16>(a + 40)?.wrapping_add(1);
            if timer >= 50 {
                timer = 0;
            }
            ram.write(a + 40, bytes_of(&timer))?;
            if timer == 0 {
                start(host, ram, model::joint_point(ram, model, 10)?, b, c, true)?;
            }
            Ok(0)
        }
        op::StageRipple => {
            let wide = d != 0 || matches!(b, 4 | 5 | 7 | 29);
            if !wide && !matches!(b, 0 | 1 | 3 | 12 | 16) {
                return Ok(0);
            }
            start(host, ram, ram.read(a)?, b, c, wide)
        }
        op::StepRipple => {
            let wide = d & 1 != 0;
            let update = d & 2 != 0;
            let mut ring: Ring = ram.read(a + 32)?;
            if update && (d & 4 != 0 || ring.life == 0) {
                Tasks::destroy(ram, a)?;
                return Ok(0);
            }
            let draw = if update {
                ring.advance(wide)
            } else {
                ring.phase != 0
            };
            if draw {
                let frame: Frame = ram.read(c)?;
                frame.draw_water(ram, &mut host.graphics.effects, |view| {
                    ring.draw(view, b, wide)
                })?;
                if update && ring.life != 0 {
                    ring.life = ring.life.wrapping_sub(1);
                }
            }
            if update {
                ram.write(a + 32, bytes_of(&ring))?;
            }
            Ok(u32::from(draw && ring.phase != 0))
        }
        _ => unreachable!(),
    }
}
