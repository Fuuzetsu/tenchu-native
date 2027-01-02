//! Direct3D 8 draw queue presentation. No gameplay callbacks or clock.
mod blood;
pub use blood::{BloodOptions, BloodStyle, WeaponCoating};
mod data;
mod doors;
mod interpolation;
pub use interpolation::{DisplayPose, Poses};
mod display;
mod lighting;
pub use lighting::{Lighting, ShadowFace};
mod attachments;
mod expressions;
mod models;
mod rope;
pub use models::ModelOptions;
pub use rope::braided_rope;
mod options;
mod pipeline;
mod resources;
mod sky;
mod stains;
pub use stains::{StainPage, StainTiles, StainVertex};
mod surfaces;
pub use crate::model::stage::foliage::Branches;
pub use sky::{Drawing as SkyDrawing, Panorama, Sky, SkyTarget};
pub use surfaces::{DecalPage, Decals, Particle};
pub mod water;
pub use water::Vertex as StageVertex;
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
pub struct PlantVertex {
    pub vertex: StageVertex,
    pub flags: u32,
}
pub type Vegetation = HashMap<usize, std::sync::Arc<[PlantVertex]>>;

use crate::{Command, Draw, Game};
use data::{Batch, Uniforms};
use display::Display;
pub use options::{CollisionView, Options, sample_counts, sample_counts_for};
use pipeline::Key;
use resources::{Buffers, Depth, Image};
use std::{
    collections::{BTreeMap, HashMap, hash_map::Entry},
    sync::Arc,
};
pub type Replacements = BTreeMap<String, Arc<tenchu_assets::pixels::Image>>;
pub struct Artwork {
    pub textures: Replacements,
    pub paintings: tenchu_assets::darkness::paintings::Paintings,
    pub reconstruction: BTreeMap<String, tenchu_assets::darkness::reconstruction::Filter>,
    pub layers: tenchu_assets::darkness::artwork::Layers,
}
use tenchu_assets::{ReadAt, Result};

/// Shared magnification functions for WGSL shaders with `image` and
/// `image_sampler` bindings.
pub const RELIEF: &str = include_str!("gpu/relief.wgsl");
pub const MAGNIFY: &str = include_str!("gpu/magnify.wgsl");

const COLOR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth24PlusStencil8;
const WHITE: u32 = u32::MAX;

pub struct Scene<'a> {
    pub size: [u32; 2],
    pub samples: u32,
    pub camera: glam::Mat4,
    pub color: &'a wgpu::TextureView,
    pub depth: &'a wgpu::TextureView,
    pub target: &'a wgpu::TextureView,
}

/// Matrices submitted by the game, in the model renderer's Y-up coordinates.
/// Position data in Game::actors and State uses the stage's downward Y.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub view: glam::Mat4,
    pub projection: glam::Mat4,
    pub viewport: [u32; 4],
}

impl View {
    pub fn matrix(self) -> glam::Mat4 {
        self.projection * self.view
    }
}

impl crate::Frame {
    pub fn primary_view(&self) -> Option<View> {
        self.world_view(0)
    }

    pub fn world_view(&self, left: u32) -> Option<View> {
        self.commands.iter().find_map(|cmd| {
            let Command::Draw(d) = cmd else { return None };
            let state = &d.device;
            if matches!(d.layer, crate::EffectLayer::DistantDoor(_))
                || state.target != 0
                || state.viewport[0] != left
                || state.render[143] == 0
                || matches!(state.shader, 0x44 | 0x144)
            {
                return None;
            }
            let [view, projection, ..] = &state.transforms;
            let view = glam::Mat4::from_cols_array_2d(view);
            let projection = glam::Mat4::from_cols_array_2d(projection);
            (view.is_finite()
                && projection.is_finite()
                && view.determinant() != 0.
                && projection.z_axis.w == 1.
                && projection.determinant() != 0.)
                .then_some(View {
                    view,
                    projection,
                    viewport: state.viewport,
                })
        })
    }
}

// Divide last so a full viewport ends exactly at the texture edge.
// For example, (486.0 / 480.0) * 480.0 rounds above a 486-pixel target.
fn scaled_viewport([x, y, w, h]: [u32; 4], [width, height]: [u32; 2]) -> [f32; 4] {
    let x_pixel = |v: u32| v as f32 * width as f32 / 640.;
    let y_pixel = |v: u32| v as f32 * height as f32 / 480.;
    [x_pixel(x), y_pixel(y), x_pixel(w), y_pixel(h)]
}

