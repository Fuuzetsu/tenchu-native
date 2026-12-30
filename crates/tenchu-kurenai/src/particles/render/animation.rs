use super::{Blend, Draw, Primitive, Texture, Vertex, World, fixed, quad};
use crate::{
    math::{normalized, sin_cos},
    particles::{Animation, Particle, status},
};
use glam::{Vec3, Vec4};
use tenchu_assets::kurenai::effects::Recipe;

fn texture(world: &World, kind: u16, recipe: &Recipe) -> Texture {
    match kind {
        87 | 88 | 90..=94 | 96 | 97 | 99 => {
            Texture::Slot(if world.stage.episode == 33 { 3 } else { 5 })
        }
        300 => Texture::Slot(9),
        _ if matches!(recipe.primitive, 0 | 1 | 15 | 32) => Texture::Solid,
        _ => Texture::Page(usize::from(recipe.environment)),
    }
}

fn start(mode: u8) -> Blend {
    match mode {
        2 | 5 => Blend::Add,
        3 => Blend::Subtract,
        _ => Blend::Alpha,
    }
}

fn switch(blend: &mut Blend, recipe: &Recipe, i: usize) {
    let n = recipe.count;
    match recipe.blend {
        0 if i == n / 2 => *blend = Blend::Add,
        4 | 5 if i == n / 2 => *blend = Blend::Subtract,
        6 if i == n / 3 => *blend = Blend::Add,
        6 if i == n * 2 / 3 => *blend = Blend::Subtract,
        _ => (),
    }
}

fn unlimited(kind: u16) -> bool {
    matches!(kind,5|10|11|34|35|61..=63|66..=81|95|102|130|166..=168|170..=173|192|197|245|253|259|260|263..=265|267|268|273|297..=301|303..=314|348|349)
}

pub(in crate::particles) fn attached_visible(
    view: crate::projection::Projection,
    p: &Particle,
    origin: Vec3,
    recipe: &Recipe,
) -> bool {
    view.project(p.position + origin)
        .and_then(|point| Draw::billboard(view, point, p, recipe))
        .is_some()
}

