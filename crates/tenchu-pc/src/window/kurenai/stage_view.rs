//! A camera references the static SMP vertices with its own index list.
//! Only new vertices created by VU slicing follow the static pool.
#[path = "blood_water.rs"]
mod blood_water;
#[path = "partner_room.rs"]
mod partner_room;
#[path = "vegetation.rs"]
mod vegetation;
#[path = "waterfalls.rs"]
mod waterfalls;
use super::{Batch, Gpu, Mesh, Vertex};
use glam::Vec3;
use std::ops::Range;
use tenchu_assets::kurenai::menu;
use tenchu_assets::kurenai::scenery::{self, Strip};
use tenchu_kurenai::{
    projection::Projection,
    scenery::{BackgroundClip, StripDraw},
};

pub(in crate::window::kurenai::graphics) struct StageDraw<'a> {
    pub source: &'a Mesh,
    pub water_steps: &'a [Option<f32>],
    pub strips: &'a [Strip],
    pub batches: &'a [Batch],
    pub chunks: &'a [Range<usize>],
    pub visible: &'a [usize],
    pub preview: bool,
    pub follow_eye: bool,
}

#[derive(Default)]
pub(in crate::window::kurenai::graphics) struct StageView {
    pub mesh: Mesh,
    clip: BackgroundClip,
    ordinary: Vec<u32>,
    visible: Vec<usize>,
    preview: bool,
    falls: Option<waterfalls::Falls>,
    plants: vegetation::Plants,
}

pub(in crate::window::kurenai::graphics) struct Backdrop {
    source: Mesh,
    view: StageView,
}

impl Backdrop {
    pub fn new(base: usize, layer: &menu::Backdrop) -> Self {
        let mut source = Mesh::default();
        for batch in &layer.batches {
            source.scenery_batch(base, batch, 0x44, Vec3::ZERO, true);
        }
        source.use_gs_projection();
        Self {
            source,
            view: StageView::default(),
        }
    }

    pub fn prepare(&mut self, gpu: &Gpu, layer: &menu::Backdrop, view: &Projection) {
        let batches = &self.source.batches;
        StageDraw {
            source: &self.source,
            water_steps: &[],
            strips: &layer.strips,
            batches,
            chunks: std::slice::from_ref(&(0..batches.len())),
            visible: &[0],
            preview: false,
            follow_eye: layer.follow_eye,
        }
        .prepare(gpu, &mut self.view, view, 1.);
    }

    pub fn mesh(&self) -> &Mesh {
        &self.view.mesh
    }
}

fn packed([x, y, z, q]: [f32; 4]) -> [f32; 4] {
    // A negative lane stores -Q for a vertex already projected in GS space.
    [x, y, z, -q]
}

/// New vertices stay tied to one authored triangle. Reuse the same
/// bounds and clipping code for curved waterfalls and extra vegetation.
struct Patch {
    at: u32,
    indices: Range<u32>,
    bounds: [[f32; 3]; 2],
}

impl Patch {
    fn new(pool: &mut Vec<Vertex>, at: u32, vertices: impl Iterator<Item = Vertex>) -> Self {
        let first = pool.len() as u32;
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = -lo;
        pool.extend(vertices.inspect(|v| {
            let [x, y, z, _] = v.position;
            let p = Vec3::new(x, y, z);
            lo = lo.min(p);
            hi = hi.max(p);
        }));
        Self {
            at,
            indices: first..pool.len() as u32,
            bounds: [lo.into(), hi.into()],
        }
    }

    fn within<'a>(all: &'a [Self], indices: &Range<u32>) -> &'a [Self] {
        let first = all.partition_point(|c| c.at < indices.start);
        let suffix = &all[first..];
        &suffix[..suffix.partition_point(|c| c.at < indices.end)]
    }
}

