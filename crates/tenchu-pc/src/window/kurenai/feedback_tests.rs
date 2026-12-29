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
                        batches: first..mesh.batches.len(),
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