impl Draw<'_> {
    pub(super) fn normal(&self) -> Vec3 {
        // The W row of viewProjection is the normalized view direction.
        -self.view.matrix.row(3).truncate()
    }

    pub(super) fn corners(&self, [a, b, c, d]: [Vec3; 4]) -> Option<[Vec4; 4]> {
        Some([
            self.project(a)?,
            self.project(b)?,
            self.project(c)?,
            self.project(d)?,
        ])
    }

    pub(super) fn animation(
        &mut self,
        world: &World,
        task: &Animation,
        room: super::Room,
        pool_scale: f32,
    ) {
        let kind = task.kind;
        if task.delay != 0
            || matches!(kind, 5 | 10 | 11)
            || status::tracked(kind)
                && (world.mission.game.cutscene_status & 1 != 0
                    || world.partner.as_deref().is_some_and(|p| {
                        task.owner == Some(p.player.actor.id) && !p.separate_view(&world.mission)
                    }))
        {
            return;
        }
        let (parent, samples) = if world.mission.game.paused && kind != 89 {
            (task.position, &task.particles)
        } else {
            (task.frame.origin, &task.frame.samples)
        };
        // CreateGndEffect requests 139–148, 150 and their companion layers.
        if matches!(
            kind,
            26 | 38..=41 | 175 | 178 | 201 | 279 | 280 | 288 | 289 | 291
        ) && !room.splash_visible(world, parent)
        {
            return;
        }
        if kind == 281 && pool_scale != 1. {
            // Scale the four stains in the surface plane before projection.
            let mut scaled = samples.clone();
            for p in &mut scaled {
                p.size *= pool_scale;
            }
            self.samples(world, kind, parent, &scaled);
        } else {
            self.samples(world, kind, parent, samples);
        }
    }

    pub(super) fn samples(&mut self, world: &World, kind: u16, parent: Vec3, samples: &[Particle]) {
        let recipe = &world.data.effects[usize::from(kind)];
        let texture = texture(world, kind, recipe);
        self.batch(kind, parent, samples, recipe, texture);
    }

    pub(super) fn batch(
        &mut self,
        kind: u16,
        parent: Vec3,
        samples: &[Particle],
        recipe: &Recipe,
        texture: Texture,
    ) {
        let mut blend = start(recipe.blend);
        let extent = recipe.texture.extent.map(f32::from);
        for (i, p) in samples.iter().enumerate() {
            if p.delay != 0
                || p.life == 0 && (!recipe.repeat || matches!(kind, 90..=92))
                || !unlimited(kind) && !self.view.particle_range(p.position)
            {
                continue;
            }
            switch(&mut blend, recipe, i);
            if recipe.primitive == 3 {
                self.framebuffer(p, blend);
                continue;
            }
            if recipe.primitive == 21 {
                self.distort(p, if recipe.rotating { p.angle } else { 0. }, blend);
                continue;
            }
            if recipe.primitive == 22 {
                self.thunder(texture, blend, p, extent);
                continue;
            }
            if recipe.primitive == 16 {
                if i == 0 {
                    self.spline(texture, blend, samples, kind, extent);
                }
                return;
            }
            if let Some(shape) = self.shape(p, parent, recipe, i) {
                (self.emit)(texture, blend, shape);
            }
        }
    }

    fn shape(&self, p: &Particle, origin: Vec3, r: &Recipe, index: usize) -> Option<Primitive> {
        let mode = r.primitive;
        let extent = r.texture.extent.map(f32::from);
        let uv = p.uv.map(f32::from);
        let position = p.position;
        let size = p.size;
        let x = Vec3::X * size.x;
        let z = Vec3::Z * size.z;
        let points = match mode {
            0 | 32 => {
                let endpoint = if mode == 0 {
                    p.previous
                } else {
                    position - normalized(p.velocity) * size.y
                };
                let [a, b] = [self.project(position)?, self.project(endpoint)?];
                let second = u32::from_le_bytes(p.color).wrapping_sub(u32::from(p.color[3]) << 23);
                return Some(Primitive::Line([
                    Vertex {
                        position: a.with_w(1.),
                        uv: [0.; 2],
                        color: p.color,
                    },
                    Vertex {
                        position: b.with_w(1.),
                        uv: [0.; 2],
                        color: second.to_le_bytes(),
                    },
                ]));
            }
            1 | 2 | 5 | 6 | 29 | 30 => {
                let position = if matches!(mode, 29 | 30) {
                    position + origin
                } else {
                    position
                };
                let center = self.project(position)?;
                return Self::billboard(self.view, center, p, r);
            }
            4 => [
                position - x - z,
                position + x - z,
                position - x + z,
                position + x + z,
            ],
            7 => {
                let (s, c) = sin_cos(std::f32::consts::FRAC_PI_2 * index as f32);
                [-x - z, -z, -x, Vec3::ZERO].map(|offset| {
                    let d = offset * 2.;
                    Vec3::new(c * d.x + s * d.z, 0., -s * d.x + c * d.z) + position
                })
            }
            9 | 23 => {
                let normal = if mode == 9 {
                    p.axis
                } else {
                    normalized(p.velocity)
                };
                p.normal_quad(normal)
            }
            12 | 24 | 28 => {
                let normal = if mode == 28 {
                    Vec3::NEG_Y
                } else {
                    normalized(self.normal())
                };
                let forward = normalized(if mode == 12 {
                    position - origin
                } else {
                    p.velocity
                });
                let side = normalized(normal.cross(forward)) * size.x;
                let top = position + forward * size.y;
                let bottom = if mode == 12 { side * 0.1 } else { side };
                [top - side, top + side, position - bottom, position + bottom]
            }
            15 => {
                let p0 = self.project(position)?.with_w(1.);
                return Some(quad(
                    [p0, p0 + Vec4::X, p0 + Vec4::Y, p0 + Vec4::X + Vec4::Y],
                    [0.; 2],
                    [0.; 2],
                    p.color,
                ));
            }
            33 => {
                let d = normalized(p.velocity) * size.x;
                let y = Vec3::Y * size.y;
                [
                    position + d - y,
                    position - d - y,
                    position + d,
                    position - d,
                ]
            }
            _ => return None,
        };
        Some(quad(self.corners(points)?, uv, extent, p.color))
    }

    fn billboard(
        view: crate::projection::Projection,
        projected: Vec4,
        p: &Particle,
        r: &Recipe,
    ) -> Option<Primitive> {
        let scale = projected.w * view.focal_length;
        let mode = r.primitive;
        let mut center = projected.with_w(1.);
        let size = p.size;
        let points = if mode == 1 || matches!(mode, 2 | 29) && r.rotating {
            let (s, c) = sin_cos(p.angle);
            let x = fixed(scale * c * size.x);
            let y = fixed(scale * s * size.x);
            if x > 512. || y > if mode == 1 { 512. } else { 480. } {
                return None;
            }
            let mut a = Vec4::new(x, fixed(scale * s * size.y * view.scale_y), 0., 0.);
            let b = Vec4::new(y, -fixed(scale * c * size.y * view.scale_y), 0., 0.);
            if mode == 1 {
                let third = center + a;
                a.x = fixed(a.x * 0.5);
                return Some(Primitive::Triangle([center - a, center - b, third].map(
                    |position| Vertex {
                        position,
                        uv: [0.; 2],
                        color: p.color,
                    },
                )));
            }
            [center - a, center + b, center - b, center + a]
        } else {
            let (width, height) = if matches!(mode, 6 | 30) {
                let depth = if mode == 6 {
                    r.start_size.minimum[2]
                } else {
                    40.
                };
                center.z += (depth * scale * 16.).trunc();
                (fixed(size.x * scale), fixed(size.y * scale * view.scale_y))
            } else {
                let x = fixed(size.x * projected.w * view.focal_length);
                let y = fixed(size.y * projected.w * view.focal_length * view.scale_y);
                (x, if mode == 5 { 2. * y } else { y })
            };
            if width > 512. || height > 480. {
                return None;
            }
            let x = Vec4::X * width;
            let y = Vec4::Y * height;
            let low = if mode == 5 { center } else { center + y };
            [center - x - y, center + x - y, low - x, low + x]
        };
        let uv = p.uv.map(|v| f32::from(v) + 0.5);
        Some(quad(points, uv, r.texture.extent.map(f32::from), p.color))
    }
}
