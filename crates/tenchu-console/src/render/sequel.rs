// The Japanese GAME.EXE uses per-map shade indices and its own camera
// projection. Follow tenchu-pc's tenchu2/native/render for the scene and HUD.
use super::*;
use tenchu_assets::{model::Part, tenchu2::level::Shading};
use tenchu_core::math::Position;
use tenchu_core::tenchu2::effects::surface::Blend;
use tenchu_core::tenchu2::{
    hud::{Image, Primitive},
    world::{Assets, Frame as Update, World},
};

pub(super) struct Palette {
    far: i32,
    colors: Shading,
    masks: Vec<u8>,
}

impl Palette {
    // Reuse each projected vertex's clip-plane tests across adjacent
    // faces. Reject only if every corner lies outside the same plane.
    fn classify(&mut self, positions: &[Vec3]) {
        self.masks.clear();
        self.masks.extend(positions.iter().map(|p| {
            let x = p.x * 300.0;
            let y = p.y * 300.0;
            let w = p.z * 160.0;
            let h = p.z * 120.0;
            u8::from(p.z < NEAR)
                | (u8::from(p.z >= self.far as f32) << 1)
                | (u8::from(x < -w) << 2)
                | (u8::from(x > w) << 3)
                | (u8::from(y < -h) << 4)
                | (u8::from(y > h) << 5)
        }));
    }

    pub(super) fn outside(&self, face: &tenchu_assets::model::Face) -> bool {
        face.corners
            .iter()
            .fold(0xff, |mask, c| mask & self.masks[usize::from(c.vertex)])
            != 0
    }

    pub(super) fn color(&self, index: u8, depth: f32) -> [u8; 3] {
        let fade = ((depth as i32 >> 4) - ((self.far >> 4) - 256)).max(0);
        self.colors.color((i32::from(index) - fade).max(0) as u8)
    }
}

pub struct Map {
    radii: Vec<i32>,
    positions: Vec<Vec3>,
    masks: Vec<u8>,
}

impl Map {
    pub fn new(assets: &Assets) -> Self {
        // Bound each terrain part in its local space. The translation and
        // the view rotation can then be tested before touching its mesh.
        let radii = assets
            .level
            .map
            .iter()
            .map(|part| {
                part.geometry
                    .iter()
                    .flat_map(|m| &m.vertices)
                    .map(|v| v.iter().map(|&x| i32::from(x).abs()).sum::<i32>())
                    .max()
                    .unwrap_or(0)
                    + 4
            })
            .collect();
        Self {
            radii,
            positions: Vec::new(),
            masks: Vec::new(),
        }
    }

    fn background(
        &mut self,
        scene: &mut Scene<'_, impl Surface>,
        world: &World,
        assets: &Assets,
        palette: &mut Palette,
    ) {
        let view = world.camera.view;
        let level = &assets.level;
        let math = &assets.resources.math;
        // The sky follows the camera. The landscape is a static model
        // whose coordinates are expressed in units of 1024 world units.
        let sky_view = Matrix {
            rotation: view.rotation,
            ..Default::default()
        };
        let far = palette.far;
        palette.far = i32::MAX;
        for sky in &level.background.sky {
            let yaw = sky.yaw.wrapping_add(if sky.drift {
                world.tick.div_ceil(2) as i16
            } else {
                0
            });
            let mv = sky_view.compose(&Matrix {
                rotation: math.rotate_yxz([0, yaw, 0]),
                translation: sky.model.position.map(i32::from).into(),
            });
            for mesh in &sky.model.geometry {
                self.positions.clear();
                self.positions.extend(
                    mesh.vertices.iter().map(|&v| {
                        Vec3::from(mv.transform(v).to_array().map(|x| x as f32)) * 1024.0
                    }),
                );
                palette.classify(&self.positions);
                scene.mesh(mesh, &self.positions, &level.vram, Some(palette));
            }
            scene.flush(&level.vram);
        }
        if let Some(landscape) = &level.background.landscape {
            for mesh in &landscape.geometry {
                self.positions.clear();
                self.positions.extend(mesh.vertices.iter().map(|&v| {
                    let p = view
                        .apply_large(v.map(|x| i32::from(x) * 1024).into())
                        .wrapping_add(view.translation);
                    Vec3::from(p.to_array().map(|x| x as f32))
                }));
                palette.classify(&self.positions);
                scene.mesh(mesh, &self.positions, &level.vram, Some(palette));
            }
            scene.flush(&level.vram);
        }
        palette.far = far;
    }

