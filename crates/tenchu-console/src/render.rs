mod raster;
pub mod sequel;

use crate::{HEIGHT, WIDTH};
use glam::{Vec2, Vec3, vec2};
use tenchu_assets::{
    Result,
    model::{Geometry, Texture},
    texture::Vram,
};
use tenchu_core::{
    game::Game,
    hud::Sprite,
    math::Matrix,
    projection::{DEPTH_CUE, DISTANCE},
};

pub use raster::{Frame, Triangle, Vertex};

pub trait Surface {
    fn clear(&mut self);
    fn translucent(&mut self) -> &mut Vec<Triangle>;
    fn triangle(&mut self, triangle: Triangle, vram: &Vram);
    fn line(&mut self, points: [Vec2; 2], z: f32, color: [u8; 3], mode: u8);
    fn band(&mut self, top: usize, bottom: usize, color: [u8; 3], mode: u8);
}

struct Scene<'a, S> {
    surface: &'a mut S,
    translucent: Vec<Triangle>,
}

pub fn draw(surface: &mut impl Surface, game: &Game) -> Result<()> {
    let translucent = std::mem::take(surface.translucent());
    let mut scene = Scene {
        surface,
        translucent,
    };
    let result = scene.draw(game);
    scene.translucent.clear();
    *scene.surface.translucent() = scene.translucent;
    result
}

const SCALE: f32 = WIDTH as f32 / 320.0;
const CENTRE: Vec2 = vec2(WIDTH as f32 * 0.5, HEIGHT as f32 * 0.5);
const NEAR: f32 = 96.0;

fn screen(xy: [i16; 2]) -> Vec2 {
    Vec2::from(xy.map(f32::from)) * SCALE + CENTRE
}