// system/frame_render.cpp submits capture, camouflage and motion history
// before flushing the queued screen primitives. Leave those last draws out
// of grading and occlusion, and keep the ungraded capture for the next tick.
fn world_end(commands: &[Command]) -> usize {
    let mut end = commands.len();
    while let Some(Command::Draw(d)) = commands[..end].last() {
        if d.device.target != 0 || d.queue_slot.is_none() {
            break;
        }
        end -= 1;
    }
    end
}

pub struct Renderer {
    size: [u32; 2],
    gl: bool,
    shader: wgpu::ShaderModule,
    uniforms: wgpu::BindGroupLayout,
    textures: wgpu::BindGroupLayout,
    layout: wgpu::PipelineLayout,
    pipelines: HashMap<Key, wgpu::RenderPipeline>,
    images: HashMap<u32, Image>,
    artwork: Option<Arc<Artwork>>,
    imported: Option<Arc<Replacements>>,
    detail_views: Vec<Option<wgpu::TextureView>>,
    motion: Option<Arc<crate::Deformations>>,
    original_bodies: bool,
    pose: Option<DisplayPose>,
    batch: Batch,
    vegetation: Vegetation,
    breeze: [f32; 4],
    buffers: Option<Buffers>,
    display: Display,
    drawn: Option<(u32, usize)>,
    filtered: Option<Image>,
    options: Options,
    shadows: Shadows,
    programs: Option<lighting::Programs>,
    lighting: Option<Lighting>,
    surfaces: Option<surfaces::Drawing>,
    particles: Option<surfaces::Drawing<Particle>>,
    stains: Option<stains::Atlas>,
    coatings: BTreeMap<usize, WeaponCoating>,
    submerged: Vec<usize>,
    doors: doors::Doors,
    backdrop: crate::model::stage::backdrop::Backdrop,
    sky: Option<sky::Drawing>,
}

// model/frame.cpp draws the previous stencil before clearing it for
// this frame's actor volumes. Keep both attachments when repainting.
#[derive(Default)]
struct Shadows {
    previous: Option<Depth>,
    tick: Option<u32>,
}

fn stencil_shade(draw: &Draw) -> bool {
    draw.device.shader == 0x44 && draw.device.render[144] != 0
}