    pub fn draw(
        &mut self,
        surface: &mut impl Surface,
        assets: &Assets,
        world: &World,
        frame: &Update,
    ) -> Result<()> {
        let level = &assets.level;
        let view = world.camera.view;
        let math = &assets.resources.math;
        let mut palette = Palette {
            far: assets.draw_distance,
            colors: level.shading.clone(),
            masks: std::mem::take(&mut self.masks),
        };
        if world.camera.underwater {
            palette.colors.underwater();
        }
        surface.clear();
        let translucent = std::mem::take(surface.translucent());
        let mut scene = Scene {
            surface,
            translucent,
        };
        self.background(&mut scene, world, assets, &mut palette);
        let far = palette.far;
        let mut draw =
            |scene: &mut Scene<'_, _>, part: &Part, mv: Matrix, joints: &[Matrix], vram: &Vram| {
                for mesh in &part.geometry {
                    self.positions.clear();
                    self.positions
                        .extend(mesh.vertices.iter().enumerate().map(|(i, &v)| {
                            let pose = mesh
                                .joints
                                .get(i)
                                .and_then(|&n| joints.get(usize::from(n)))
                                .unwrap_or(&mv);
                            Vec3::from(pose.transform(v).to_array().map(|n| n as f32))
                        }));
                    palette.classify(&self.positions);
                    scene.mesh(mesh, &self.positions, vram, Some(&palette));
                }
            };
        for (part, &r) in level.map.iter().zip(&self.radii) {
            let mv = view.compose(&Matrix {
                translation: part.position.map(|v| i32::from(v) * 10).into(),
                ..Default::default()
            });
            let p = mv.translation;
            if p.z + r < NEAR as i32
                || p.z - r > far
                || (p.x.abs() - r) * 300 > (p.z + r) * 160
                || (p.y.abs() - r) * 300 > (p.z + r) * 120
            {
                continue;
            }
            draw(&mut scene, part, mv, &[], &level.vram);
        }
        for model in &frame.scenery.models {
            let part = if model.stump {
                level.stumps.get(&model.model)
            } else {
                level.objects.get(model.model)
            }
            .ok_or("Missing scenery model")?;
            let mv = view.compose(&Matrix {
                translation: model.position,
                rotation: math.rotate_yxz(model.rotation),
            });
            draw(&mut scene, part, mv, &[], &level.vram);
        }
        scene.flush(&level.vram);
        let mut skeleton = world.scene.clone();
        let mut matrices = Vec::new();
        for (agent, instance) in world.actors.iter().zip(&world.instances) {
            let actor = &agent.actor;
            if actor.flags & 8 != 0 {
                continue;
            }
            let rig = &instance.rig;
            let def = assets
                .resources
                .registry
                .actor(actor.definition_kind())
                .ok_or("Missing actor definition")?;
            let body = &assets.models[&def.model];
            matrices.clear();
            for &joint in &rig.joints {
                matrices.push(view.compose(&skeleton.world(joint)?));
            }
            for (part, &mv) in body.parts.iter().zip(&matrices) {
                draw(&mut scene, part, mv, &matrices, &body.vram);
            }
            scene.flush(&body.vram);
            // Drawing or sheathing swaps slots. The model names stay in
            // allocation order, as in native/interpolation::weapons.
            let mut roots = rig.weapons;
            roots.sort_unstable();
            let names = assets
                .resources
                .weapons
                .parts(def.weapon)
                .filter_map(|p| p.model.as_ref());
            for (root, name) in roots.into_iter().flatten().zip(names) {
                if !rig.weapons[..3].contains(&Some(root)) {
                    continue;
                }
                for (i, part) in assets.weapons[name].iter().enumerate() {
                    draw(
                        &mut scene,
                        part,
                        view.compose(&skeleton.world(root + 1 + i)?),
                        &[],
                        &assets.weapon_vram,
                    );
                }
            }
            scene.flush(&assets.weapon_vram);
        }
        let mut item =
            |scene: &mut Scene<'_, _>, id, transform: Matrix, grounded: bool| -> Result<()> {
                if let Some(parts) = assets.items.model(id) {
                    let mut model = tenchu_core::scene::Scene::default();
                    let root = model.add(None, transform);
                    let pose = tenchu_core::motion::Pose::new(parts)?.bind(&mut model, root, math);
                    let mut offset = 0;
                    if grounded {
                        let mut bottom = None;
                        for (part, &joint) in parts.iter().zip(&pose) {
                            let matrix = model.world(joint)?;
                            for v in part.geometry.iter().flat_map(|mesh| &mesh.vertices) {
                                let y = matrix.transform(*v).y;
                                bottom = Some(bottom.map_or(y, |old: i32| old.max(y)));
                            }
                        }
                        if let Some(y) = bottom {
                            offset = y.wrapping_sub(transform.translation.y);
                        }
                    }
                    for (part, joint) in parts.iter().zip(pose) {
                        let mut mv = model.world(joint)?;
                        mv.translation.y = mv.translation.y.wrapping_sub(offset);
                        draw(scene, part, view.compose(&mv), &[], &assets.items.vram);
                    }
                }
                Ok(())
            };
        for (owner, id) in world.held_items() {
            let hand = world.instances[owner].rig.joints[11];
            item(&mut scene, id, skeleton.world(hand)?, false)?;
        }
        for entry in &world.items.entries {
            use tenchu_core::tenchu2::items::State;
            let Some((id, transform)) = entry.drawing(&mut skeleton, math)? else {
                continue;
            };
            item(
                &mut scene,
                id,
                transform,
                matches!(entry.state, State::Pickup(_)),
            )?;
        }
        for hook in world.items.grapples() {
            item(&mut scene, 0, hook.transform, false)?;
            let hand = world.instances[hook.owner].rig.joints[11];
            let mut previous = skeleton.world(hand)?.translation;
            let rope = if hook.state == tenchu_core::tenchu2::items::grapple::State::Flying {
                hook.rope.as_slice()
            } else {
                &[]
            };
            for &p in rope
                .iter()
                .chain(std::iter::once(&hook.transform.translation))
            {
                let [a, b] = [previous, p].map(|p| {
                    view.compose(&Matrix {
                        translation: p,
                        ..Default::default()
                    })
                    .translation
                });
                if a.z >= NEAR as i32 && b.z >= NEAR as i32 {
                    let points = [a, b].map(|v| {
                        CENTRE + vec2(v.x as f32, v.y as f32) * (300.0 * SCALE / v.z as f32)
                    });
                    scene
                        .surface
                        .line(points, 1.0 / a.z as f32, [105, 88, 64], 0);
                }
                previous = p;
            }
        }
        scene.flush(&assets.items.vram);
        self.masks = palette.masks;
        scene.quads(view, &mut skeleton, assets, frame)?;
        scene.billboards(world, assets, frame);
        scene.hud(world, assets);
        *scene.surface.translucent() = scene.translucent;
        Ok(())
    }
}