impl StageDraw<'_> {
    // The simplified wall collision can sit well below the eaves. Trace
    // the actual room mesh once, before clipping and camera projection.
    pub fn roofs(&self) -> crate::visuals::surfaces::Surfaces {
        use crate::window::kurenai::graphics::weather::UNITS;
        use crate::{
            render_mesh,
            visuals::surfaces::{GridFace, Surfaces},
        };
        let mut faces = Vec::new();
        for &index in self.visible {
            for batch in &self.batches[self.chunks[index].clone()] {
                if !matches!(batch.mode, super::Mode::Opaque) {
                    continue;
                }
                let range = batch.indices.start as usize..batch.indices.end as usize;
                for tri in self.source.indices[range].chunks_exact(3) {
                    faces.push(GridFace {
                        positions: [0, 1, 2].map(|i| {
                            let [x, y, z, _] = self.source.vertices[tri[i] as usize].position;
                            Vec3::new(x, y, z) * UNITS
                        }),
                        flags: render_mesh::FOG,
                    });
                }
            }
        }
        // SMP groups faces by material. Restore spatial locality before
        // indexing the grid so a roof ray skips unrelated streets.
        faces.sort_by_cached_key(|f| {
            let [a, b, c] = f.positions;
            let center = (a + b + c) / (3. * 2000.);
            [center.x, center.z, center.y].map(|p| p.floor() as i16)
        });
        Surfaces::with_grid(&[], faces)
    }

    pub fn prepare(&self, gpu: &Gpu, cached: &mut StageView, view: &Projection, horizontal: f32) {
        // Immutable SMP data and seams derived from this ordered room list
        // determine all index ranges. Textures and fog update independently.
        let changed = if self.follow_eye {
            cached.clip.update_at(view, horizontal, view.eye)
        } else {
            cached.clip.update(view, horizontal)
        };
        if !changed && cached.visible == self.visible && cached.preview == self.preview {
            return;
        }
        cached.visible.clear();
        cached.visible.extend_from_slice(self.visible);
        cached.preview = self.preview;
        let dst = &mut cached.mesh;
        let ordinary = &mut cached.ordinary;
        let ranges = self.visible.iter().map(|&i| self.chunks[i].clone());
        dst.clear();
        if self.follow_eye {
            dst.vertices.extend_from_slice(&self.source.vertices);
        }
        dst.batches.extend_from_slice(self.batches);
        let mut last: Option<usize> = None;
        let source = self.source;
        let strips = self.strips;
        for index in ranges.flatten() {
            let range = self.batches[index].indices.clone();
            // The second AFAIL pass uses the same strip geometry.
            if let Some(previous) = last
                && self.batches[previous].indices == range
            {
                dst.batches[index].indices = dst.batches[previous].indices.clone();
                continue;
            }
            let start = dst.indices.len() as u32;
            let batch = &self.batches[index];
            let patches = if batch.water == super::Kind::Waterfall
                && let Some(falls) = &cached.falls
            {
                falls.curves.as_slice()
            } else {
                cached.plants.patches(batch.image)
            };
            let first = strips.partition_point(|s| s.indices.end <= range.start);
            for strip in &strips[first..] {
                if strip.indices.start >= range.end {
                    break;
                }
                // All Areas may retain only part of a strip at a room seam.
                let indices =
                    strip.indices.start.max(range.start)..strip.indices.end.min(range.end);
                let data = &source.indices[indices.start as usize..indices.end as usize];
                let curves = Patch::within(patches, &indices);
                let bounds = curves.iter().fold(strip.bounds, |[lo, hi], patch| {
                    let [min, max] = patch.bounds.map(Vec3::from);
                    [
                        Vec3::from(lo).min(min).into(),
                        Vec3::from(hi).max(max).into(),
                    ]
                });
                match cached.clip.classify(bounds) {
                    StripDraw::Reject => (),
                    StripDraw::Full if curves.is_empty() => dst.indices.extend_from_slice(data),
                    state => {
                        ordinary.clear();
                        let mut next = curves.iter().peekable();
                        for (i, tri) in data.chunks_exact(3).enumerate() {
                            let at = indices.start + 3 * i as u32;
                            if let Some(curve) = next.next_if(|c| c.at == at) {
                                self.patch(&mut cached.clip, dst, ordinary, curve, state);
                            } else if state == StripDraw::Full
                                || !self.replace(&mut cached.clip, dst, tri, strip.reversed(at))
                            {
                                ordinary.extend_from_slice(tri);
                            }
                        }
                        // The fan XGKICKs precede the strip with ADC holes.
                        dst.indices.extend_from_slice(ordinary);
                    }
                }
            }
            dst.batches[index].indices = start..dst.indices.len() as u32;
            last = Some(index);
        }
        if self.follow_eye {
            // Only the camera-relative selector layer has a translated
            // model matrix. Project its accepted vertices once when the
            // matrix changes. All other layers retain their static prefix.
            if dst.indices.is_empty() {
                dst.batches.clear();
                return;
            }
            for &index in &dst.indices {
                let p = &mut dst.vertices[index as usize].position;
                if p[3] == 0. {
                    *p = packed(cached.clip.project([p[0], p[1], p[2]]));
                }
            }
            dst.upload(gpu);
        } else {
            dst.upload_with_prefix(gpu, &source.vertices);
        }
    }

    fn patch(
        &self,
        clip: &mut BackgroundClip,
        dst: &mut Mesh,
        ordinary: &mut Vec<u32>,
        curve: &Patch,
        state: StripDraw,
    ) {
        // An interior patch needs only the new indices. At a crossing
        // slice each curved triangle with the active wide clip matrix.
        let state = if state == StripDraw::Full {
            state
        } else {
            clip.classify(curve.bounds)
        };
        match state {
            StripDraw::Reject => (),
            StripDraw::Full => ordinary.extend(curve.indices.clone()),
            StripDraw::Test => {
                for first in curve.indices.clone().step_by(3) {
                    let tri = [first, first + 1, first + 2];
                    if !self.replace(clip, dst, &tri, false) {
                        ordinary.extend(tri);
                    }
                }
            }
        }
    }

    fn replace(
        &self,
        clip: &mut BackgroundClip,
        dst: &mut Mesh,
        tri: &[u32],
        reversed: bool,
    ) -> bool {
        let pos = |idx: u32| {
            let [x, y, z, _] = self.source.vertices[idx as usize].position;
            [x, y, z]
        };
        match clip.triangle(pos(tri[0]), pos(tri[1]), pos(tri[2])) {
            StripDraw::Reject => return true,
            StripDraw::Full => return false,
            StripDraw::Test => (),
        }
        let mut points: [Vertex; 3] =
            std::array::from_fn(|j| self.source.vertices[tri[j] as usize]);
        if reversed {
            points.swap(0, 1);
        }
        let input = points.map(|p| {
            let [x, y, z, _] = p.position;
            scenery::Vertex {
                position: [x, y, z],
                uv: p.uv,
                color: p.color,
            }
        });
        let fan = clip.slice(input);
        let prefix = if self.follow_eye {
            0
        } else {
            self.source.vertices.len()
        };
        let base = (prefix + dst.vertices.len()) as u32;
        dst.vertices.extend(fan.iter().map(|p| Vertex {
            position: packed(p.xyzq),
            uv: p.uv,
            color: p.color,
            cutoff: points[0].cutoff,
        }));
        for i in 2..fan.len() as u32 {
            dst.indices.extend([base, base + i - 1, base + i]);
        }
        true
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384 and a graphics adapter"]
fn kurenai_disc_stage_slices_the_mission_camera() -> tenchu_assets::Result<()> {
    use super::super::{Assets, Graphics, Hero, Mission, Save, Scene, gpu};
    use crate::capture;

    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let save = Save::default();
    let mut world = save.loadout(Hero::for_episode(0).unwrap()).load_world(
        &assets,
        0,
        Mission::new(0, 1),
        &save,
    )?;
    world.story = None;
    world.mission.game.cutscene_status = 0;
    world.mission.game.cutscene_mode = 0;
    world.mission.game.hidden = false;
    for _ in 0..12 {
        world.tick(&Default::default(), Default::default(), &mut || 7)?;
    }
    world.mission.game.fade.alpha = 0.;
    let mut graphics = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Graphics::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    let target = graphics.gpu.capture_target([640, 480]);
    let seed = world.mission.random;
    let mut initial = None;
    for wide in [false, false, true, false] {
        graphics.options.widescreen = wide;
        graphics.draw(&assets, &world, &target)?;
        let lens = graphics.options.projection(&world, 0);
        let aspect = graphics.options.aspect(&world);
        let Scene::Stage(s) = &mut graphics.scene else {
            unreachable!()
        };
        let slots = world.streaming.resident;
        let mask = world.background_mask(world.player.actor.position.into());
        let visible: Vec<_> = s.scene.visible_mask(&slots, mask).collect();
        let pool = s.stage.vertices.len() as u32;
        let fans = s
            .projected
            .mesh
            .indices
            .iter()
            .filter(|&&i| i >= pool)
            .count();
        let mut view = gpu::SCREEN;
        view[..4].copy_from_slice(&aspect.clip(lens.matrix));
        view[7..11].copy_from_slice(&lens.matrix.to_cols_array_2d());
        view[5][1] = 1.;
        view[6][0] = aspect.horizontal();
        let gpu = &mut graphics.gpu;
        s.stage.upload(gpu);
        let mut draw = |mesh: &Mesh, label: &str| {
            gpu.draw(&target, &view, [0., 0., 640., 480.], true, |gpu, pass| {
                mesh.bind(pass);
                for &i in &visible {
                    gpu.batch(pass, mesh, s.chunks[i].clone());
                }
            });
            if !wide && let Some(dir) = std::env::var_os("TENCHU_MODEL_REVIEW") {
                capture::read_image(
                    &gpu.device,
                    &gpu.queue,
                    &target,
                    &std::path::Path::new(&dir).join(format!("kurenai-stage-{label}.png")),
                )?;
            }
            capture::read_pixels(&gpu.device, &gpu.queue, &target)
        };
        let raw = draw(&s.stage, "whole")?;
        let clipped = draw(&s.projected.mesh, "sliced")?;
        let changed = raw
            .chunks_exact(4)
            .zip(clipped.chunks_exact(4))
            .filter(|(a, b)| a != b)
            .count();
        assert!(
            fans >= 3 && changed > 50,
            "wide {wide}, {fans} fan indices, {changed} changed pixels"
        );
        if !wide {
            if let Some(ref first) = initial {
                assert!(first == &clipped);
            } else {
                initial = Some(clipped);
            }
        }
    }
    assert_eq!(seed, world.mission.random);
    Ok(())
}

#[test]
#[ignore = "requires a graphics adapter"]
fn kurenai_smp_uses_gs_xyz_before_the_viewport_transform() -> tenchu_assets::Result<()> {
    use super::super::{gpu, material_tests::quad};
    use glam::{Mat4, Vec3, Vec4};

    let mut gpu = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Gpu::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    let mut view = gpu::SCREEN;
    view[..4].copy_from_slice(&Mat4::IDENTITY.to_cols_array_2d());
    view[5][1] = 1.;
    // At three output pixels per GS pixel, x=2048.18 is just right of
    // the first center. FTOI4 puts the edge at 2048.125 to its left.
    let gs = Mat4::from_cols(
        Vec4::X * 32.,
        -Vec4::Y * 112.,
        Vec4::ZERO,
        Vec4::new(2080.18, 2048., 10000.04, 1.),
    );
    view[7..11].copy_from_slice(&gs.to_cols_array_2d());

    let mut mesh = Mesh::default();
    mesh.scenery_batch(0, &quad(0., 1., [220, 0, 0]), 0x44, Vec3::ZERO, true);
    for v in &mut mesh.vertices {
        v.position[3] = 0.;
    }
    // The positive-W foreground uses the host clip matrix. Its Z
    // lies between the original 10000.04 and the packed 10000.0.
    mesh.scenery_batch(
        0,
        &quad(10000.02 / 230000000., 0., [0, 212, 0]),
        0x44,
        Vec3::ZERO,
        true,
    );
    mesh.upload(&gpu);
    let target = gpu.capture_target([1536, 64]);
    gpu.draw(&target, &view, [0., 0., 1536., 64.], true, |gpu, pass| {
        mesh.bind(pass);
        // Submit the foreground first. GL can quantize both depths
        // to the same value when mapping into its signed clip range.
        // GREATER then keeps the first writer. With full depth precision
        // the strip would replace it if Z were left unsnapped.
        gpu.batch(pass, &mesh, 1..2);
        gpu.batch(pass, &mesh, 0..1);
    });
    let bytes = crate::capture::read_pixels(&gpu.device, &gpu.queue, &target)?;
    let at = |x: usize, y: usize| &bytes[(y * 1536 + x) * 4..][..3];
    assert_eq!(at(767, 16), [0, 0, 0]);
    assert_eq!(at(768, 16), [220, 0, 0]);
    assert_eq!(at(790, 48), [0, 212, 0]);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384 and a graphics adapter"]
fn kurenai_disc_player_selector_backdrops() -> tenchu_assets::Result<()> {
    use super::super::{Aspect, Assets, gpu};
    use tenchu_kurenai::player::View;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let art = assets.menu_art(menu::Screen::Players)?;
    assert_eq!(art.backdrops.len(), 2);
    let mut gpu = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Gpu::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    let base = gpu.upload(&art.pages);
    let target = gpu.capture_target([320, 240]);
    for (i, layer) in art.backdrops.iter().enumerate() {
        let mut backdrop = Backdrop::new(base, layer);
        assert_eq!(
            layer.strips.last().unwrap().indices.end as usize,
            backdrop.source.indices.len()
        );
        let mut draw = |dx: f32| -> tenchu_assets::Result<Vec<u8>> {
            // PlayerSelect starts with this 800-unit lens. Move both
            // ends by the same amount to isolate the model translation.
            let view = Projection::player(
                View {
                    eye: Vec3::new(dx, 370., -890.),
                    target: Vec3::new(dx, 0., -260.),
                    ..Default::default()
                },
                800.,
            );
            backdrop.prepare(&gpu, layer, &view);
            let mesh = backdrop.mesh();
            let mut params = gpu::SCREEN;
            params[..4].copy_from_slice(&Aspect::Original.clip(view.matrix));
            params[7..11].copy_from_slice(&view.matrix.to_cols_array_2d());
            params[5][1] = 1.;
            gpu.draw(&target, &params, [0., 0., 320., 240.], true, |gpu, pass| {
                mesh.bind(pass);
                gpu.batch(pass, mesh, 0..mesh.batches.len());
            });
            if let Some(dir) = std::env::var_os("TENCHU_MODEL_REVIEW") {
                crate::capture::read_image(
                    &gpu.device,
                    &gpu.queue,
                    &target,
                    &std::path::Path::new(&dir).join(format!("kurenai-plsel-{i}-{dx}.png")),
                )?;
            }
            crate::capture::read_pixels(&gpu.device, &gpu.queue, &target)
        };
        let initial = draw(0.)?;
        let moved = draw(512.)?;
        assert!(initial == draw(0.)?);
        let visible = initial.chunks_exact(4).filter(|p| p[..3] != [0; 3]).count();
        let changed = initial
            .chunks_exact(4)
            .zip(moved.chunks_exact(4))
            .filter(|(a, b)| a != b)
            .count();
        assert!(visible > 100, "layer {i} visible {visible}");
        if i == 0 {
            assert!(
                changed < visible / 20,
                "selector sky changed {changed} / {visible}"
            );
        } else {
            assert!(
                changed > visible / 4,
                "selector stage changed {changed} / {visible}"
            );
        }
    }
    Ok(())
}
