use super::{
    geometry::{Mesh, Page},
    gpu::{Capture, Gpu},
};
use std::collections::HashMap;
use tenchu_assets::kurenai::{
    hud::HudData,
    scenery::{Environment, SceneTexture},
    ui::SOLID,
};
use tenchu_kurenai::{
    particles::render::{self, Texture},
    projection::Projection,
};
use tenchu_kurenai::{player::View, scenery::project_sky, world::World};

#[derive(Clone, Copy)]
struct Entry {
    original: Page,
    scene: Page,
}

pub(super) struct Effects<'a> {
    pub precipitation: bool,
    pub compact_flames: bool,
    pub blood: &'a crate::settings::Blood,
    pub replaced_ropes: &'a [usize],
    pub tracks: Option<&'a super::super::tracks::Tracks>,
    pub weather: &'a mut super::weather::Atmosphere,
    pub map: &'a super::geometry::StageDraw<'a>,
}

// The PS2 chooses width and height independently. Limit extreme aspect
// ratios while preserving each sprite's area and its base on the brazier.
fn compact_flame(q: &mut [render::Vertex; 4], scale_y: f32) {
    let width = q[1].position.x - q[0].position.x;
    let height = (q[2].position.y - q[0].position.y) / scale_y;
    if width <= 0. || height <= 0. || (0.5..=2.).contains(&(height / width)) {
        return;
    }
    let ratio = (height / width).clamp(0.5, 2.);
    let w = (width * height / ratio).sqrt();
    let center = q[0].position.x + width * 0.5;
    let top = q[2].position.y - w * ratio * scale_y;
    for (i, vertex) in q.iter_mut().enumerate() {
        vertex.position.x = center + if i & 1 == 0 { -0.5 * w } else { 0.5 * w };
        if i < 2 {
            vertex.position.y = top;
        }
    }
}

pub(super) struct Overlay {
    pages: HashMap<usize, Entry>,
    slots: HashMap<i32, Entry>,
}

impl Overlay {
    pub fn new(gpu: &mut Gpu, textures: Vec<SceneTexture>, episode: u8, env: &Environment) -> Self {
        let mut slots = HashMap::new();
        let mut pages = HashMap::from([(
            SOLID,
            Entry {
                original: Page::SOLID,
                scene: Page::SOLID,
            },
        )]);
        for texture in &textures {
            let page = usize::from(texture.page);
            let cockpit =
                HudData::texture(&textures, page).is_some_and(|t| std::ptr::eq(t, texture));
            if !cockpit && texture.slot < 0 {
                continue;
            }
            let original = Page {
                image: gpu.upload(std::slice::from_ref(&texture.image)),
                size: texture.image.size,
                origin: texture.origin,
            };
            let mut scene = original;
            if super::super::artwork::scene_role(episode, env, texture).is_some() {
                scene.image = gpu.scene_binding(original.image, &texture.image);
            }
            let entry = Entry { original, scene };
            if cockpit {
                pages.insert(page, entry);
            }
            if texture.slot >= 0 {
                slots.insert(texture.slot, entry);
            }
        }
        Self { pages, slots }
    }

    pub fn cloth(&self, mesh: &mut Mesh, world: &World, view: Projection) {
        render::cloth(&world.mission.particles, view, |blend, primitive| {
            mesh.effect(Page::SOLID, blend, primitive);
        });
    }