fn blend(mode: Blend, image: u8) -> u8 {
    match mode {
        Blend::Texture => match image {
            1 | 5 | 11 | 18 | 27 | 31 => 0,
            24 | 25 | 28 => 3,
            30 => 1,
            _ => 2,
        },
        Blend::Opaque => 0,
        Blend::Add => 2,
        Blend::SubtractMask => 3,
    }
}

impl<S: Surface> Scene<'_, S> {
    fn quads(
        &mut self,
        view: Matrix,
        skeleton: &mut tenchu_core::scene::Scene,
        assets: &Assets,
        frame: &Update,
    ) -> Result<()> {
        use tenchu_core::tenchu2::effects::surface::Image;
        let sprites = &assets.sprites;
        for quad in &frame.effects.quads {
            let (mut image, id) = match quad.image {
                Image::Effect(id) => (sprites.effects[usize::from(id)], id),
                Image::Item(id) => (sprites.items[usize::from(id)], 0),
            };
            if quad.blend == Blend::SubtractMask {
                image.palette = sprites.effects[5].palette;
            }
            let mut transform = Matrix {
                translation: quad.position,
                ..Default::default()
            };
            if let Some(parent) = quad.parent {
                transform = skeleton.world(parent)?.compose(&transform);
            }
            let mv = view.compose(&transform);
            let vertices = [0, 1, 2, 3].map(|i| {
                let uv = Vec2::from(image.uv.map(f32::from))
                    + vec2((i & 1) as f32, (i >> 1) as f32)
                        * (Vec2::from(image.size.map(f32::from)) - Vec2::splat(0.01));
                let p = mv.transform(quad.corners[i].to_array());
                Vertex {
                    position: Vec3::from(p.to_array().map(|v| v as f32)),
                    uv,
                    color: Vec3::from(quad.color.map(f32::from)),
                }
            });
            for indices in [[0, 1, 2], [1, 3, 2]] {
                self.clip(
                    Triangle {
                        vertices: indices.map(|i| vertices[i]),
                        texture: Some(Texture {
                            page: image.page,
                            palette: image.palette,
                        }),
                        blend: blend(quad.blend, id),
                    },
                    true,
                    true,
                    &sprites.vram,
                );
            }
        }
        Ok(())
    }

    fn billboards(&mut self, world: &World, assets: &Assets, frame: &Update) {
        let view = world.camera.view;
        let project = |p: Position| {
            let v = view.apply_large(p).wrapping_add(view.translation);
            if v.z < NEAR as i32 {
                return None;
            }
            Some(([(v.x * 300 / v.z) as i16, (v.y * 300 / v.z) as i16], v.z))
        };
        let images = &assets.sprites;
        for source in &frame.scenery.sprites {
            let Some((xy, z)) = project(source.position) else {
                continue;
            };
            let mut sprite = Sprite::new(source.image, xy);
            sprite.scale = source
                .scale
                .map(|n| (n * 16 * 300 / z).clamp(0, 32767) as i16);
            sprite.rotation = source.rotation;
            sprite.color = [source.color; 3];
            sprite.blend = source.blend + 1;
            self.sprite(&sprite, 1.0 / z as f32, &images.vram);
        }
        for entry in &world.items.entries {
            if let tenchu_core::tenchu2::items::State::Arrow(arrow) = &entry.state
                && arrow.flame
                && let Some((xy, z)) = project(arrow.flight.position)
            {
                let mut sprite = Sprite::new(
                    images.effects[12 + (world.tick.wrapping_sub(1) & 3) as usize],
                    xy,
                );
                sprite.scale = [(4096 * 2400 / z).min(32767) as i16; 2];
                sprite.blend = 2;
                self.sprite(&sprite, 1.0 / z as f32, &images.vram);
            }
        }
        for source in &frame.effects.sprites {
            let Some((xy, z)) = project(source.position) else {
                continue;
            };
            let mut image = images.effects[usize::from(source.image)];
            if source.blend == Blend::SubtractMask {
                image.palette = images.effects[5].palette;
            }
            let mut sprite = Sprite::new(image, xy);
            sprite.scale = if source.depth == 0 {
                source.size.map(|r| {
                    tenchu_core::tenchu2::effects::blood::billboard_scale(
                        i32::from(r),
                        (z as u16) >> 4,
                    )
                })
            } else {
                source.scale
            };
            sprite.color = source.color;
            sprite.rotation = source.rotation;
            sprite.blend = blend(source.blend, source.image);
            self.sprite(&sprite, 1.0 / z as f32, &images.vram);
        }
        self.flush(&images.vram);
    }

    fn hud(&mut self, world: &World, assets: &Assets) {
        let images = &assets.sprites;
        for (i, primitive) in world.controls.hud.frame.iter().rev().enumerate() {
            let z = 1.0 + i as f32;
            let source = match primitive {
                Primitive::Breath(w) => {
                    let a = screen([-113, 84]);
                    let b = screen([-113 + *w as i16, 84]);
                    for y in [0.0, 1.0] {
                        self.surface
                            .line([a, b].map(|p| p + vec2(0.0, y)), z, [32, 64, 128], 0);
                    }
                    continue;
                }
                Primitive::Sprite(source) => source,
            };
            let image = match source.image {
                Image::Item(id) => images.items[42 + id],
                Image::Selection => images.items[63],
                Image::PlayerFrame => images.items[34],
                Image::PlayerFill => images.items[40],
                Image::EnemyFrame => images.items[35],
                Image::EnemyFill => images.items[41],
                Image::Ki(id) => images.items[36 + id],
                Image::Digit(_) => images.effects[27],
                Image::Aim => images.effects[30],
                Image::Bandage => continue,
            };
            let mut sprite = Sprite::new(image, source.position);
            if let Image::Digit(n) = source.image {
                sprite.image.uv[0] = image.uv[0].wrapping_add(n * 4);
                sprite.image.size = [4, 5];
                sprite.origin = [2, 3];
            }
            if let Some(w) = source.width {
                sprite.image.size[0] = w;
            }
            sprite.scale = [source.scale; 2];
            sprite.rotation = source.rotation;
            sprite.color = source.color;
            sprite.blend = match source.image {
                Image::Selection | Image::Ki(_) => 2,
                Image::Aim => 1,
                _ => 0,
            };
            self.sprite(&sprite, z, &images.vram);
        }
    }
}
