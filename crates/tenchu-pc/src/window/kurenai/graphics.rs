//! GPU assets live for the duration of a stage. A draw samples the last
//! completed tick, including the game camera, stage visibility and cast.
#[path = "aspect.rs"]
mod aspect;
pub(super) use aspect::Aspect;
#[path = "actors.rs"]
mod actors;
pub(super) use actors::visit_bodies;
#[cfg(test)]
#[path = "blade_tests.rs"]
mod blade_tests;
#[path = "body.rs"]
mod body;
#[cfg(test)]
#[path = "model_blood_tests.rs"]
mod model_blood_tests;
pub(super) use body::Detail;
#[path = "areas.rs"]
mod areas;
#[cfg(test)]
#[path = "edges_tests.rs"]
mod edges_tests;
#[cfg(test)]
#[path = "feedback_tests.rs"]
mod feedback_tests;
#[cfg(test)]
#[path = "filter_tests.rs"]
mod filter_tests;
#[path = "geometry.rs"]
mod geometry;
#[path = "gpu.rs"]
mod gpu;
#[path = "impacts.rs"]
mod impacts;
#[path = "language/mod.rs"]
mod language;
#[cfg(test)]
#[path = "lighting_tests.rs"]
mod lighting_tests;
#[path = "lights.rs"]
mod lights;
#[cfg(test)]
#[path = "motion_tests.rs"]
mod motion_tests;
pub(super) use lights::room_lights;
#[path = "spray.rs"]
mod spray;
pub(super) use spray::Spray;
#[path = "floor_marks.rs"]
mod floor_marks;
#[cfg(test)]
#[path = "lettering_tests.rs"]
mod lettering_tests;
#[cfg(test)]
#[path = "mask_tests.rs"]
mod mask_tests;
#[cfg(test)]
#[path = "material_tests.rs"]
mod material_tests;
#[path = "materials.rs"]
mod materials;
#[path = "overlay.rs"]
mod overlay;
#[cfg(test)]
#[path = "room_effect_tests.rs"]
mod room_effect_tests;
#[cfg(test)]
#[path = "runoff_tests.rs"]
pub(super) mod runoff_tests;
#[cfg(test)]
#[path = "screen_tests.rs"]
mod screen_tests;
#[path = "sky.rs"]
mod sky;
#[cfg(test)]
#[path = "sky_tests.rs"]
mod sky_tests;
#[cfg(test)]
#[path = "water_tests.rs"]
mod water_tests;
#[path = "weather.rs"]
mod weather;
#[cfg(test)]
#[path = "weather_tests.rs"]
mod weather_tests;
use actors::Actors;
use geometry::{Mesh, Page};
use gpu::Gpu;
use std::ops::Range;
#[cfg(test)]
use std::path::Path;
use tenchu_assets::{
    ReadAt, Result,
    kurenai::{
        menu::{Art, Screen},
        player::Hero,
        scenery::{Light, Residency, Scenery},
        ui::{Quad, SOLID},
    },
};
use tenchu_kurenai::{
    Assets, game::Fade, menu::Preview, projection::Projection, skin, world::World,
};
#[cfg(test)]
use tenchu_kurenai::{mission::Mission, player::Control, save::Save};
pub(super) use weather::UNITS;

#[derive(Clone)]
pub(super) struct Options {
    pub network_view: Option<usize>,
    pub widescreen: bool,
    pub split_layout: crate::settings::KurenaiSplit,
    pub partner_marker: bool,
    pub sharp_text: bool,
    pub hud_scale: f32,
    pub bleeding_details: bool,
    pub hud: bool,
    pub collision_only: bool,
    pub curtains: bool,
    pub english_menus: bool,
    pub menu_buttons: crate::settings::MenuButtons,
    pub english_subtitles: bool,
    pub fog: Option<f32>,
    pub stage_blur: bool,
    pub compact_flames: bool,
    pub stealth_blur: bool,
    pub exposure: f32,
    pub post: crate::settings::Post,
    pub lighting: crate::settings::Lighting,
    pub weapon_reflections: u16,
    pub weapon_models: [Option<u16>; 2],
    pub sky: crate::settings::Sky,
    pub motion: crate::settings::Motion,
    pub weather: crate::settings::Weather,
    pub water: crate::settings::Water,
    pub blood: crate::settings::Blood,
    pub effects: crate::settings::Effects,
    pub grapple: bool,
    pub foliage: u16,
    pub variation: bool,
    pub detail: Detail,
    pub textures: bool,
    pub samples: u32,
    pub filtering: u16,
    pub magnification: u16,
    pub upscale: u16,
    pub surface_detail: u16,
    pub surface_strength: u16,
    pub shading: bool,
    pub shadows: bool,
    pub debug_light: Option<Light>,
    pub all_areas: bool,
    pub distant_doors: bool,
    pub cinematic: [Option<(tenchu_kurenai::player::View, f32)>; 2],
    pub camera: Option<tenchu_kurenai::player::View>,
    pub focal: f32,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            network_view: None,
            widescreen: false,
            split_layout: Default::default(),
            partner_marker: true,
            sharp_text: false,
            hud_scale: 1.,
            bleeding_details: false,
            hud: true,
            collision_only: false,
            curtains: true,
            english_menus: false,
            menu_buttons: crate::settings::MenuButtons::CircleCross,
            english_subtitles: false,
            fog: Some(1.),
            stage_blur: true,
            compact_flames: false,
            stealth_blur: true,
            exposure: 1.,
            post: Default::default(),
            lighting: Default::default(),
            weapon_reflections: 0,
            weapon_models: [None; 2],
            sky: Default::default(),
            motion: Default::default(),
            weather: Default::default(),
            water: Default::default(),
            blood: Default::default(),
            effects: Default::default(),
            grapple: false,
            foliage: 0,
            variation: false,
            detail: Detail::default(),
            textures: true,
            samples: 1,
            filtering: 0,
            magnification: 0,
            upscale: 1,
            surface_detail: 0,
            surface_strength: 0,
            shading: true,
            shadows: true,
            debug_light: None,
            all_areas: false,
            distant_doors: false,
            cinematic: [None; 2],
            camera: None,
            focal: 0.,
        }
    }
}

pub(super) struct WireVertex {
    pub screen: [f32; 3],
    pub color: [f32; 3],
}

// modelDataDispRequestBG reads the previous glbFadeAlpha. During the
// first field of a fade-in use the same empty mask as the solo camera.
fn submitted_rooms(world: &World) -> Option<[(Residency, u32); 2]> {
    if world.mission.game.fade.models_hidden() {
        None
    } else {
        world.split_rooms()
    }
}

pub(super) fn model_lights(world: &World) -> std::borrow::Cow<'_, [Light]> {
    let mut lights = std::borrow::Cow::Borrowed(world.display.lights.as_slice());
    let extra = &world.mission.particles.lights;
    if !extra.is_empty() && !world.mission.game.paused {
        lights.to_mut().extend_from_slice(extra);
    }
    lights
}

impl Options {
    pub fn split(&self, world: &World) -> bool {
        world
            .partner
            .as_ref()
            .is_some_and(|p| p.separate_view(&world.mission))
    }

    pub fn projection(&self, world: &World, index: usize) -> Projection {
        if let Some(view) = self.camera.filter(|_| index == 0) {
            Projection::player(view, self.focal)
        } else if let Some((view, focal)) = self.cinematic[index] {
            let (_, center, roll) = world.sky_camera(index, None);
            Projection::camera(view, focal, center, roll)
        } else {
            world.projection_for(index)
        }
    }
}

pub(super) struct Graphics {
    pub wires: [Vec<WireVertex>; 2],
    pub options: Options,
    pub artwork: Option<std::sync::Arc<super::artwork::Images>>,
    pub fatal_shadows: Option<tenchu_assets::kurenai::cutscene::fatal_shadows::Captions>,
    pub(super) gpu: Gpu,
    pub(super) poses: super::interpolation::Poses,
    scene: Scene,
    frame: Mesh,
}

enum Scene {
    Empty,
    Stage(Box<Stage>),
    Menu(Box<Pages>),
    Movie(usize, wgpu::Texture),
}