    pub fn effects(
        &self,
        mesh: &mut Mesh,
        world: &World,
        view: Projection,
        viewer: glam::Vec3,
        room: render::Room,
        Effects {
            precipitation,
            compact_flames,
            blood,
            replaced_ropes,
            tracks,
            weather,
            map,
        }: Effects<'_>,
    ) -> Vec<(usize, Capture)> {
        let camera = room.camera;
        let mut captures = Vec::new();
        let mut sampling = false;
        let stains = tracks
            .map(|t| &t.stains)
            .filter(|_| !world.mission.particles.no_blood);
        let pool_scale = f32::from(blood.death_size) / 100.;
        if let Some(s) = stains {
            for (stamp, alpha) in s.visible(blood) {
                stamp.draw(
                    world,
                    view,
                    pool_scale,
                    alpha,
                    |layer, texture, blend, primitive| {
                        if let Texture::Page(page) = texture
                            && let Some(p) = self.pages.get(&page)
                        {
                            let style = if stamp.pool {
                                blood.death
                            } else {
                                blood.ground
                            };
                            let mut draw =
                                |shape| mesh.layered_effect(p.scene, blend, shape, layer, blood);
                            if (blood.conform_retained
                                || style == crate::settings::BloodStyle::Modern)
                                && let render::Primitive::Quad(quad) = primitive
                            {
                                weather
                                    .floor(camera, map)
                                    .draw(stamp, pool_scale, view, quad, draw);
                            } else {
                                draw(primitive);
                            }
                        }
                    },
                );
            }
            let mut trails = s
                .trails(blood)
                .filter(|(t, _)| {
                    view.billboard(
                        t.position / super::UNITS,
                        glam::Vec2::splat(t.radius / super::UNITS),
                        None,
                    )
                })
                .peekable();
            let recipe = &world.data.effects[126];
            if trails.peek().is_some()
                && let Some(p) = self.pages.get(&usize::from(recipe.environment))
            {
                mesh.screen_boundary();
                let mut floor = weather.floor(camera, map);
                for (trail, alpha) in trails {
                    floor.trail(trail, view, recipe, alpha, |shape| {
                        mesh.layered_effect(
                            p.scene,
                            render::Blend::Alpha,
                            shape,
                            render::Layer::BloodMark,
                            blood,
                        );
                    });
                }
                mesh.screen_boundary();
            }
            if blood.water() {
                weather.blood_water(mesh, camera, map, s, blood);
            }
            if (blood.footprints || blood.smears) && blood.retained_ground() {
                weather.blood_prints(mesh, camera, map, view, s, blood);
            }
        }
        if let Some(t) = tracks
            && !world.mission.particles.no_blood
        {
            t.spray.draw(mesh, view, blood);
        }
        render::draw_layers(
            world,
            view,
            viewer,
            room,
            render::LayerOptions {
                precipitation,
                pool_scale,
                player_pools: blood.kurenai_player_pools,
                replaced_ropes,
            },
            |layer, texture, blend, mut primitive| {
                if compact_flames
                    && layer == render::Layer::Torch
                    && let render::Primitive::Quad(q) = &mut primitive
                {
                    compact_flame(q, view.scale_y);
                }
                if stains.is_some_and(|s| s.replaces(layer, blood)) {
                    return;
                }
                let active = matches!(texture, Texture::Framebuffer | Texture::Distortion { .. });
                if sampling && !active {
                    mesh.screen_boundary();
                }
                sampling = active;
                let mut frame = |source: Capture, start: bool| {
                    if start {
                        captures.push((mesh.screen_boundary(), source));
                    }
                    Some(Page {
                        size: source.size(),
                        ..Page::SOLID
                    })
                };
                let page = match texture {
                    Texture::Page(page) => self.pages.get(&page).map(|e| e.scene),
                    Texture::Slot(slot) => self.slots.get(&slot).map(|e| e.scene),
                    Texture::Framebuffer => frame(Capture::Framebuffer, true),
                    Texture::Distortion { capture } => frame(Capture::Distortion, capture),
                    Texture::Solid => Some(Page::SOLID),
                };
                if let Some(page) = page {
                    mesh.layered_effect(page, blend, primitive, layer, blood);
                }
            },
        );
        captures
    }

    pub fn moons(
        &self,
        mesh: &mut Mesh,
        world: &World,
        index: usize,
        sky: (View, glam::Vec2, f32),
    ) {
        world.moons_from(index, sky, |page, sprite| {
            if let Some(&page) = self.pages.get(&page) {
                mesh.effect(page.scene, render::Blend::Alpha, sprite);
            }
        });
    }