impl<S: Surface> Scene<'_, S> {
    fn draw(&mut self, game: &Game) -> Result<()> {
        self.surface.clear();
        let mission = &game.mission;
        let view = game.rendered_view;
        let vram = &mission.vram;
        let mut positions = Vec::new();
        let mut draw = |meshes: &[Geometry], transform: Matrix| {
            let mv = view.compose(&transform);
            for mesh in meshes {
                positions.clear();
                positions.extend(
                    mesh.vertices
                        .iter()
                        .map(|&v| Vec3::from(mv.transform(v).to_array().map(|n| n as f32))),
                );
                self.mesh(mesh, &positions, vram, None);
            }
        };
        for id in game
            .construction
            .select(&game.scene, &game.camera)?
            .into_iter()
            .flatten()
        {
            let object = &game.construction.objects[id];
            let mesh = game.construction.geometry(object, mission)?;
            draw(
                std::slice::from_ref(mesh),
                game.scene.models[object.model].local,
            );
        }
        for &id in &game.visible {
            let actor = game.roster.get(id);
            for (i, (part, &pose)) in mission.models[&actor.rendered_mesh_kind]
                .iter()
                .zip(&actor.rendered)
                .enumerate()
            {
                if actor.render_mask & (1 << i) != 0 {
                    draw(&part.geometry, pose);
                }
            }
            for weapon in actor.weapons.iter().take(2).flatten() {
                draw(&mission.weapons.models[&weapon.kind], weapon.rendered);
            }
        }
        for &(index, matrix) in game.items.models.iter().chain(&game.misc.models) {
            draw(&mission.common_models[&index], matrix);
        }
        for &(kind, matrix) in &game.items.weapons {
            draw(&mission.weapons.models[&kind], matrix);
        }
        for wire in &game.effects.wires {
            if let Some((matrix, _)) = wire.hook {
                draw(&mission.common_models[&26], matrix);
            }
        }
        for (instances, index) in [(&game.effects.shadows, 25), (&game.effects.blood_pools, 31)] {
            for shadow in instances {
                let rotation = game
                    .math
                    .rotate_yxz(shadow.rotation)
                    .map(|row| row.map(|n| (i32::from(n).wrapping_mul(shadow.scale) >> 12) as i16));
                draw(
                    &mission.common_models[&index],
                    Matrix {
                        rotation,
                        translation: shadow.position,
                    },
                );
            }
        }
        self.effects(game);
        self.flush(vram);
        self.interface(game);
        Ok(())
    }

    fn flush(&mut self, vram: &Vram) {
        self.translucent.sort_by_key(|t| {
            t.vertices
                .iter()
                .map(|v| v.position.z)
                .sum::<f32>()
                .to_bits()
        });
        for triangle in self.translucent.drain(..) {
            self.surface.triangle(triangle, vram);
        }
    }

    fn mesh(
        &mut self,
        mesh: &Geometry,
        positions: &[Vec3],
        vram: &Vram,
        palette: Option<&sequel::Palette>,
    ) {
        for face in mesh.faces.iter().take_while(|face| face.flags & 1 != 0) {
            if palette.is_some_and(|p| p.outside(face)) {
                continue;
            }
            let blend = if face.translucent {
                face.texture.map_or(1, |t| ((t.page >> 5) & 3) as u8 + 1)
            } else {
                0
            };
            let vertex = |i: usize| {
                let corner = face.corners[i];
                let position = positions[usize::from(corner.vertex)];
                Vertex {
                    position,
                    uv: Vec2::from(corner.uv.map(f32::from)) + Vec2::splat(0.5),
                    color: Vec3::from(
                        palette
                            .map_or(corner.color, |p| p.color(corner.color[0], position.z))
                            .map(f32::from),
                    ),
                }
            };
            let [a, b, c] = [0, 1, 2].map(vertex);
            let mut submit = |v| {
                self.clip(
                    Triangle {
                        vertices: v,
                        texture: face.texture,
                        blend,
                    },
                    face.double_sided,
                    palette.is_some(),
                    vram,
                )
            };
            submit([a, b, c]);
            if face.corners.len() == 4 {
                submit([b, vertex(3), c]);
            }
        }
    }

    fn clip(&mut self, triangle: Triangle, double_sided: bool, sequel: bool, vram: &Vram) {
        let mut poly = [Vertex::default(); 4];
        let mut count = 0;
        let mut prev = triangle.vertices[2];
        for v in triangle.vertices {
            let (z0, z1) = (prev.position.z, v.position.z);
            if (z0 < NEAR) != (z1 < NEAR) {
                poly[count] = prev.lerp(v, (NEAR - z0) / (z1 - z0));
                count += 1;
            }
            if z1 >= NEAR {
                poly[count] = v;
                count += 1;
            }
            prev = v;
        }
        for v in &mut poly[..count] {
            let q = v.position.z.recip();
            let distance = if sequel { 300.0 } else { f32::from(DISTANCE) };
            let xy = v.position.truncate() * (distance * SCALE * q) + CENTRE;
            v.position = xy.extend(q);
            v.uv *= q;
            if sequel {
                continue;
            }
            let fog = (DEPTH_CUE[0] as f32 * f32::from(DISTANCE) / 256.0 * q
                + DEPTH_CUE[1] as f32 / 16_777_216.0)
                .clamp(0.0, 1.0);
            v.color *= 1.0 - fog;
        }
        for i in 2..count {
            let vertices = [poly[0], poly[i - 1], poly[i]];
            let [a, b, c] = vertices.map(|v| v.position.truncate());
            let area = (b - a).perp_dot(c - a);
            if (!double_sided && area < 0.0) || area.abs() < 0.001 {
                continue;
            }
            let min = a.min(b).min(c);
            let max = a.max(b).max(c);
            if min.x >= WIDTH as f32 || min.y >= HEIGHT as f32 || max.x <= 0.0 || max.y <= 0.0 {
                continue;
            }
            self.submit(
                Triangle {
                    vertices,
                    ..triangle
                },
                vram,
            );
        }
    }

    fn submit(&mut self, triangle: Triangle, vram: &Vram) {
        if triangle.blend == 0 {
            self.surface.triangle(triangle, vram);
        } else {
            self.translucent.push(triangle);
        }
    }

    fn sprite(&mut self, sprite: &Sprite, z: f32, vram: &Vram) {
        let image = sprite.image;
        let (sin, cos) = (sprite.rotation as f32 / 4096.0).to_radians().sin_cos();
        let corners = [Vec2::ZERO, Vec2::X, Vec2::Y, Vec2::ONE].map(|corner| {
            let local = corner * Vec2::from(image.size.map(f32::from));
            let offset = (local - Vec2::from(sprite.origin.map(f32::from)))
                * Vec2::from(sprite.scale.map(f32::from))
                * (SCALE / 4096.0);
            let pos = screen(sprite.xy)
                + vec2(
                    cos * offset.x - sin * offset.y,
                    sin * offset.x + cos * offset.y,
                );
            Vertex {
                position: pos.extend(z),
                uv: (Vec2::from(image.uv.map(f32::from)) + local) * z,
                color: Vec3::from(sprite.color.map(f32::from)),
            }
        });
        for indices in [[0, 1, 2], [1, 3, 2]] {
            let triangle = Triangle {
                vertices: indices.map(|i| corners[i]),
                texture: Some(Texture {
                    page: image.page,
                    palette: image.palette,
                }),
                blend: sprite.blend,
            };
            if z >= 1.0 {
                self.surface.triangle(triangle, vram);
            } else {
                self.submit(triangle, vram);
            }
        }
    }

    fn effects(&mut self, game: &Game) {
        let mission = &game.mission;
        for wire in &game.effects.wires {
            for &(points, depth) in &wire.lines {
                self.surface.line(
                    points.map(screen),
                    1.0 / (16.0 * f32::from(depth.max(1))),
                    [80, 72, 56],
                    0,
                );
            }
        }
        for line in &game.effects.lines {
            self.surface.line(
                line.points.map(screen),
                1.0 / (16.0 * f32::from(line.depth.max(1))),
                line.color,
                2,
            );
        }
        for drawing in game
            .effects
            .drawings
            .iter()
            .chain(&game.items.drawings)
            .chain(&game.misc.drawings)
        {
            let (image, blend, bottom) = drawing.graphic.material();
            let q = 1.0 / (16.0 * f32::from(drawing.depth.max(1)));
            if let Some(index) = image {
                let mut sprite = Sprite::new(mission.images[index], drawing.xy);
                if bottom {
                    sprite.origin[1] = sprite.image.size[1] as i16;
                }
                sprite.rotation = drawing.rotation;
                sprite.scale = drawing.scale.map(|n| n as i16);
                sprite.color = drawing.color;
                sprite.blend = blend;
                self.sprite(&sprite, q, &mission.vram);
            } else {
                let a = screen(drawing.xy);
                let b = a + Vec2::from(drawing.scale.map(|n| n as f32)) * SCALE;
                self.surface.line([a, b], q, drawing.color, blend);
            }
        }
        let trails = game
            .visible
            .iter()
            .flat_map(|&id| game.roster.get(id).trails.iter().flatten());
        for trail in trails.chain(&game.items.trails) {
            if trail.depth == 0 {
                continue;
            }
            let image = mission.images[10];
            let q = 1.0 / (4.0 * f32::from(trail.depth));
            for i in 1..trail.count {
                let vertices = [0, 1, 2, 3].map(|n| {
                    let j = i - (n & 1);
                    let uv = vec2((n & 1) as f32, (n >> 1) as f32)
                        * Vec2::from(image.size.map(f32::from));
                    Vertex {
                        position: screen(trail.points[j][n >> 1]).extend(q),
                        uv: (uv + Vec2::from(image.uv.map(f32::from))) * q,
                        color: Vec3::splat(((trail.count - j) * 127 / trail.count) as f32),
                    }
                });
                for idx in [[0, 1, 2], [1, 3, 2]] {
                    self.translucent.push(Triangle {
                        vertices: idx.map(|j| vertices[j]),
                        texture: Some(Texture {
                            page: image.page,
                            palette: image.palette,
                        }),
                        blend: 2,
                    });
                }
            }
        }
    }

    fn interface(&mut self, game: &Game) {
        if game.cinematic.frame {
            let bar = (SCALE * 30.0).round() as usize;
            self.surface.band(0, bar, [1; 3], 0);
            self.surface.band(HEIGHT - bar, HEIGHT, [1; 3], 0);
        }
        if let Some(shade) = game.hud.map.dim {
            self.surface.band(0, HEIGHT, [shade; 3], 3);
        }
        for sprite in game
            .items
            .sprites
            .iter()
            .chain(game.hud.sprites.iter().rev())
            .chain(&game.cinematic.sprites)
        {
            self.sprite(sprite, 256.0 - f32::from(sprite.depth), &game.mission.vram);
        }
        for line in &game.hud.map.lines {
            self.surface
                .line(line.points.map(screen), 257.0, line.color, 0);
        }
        for &(_, color) in &game.effects.fades {
            self.surface.band(0, HEIGHT, color, 2);
        }
    }
}
