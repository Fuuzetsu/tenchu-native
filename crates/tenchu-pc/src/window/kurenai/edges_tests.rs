use super::*;
use crate::capture;
use glam::Vec3;

#[test]
#[ignore = "requires a graphics adapter"]
fn kurenai_msaa_scene_edges_keep_hud_coverage() -> Result<()> {
    let mut gpu = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Gpu::new(&adapter, wgpu::TextureFormat::Bgra8Unorm).await
    })?;
    let target = gpu.capture_target([64, 64]);
    let mut view = gpu::SCREEN;
    view[..4].copy_from_slice(&glam::Mat4::IDENTITY.to_cols_array_2d());
    view[5][1] = 1.;
    let mut mesh = Mesh::default();
    // The red polygon starts through the middle of row 25. Draw a
    // distant blue surface second to exercise per-sample depth as well.
    for face in [
        material_tests::quad(0.8, 1. - 25.5 / 32., [255, 0, 0]),
        material_tests::quad(0.1, 1., [0, 0, 255]),
    ] {
        mesh.scenery_batch(0, &face, 0x44, Vec3::ZERO, true);
    }
    let end = mesh.screen_boundary();
    mesh.rect([0., 0., 10.5 * 8., 224.], [0., 1., 0., 1.]);
    mesh.upload(&gpu);
    // The shadow receiver starts halfway down row 10. One nonzero
    // sample in the shadow count must not darken the entire pixel.
    let mut volumes = Mesh::default();
    let corners = [[16., 10.5], [48., 10.5], [16., 20.], [48., 20.]]
        .map(|[x, y]| Vec3::new(1792. + x * 8., 1936. + y * 3.5, 207000000.));
    for triangle in [[0, 1, 2], [2, 1, 3]] {
        volumes.shadow(
            tenchu_kurenai::skin::shadow::Operation::Add,
            triangle.map(|i| corners[i]),
        );
    }
    volumes.upload(&gpu);
    let choices = gpu.sample_counts().to_vec();
    eprintln!("Available sample counts {choices:?}");
    assert_eq!(choices.first(), Some(&1));
    let mut draw = |request: u32| {
        gpu.set_samples(request);
        let selected = choices
            .iter()
            .copied()
            .filter(|&n| n <= request)
            .max()
            .unwrap_or(1);
        assert_eq!(gpu.samples(), selected);
        gpu.layers(
            gpu::Frame {
                lists: None,
                water: None,
                materials: None,
                effect: Default::default(),
                target: &target,
                view: &view,
                rect: [0., 0., 64., 64.],
                clear: true,
            },
            Some(&volumes),
            |gpu, pass| {
                mesh.bind(pass);
                gpu.batch(pass, &mesh, 0..end);
            },
            |_, _, _, _| {},
            |gpu, pass| {
                mesh.bind(pass);
                gpu.overlay(pass, &mesh, end..mesh.batches.len());
            },
        );
        capture::read_pixels(&gpu.device, &gpu.queue, &target)
    };
    let original = draw(1)?;
    let at = 4 * (25 * 64 + 45);
    let edge = (10 * 64 + 35) * 4 + 2;
    assert!(original[edge + 64 * 4].abs_diff(159) <= 1);
    assert!(matches!(original[at], 0 | 255));
    assert_eq!(original[at] + original[at + 2], 255);
    for samples in choices.iter().copied().skip(1) {
        let aa = draw(samples)?;
        assert!(
            aa[edge].abs_diff(207) <= 1,
            "shadow at {samples}x = {}",
            aa[edge]
        );
        assert!(aa[at].abs_diff(128) <= 1 && aa[at + 2].abs_diff(128) <= 1);
        for (i, (a, b)) in original.chunks_exact(4).zip(aa.chunks_exact(4)).enumerate() {
            assert_eq!(b[3], 255);
            if !matches!(i / 64, 10 | 25) || i % 64 < 10 {
                assert_eq!(a, b, "unexpected change at {i} with {samples} samples");
            }
        }
        assert!(aa == draw(samples)?);
    }
    assert!(original == draw(0)?);
    assert!(original == draw(1)?);
    Ok(())
}