#[derive(Clone, Copy)]
pub(super) struct Interface<'a> {
    pub pause: &'a tenchu_kurenai::pause::Pause,
    pub tracks: Option<&'a super::tracks::Tracks>,
    pub subtitles: bool,
    pub result: Option<&'a tenchu_kurenai::results::RoundResult>,
}

struct Stage {
    episode: u8,
    heroes: (Hero, Option<Hero>),
    scene: Scenery,
    water_steps: Vec<Option<f32>>,
    chunks: Vec<Range<usize>>,
    areas: Option<areas::Areas>,
    materials: materials::Materials,
    stage: Mesh,
    projected: geometry::StageView,
    actors: Actors,
    overlay: overlay::Overlay,
    weather: weather::Atmosphere,
    dome: sky::Dome,
    casters: Option<gpu::Casters>,
    messages: tenchu_assets::kurenai::messages::Messages,
    round: Option<(Art, usize)>,
}

struct Pages {
    screen: Screen,
    pages: Vec<Page>,
    characters: std::collections::HashMap<u16, usize>,
    backdrops: Vec<geometry::Backdrop>,
}

fn fade(frame: &mut Mesh, color: u32, alpha: f32) {
    if alpha >= 0.5 {
        let [r, g, b, _] = color.to_le_bytes().map(|c| f32::from(c) / 255.);
        frame.rect([0., 0., 512., 224.], [r, g, b, alpha.round() / 128.]);
    }
}

fn trim(frame: &mut Mesh) {
    for bar in tenchu_kurenai::messages::trim() {
        frame.quad(Page::SOLID, &bar);
    }
}

impl Graphics {
    pub async fn new(adapter: &wgpu::Adapter, format: wgpu::TextureFormat) -> Result<Self> {
        Ok(Self::with_gpu(Gpu::new(adapter, format).await?))
    }

    pub fn benchmark(&self) -> Self {
        Self {
            artwork: self.artwork.clone(),
            ..Self::with_gpu(self.gpu.benchmark())
        }
    }

    fn with_gpu(gpu: Gpu) -> Self {
        Self {
            gpu,
            options: Options::default(),
            poses: Default::default(),
            artwork: None,
            fatal_shadows: None,
            wires: Default::default(),
            scene: Scene::Empty,
            frame: Mesh::default(),
        }
    }

    pub fn movie(&mut self, sequence: &tenchu_kurenai::movie::Sequence, target: &wgpu::Texture) {
        self.gpu.set_samples(1);
        self.frame.clear();
        if let Some(movie) = sequence.movie.as_deref()
            && let Some(image) = movie.image()
        {
            let [width, height] = image.size;
            let index = match &self.scene {
                Scene::Movie(id, texture)
                    if texture.width() == width && texture.height() == height =>
                {
                    self.gpu.queue.write_texture(
                        texture.as_image_copy(),
                        &image.rgba,
                        wgpu::TexelCopyBufferLayout {
                            offset: 0,
                            bytes_per_row: Some(width * 4),
                            rows_per_image: Some(height),
                        },
                        texture.size(),
                    );
                    *id
                }
                _ => {
                    self.gpu.release_scene();
                    let (id, texture) = self.gpu.upload_material(image);
                    self.scene = Scene::Movie(id, texture);
                    id
                }
            };
            let [w, h] = movie.display_size().map(f32::from);
            let quad = Quad::rect(
                0,
                [0., 0., 512., 224.],
                [0.5, 0.5, w + 0.5, h + 0.5],
                [128; 4],
                tenchu_assets::kurenai::ui::Blend::Opaque,
            );
            self.frame.quad(
                Page {
                    image: index,
                    size: image.size,
                    origin: [0; 2],
                },
                &quad,
            );
            self.frame.upload(&self.gpu);
        }
        self.gpu.draw(
            target,
            &gpu::SCREEN,
            Aspect::Original.viewport([target.width() as f32, target.height() as f32], 0, None),
            true,
            |gpu, pass| {
                if !self.frame.batches.is_empty() {
                    self.frame.bind(pass);
                    gpu.batch(pass, &self.frame, 0..self.frame.batches.len());
                }
            },
        );
    }

    pub fn menu(
        &mut self,
        art: &Art,
        quads: &[Quad],
        transition: &Fade,
        preview: Option<Preview<'_>>,
        target: &wgpu::Texture,
    ) -> Result<()> {
        self.menu_text(art, quads, &[], transition, preview, target)
    }

