use super::*;
use glam::Vec4;
use gpu::Capture;
use tenchu_kurenai::particles::render::{Blend, Primitive, Vertex};

fn sample(mesh: &mut Mesh, source: Capture, left: f32, right: f32, u: f32) {
    let size = source.size();
    let vertices = [[left, 64.], [right, 64.], [left, 160.], [right, 160.]].map(|[x, y]| Vertex {
        position: Vec4::new(1792. + x, 1936. + y, 115000000., 1.),
        uv: [u, 112.],
        color: [128; 4],
    });
    mesh.effect(
        Page {
            size,
            ..Page::SOLID
        },
        Blend::Alpha,
        Primitive::Quad(vertices),
    );
}

#[test]
#[ignore = "requires a graphics adapter"]
fn kurenai_feedback_samples_prior_effects_in_each_camera() -> Result<()> {
    let mut gpu = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Gpu::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    let target = gpu.capture_target([1499, 357]);
    for swap in [false, true] {
        for side in 0..2 {
            let mut view = gpu::SCREEN;
            if side == 1 {
                view[6][0] = 0.75;
            }
            let mut mesh = Mesh::default();
            let channel = side ^ usize::from(swap);
            let mut color = [0., 0., 0., 1.];
            color[channel] = 1.;
            mesh.rect([0., 64., 64., 160.], color);
            let first = mesh.screen_boundary();
            sample(&mut mesh, Capture::Framebuffer, 164., 244., 24.);
            let second = mesh.screen_boundary();
            // Both cells of this grid should sample the first sprite.
            sample(&mut mesh, Capture::Distortion, 284., 324., 102.);
            sample(&mut mesh, Capture::Distortion, 324., 364., 102.);
            let third = mesh.screen_boundary();
            sample(&mut mesh, Capture::Framebuffer, 396., 476., 340.);
            let captures = [
                (first, Capture::Framebuffer),
                (second, Capture::Distortion),
                (third, Capture::Framebuffer),
            ];
            mesh.upload(&gpu);
            gpu.layers(
                gpu::Frame {
                    feedback: Some(gpu::Feedback {
                        mesh: &mesh,
                        captures: &captures,
                        actors: 0..0,
                        camouflage: &[],
                        particles: first..mesh.batches.len(),
                    }),
                    water: None,
                    materials: None,
                    target: &target,
                    view: &view,
                    rect: [side as f32 * 749.5, 15.5, 749.5, 326.],
                    clear: side == 0,
                    effect: Default::default(),
                },
                None,
                |gpu, pass| {
                    mesh.bind(pass);
                    gpu.batch(pass, &mesh, 0..first);
                },
                |_, _, _, _| {},
                |_, _| {},
            );
        }
        let pixels = crate::capture::read_pixels(&gpu.device, &gpu.queue, &target)?;
        for side in 0..2 {
            let channel = side ^ usize::from(swap);
            let scale = if side == 1 { 0.75 } else { 1. };
            // TEXA=112/128 on each read. The middle sprite is also
            // reduced by the accumulation-buffer write using ALPHA 0x88.
            for (x, value) in [
                (24., 255),
                (128., 0),
                (204., 223),
                (300., 171),
                (340., 171),
                (436., 150),
            ] {
                let pos = side as f32 + 0.5 + (x / 512. - 0.5) * scale;
                let at = 4 * ((pos * 749.5) as usize + 178 * 1499);
                let rgb = &pixels[at..at + 3];
                assert_eq!(rgb[1 - channel], 0);
                assert_eq!(rgb[2], 0);
                assert!(
                    rgb[channel].abs_diff(value) <= 2,
                    "side {side} x={x}: {rgb:?}"
                );
            }
        }
    }
    Ok(())
}

fn pane(mesh: &mut Mesh, [x, end]: [f32; 2], y: f32, z: f32, color: [u8; 4]) {
    use tenchu_assets::kurenai::scenery::ModelLighting;
    use tenchu_kurenai::skin;
    let light = ModelLighting {
        ambient: [1.; 3],
        directions: [[0.; 3]; 3],
        colors: [[0.; 3]; 3],
        strength: 0.,
    };
    let mat = skin::Material {
        texture: None,
        alpha_test: 8,
        blend: false,
        cull: false,
        lit: false,
        flags: 0x20000,
        primitive: 3,
    };
    let vertices = [[x, y], [end, y], [x, 224.], [end, 224.]].map(|[x, y]| skin::Vertex {
        position: glam::Vec3::new(x, y, z),
        color: color.map(|c| f32::from(c) / 255.),
        w: 1.,
        ..Default::default()
    });
    for strip in [[0, 1, 2], [2, 1, 3]] {
        mesh.triangle(0, &light, mat, strip.map(|i| vertices[i]));
    }
}

#[test]
#[ignore = "requires a graphics adapter"]
fn kurenai_feedback_camouflage_keeps_skin_depth_and_destination_alpha() -> Result<()> {
    let mut gpu = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Gpu::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    let target = gpu.capture_target([768, 336]);
    let mut view = gpu::SCREEN;
    view[..4].copy_from_slice(&[
        [1. / 256., 0., 0., 0.],
        [0., -1. / 112., 0., 0.],
        [0., 0., 1., 0.],
        [-1., 1., 0., 1.],
    ]);
    view[5][1] = 1.;
    let mut mesh = Mesh::default();
    mesh.rect([0., 0., 512., 224.], [1., 0., 0., 1.]);
    mesh.rect([96., 0., 160., 224.], [0., 1., 0., 1.]);
    pane(&mut mesh, [420., 480.], 0., 0.9, [255; 4]);
    let start = mesh.screen_boundary();
    for (x, alpha) in [(24., 255), (170., 254), (240., 8), (320., 6), (420., 255)] {
        pane(&mut mesh, [x, x + 60.], 0., 0.7, [128, 128, 128, alpha]);
    }
    let end = mesh.screen_boundary();
    pane(&mut mesh, [0., 512.], 112., 0.4, [0, 0, 255, 255]);
    mesh.upload(&gpu);
    let range = start..end;
    gpu.layers(
        gpu::Frame {
            feedback: Some(gpu::Feedback {
                mesh: &mesh,
                actors: 0..mesh.batches.len(),
                camouflage: std::slice::from_ref(&range),
                particles: 0..0,
                captures: &[],
            }),
            water: None,
            materials: None,
            effect: Default::default(),
            view: &view,
            target: &target,
            rect: [0., 0., 768., 336.],
            clear: true,
        },
        None,
        |_, _| {},
        |_, _, _, _| {},
        |_, _| {},
    );
    let pixels = crate::capture::read_pixels(&gpu.device, &gpu.queue, &target)?;
    let at = |x: usize, y: usize| {
        let i = 4 * (x * 3 / 2 + y * 768);
        &pixels[i..i + 3]
    };
    // The first pane sees the green strip through the shifted image.
    // A closer white pane occludes the final one. The blue object
    // behind them only wins where GEQUAL 4 rejected the model's Z.
    for y in [84, 252] {
        assert_eq!(at(48, y), [0, 195, 0]);
        assert_eq!(at(200, y), [255, 0, 0]);
        assert_eq!(at(270, y), [255, 0, 0]);
        assert_eq!(at(450, y), [255; 3]);
    }
    assert_eq!(at(350, 84), [255, 0, 0]);
    assert_eq!(at(350, 252), [0, 0, 255]);
    Ok(())
}