#[test]
#[ignore = "requires a graphics adapter"]
fn kurenai_depth_fog_uses_last_z_writer_before_screen_sprites() -> Result<()> {
    use tenchu_assets::kurenai::scenery::AlphaTest;
    let mut gpu = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Gpu::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    let target = gpu.capture_target([128, 64]);
    let mut view = gpu::SCREEN;
    view[..4].copy_from_slice(&glam::Mat4::IDENTITY.to_cols_array_2d());
    view[5][1] = 1.;
    let mut mesh = Mesh::default();
    mesh.rect([0., 0., 512., 224.], [1., 0., 0., 1.]);
    let mut stripe = |i: usize, depth: u32, top: f32| {
        let mut face = material_tests::quad(depth as f32 / 65536., top, [255, 0, 0]);
        for v in &mut face.vertices {
            v.position[0] = -1. + i as f32 / 4. + (v.position[0] + 1.) / 8.;
        }
        mesh.scenery_batch(0, &face, 0x44, Vec3::ZERO, true);
    };
    for (i, depth) in [1, 2, 255, 256, 16384, 32767, 32768]
        .into_iter()
        .enumerate()
    {
        stripe(i, depth, 1.);
    }
    // Two red surfaces with different Z meet halfway down pixel row 16.
    stripe(1, 40000, 1. - 16.5 / 32.);
    // The green panel replaces RGB below the center but leaves the previous depth intact.
    let mut panel = material_tests::quad(0.9, 0., [0, 255, 0]);
    panel.test = AlphaTest::FramebufferOnly;
    mesh.scenery_batch(0, &panel, 0x44, Vec3::ZERO, true);
    let sprites = mesh.screen_boundary();
    mesh.rect([0., 0., 512., 14.], [1., 1., 0., 1.]);
    mesh.upload(&gpu);
    for n in gpu.sample_counts().to_vec() {
        gpu.set_samples(n);
        for (depth, rate, haze) in [
            (65536., 0., false),
            (65536., 32., false),
            (0., 0., false),
            (65536., 0., true),
        ] {
            if haze && gpu.post_backend.is_none() {
                continue;
            }
            let post = crate::settings::Post {
                enabled: haze,
                haze: 100,
                filmic: false,
                bloom: 0,
                occlusion: 0,
                ..Default::default()
            };
            view[4] = [0., 0., 1., depth];
            view[5][0] = rate;
            gpu.layers(
                gpu::Frame {
                    lists: Some(gpu::DrawLists {
                        mist: None,
                        blades: None,
                        mesh: &mesh,
                        actors: 0..0,
                        camouflage: &[],
                        sprites: sprites..mesh.batches.len(),
                        captures: &[],
                    }),
                    water: None,
                    materials: None,
                    effect: gpu::ScreenEffect {
                        post: haze.then_some((post, 1.)),
                        ..Default::default()
                    },
                    target: &target,
                    view: &view,
                    rect: [0., 0., 128., 64.],
                    clear: true,
                },
                None,
                |gpu, pass| {
                    mesh.bind(pass);
                    gpu.batch(pass, &mesh, 0..sprites);
                },
                |_, _, _, _| {},
                |_, _| {},
            );
            let pixels = capture::read_pixels(&gpu.device, &gpu.queue, &target)?;
            let at = |i: usize, y: usize| -> [u8; 4] {
                let j = (y * 128 + 16 * i + 8) * 4;
                pixels[j..j + 4].try_into().unwrap()
            };
            // The high byte starts contributing at Z = 256. Clear pixels,
            // Z = 1 and Z >= 0x8000 retain their original colors.
            for (i, k) in [255, 0, 0, 2, 128, 253, 255, 255].into_iter().enumerate() {
                let k = if depth == 0. {
                    255
                } else {
                    k.max((rate * 2.) as u8)
                };
                // Full haze squares the remaining fraction of source light.
                let k = if haze {
                    (f32::from(k).powi(2) / 255.).round() as u8
                } else {
                    k
                };
                assert_eq!(at(i, 1), [255, 255, 0, 255]);
                let top = at(i, 8);
                assert!(
                    top[0].abs_diff(k) <= 1 && top[2].abs_diff(255 - k) <= 1,
                    "{n}x {i} top {top:?}"
                );
                let lower = at(i, 52);
                let k = if i == 1 { 255 } else { k };
                assert!(
                    lower[1].abs_diff(k) <= 1 && lower[2].abs_diff(255 - k) <= 1,
                    "{n}x {i} lower {lower:?}"
                );
            }
            if depth > 0. && rate == 0. && n > 1 {
                let edge = at(1, 16);
                assert!(edge[0] > 0 && edge[2] > 0, "{n}x split sample {edge:?}");
            }
        }
    }
    Ok(())
}
