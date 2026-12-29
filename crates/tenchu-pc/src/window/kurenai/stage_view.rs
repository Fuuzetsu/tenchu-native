//! A camera references the static SMP vertices with its own index list.
//! Only new vertices created by VU slicing follow the static pool.
use super::{Batch, Gpu, Mesh, Vertex};
use std::ops::Range;
use tenchu_assets::kurenai::scenery::{self, Strip};
use tenchu_kurenai::{
    projection::Projection,
    scenery::{BackgroundClip, StripDraw},
};

pub(in crate::window::kurenai::graphics) struct StageDraw<'a> {
    pub source: &'a Mesh,
    pub strips: &'a [Strip],
    pub batches: &'a [Batch],
    pub chunks: &'a [Range<usize>],
    pub visible: &'a [usize],
    pub preview: bool,
}

#[derive(Default)]
pub(in crate::window::kurenai::graphics) struct StageView {
    pub mesh: Mesh,
    clip: BackgroundClip,
    ordinary: Vec<u32>,
    visible: Vec<usize>,
    preview: bool,
}

impl StageDraw<'_> {
    pub fn prepare(&self, gpu: &Gpu, cached: &mut StageView, view: &Projection, horizontal: f32) {
        // Immutable SMP data and seams derived from this ordered room list
        // determine all index ranges. Textures and fog update independently.
        if !cached.clip.update(view, horizontal)
            && cached.visible == self.visible
            && cached.preview == self.preview
        {
            return;
        }
        cached.visible.clear();
        cached.visible.extend_from_slice(self.visible);
        cached.preview = self.preview;
        let dst = &mut cached.mesh;
        let ordinary = &mut cached.ordinary;
        let ranges = self.visible.iter().map(|&i| self.chunks[i].clone());
        dst.clear();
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
            let first = strips.partition_point(|s| s.indices.end <= range.start);
            for strip in &strips[first..] {
                if strip.indices.start >= range.end {
                    break;
                }
                // All Areas may retain only part of a strip at a room seam.
                let indices =
                    strip.indices.start.max(range.start)..strip.indices.end.min(range.end);
                let data = &source.indices[indices.start as usize..indices.end as usize];
                match cached.clip.classify(strip.bounds) {
                    StripDraw::Reject => (),
                    StripDraw::Full => dst.indices.extend_from_slice(data),
                    StripDraw::Test => {
                        ordinary.clear();
                        for (i, tri) in data.chunks_exact(3).enumerate() {
                            let reversed = strip.reversed(indices.start + 3 * i as u32);
                            if !self.replace(&mut cached.clip, dst, tri, reversed) {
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
        dst.upload_with_prefix(gpu, &self.source.vertices);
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
        let base = (self.source.vertices.len() + dst.vertices.len()) as u32;
        dst.vertices.extend(fan.iter().map(|p| Vertex {
            // Zero W is an ordinary strip. A negative lane stores -Q
            // for a fan already projected by the clip-to-view matrix.
            position: [p.xyzq[0], p.xyzq[1], p.xyzq[2], -p.xyzq[3]],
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
    use super::super::{Assets, Graphics, Hero, Mission, Save, Scene, areas, gpu};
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
        let (slots, mask) = areas::room(&world, 0, world.player.actor.position.into(), false);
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
        view[7..].copy_from_slice(&lens.matrix.to_cols_array_2d());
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
    view[7..].copy_from_slice(&gs.to_cols_array_2d());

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