    pub fn menu_text(
        &mut self,
        art: &Art,
        quads: &[Quad],
        labels: &[tenchu_kurenai::menu::Label],
        transition: &Fade,
        preview: Option<Preview<'_>>,
        target: &wgpu::Texture,
    ) -> Result<()> {
        self.gpu.set_samples(1);
        let different_art = self
            .gpu
            .select_artwork(self.artwork.as_ref(), self.options.upscale);
        if different_art || !matches!(&self.scene, Scene::Menu(p) if p.screen == art.screen) {
            self.gpu.release_scene();
            self.gpu
                .set_artwork(self.artwork.clone(), self.options.upscale);
            let base = self.gpu.upload(&art.pages);
            self.scene = Scene::Menu(Box::new(Pages {
                screen: art.screen,
                pages: art
                    .pages
                    .iter()
                    .enumerate()
                    .map(|(i, image)| Page {
                        image: base + i,
                        size: image.size,
                        origin: [0; 2],
                    })
                    .collect(),
                characters: Default::default(),
                backdrops: art
                    .backdrops
                    .iter()
                    .map(|b| geometry::Backdrop::new(base, b))
                    .collect(),
            }));
        }
        let Scene::Menu(pages) = &mut self.scene else {
            unreachable!()
        };
        self.frame.clear();
        let mut uniforms = gpu::SCREEN;
        uniforms[5][1] = 1.;
        uniforms[6][1] = f32::from(self.options.sharp_text);
        let draw = |frame: &mut Mesh, pages: &[Page], quads: &[Quad]| -> Result<()> {
            for q in quads {
                let page = if q.page == SOLID {
                    Page::SOLID
                } else {
                    *pages.get(q.page).ok_or("Missing Kurenai menu texture")?
                };
                frame.quad(page, q);
            }
            Ok(())
        };
        let behind = preview.as_ref().map_or(0, |p| p.behind);
        let (back, front) = quads
            .split_at_checked(behind)
            .ok_or("Missing Kurenai preview layers")?;
        draw(&mut self.frame, &pages.pages, back)?;
        let first = self.frame.screen_boundary();
        let backdrops = if preview.is_some() {
            pages.backdrops.as_mut_slice()
        } else {
            &mut []
        };
        let mut water = None;
        if let Some(preview) = preview {
            let view = preview.projection;
            uniforms[..4].copy_from_slice(&Aspect::Original.clip(view.matrix));
            uniforms[7..11].copy_from_slice(&view.matrix.to_cols_array_2d());
            for (i, (layer, data)) in backdrops.iter_mut().zip(&art.backdrops).enumerate() {
                layer.prepare(&self.gpu, data, &view);
                if i == 0 && !preview.water.is_empty() {
                    water = Some(gpu::Surface {
                        batches: 0..layer.mesh().batches.len(),
                        lines: self.frame.water_rows(preview.water, gpu::Water::MONZEN),
                    });
                }
            }
            let model_view = skin::ModelView::new(&view, 230_000_000.);
            for actor in &preview.actors {
                let base = *pages
                    .characters
                    .entry(actor.slot)
                    .or_insert_with(|| self.gpu.upload_world(&actor.skin.textures, &[]));
                skin::draw(
                    actor.skin,
                    actor.model,
                    view.eye,
                    view.focal_length,
                    |mat, tri| {
                        self.frame.model_triangle(
                            &model_view,
                            base,
                            &actor.lighting,
                            mat,
                            tri,
                            Default::default(),
                        )
                    },
                );
            }
            if let Some((page, light)) = preview.light_sprite(art) {
                self.frame.effect(
                    pages.pages[page],
                    tenchu_kurenai::particles::render::Blend::Alpha,
                    light,
                );
            }
            preview.effects(art, |page, blend, vertices| {
                self.frame.effect(pages.pages[page], blend, vertices);
            });
        }
        draw(&mut self.frame, &pages.pages, front)?;
        language::draw(
            &mut self.gpu,
            &mut self.frame,
            labels,
            self.options.menu_buttons,
        );
        fade(&mut self.frame, transition.color, transition.alpha);
        self.frame.upload(&self.gpu);
        // Monzen's first background is the water pass. Both selector
        // backgrounds and the dry Monzen preview use ordinary mesh draws.
        let foreground = |gpu: &Gpu, pass: &mut wgpu::RenderPass<'_>| {
            for layer in &backdrops[usize::from(water.is_some())..] {
                let mesh = layer.mesh();
                mesh.bind(pass);
                gpu.batch(pass, mesh, 0..mesh.batches.len());
            }
            self.frame.bind(pass);
            gpu.batch(pass, &self.frame, first..self.frame.batches.len());
        };
        self.gpu.layers(
            gpu::Frame {
                lists: None,
                water: water.as_ref().map(|surface| gpu::Water {
                    mesh: backdrops[0].mesh(),
                    rows: &self.frame,
                    surfaces: std::slice::from_ref(surface),
                    size: gpu::Water::MONZEN,
                }),
                materials: None,
                effect: Default::default(),
                target,
                view: &uniforms,
                rect: Aspect::Original.viewport(
                    [target.width() as f32, target.height() as f32],
                    0,
                    None,
                ),
                clear: true,
            },
            None,
            |gpu, pass| {
                self.frame.bind(pass);
                gpu.batch(pass, &self.frame, 0..first);
                if water.is_none() {
                    foreground(gpu, pass);
                }
            },
            |gpu, pass, _, part| {
                if part == 1 && water.is_some() {
                    foreground(gpu, pass);
                }
            },
            |_, _| {},
        );
        Ok(())
    }

    #[cfg(test)]
    pub fn draw(
        &mut self,
        assets: &Assets<impl ReadAt>,
        world: &World,
        target: &wgpu::Texture,
    ) -> Result<()> {
        self.play(
            assets,
            world,
            Interface {
                pause: &Default::default(),
                tracks: None,
                subtitles: true,
                result: None,
            },
            target,
        )
    }

    pub fn play(
        &mut self,
        assets: &Assets<impl ReadAt>,
        world: &World,
        ui: Interface,
        target: &wgpu::Texture,
    ) -> Result<()> {
        let heroes = (
            world.data.definition.hero,
            world.partner.as_ref().map(|p| p.data.definition.hero),
        );
        let preview = self.options.all_areas && self.options.camera.is_some();
        // Build mips only on first use. Keep their original level zero
        // available for the F8 comparison and for GS texture-copy passes.
        let mipmaps = self.options.filtering >= 2 || self.options.magnification != 0;
        let relief = self.options.surface_detail != 0
            && self.options.surface_strength != 0
            && self.options.textures
            && self.options.shading;
        let new_scene = !matches!(&self.scene, Scene::Stage(s) if s.episode == world.stage.episode && s.heroes == heroes);
        let different_art = self
            .gpu
            .select_artwork(self.artwork.as_ref(), self.options.upscale);
        if new_scene
            || different_art
            || mipmaps && !self.gpu.mipmaps
            || relief && !self.gpu.relief_maps
        {
            let mut scene = assets.scenery(&world.stage)?;
            if new_scene {
                self.gpu.release_scene();
            } else {
                // A filter toggle shouldn't erase the previous frame used by motion blur.
                self.gpu.release_textures();
            }
            self.gpu.mipmaps = mipmaps;
            self.gpu.relief_maps = relief;
            self.gpu
                .set_artwork(self.artwork.clone(), self.options.upscale);
            let areas = preview.then(|| areas::Areas::new(&scene));
            let water_steps = geometry::StageDraw::water_steps(&scene);
            let (stage, chunks, materials, projected) =
                Mesh::scenery(&mut self.gpu, &mut scene, world.stage.episode);
            let overlay = overlay::Overlay::new(
                &mut self.gpu,
                assets.scene_textures_for(world.stage.episode, heroes.0, heroes.1)?,
                world.stage.episode,
                &world.display.environment,
            );
            let round = if let Some(round) = &world.round {
                let mut art = assets.menu_art(round.screen())?;
                let base = self.gpu.upload(&art.pages);
                for page in &mut art.pages {
                    page.rgba = Vec::new();
                }
                Some((art, base))
            } else {
                None
            };
            self.scene = Scene::Stage(Box::new(Stage {
                messages: assets.messages(world.stage.episode)?,
                round,
                episode: world.stage.episode,
                heroes,
                overlay,
                weather: Default::default(),
                dome: Default::default(),
                casters: None,
                scene,
                water_steps,
                chunks,
                areas,
                materials,
                stage,
                projected,
                actors: Actors::default(),
            }));
        }
        self.gpu.use_relief = relief;
        self.gpu.set_samples(self.options.samples);
        self.gpu.filtering = self.options.filtering.min(6);
        if let Scene::Stage(stage) = &mut self.scene {
            let coats = ui.tracks.is_some_and(|t| !t.spray.blades.empty())
                && self.options.blood.weapons
                && self.options.blood.amount > 0
                && self.options.blood.weapon_coverage > 0;
            let faces = stage
                .weather
                .prepare(&self.gpu, world, &self.options, coats, ui.tracks);
            if !faces.is_empty() {
                let rooms = lights::caster_rooms(&self.options, world, &stage.scene);
                let casters = stage.casters.get_or_insert_with(|| {
                    stage.stage.upload(&self.gpu);
                    gpu::Casters::new(&self.gpu, &stage.stage, &stage.chunks, |chunk| {
                        stage.scene.chunks[chunk].animated_texture.is_some()
                    })
                });
                casters.models.clear();
                if let Some(light) = self.options.debug_light
                    && faces.iter().any(|f| f.index < 6)
                {
                    stage.actors.cast(
                        &mut self.gpu,
                        assets,
                        world,
                        &self.poses,
                        (&mut casters.models, light),
                        &self.options,
                    )?;
                    casters.models.upload(&self.gpu);
                }
                casters.draw(&self.gpu, &stage.stage, rooms, &faces);
            }
            stage.projected.configure_plants(
                &mut stage.stage,
                self.options.foliage,
                self.options.variation,
            );
            stage.projected.configure_falls(
                &mut stage.stage,
                &stage.chunks,
                &stage.scene.strips,
                &self.options.water,
                self.options.textures && self.options.shading,
            );
        }
        let split = self.options.split(world);
        if split && let Some(local) = self.options.network_view {
            return self.draw_view(assets, world, ui, target, local.min(1), 1);
        }
        if let Some(p) = &mut self.gpu.profile {
            p.split = split;
        }
        let count = if split { 2 } else { 1 };
        for index in 0..count {
            self.draw_view(assets, world, ui, target, index, count)?;
        }
        Ok(())
    }

    fn draw_view(
        &mut self,
        assets: &Assets<impl ReadAt>,
        world: &World,
        ui: Interface,
        target: &wgpu::Texture,
        index: usize,
        count: usize,
    ) -> Result<()> {
        let Scene::Stage(stage) = &mut self.scene else {
            unreachable!()
        };
        let game = &world.mission.game;
        let partner = world.partner.as_deref().filter(|_| index == 1);
        let player = partner
            .map_or(&world.player, |p| &p.player)
            .actor
            .position
            .to_array();
        let camera = self.options.camera.filter(|_| index == 0);
        let view = self.options.projection(world, index);
        let mut sky = world.sky_camera(index, camera);
        if camera.is_none()
            && let Some((pose, _)) = self.options.cinematic[index]
        {
            sky.0 = pose;
        }
        let draw_scene = !game.hidden && !self.options.collision_only;
        let resident = &world.streaming.resident;
        let preview = draw_scene && camera.is_some() && self.options.all_areas;
        let rooms = submitted_rooms(world);
        let (batches, chunks, visible) = if preview {
            // The initial upload drains the source batches. On first activation
            // recover only the overlap table, preserving all GPU resources.
            let areas = match &mut stage.areas {
                Some(areas) => areas,
                None => stage
                    .areas
                    .insert(areas::Areas::new(&assets.scenery(&world.stage)?)),
            };
            let preview = areas.view(
                &stage.scene,
                &stage.stage,
                &stage.chunks,
                *resident,
                stage.episode,
            );
            (
                &preview.mesh.batches,
                &preview.chunks,
                preview.visible.clone(),
            )
        } else {
            let (slots, mask) = rooms.map_or_else(
                || (*resident, world.background_mask(player)),
                |rooms| rooms[index],
            );
            let visible = stage.scene.visible_mask(&slots, mask).collect();
            (&stage.stage.batches, &stage.chunks, visible)
        };
        if draw_scene {
            stage.materials.prepare(
                &self.gpu,
                &stage.scene,
                &world.streaming.animations,
                resident,
                &visible,
            );
        }
        let fog = partner.map_or(world.display.fog.current, |p| p.fog.current);
        let aspect = self.options.aspect(world);
        let map = geometry::StageDraw {
            source: &stage.stage,
            water_steps: &stage.water_steps,
            strips: &stage.scene.strips,
            batches,
            chunks,
            visible: &visible,
            preview,
            follow_eye: false,
        };
        if draw_scene {
            map.prepare(&self.gpu, &mut stage.projected, &view, aspect.horizontal());
        }
        let scenery = &stage.projected.mesh;
        let [x, y, z, w] = aspect.clip(view.matrix);
        let [gx, gy, gz, gw] = view.matrix.to_cols_array_2d();
        let post = (draw_scene && self.options.post.enabled && self.gpu.post_backend.is_some())
            .then_some((self.options.post, self.options.exposure));
        let daylight = self.options.daylight(world);
        let dome = draw_scene
            && self.options.scene_sky(world)
            && (daylight.is_some() || self.options.sky.scenery())
            && world
                .display
                .environment
                .sky
                .as_ref()
                .is_some_and(|s| s.visible(sky.0.eye.into()));
        // The six dome-free maps and the ST04 cave interiors use the
        // stage fog color as their backdrop, even at noon outdoors.
        let horizon = daylight.filter(|_| dome || !self.options.sky.rfd_shelter);
        let [r, g, b] = if let Some(sun) = horizon {
            sun.horizon.powf(1. / 2.2).to_array()
        } else if post.is_some() && self.options.fog.is_some() && self.options.post.fog_tint != 0 {
            self.options.post.fog_color().map(|c| c.powf(1. / 2.2))
        } else {
            fog.color.map(|c| f32::from(c) / 255.)
        };
        let water = self.gpu.water(
            &self.options,
            world,
            index,
            stage.projected.falling(),
            draw_scene
                && self.options.water.enabled
                && visible.iter().any(|&i| {
                    scenery.batches[chunks[i].clone()].iter().any(|b| {
                        b.water != crate::visuals::water::Kind::Off && !b.indices.is_empty()
                    })
                }),
        );
        let [rx, ry, rz] = if self.gpu.use_relief || stage.weather.uses_projection() || water {
            // The VU clipper supplies fan vertices in GS coordinates.
            // Undo XYW projection to recover their eye-relative positions.
            let axis = |[x, y, _, w]: [f32; 4]| glam::Vec3::new(x, y, w);
            glam::Mat3::from_cols(axis(gx), axis(gy), axis(gz))
                .inverse()
                .to_cols_array_2d()
        } else {
            [[0.; 3]; 3]
        };
        let light = self
            .options
            .debug_light
            .unwrap_or_else(|| world.display.environment.material(false).light);
        // A dynamic sky evaluates the relief normal in lit_surface.
        // Keep the original key from applying a second highlight there.
        let strength = if light.enabled
            && (self.options.debug_light.is_some() || self.options.sky_key(world).is_none())
        {
            glam::Vec3::from(light.color).max_element().clamp(0., 1.)
        } else {
            0.
        };
        let uniforms = [
            x,
            y,
            z,
            w,
            [r, g, b, self.options.fog.map_or(0., |f| fog.depth * f)],
            [
                fog.rate as f32,
                if post.is_some() {
                    1.
                } else {
                    self.options.exposure
                },
                f32::from(!self.options.textures),
                f32::from(!self.options.shading),
            ],
            [
                aspect.horizontal(),
                f32::from(self.options.sharp_text),
                f32::from(self.options.magnification),
                0.,
            ],
            gx,
            gy,
            gz,
            gw,
            [
                f32::from(self.options.surface_detail.min(2)),
                f32::from(self.options.surface_strength.min(100)) * 0.01,
                tenchu_assets::relief::GRADIENT_RANGE,
                strength,
            ],
            view.eye
                .extend(daylight.map_or(0., |s| s.relighting))
                .to_array(),
            (glam::Vec3::from(light.position) - view.eye)
                .extend(if light.is_point() { light.radius } else { -1. })
                .to_array(),
            glam::Vec3::from(rx).extend(0.).to_array(),
            glam::Vec3::from(ry).extend(0.).to_array(),
            glam::Vec3::from(rz).extend(0.).to_array(),
            [
                if self.options.shading && self.options.textures {
                    f32::from(self.options.weapon_reflections) / 100.
                } else {
                    0.
                },
                f32::from(daylight.is_some()),
                if self.options.debug_light.is_none() {
                    strength
                } else {
                    0.
                },
                0.,
            ],
        ];
        self.frame.clear();
        if draw_scene {
            if dome {
                stage.dome.prepare(
                    &self.gpu,
                    world,
                    &self.options,
                    glam::Mat4::from_cols_array_2d(&[x, y, z, w]),
                    glam::Vec3::new(r, g, b).powf(2.2),
                    uniforms[5][1],
                );
            } else {
                self.frame.rect([0., 0., 512., 224.], [r, g, b, 1.]);
            }
            stage.overlay.background(
                &mut self.frame,
                world,
                index,
                sky,
                aspect,
                (!dome).then_some(|image, layers| {
                    stage.materials.clouds(&mut self.gpu, image, layers)
                }),
            );
        }
        let background = self.frame.batches.len();
        let room = tenchu_kurenai::particles::render::Room {
            camera: index,
            preview,
            occluded: rooms.filter(|_| draw_scene).and_then(|r| {
                map.occluded_hero(world, &stage.scene, &r[1 - index], index, view.eye)
            }),
        };
        if draw_scene {
            stage.actors.draw(
                &mut self.gpu,
                assets,
                world,
                (
                    &mut self.frame,
                    &mut stage.materials,
                    &self.poses,
                    stage.weather.actors(world, &self.options),
                    ui.tracks.map(|t| &t.spray),
                ),
                (view, player.into(), fog.depth, room),
                &self.options,
            )?;
            stage.weather.upload_coats(&self.gpu, &self.frame);
            if self.options.shadows {
                stage.actors.shadows.upload(&self.gpu);
            }
        }
        let actors = if draw_scene {
            stage.actors.group4
        } else {
            background
        };
        let mut replaced_ropes = Vec::new();
        if draw_scene && self.options.grapple {
            self.frame.screen_boundary();
            for item in &world.mission.items.items {
                if item.code == 0x2710 && self.frame.grapple(item.display_rope(world)) {
                    replaced_ropes.push(item.id);
                }
            }
        }
        let cloth = self.frame.screen_boundary();
        if draw_scene {
            stage.overlay.cloth(&mut self.frame, world, view);
        }
        let effects = self.frame.screen_boundary();
        let mut menu_labels = Vec::new();
        let prompts = tenchu_kurenai::messages::layers_with_options(
            world,
            &stage.messages,
            index,
            self.options.curtains,
            self.options.english_menus.then_some(&mut menu_labels),
        );
        let in_scene = game.cutscene_status & 1 != 0;
        let captures = if draw_scene {
            // GIF priority 0 in task order. Moon (49), system track (60),
            // moving curtains (9400), then the ordinary particle tasks.
            if !dome || daylight.is_none() {
                stage.overlay.moons(&mut self.frame, world, index, sky);
            }
            if prompts.board {
                self.frame.curtain([0., 0., 512., 224.], fog.depth);
            }
            if self.options.curtains
                && in_scene
                && let Some(story) = &world.story
            {
                for curtain in story
                    .director
                    .playback
                    .screen
                    .curtains
                    .iter()
                    .flatten()
                    .filter(|c| c.visible())
                {
                    self.frame
                        .curtain(curtain.edges.map(|n| n as f32), fog.depth);
                }
            }
            let replace = self.options.weather.mode != crate::settings::WeatherMode::Original;
            let captures = stage.overlay.effects(
                &mut self.frame,
                world,
                view,
                player.into(),
                room,
                overlay::Effects {
                    precipitation: !replace,
                    compact_flames: self.options.compact_flames,
                    blood: &self.options.blood,
                    replaced_ropes: &replaced_ropes,
                    tracks: ui.tracks,
                    weather: &mut stage.weather,
                    map: &map,
                },
            );
            impacts::draw(
                &mut self.frame,
                world,
                view,
                aspect,
                room,
                &self.options.effects,
            );
            stage.weather.leaves(
                &mut self.frame,
                world,
                view,
                &self.options,
                &stage.projected,
                &map,
            );
            stage.projected.spray(
                &mut self.frame,
                chunks,
                &visible,
                &self.options.water,
                &view,
                gpu::water_time(world),
            );
            if replace {
                stage.weather.draw(
                    &mut self.frame,
                    world,
                    view,
                    aspect,
                    &self.options,
                    (index, &map, ui.tracks),
                );
            }
            captures
        } else {
            Vec::new()
        };
        self.frame.screen_boundary();
        self.frame.wires(&self.wires[index]);
        let after_effect = self.frame.screen_boundary();
        // During a cut, scEffectFade closes the priority 0 chain after
        // blur. In play it closes priority 1, after the HUD.
        let alpha = game.fade.view_alpha(index);
        if in_scene {
            fade(&mut self.frame, game.fade.color, alpha);
        }
        if prompts.stealth_trim {
            trim(&mut self.frame);
        }
        if !game.hidden && self.options.hud && camera.is_none() {
            if world.show_hud {
                stage.overlay.hud(
                    &mut self.frame,
                    world,
                    index,
                    tenchu_kurenai::hud::Layout {
                        margin: aspect.margin(),
                        scale: self.options.hud_scale,
                        bleeding_details: self.options.bleeding_details,
                    },
                );
            }
            stage.overlay.quads(
                &mut self.frame,
                world.minimap_quads(index, self.options.partner_marker),
            );
        }
        if draw_scene {
            for plate in world.mission.clash_plates_for(index) {
                self.frame.quad(Page::SOLID, &plate);
            }
        }
        if let (Some(round), Some((art, base))) = (&world.round, &stage.round) {
            let quads = if let Some(result) = ui.result {
                result.draw(art)
            } else {
                round.overlay(
                    art,
                    game.mode_timer.tenths,
                    self.options.hud && camera.is_none(),
                )
            };
            for q in quads {
                let page = Page {
                    image: base + q.page,
                    size: art.pages[q.page].size,
                    origin: [0; 2],
                };
                self.frame.quad(page, &q);
            }
        }
        stage.overlay.quads(&mut self.frame, prompts.front);
        language::draw(
            &mut self.gpu,
            &mut self.frame,
            &menu_labels,
            self.options.menu_buttons,
        );
        if self.options.curtains && in_scene && game.cutscene_status & 0xc0 == 0 {
            trim(&mut self.frame);
        }
        if game.hidden {
            self.frame.rect([0., 0., 512., 224.], [0., 0., 0., 1.]);
        }
        if !in_scene {
            fade(&mut self.frame, game.fade.color, alpha);
        }
        if let Some(result) = ui.result {
            fade(&mut self.frame, result.fade.color, result.fade.alpha);
        }
        let english = language::subtitles(
            world,
            ui.subtitles && self.options.english_subtitles,
            self.fatal_shadows.as_ref(),
        );
        let japanese = ui.subtitles && english.is_none();
        let mut labels = english.unwrap_or_default();
        stage.overlay.quads(
            &mut self.frame,
            tenchu_kurenai::messages::overlay_localized(
                world,
                &stage.messages,
                ui.pause,
                japanese,
                self.options
                    .english_menus
                    .then_some((&mut labels, self.options.network_view.is_some())),
            ),
        );
        language::draw(
            &mut self.gpu,
            &mut self.frame,
            &labels,
            self.options.menu_buttons,
        );
        let mut surfaces = Vec::new();
        // In Modern water the normal foreground pass draws these same batches
        // in place. Reapplying the PS2 scanlines would jitter the new shading.
        let modern = self.options.water.enabled && self.options.textures && self.options.shading;
        if draw_scene && !modern {
            for &i in &visible {
                let model = &stage.scene.chunks[i];
                let (_, rows) = world.streaming.animations.surface(resident, model);
                if model.flags & 0x8000_0000 != 0 && !rows.is_empty() {
                    surfaces.push(gpu::Surface {
                        batches: chunks[i].clone(),
                        lines: self.frame.water_rows(rows, gpu::Water::STAGE),
                    });
                }
            }
        }
        self.frame.upload(&self.gpu);
        let stealth = partner.map_or(&world.mission.stealth, |p| &p.stealth);
        let flames = crate::renderer::post::kurenai::Flames {
            lights: &stage.weather.lights,
            eye: view.eye * weather::UNITS,
            time: gpu::water_time(world),
            strength: if self.options.shading
                && self.options.lighting.enabled
                && self.options.lighting.count > 0
            {
                self.options.lighting.heat_shimmer
            } else {
                0
            },
        };
        let effect = if game.event_active || game.hidden {
            gpu::ScreenEffect {
                flames,
                post,
                ..Default::default()
            }
        } else {
            gpu::ScreenEffect {
                flames,
                post,
                time: (camera.is_none() && !self.options.collision_only && !game.paused).then_some(
                    gpu::FrameTime {
                        aspect,
                        episode: world.mission.episode,
                        layout: if count == 1 {
                            gpu::FrameLayout::Single(index)
                        } else {
                            gpu::FrameLayout::Split(self.options.split_layout)
                        },
                        tick: world.mission.total_count,
                    },
                ),
                blur: fog.blur,
                effects: if camera.is_some() || self.options.collision_only {
                    0
                } else if in_scene || self.options.stage_blur {
                    fog.effects
                } else {
                    // Use the current frame for stage tint without a motion trail.
                    fog.effects | 2
                },
                negate: stealth.negate()
                    || (game.cutscene_status & 1 != 0
                        && world
                            .story
                            .as_ref()
                            .is_some_and(|s| s.director.playback.screen.negate)),
                zoom_alpha: if self.options.stealth_blur {
                    stealth.blur()
                } else {
                    0
                },
                defocus: if self.options.collision_only || camera.is_some() {
                    [0.; 4]
                } else if in_scene {
                    view.defocus(sky.0, fog, false)
                } else if self.options.stage_blur {
                    let subject = partner.map_or(&world.camera, |p| &p.camera);
                    view.defocus(subject.view(), fog, world.gameplay())
                } else {
                    [0.; 4]
                },
                focus: std::array::from_fn(|i| {
                    let story = world.story.as_ref()?;
                    let layer = &story.director.playback.screen.layers[i];
                    (game.cutscene_status & 1 != 0 && layer.active && layer.mode < 3).then(|| {
                        gpu::Focus {
                            depth: view.focus_depth(layer.position),
                            level: usize::from(layer.mode),
                        }
                    })
                }),
            }
        };
        self.gpu.layers(
            gpu::Frame {
                lists: Some(gpu::DrawLists {
                    mesh: &self.frame,
                    mist: stage.weather.mist(),
                    blades: stage.weather.blades(),
                    captures: &captures,
                    actors: actors..cloth,
                    camouflage: if draw_scene {
                        &stage.actors.camouflage
                    } else {
                        &[]
                    },
                    sprites: effects..after_effect,
                }),
                water: (!surfaces.is_empty()).then_some(gpu::Water {
                    mesh: scenery,
                    rows: &self.frame,
                    surfaces: &surfaces,
                    size: gpu::Water::STAGE,
                }),
                materials: draw_scene.then_some(&stage.materials),
                effect,
                target,
                view: &uniforms,
                rect: aspect.viewport(
                    [target.width() as f32, target.height() as f32],
                    index,
                    (count == 2).then_some(self.options.split_layout),
                ),
                clear: count == 1 || index == 0,
            },
            (draw_scene && self.options.shadows).then_some(&stage.actors.shadows),
            |gpu, pass| {
                let mut visible = visible.into_iter().peekable();
                if draw_scene {
                    if dome {
                        stage.dome.draw(gpu, pass);
                    }
                    self.frame.bind(pass);
                    gpu.batch(pass, &self.frame, 0..background);
                    scenery.bind(pass);
                    while let Some(i) = visible.next_if(|&i| !stage.scene.chunks[i].late()) {
                        gpu.stage_batch(pass, scenery, chunks[i].clone(), stage.weather.surface());
                    }
                    // At the group-4 marker, effectClothDisplay runs
                    // immediately before shadowListDiaplay.
                    self.frame.bind(pass);
                    gpu.actor_batch(
                        pass,
                        &self.frame,
                        background..actors,
                        stage.weather.blades(),
                    );
                    gpu.batch(pass, &self.frame, cloth..effects);
                }
                visible
            },
            |gpu, pass, visible, part| {
                if draw_scene {
                    scenery.bind(pass);
                    for i in visible.by_ref() {
                        if surfaces.get(part).is_some_and(|s| s.batches == chunks[i]) {
                            return;
                        }
                        gpu.stage_batch(pass, scenery, chunks[i].clone(), stage.weather.surface());
                    }
                }
            },
            |gpu, pass| {
                self.frame.bind(pass);
                gpu.overlay(pass, &self.frame, after_effect..self.frame.batches.len());
            },
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires a graphics adapter"]
    fn kurenai_focus_depth_sides() {
        let mut gpu = pollster::block_on(async {
            let adapter = wgpu::Instance::default()
                .request_adapter(&Default::default())
                .await
                .unwrap();
            Gpu::new(&adapter, wgpu::TextureFormat::Rgba8Unorm)
                .await
                .unwrap()
        });
        let mut mesh = Mesh::default();
        for x in (0..512).step_by(2) {
            mesh.rect([x as f32, 0., x as f32 + 1., 224.], [1.; 4]);
            mesh.batches.last_mut().unwrap().mode = gpu::Mode::Opaque;
            mesh.rect([x as f32 + 1., 0., x as f32 + 2., 224.], [0., 0., 0., 1.]);
            mesh.batches.last_mut().unwrap().mode = gpu::Mode::Opaque;
        }
        mesh.upload(&gpu);
        let mut view = gpu::SCREEN;
        view[0] = [1. / 256., 0., 1. / 512., 0.];
        view[1] = [0., -1. / 112., 0., 0.];
        view[3] = [-1., 1., 0., 1.];
        view[5] = [0., 1., 1., 0.];
        let target = gpu.capture_target([512, 224]);
        let effect = gpu::ScreenEffect {
            focus: [
                Some(gpu::Focus {
                    depth: 0.75,
                    level: 0,
                }),
                Some(gpu::Focus {
                    depth: 0.25,
                    level: 1,
                }),
            ],
            ..Default::default()
        };
        let mut draw = |effect| {
            gpu.layers(
                gpu::Frame {
                    lists: None,
                    water: None,
                    materials: None,
                    target: &target,
                    view: &view,
                    rect: [0., 0., 512., 224.],
                    clear: true,
                    effect,
                },
                None,
                |gpu, pass| {
                    mesh.bind(pass);
                    gpu.batch(pass, &mesh, 0..mesh.batches.len());
                },
                |_, _, _, _| {},
                |_, _| {},
            );
            crate::capture::read_pixels(&gpu.device, &gpu.queue, &target).unwrap()
        };
        let rgba = draw(effect);
        let pair = |x: usize| {
            let i = (512 * 112 + x) * 4;
            [rgba[i], rgba[i + 4]]
        };
        // Z increases from left to right. Only the centre should stay sharp.
        assert_eq!(pair(256), [255, 0]);
        for x in [64, 448] {
            assert!(
                pair(x).iter().all(|n| n.abs_diff(128) <= 1),
                "{:?}",
                pair(x)
            );
        }
        let defocus = draw(gpu::ScreenEffect {
            defocus: [0., 0., 0.25, 0.],
            ..Default::default()
        });
        for (x, expected) in [(64, [177u8, 78]), (448, [255, 0])] {
            let i = (512 * 112 + x) * 4;
            let stripe = [defocus[i], defocus[i + 4]];
            assert!(
                stripe[0].abs_diff(expected[0]) <= 1 && stripe[1].abs_diff(expected[1]) <= 1,
                "{x} {stripe:?}"
            );
        }
    }

    #[test]
    #[ignore = "requires a graphics adapter"]
    fn kurenai_screen_effects_are_local_and_precede_the_pause_overlay() {
        let mut gpu = pollster::block_on(async {
            let adapter = wgpu::Instance::default()
                .request_adapter(&Default::default())
                .await
                .unwrap();
            Gpu::new(&adapter, wgpu::TextureFormat::Rgba8Unorm)
                .await
                .unwrap()
        });
        let mut mesh = Mesh::default();
        mesh.rect([0., 0., 64., 224.], [1., 0., 0., 1.]);
        mesh.rect([64., 0., 512., 224.], [0., 1., 0., 1.]);
        mesh.rect([0., 0., 16., 16.], [1.; 4]);
        mesh.upload(&gpu);
        let target = gpu.capture_target([1024, 224]);
        for (slot, effect) in [
            gpu::ScreenEffect::default(),
            gpu::ScreenEffect {
                negate: true,
                zoom_alpha: 64,
                ..Default::default()
            },
        ]
        .into_iter()
        .enumerate()
        {
            gpu.layers(
                gpu::Frame {
                    lists: None,
                    water: None,
                    materials: None,
                    target: &target,
                    view: &gpu::SCREEN,
                    rect: [slot as f32 * 512., 0., 512., 224.],
                    clear: slot == 0,
                    effect,
                },
                None,
                |gpu, pass| {
                    mesh.bind(pass);
                    gpu.batch(pass, &mesh, 0..2);
                },
                |_, _, _, _| {},
                |gpu, pass| {
                    mesh.bind(pass);
                    gpu.batch(pass, &mesh, 2..3);
                },
            );
        }
        let rgba = crate::capture::read_pixels(&gpu.device, &gpu.queue, &target).unwrap();
        let pixel = |x: usize, y: usize| {
            let at = 4 * (x + 1024 * y);
            &rgba[at..at + 3]
        };
        assert_eq!(pixel(63, 100), [255, 0, 0]);
        assert_eq!(pixel(512 + 30, 100), [0, 128, 128]);
        assert_eq!(pixel(512 + 63, 100), [64, 64, 128]);
        assert_eq!(pixel(512 + 120, 100), [128, 0, 128]);
        assert_eq!(pixel(512 + 8, 8), [255, 255, 255]);

        // Flat red and green on opposite halves, followed by black.
        let mut trail = |tick, effects, zoom_alpha, lit| {
            // Switching sample counts must retain the prior tick in both
            // viewports, including repeated drawing before the next tick.
            gpu.set_samples(if tick == 8 { 4 } else { 1 });
            for slot in 0..2 {
                gpu.layers(
                    gpu::Frame {
                        lists: None,
                        water: None,
                        materials: None,
                        target: &target,
                        view: &gpu::SCREEN,
                        rect: [slot as f32 * 512., 0., 512., 224.],
                        clear: slot == 0,
                        effect: gpu::ScreenEffect {
                            time: Some(gpu::FrameTime {
                                aspect: Aspect::Original,
                                episode: 3,
                                layout: gpu::FrameLayout::Split(if tick == 14 {
                                    crate::settings::KurenaiSplit::Stacked
                                } else {
                                    crate::settings::KurenaiSplit::SideBySide
                                }),
                                tick,
                            }),
                            effects,
                            zoom_alpha,
                            blur: [64, 128, 128, 64],
                            ..Default::default()
                        },
                    },
                    None,
                    |gpu, pass| {
                        if lit {
                            mesh.bind(pass);
                            gpu.batch(pass, &mesh, slot..slot + 1);
                        }
                    },
                    |_, _, _, _| {},
                    |_, _| {},
                );
            }
            let pixels = crate::capture::read_pixels(&gpu.device, &gpu.queue, &target).unwrap();
            [30, 512 + 120].map(|x| {
                let i = (1024 * 100 + x) * 4;
                [pixels[i], pixels[i + 1], pixels[i + 2]]
            })
        };
        assert_eq!(trail(7, 0, 0, true), [[255, 0, 0], [0, 255, 0]]);
        let blended = trail(8, 1, 0, false);
        assert_eq!(blended, [[63, 0, 0], [0, 127, 0]]);
        assert_eq!(trail(8, 1, 0, false), blended);
        let zoomed = trail(9, 0, 64, false);
        assert!(
            zoomed[0][0].abs_diff(32) <= 1 && zoomed[1][1].abs_diff(64) <= 1,
            "{zoomed:?}"
        );
        assert_eq!([zoomed[0][1], zoomed[1][0]], [0, 0]);
        assert_eq!(trail(11, 1, 0, false), [[0; 3]; 2]);
        assert_eq!(trail(12, 3, 0, true), [[191, 0, 0], [0, 255, 0]]);
        assert_eq!(trail(13, 5, 0, true), [[255, 0, 0], [0, 255, 0]]);
        // A new arrangement must not blend either camera's old picture.
        assert_eq!(trail(14, 1, 0, false), [[0; 3]; 2]);
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
    fn kurenai_disc_technique_fade_viewports() -> Result<()> {
        use crate::{capture, kurenai::coop_tests::cameras::throw_handoff};

        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
        let mut world = throw_handoff(Hero::Rin);
        let mut graphics = pollster::block_on(async {
            let adapter = wgpu::Instance::default()
                .request_adapter(&Default::default())
                .await
                .unwrap();
            Graphics::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
        })?;
        let mut draw = |world: &World, local: Option<usize>, label: &str| -> Result<_> {
            graphics.options.network_view = local;
            let width = if local.is_some() { 384 } else { 768 };
            let target = graphics.gpu.capture_target([width, 288]);
            graphics.draw(&assets, world, &target)?;
            let gpu = &graphics.gpu;
            if local.is_none()
                && let Some(dir) = std::env::var_os("TENCHU_MODEL_REVIEW")
            {
                capture::read_image(
                    &gpu.device,
                    &gpu.queue,
                    &target,
                    &std::path::Path::new(&dir).join(format!("kurenai-throw-{label}.png")),
                )?;
            }
            let pixels = capture::read_pixels(&gpu.device, &gpu.queue, &target)?;
            let mut rgb = [0_u64; 2];
            for (index, pixel) in pixels.chunks_exact(4).enumerate() {
                let view = local.unwrap_or(index % width as usize / 384);
                rgb[view] += pixel[..3].iter().map(|&c| u64::from(c)).sum::<u64>();
            }
            Ok(rgb)
        };

        // P2 Ayame has released her camera, P1 Rin is still throwing.
        let scoped = draw(&world, None, "scoped")?;
        for (index, level) in scoped.into_iter().enumerate() {
            let local = draw(&world, Some(index), "local")?;
            assert!(level.abs_diff(local[index]) < 384 * 288 * 3);
        }
        world.mission.game.fade.start(15, 0x20000000, 0);
        world.mission.game.fade.tick(false);
        let shared = draw(&world, None, "shared")?;
        world.mission.game.fade.alpha = 0.;
        let clear = draw(&world, None, "clear")?;
        assert!(shared[0] * 2 < clear[0] && shared[1] * 2 < clear[1]);
        assert_eq!(scoped, [clear[0], shared[1]]);
        Ok(())
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
    fn kurenai_disc_shadow_composite() {
        use glam::Vec3;
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
        let save = Save::default();
        let mut world = save
            .loadout(Hero::Rin)
            .load_world(&assets, 0, Mission::new(0, 1), &save)
            .unwrap();
        world.story = None;
        world.mission.game.hidden = false;
        world.mission.game.cutscene_status = 0;
        world.mission.game.cutscene_mode = 0;
        for _ in 0..8 {
            world
                .tick(&Default::default(), Default::default(), &mut || 7)
                .unwrap();
        }
        world.mission.game.fade.alpha = 0.;
        world.mission.game.hidden = false;
        let mut graphics = pollster::block_on(async {
            let adapter = wgpu::Instance::default()
                .request_adapter(&Default::default())
                .await
                .unwrap();
            Graphics::new(&adapter, wgpu::TextureFormat::Rgba8Unorm)
                .await
                .unwrap()
        });
        let pos = world.player.model.position;
        graphics.options.camera = Some(tenchu_kurenai::player::View {
            eye: pos + Vec3::new(-300., -250., 0.),
            target: pos - Vec3::Y * 80.,
            ..Default::default()
        });
        graphics.options.focal = 450.;
        let target = graphics.gpu.capture_target([320, 240]);
        let mut draw = |world: &World, enabled, light| {
            graphics.options.debug_light = light;
            graphics.options.shadows = enabled;
            graphics.draw(&assets, world, &target).unwrap();
            crate::capture::read_pixels(&graphics.gpu.device, &graphics.gpu.queue, &target).unwrap()
        };
        world.player.model.render_flags &= !0x80;
        let shadow = draw(&world, true, None);
        world.player.model.render_flags |= 0x80;
        let plain = draw(&world, true, None);
        // The shadow mask precedes the actor list. Compare the center of
        // Rin's torso, away from the floor visible around the silhouette.
        for y in 86..118 {
            let body = (320 * y + 153) * 4..(320 * y + 164) * 4;
            assert_eq!(shadow[body.clone()], plain[body], "row {y}");
        }
        // The accumulated shadow uses TEXA=48, blending black at 48/128.
        let count = plain
            .chunks_exact(4)
            .zip(shadow.chunks_exact(4))
            .filter(|(a, b)| {
                a != b && (0..3).all(|c| (f32::from(a[c]) * 0.625 - f32::from(b[c])).abs() <= 1.)
            })
            .count();
        assert!(count > 300, "{count} shaded pixels at {pos:?}");
        world.player.model.render_flags &= !0x80;
        assert_eq!(draw(&world, false, None), plain);
        assert_eq!(draw(&world, true, None), shadow);
        let seed = world.mission.random;
        world.player.model.render_flags |= 0x20000;
        let concealed = draw(&world, true, None);
        let changed = concealed
            .chunks_exact(4)
            .zip(shadow.chunks_exact(4))
            .filter(|(a, b)| a[..3] != b[..3])
            .count();
        assert!(changed > 1200, "{changed} concealed pixels at {pos:?}");
        assert_eq!(draw(&world, true, None), concealed);
        world.player.model.render_flags &= !0x20000;
        assert_eq!(draw(&world, true, None), shadow);
        let mut light = Light {
            position: (pos + Vec3::new(-150., -130., 0.)).into(),
            radius: 400.,
            color: [2., 1., 0.],
            flags: 0,
            mode: 0,
            enabled: true,
        };
        let lit = draw(&world, true, Some(light));
        let changed = lit
            .chunks_exact(4)
            .zip(shadow.chunks_exact(4))
            .filter(|(a, b)| a[0] > b[0])
            .count();
        assert!(changed > 100, "{changed} brighter pixels");
        light.position[0] += 20000.;
        assert_eq!(draw(&world, true, Some(light)), shadow);
        assert_eq!(draw(&world, true, None), shadow);
        assert_eq!(world.mission.random, seed);

        // Face the first SSP banner across the alley. The same dynamic
        // geometry is submitted on every draw until the next game tick.
        let center = Vec3::new(1072., -2635., -6470.);
        graphics.options.camera = Some(tenchu_kurenai::player::View {
            eye: center + Vec3::X * 240.,
            target: center,
            ..Default::default()
        });
        let mut banner = |w: &World| {
            graphics.draw(&assets, w, &target).unwrap();
            crate::capture::read_pixels(&graphics.gpu.device, &graphics.gpu.queue, &target).unwrap()
        };
        let cloth = banner(&world);
        let entries = std::mem::take(&mut world.objects.cloth);
        let gap = banner(&world);
        let changed = cloth
            .chunks_exact(4)
            .zip(gap.chunks_exact(4))
            .filter(|(a, b)| a[..3] != b[..3])
            .count();
        assert!(changed > 300, "{changed} banner pixels at {center:?}");
        world.objects.cloth = entries;
        assert_eq!(banner(&world), cloth);
        assert_eq!(world.mission.random, seed);
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
    fn kurenai_disc_repeated_drawing() {
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
        let save = Save::default();
        let mut world = save
            .loadout(Hero::Ayame)
            .load_world(&assets, 0, Mission::new(3, 1), &save)
            .unwrap();
        for _ in 0..120 {
            world
                .tick(&Default::default(), Default::default(), &mut || 7)
                .unwrap();
        }
        let mut graphics = pollster::block_on(async {
            let adapter = wgpu::Instance::default()
                .request_adapter(&Default::default())
                .await
                .unwrap();
            Graphics::new(&adapter, wgpu::TextureFormat::Rgba8Unorm)
                .await
                .unwrap()
        });
        let target = graphics.gpu.capture_target([320, 240]);
        let mut clip =
            tenchu_kurenai::movie::Sequence::new(tenchu_kurenai::movie::Part::Gallery(1));
        let mut clip_save = Save::default();
        let mut audio = tenchu_kurenai::audio::Audio::load(&assets).unwrap();
        graphics.movie(&clip, &target);
        for _ in 0..61 {
            clip.tick(&assets, 0, &mut clip_save, &mut audio).unwrap();
        }
        let picture = || clip.movie.as_ref().unwrap().frame();
        let mut render_clip = || {
            graphics.movie(&clip, &target);
            crate::capture::read_pixels(&graphics.gpu.device, &graphics.gpu.queue, &target).unwrap()
        };
        let first = render_clip();
        assert!(first.chunks_exact(4).any(|p| p[0] > 64));
        assert_eq!(first, render_clip());
        assert_eq!(picture(), 30);
        let mut selector = tenchu_kurenai::menu::Menu::players(Default::default());
        let art = assets.menu_art(selector.screen()).unwrap();
        let tables = assets.save_tables().unwrap();
        let mut random = Default::default();
        for _ in 0..260 {
            selector
                .tick(&mut tenchu_kurenai::menu::Tick {
                    save: &mut clip_save,
                    music: audio.music_status(),
                    tables: &tables,
                    art: &art,
                    port: &Default::default(),
                    flags: &mut 0,
                    random: &mut random,
                    timer: &mut || 7,
                    events: &mut Vec::new(),
                })
                .unwrap();
        }
        let quads = selector.draw(&clip_save, &art);
        let replacement = super::super::artwork::Images::fixture(
            selector
                .preview()
                .unwrap()
                .actors
                .iter()
                .flat_map(|a| &a.skin.textures),
            tenchu_assets::pixels::Image {
                size: [4; 2],
                rgba: [255, 12, 210, 255].repeat(16),
            },
        );
        let mut preview = |actor: bool, pack| {
            graphics.artwork = pack;
            let mut view = selector.preview().unwrap();
            if !actor {
                view.actors.clear();
            }
            graphics
                .menu(&art, &quads, selector.fade(), Some(view), &target)
                .unwrap();
            crate::capture::read_pixels(&graphics.gpu.device, &graphics.gpu.queue, &target).unwrap()
        };
        let player = preview(true, None);
        let moon = preview(false, None);
        assert!(preview(true, Some(replacement.clone())) != player);
        assert!(preview(false, Some(replacement)) == moon);
        assert!(preview(true, None) == player);
        // Only the upper body overlaps the moon. Testing the entire image
        // would also pass if just the character's feet remained visible.
        assert!(
            player
                .chunks_exact(4)
                .zip(moon.chunks_exact(4))
                .skip(320 * 112)
                .take(320 * 43)
                .filter(|(a, b)| a != b)
                .count()
                > 70
        );
        let mut draw = |world: &World| {
            graphics.draw(&assets, world, &target).unwrap();
            crate::capture::read_pixels(&graphics.gpu.device, &graphics.gpu.queue, &target).unwrap()
        };
        let frame = draw(&world);
        assert!(frame.chunks_exact(4).any(|p| p[0] > 64));
        assert_eq!(frame, draw(&world));
        for _ in 0..30 {
            world
                .tick(&Default::default(), Default::default(), &mut || 7)
                .unwrap();
        }
        assert_ne!(frame, draw(&world));

        let mut coop = save
            .loadout(Hero::Ayame)
            .load_world(&assets, 0, Mission::new(3, 1), &save)
            .unwrap();
        coop.enable_coop(&assets, 0).unwrap();
        for _ in 0..120 {
            coop.tick_coop(
                [&Default::default(), &Default::default()],
                [Control::default(); 2],
                &mut || 7,
            )
            .unwrap();
        }
        let target = graphics.gpu.capture_target([640, 240]);
        graphics.draw(&assets, &coop, &target).unwrap();
        let pixels =
            crate::capture::read_pixels(&graphics.gpu.device, &graphics.gpu.queue, &target)
                .unwrap();
        let rows = pixels.chunks_exact(640 * 4);
        for base in [0, 320 * 4] {
            assert!(
                rows.clone()
                    .flat_map(|row| row[base..base + 320 * 4].chunks_exact(4))
                    .any(|pixel| pixel[0] > 64)
            );
        }
        assert!(rows.filter(|row| row[..320 * 4] != row[320 * 4..]).count() > 150);

        // Look along the episode-three moon vector above the rooftops.
        // Repeated captures must leave its task and the random stream alone.
        let eye = glam::Vec3::new(0., -5000., 0.);
        graphics.options.camera = Some(tenchu_kurenai::player::View {
            eye,
            target: eye + glam::Vec3::new(-8400., -4100., 3200.),
            ..Default::default()
        });
        graphics.options.focal = 450.;
        let target = graphics.gpu.capture_target([321, 241]);
        let seed = world.mission.random;
        let textures = assets.scene_textures(world.stage.episode).unwrap();
        let replacement = |slot, page| {
            let texture = textures
                .iter()
                .find(|t| t.slot == slot && t.page == page)
                .unwrap();
            super::super::artwork::Images::fixture(
                [&texture.image],
                tenchu_assets::pixels::Image {
                    size: [15, 7],
                    rgba: [244, 15, 223, 255].repeat(15 * 7),
                },
            )
        };
        let mut sky = |world: &World, pack| {
            graphics.artwork = pack;
            graphics.draw(&assets, world, &target).unwrap();
            crate::capture::read_pixels(&graphics.gpu.device, &graphics.gpu.queue, &target).unwrap()
        };
        let moon = sky(&world, None);
        let tasks = std::mem::take(&mut world.display.environment.moons);
        let clouds = sky(&world, None);
        let difference = |frame: &[u8]| {
            moon.chunks_exact(4)
                .zip(frame.chunks_exact(4))
                .filter(|(a, b)| a != b)
                .count()
        };
        let changed = difference(&clouds);
        assert!(changed > 500, "{changed} moon pixels");
        world.display.environment.moons = tasks;
        assert!(difference(&sky(&world, Some(replacement(-1, 32)))) > 500);
        assert!(difference(&sky(&world, Some(replacement(0, 17)))) > 5000);
        assert!(sky(&world, None) == moon);
        if let Some(dir) = std::env::var_os("TENCHU_MODEL_REVIEW") {
            crate::capture::read_image(
                &graphics.gpu.device,
                &graphics.gpu.queue,
                &target,
                &std::path::Path::new(&dir).join("kurenai-dome.png"),
            )
            .unwrap();
        }
        assert_eq!(world.mission.random, seed);
    }
}