    pub fn background(
        &self,
        mesh: &mut Mesh,
        world: &World,
        index: usize,
        (view, center, roll): (View, glam::Vec2, f32),
        aspect: super::Aspect,
        clouds: Option<impl FnOnce(usize, tenchu_kurenai::scenery::SkyLayers) -> usize>,
    ) {
        let partner = world.partner.as_deref().filter(|_| index == 1);
        let player = partner.map_or(&world.player, |p| &p.player);
        let environment = &world.display.environment;
        if let Some(clouds) = clouds
            && let Some(sky) = &environment.sky
            && let Some(&page) = self.slots.get(&0)
        {
            let batch = project_sky(sky, view, center, roll);
            if !batch.indices.is_empty() {
                let image = clouds(page.scene.image, world.display.sky.layers(sky));
                mesh.sky(image, &batch, sky.alpha);
            }
        }
        let part = world
            .stage
            .events
            .get(3)
            .map_or(0, |grid| grid.lookup(player.actor.position.into()));
        if let Some(landscape) = &environment.landscape
            && landscape.visible(view.eye.into(), view.yaw, part)
        {
            for quad in landscape.quads_from(
                view.eye.into(),
                view.target.into(),
                center.y,
                -aspect.margin(),
            ) {
                if let Some(&page) = self.slots.get(&quad.slot) {
                    mesh.panorama(page.scene, quad, landscape);
                }
            }
        }
    }

    pub fn hud(
        &self,
        mesh: &mut Mesh,
        world: &World,
        index: usize,
        layout: tenchu_kurenai::hud::Layout,
    ) {
        let quads = if let Some(partner) = world.partner.as_deref().filter(|_| index == 1) {
            partner.placed_hud(layout)
        } else {
            world
                .display
                .hud
                .placed(&world.mission, &world.player, layout)
        };
        self.quads(mesh, quads);
    }

    pub fn quads(&self, mesh: &mut Mesh, quads: Vec<tenchu_assets::kurenai::ui::Quad>) {
        for quad in quads {
            let entry = if let Some(slot) = quad.slot() {
                self.slots.get(&slot)
            } else {
                self.pages.get(&quad.page)
            };
            if let Some(&page) = entry {
                mesh.quad(page.original, &quad);
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_effect_art_and_ui_share_a_page() -> tenchu_assets::Result<()> {
    use super::{Assets, gpu};
    use tenchu_assets::{
        kurenai::ui::{Blend, Quad},
        pixels::Image,
    };
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let env = assets.environment(&assets.stage(0)?)?;
    let textures = assets.scene_textures(0)?;
    let page = usize::from(assets.effects()?[267].environment);
    let source = HudData::texture(&textures, page).unwrap();
    let pack = super::super::artwork::Images::fixture(
        [&source.image],
        Image {
            size: [19, 8],
            rgba: [200, 20, 230, 255].repeat(19 * 8),
        },
    );
    let mut gpu = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Gpu::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    gpu.set_artwork(Some(pack.clone()), 1);
    let overlay = Overlay::new(&mut gpu, textures, 0, &env);
    let mut mesh = Mesh::default();
    let scene = overlay.pages[&page].scene;
    let [w, h] = scene.size.map(|n| n as f32);
    let quad = |x| {
        Quad::rect(
            page,
            [x, 0., x + 256., 224.],
            [0., 0., w, h],
            [128; 4],
            Blend::Opaque,
        )
    };
    mesh.quad(scene, &quad(0.));
    overlay.quads(&mut mesh, vec![quad(256.)]);
    mesh.upload(&gpu);
    let target = gpu.capture_target([128, 64]);
    let mut render = |pack| {
        assert!(!gpu.select_artwork(pack, 1));
        gpu.draw(
            &target,
            &gpu::SCREEN,
            [0., 0., 128., 64.],
            true,
            |gpu, pass| {
                mesh.bind(pass);
                gpu.batch(pass, &mesh, 0..mesh.batches.len());
            },
        );
        crate::capture::read_pixels(&gpu.device, &gpu.queue, &target)
    };
    let disc = render(None)?;
    let painted = render(Some(&pack))?;
    assert!(render(None)? == disc);
    for (a, b) in disc.chunks_exact(512).zip(painted.chunks_exact(512)) {
        assert_eq!(&a[..256], &a[256..]);
        assert_eq!(&a[256..], &b[256..]);
        assert!(b[..256].chunks_exact(4).all(|p| p[..3] == [200, 20, 230]));
    }
    Ok(())
}