impl Renderer {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        size: [u32; 2],
        gl: bool,
    ) -> Self {
        let uniforms = resources::uniform_layout(device);
        let textures = resources::texture_layout(device);
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("RFD render"),
            bind_group_layouts: &[&uniforms, &textures, &textures],
            push_constant_ranges: &[],
        });
        let shader = lighting::shader(device, lighting::ORIGINAL, gl);
        let display = Display::new(device, format, &textures);
        let mut white = Image::create(device, [1, 1], false, [1.; 2]);
        white.upload(queue, &[255; 4]);
        let back = Image::target(device, size, [1.; 2], 1);
        Self {
            size,
            gl,
            uniforms,
            textures,
            layout,
            shader,
            display,
            artwork: None,
            imported: None,
            detail_views: Vec::new(),
            motion: None,
            original_bodies: false,
            pose: None,
            drawn: None,
            filtered: None,
            options: Options::default(),
            shadows: Shadows::default(),
            programs: None,
            lighting: None,
            surfaces: None,
            particles: None,
            stains: None,
            coatings: BTreeMap::new(),
            submerged: Vec::new(),
            doors: Default::default(),
            backdrop: Default::default(),
            sky: None,
            pipelines: HashMap::new(),
            images: HashMap::from([(0, back), (WHITE, white)]),
            batch: Batch::default(),
            vegetation: Vegetation::new(),
            breeze: [0.; 4],
            buffers: None,
        }
    }

    pub fn set_weapon_coatings(&mut self, coatings: Vec<WeaponCoating>) {
        let coatings = coatings.into_iter().map(|c| (c.attachment, c)).collect();
        if self.coatings != coatings {
            self.coatings = coatings;
            self.drawn = None;
        }
    }

    pub fn resize(&mut self, device: &wgpu::Device, size: [u32; 2]) {
        self.configure(device, size, self.options);
    }

    fn invalidate_textures(&mut self) {
        self.drawn = None;
        self.images
            .retain(|&id, t| id == WHITE || t.depth.is_some());
    }

    pub fn show_original_bodies(&mut self, original: bool) {
        if self.original_bodies != original {
            self.original_bodies = original;
            self.drawn = None;
        }
    }

    pub fn set_pose(&mut self, pose: Option<DisplayPose>) {
        if pose.is_some() || self.pose.is_some() {
            self.drawn = None;
        }
        self.pose = pose;
    }

    pub fn set_motion(&mut self, motion: Option<&Arc<crate::Deformations>>) {
        match (&self.motion, motion) {
            (None, None) => return,
            (Some(old), Some(next)) if Arc::ptr_eq(old, next) => return,
            _ => {}
        }
        self.motion = motion.cloned();
        self.drawn = None;
    }

    pub fn set_imported_artwork(&mut self, images: Option<&Arc<Replacements>>) {
        match (&self.imported, images) {
            (None, None) => return,
            (Some(active), Some(next)) if Arc::ptr_eq(active, next) => return,
            _ => {}
        }
        self.imported = images.cloned();
        self.invalidate_textures();
    }

    pub fn set_artwork(&mut self, artwork: Option<&Arc<Artwork>>) {
        match (&self.artwork, artwork) {
            (None, None) => return,
            (Some(active), Some(new)) if Arc::ptr_eq(active, new) => return,
            _ => {}
        }
        self.artwork = artwork.cloned();
        self.detail_views.clear();
        if let Some(pack) = artwork {
            self.detail_views.resize(pack.layers.tiles().len(), None);
        }
        self.invalidate_textures();
    }

    pub fn configure(&mut self, device: &wgpu::Device, size: [u32; 2], options: Options) {
        if self.options != options {
            self.drawn = None;
            if self.options.models != options.models
                && let Some(atlas) = &mut self.stains
            {
                atlas.overlay.meshes.clear();
            }
            if self.options.mipmaps() != options.mipmaps()
                || self.options.upscale != options.upscale
            {
                self.invalidate_textures();
            }
        }
        if self.size != size {
            self.shadows = Shadows::default();
            self.filtered = None;
            self.images.retain(|_, t| t.depth.is_none());
        }
        if self.size != size || self.options.samples != options.samples {
            if self.options.samples != options.samples {
                self.sky = None;
                self.particles = None;
            }
            self.size = size;
            self.drawn = None;
            self.images
                .insert(0, Image::target(device, size, [1.; 2], options.samples));
        }
        self.options = options;
    }

    /// Replacement stage triangles keyed by command index for this frame.
    pub fn set_vegetation(
        &mut self,
        mut meshes: Vegetation,
        seconds: f32,
        strength: u16,
        units: f32,
    ) {
        meshes.retain(|_, v| {
            !v.is_empty() && v.len() <= usize::from(u16::MAX) && v.len().is_multiple_of(3)
        });
        let wind = [seconds, f32::from(strength) * 0.01, units, 0.];
        if (!meshes.is_empty() && self.breeze != wind)
            || self.vegetation.len() != meshes.len()
            || meshes.iter().any(|(i, v)| {
                self.vegetation
                    .get(i)
                    .is_none_or(|old| !std::sync::Arc::ptr_eq(old, v))
            })
        {
            self.drawn = None;
        }
        self.breeze = wind;
        self.vegetation = meshes;
    }

    fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        game: &Game<impl ReadAt>,
        world_end: usize,
        particle_atlas: Option<u32>,
    ) -> Result<()> {
        let changed = self.backdrop.prepare(game, self.options.all_areas)?;
        let resources = &game.host.graphics.textures;
        let texture = |id: &u32| resources.get(id).or_else(|| self.backdrop.textures.get(id));
        self.images.retain(|k, _| {
            *k == WHITE
                || *k == 0
                || resources.contains_key(k)
                || (!changed && self.backdrop.textures.contains_key(k))
        });
        let mut upload = |t: &crate::Texture| {
            let mut image = Image::from_texture(
                device,
                queue,
                t,
                self.size,
                &self.options,
                (self.artwork.as_deref(), self.imported.as_deref()),
                &mut self.detail_views,
            );
            image.update(queue, t);
            image
        };
        // Render targets and screen history can receive copies or clears
        // before any draw samples them. Delay static images until first use.
        for (&id, t) in resources {
            if let Some(image) = self.images.get_mut(&id) {
                image.update(queue, t);
            } else if particle_atlas == Some(id)
                || t.pixels.is_none()
                || matches!(t.format, 0x12 | 0x24)
            {
                self.images.insert(id, upload(t));
            }
        }
        self.batch.clear();
        let draws = game
            .frame()
            .commands
            .iter()
            .enumerate()
            .filter_map(|(i, cmd)| {
                let Command::Draw(draw) = cmd else {
                    return None;
                };
                Some((i, draw.as_ref()))
            })
            .flat_map(|(i, d)| self.backdrop.draws(Some(i), d));
        self.doors =
            doors::Doors::for_frame(draws.clone().map(|(_, d)| d), self.options.distant_doors);
        self.batch
            .models
            .begin(self.options.models, game.characters());
        if let Some(atlas) = &mut self.stains {
            atlas.begin(
                device,
                &self.shader,
                &self.uniforms,
                &self.textures,
                self.options.samples,
            );
        }
        let alignment = device.limits().min_uniform_buffer_offset_alignment as usize;
        for (index, draw) in draws {
            if self.doors.skip(draw) {
                continue;
            }
            let rope = if self.options.models.grapple {
                rope::detailed(draw)
            } else {
                None
            };
            let draw = rope.as_deref().unwrap_or(draw);
            let resting = draw.resting_eyes(self.options.recover_eyes);
            let draw = resting.as_ref().unwrap_or(draw);
            let samples = if draw.device.target == 0 && index.is_none_or(|i| i < world_end) {
                self.options.samples
            } else {
                1
            };
            let lights = self.lighting.as_ref();
            let water = index.and_then(|i| lights?.water.surfaces.get(&i));
            let mut key = Key::from_draw(draw, samples, lights.is_some_and(|l| l.enabled))?;
            let vegetation = index.and_then(|i| self.vegetation.get(&i)).filter(|_| {
                draw.layer == crate::EffectLayer::OpaqueStage
                    && draw.primitive == 6
                    && key.shader == 0x142
                    && water.is_none()
            });
            if vegetation.is_some() {
                key.shader = pipeline::PLANT;
            }
            let metal = lights.is_some_and(|l| l.weapon_reflections > 0.)
                && game.blade_material(draw)
                && game.weapons().iter().any(|weapon| weapon.submitted(draw));
            key.lit |= water.is_some() || metal;
            if let Entry::Vacant(slot) = self.pipelines.entry(key) {
                let (layout, shader) = if key.lit {
                    let programs = self.programs.as_ref().unwrap();
                    (&programs.layout, &programs.receiver)
                } else {
                    (&self.layout, &self.shader)
                };
                slot.insert(key.create(device, layout, shader)?);
            }
            let state = &draw.device;
            let world = !matches!(state.shader, 0x44 | 0x144);
            let mut options = if world {
                self.options
            } else if self.options.sharp_text
                && matches!(
                    draw.layer,
                    crate::EffectLayer::Glyph | crate::EffectLayer::SplitStatus
                )
            {
                Options {
                    sharp_text: true,
                    filtering: 1,
                    ..Options::default()
                }
            } else {
                Options::default()
            };
            options.single_view = self.options.single_view;
            options.widescreen = self.options.widescreen;
            if matches!(
                options.blood.style(draw.layer),
                Some(BloodStyle::OriginalHd | BloodStyle::Modern)
            ) {
                options.filtering = options.filtering.max(1);
                options.magnification = 2;
            }
            let mut scale = [1.; 4];
            let mut bindings = [(WHITE, 0); 2];
            for (i, binding) in bindings.iter_mut().enumerate() {
                let s = state.stage[i];
                let id = state.textures[i];
                let id = if id == 0
                    || s[12] == 1
                    || (s[12] == 3 && s[16] == 3)
                    || matches!(state.shader, 0x42 | 0x44 | 0x1002)
                    || id == state.target
                {
                    WHITE
                } else {
                    id
                };
                let image = match self.images.entry(id) {
                    Entry::Occupied(slot) => slot.into_mut(),
                    Entry::Vacant(slot) => {
                        let source = texture(&id).ok_or_else(|| {
                            format!(
                                "Unknown RFD sampler {id} shader {:x} stage {:?}",
                                state.shader,
                                &s[12..22]
                            )
                        })?;
                        slot.insert(upload(source))
                    }
                };
                let level = if id == WHITE || image.scale != [1.; 2] {
                    0
                } else {
                    options.filtering.min(6) as u8
                };
                let sampler = u8::from(s[0] == 3)
                    | (u8::from(s[1] == 3) << 1)
                    | (u8::from(level != 0 || s[3] == 2 || s[4] == 2) << 2)
                    | (level << 3);
                image.bind(device, &self.textures, sampler);
                *binding = (id, sampler);
                scale[i * 2..i * 2 + 2].copy_from_slice(&game.host.graphics.texel(id, image.scale));
            }
            let [(color, filter), (overlay, _)] = bindings;
            // Captured scene color already includes scene exposure. Applying it
            // again feeds brightness back through every overlapping heat card.
            if texture(&color).is_some_and(|t| t.format == 0x12) {
                options.exposure = 1.;
            }
            if options.surface_detail != 0
                && options.surface_strength != 0
                && options.textures
                && options.shading
                && draw.layer == crate::EffectLayer::OpaqueStage
                && state.target == 0
                && water.is_none()
                && overlay == WHITE
                && scale[..2] == [1.; 2]
                && state.transforms[1][2][3] == 1.
                && let Some(texture) = texture(&color)
                && let Some(sampler) = self.images.get_mut(&color).unwrap().relief(
                    device,
                    queue,
                    &self.textures,
                    texture,
                    filter,
                )
            {
                bindings[1] = (color, sampler);
            } else {
                options.surface_detail = 0;
            }
            let coating = game
                .weapons()
                .iter()
                .find(|weapon| weapon.submitted(draw))
                .and_then(|weapon| self.coatings.get(&weapon.attachment))
                .copied()
                .filter(|coat| !coat.metal_only || game.blade_material(draw));
            self.batch.add(
                draw,
                key,
                bindings,
                Uniforms::new(
                    draw,
                    data::Sampling {
                        texel: scale,
                        detail: self
                            .artwork
                            .as_ref()
                            .and_then(|_| self.images[&color].detail.as_ref()),
                    },
                    options,
                    lights.filter(|_| key.lit),
                    water,
                    metal,
                    self.pose.as_ref(),
                )
                .emitter(
                    key.shader == 0x142
                        && texture(&color)
                            .and_then(|t| t.name.as_deref())
                            .is_some_and(|name| name.eq_ignore_ascii_case("choutin2.dds")),
                )
                .weapon_coating(coating, options.blood.amount),
                alignment,
                data::Scenery {
                    water,
                    vegetation: vegetation.map(AsRef::as_ref),
                    breeze: self.breeze,
                    motion: self.motion.as_deref(),
                    stains: self.stains.as_mut().map(|a| (device, a)),
                },
            );
        }
        Buffers::upload(
            &mut self.buffers,
            device,
            queue,
            &self.uniforms,
            &mut self.batch,
        );
        Ok(())
    }

    fn hidden(&self, d: &Draw, index: Option<usize>, has_sky: bool) -> bool {
        let id = d.device.target;
        // The collection scroll uses the same texture as the per-player HUD.
        let hud = d.layer == crate::EffectLayer::AlertHud
            || (d.layer != crate::EffectLayer::SplitStatus
                && matches!(d.queue_slot, Some(1 | 3 | 8 | 25..=27)));
        (id == 0
            && d.device.viewport[2] == 320
            && self
                .options
                .single_view
                .is_some_and(|view| d.device.viewport[0] != u32::from(view) * 320))
            || (d.culled && self.options.camera.is_none() && !self.options.all_areas)
            || (self.original_bodies && d.layer == crate::EffectLayer::Outfit)
            || (!self.original_bodies && d.layer == crate::EffectLayer::OriginalBody)
            || d.layer == crate::EffectLayer::OriginalPatrolBody
            || (d.background && self.sky.is_some() && has_sky && id == 0)
            || (self.options.replace_weather && d.layer == crate::EffectLayer::Precipitation)
            || (self.options.replace_gunfire && d.layer == crate::EffectLayer::Gunfire)
            || (self.options.replace_splashes && d.layer == crate::EffectLayer::WaterContact)
            || (self.options.replace_tracks && d.layer == crate::EffectLayer::Tracks)
            || self.options.blood.style(d.layer) == Some(BloodStyle::Off)
            || index.is_some_and(|i| self.submerged.binary_search(&i).is_ok())
            || (self.options.hide_cinematic_bars && d.letterbox)
            || (self.options.hide_frame_history && d.layer == crate::EffectLayer::FrameHistory)
            || (self.options.single_view.is_some() && d.layer == crate::EffectLayer::SplitDivider)
            || (self.options.hide_hud && d.layer == crate::EffectLayer::SplitStatus)
            || ((self.options.hide_hud || self.options.single_view.is_some()) && hud)
    }

    fn scene(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        commands: &[Command],
        overlay: Option<&Image>,
        sky_start: Option<usize>,
    ) -> Result<()> {
        let mut records = if overlay.is_some() {
            // The final 2D queue contains only draws.
            self.batch.records[self.batch.records.len() - commands.len()..].iter()
        } else {
            self.batch.records.iter()
        };
        let mut remaining = commands;
        while let Some(first) = remaining.first() {
            let (id, flags, color, z) = match *first {
                Command::Copy { source, target } => {
                    let src = &self.images[&source].texture;
                    let dst = &self.images[&target].texture;
                    encoder.copy_texture_to_texture(
                        src.as_image_copy(),
                        dst.as_image_copy(),
                        dst.size(),
                    );
                    remaining = &remaining[1..];
                    continue;
                }
                Command::Clear {
                    target,
                    flags,
                    color,
                    depth,
                } => {
                    remaining = &remaining[1..];
                    (target, flags, color, depth)
                }
                Command::Draw(ref d) => (d.device.target, 0, 0, 1.),
            };
            let target = overlay
                .or_else(|| self.images.get(&id))
                .ok_or("RFD missing render target")?;
            let shade = matches!(remaining.first(), Some(Command::Draw(d)) if stencil_shade(d));
            let depth = if shade {
                self.shadows
                    .previous
                    .as_ref()
                    .filter(|d| d.samples == self.options.samples)
            } else {
                None
            };
            // Switching MSAA on a paused tick can leave the previous
            // stencil incompatible. The fresh target has no shadow.
            // Repainting it must not read this tick's own volumes.
            let skip_shade = shade && (!self.options.stencil_shadows || depth.is_none());
            let depth = depth
                .or(target.depth.as_ref())
                .ok_or("RFD missing depth surface")?;
            let [r, g, b, a] = data::color(color).map(f64::from);
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("RFD scene"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target.multisampled.as_ref().unwrap_or(&target.view),
                    resolve_target: target.multisampled.as_ref().map(|_| &target.view),
                    ops: operations(flags & 0xf0 != 0, wgpu::Color { r, g, b, a }),
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &depth.attachment,
                    depth_ops: Some(operations(flags & 1 != 0, z)),
                    stencil_ops: Some(operations(flags & 2 != 0, 0)),
                }),
                ..Default::default()
            });
            if id == 0
                && sky_start == Some(commands.len() - remaining.len())
                && let Some(sky) = &self.sky
            {
                sky.draw(&mut pass);
            }
            while let Some(Command::Draw(d)) = remaining.first() {
                if d.device.target != id || stencil_shade(d) != shade {
                    break;
                }
                let index = overlay
                    .is_none()
                    .then_some(commands.len() - remaining.len());
                remaining = &remaining[1..];
                for (index, d) in self.backdrop.draws(index, d) {
                    if self.doors.skip(d) {
                        continue;
                    }
                    let record = records.next().unwrap();
                    if skip_shade
                        || record.indices.is_empty()
                        || self.hidden(d, index, sky_start.is_some())
                    {
                        continue;
                    }
                    let buffers = self.buffers.as_ref().unwrap();
                    pass.set_pipeline(&self.pipelines[&record.pipeline]);
                    if record.pipeline.lit {
                        pass.set_bind_group(3, &self.lighting.as_ref().unwrap().bindings, &[]);
                    }
                    let viewport = if id == 0
                        && self.options.single_view.is_some()
                        && record.viewport[2] == 320
                    {
                        [0, 0, 640, 480]
                    } else {
                        record.viewport
                    };
                    let [x, y, w, h] = scaled_viewport(viewport, self.size);
                    pass.set_viewport(x, y, w, h, record.depth[0], record.depth[1]);
                    record.draw(&mut pass, buffers, &self.images, None);
                }
            }
        }
        Ok(())
    }

    pub fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        game: &Game<impl ReadAt>,
        encoder: &mut wgpu::CommandEncoder,
        dest: &wgpu::TextureView,
        viewport: [f32; 4],
    ) -> Result<()> {
        self.render_scene(device, queue, game, encoder, false)?;
        self.present(device, queue, game, encoder, dest, viewport)
    }

    /// If requested, return the resolved world and a separate color target
    /// for an optional finishing pass before the game's deferred HUD.
    pub fn render_scene(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        game: &Game<impl ReadAt>,
        encoder: &mut wgpu::CommandEncoder,
        process: bool,
    ) -> Result<Option<Scene<'_>>> {
        let commands = &game.frame().commands;
        let camera = process
            .then(|| {
                self.options
                    .camera
                    .or_else(|| game.frame().primary_view().map(View::matrix))
            })
            .flatten();
        let end = if camera.is_some() {
            world_end(commands)
        } else {
            commands.len()
        };
        let index = (game.state().total, end);
        if self.drawn != Some(index) {
            let particle_atlas = self.particle_atlas(game);
            self.prepare(device, queue, game, end, particle_atlas)?;
            self.cast_shadows(device, queue, encoder)?;
            if self.shadows.tick != Some(game.state().total)
                && game
                    .frame()
                    .commands
                    .iter()
                    .any(|c| matches!(c, Command::Draw(d) if stencil_shade(d)))
            {
                let depth = &mut self.images.get_mut(&0).unwrap().depth;
                let spare = self
                    .shadows
                    .previous
                    .take()
                    .filter(|d| d.samples == self.options.samples)
                    .unwrap_or_else(|| Depth::new(device, self.size, self.options.samples));
                self.shadows.previous = depth.replace(spare);
                self.shadows.tick = Some(game.state().total);
            }
            for (&id, image) in &mut self.images {
                if id != 0 && image.depth.is_some() {
                    image.begin_tick(device, encoder, game.state().total);
                }
            }
            if (particle_atlas.is_some()
                || self.options.collision != CollisionView::Hidden && game.state().playing())
                && let Some(view) = game.frame().primary_view()
            {
                let split = world_end(commands);
                self.scene(encoder, &commands[..split], None, game.frame().sky_start)?;
                self.draw_surfaces(device, queue, encoder, game, view, particle_atlas);
                if split < end {
                    self.scene(encoder, &commands[split..end], Some(&self.images[&0]), None)?;
                }
            } else {
                self.scene(encoder, &commands[..end], None, game.frame().sky_start)?;
                self.surfaces = None;
            }
            self.drawn = Some(index);
        }
        let Some(camera) = camera else {
            self.filtered = None;
            return Ok(None);
        };
        let back = &self.images[&0];
        let target = self
            .filtered
            .get_or_insert_with(|| Image::target(device, self.size, [1.; 2], 1));
        Ok(Some(Scene {
            size: self.size,
            samples: self.options.samples,
            camera,
            color: &back.view,
            depth: &back.depth.as_ref().unwrap().sampled,
            target: &target.view,
        }))
    }

    pub fn present(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        game: &Game<impl ReadAt>,
        encoder: &mut wgpu::CommandEncoder,
        dest: &wgpu::TextureView,
        viewport: [f32; 4],
    ) -> Result<()> {
        let (tick, end) = self.drawn.ok_or("Missing RFD scene")?;
        if tick != game.state().total {
            return Err("Stale RFD scene".into());
        }
        if let Some(overlay) = &self.filtered {
            self.scene(encoder, &game.frame().commands[end..], Some(overlay), None)?;
        }
        let back = self
            .filtered
            .as_mut()
            .unwrap_or_else(|| self.images.get_mut(&0).unwrap())
            .bind(device, &self.textures, 7);
        self.display.apply(
            queue,
            encoder,
            back,
            dest,
            game.frame().gamma.as_deref(),
            viewport,
        );
        Ok(())
    }
}

fn operations<T>(clear: bool, value: T) -> wgpu::Operations<T> {
    wgpu::Operations {
        load: if clear {
            wgpu::LoadOp::Clear(value)
        } else {
            wgpu::LoadOp::Load
        },
        store: wgpu::StoreOp::Store,
    }
}
