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
                feedback: None,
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
