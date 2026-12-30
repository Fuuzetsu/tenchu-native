use super::*;
use glam::Vec4;
use gpu::Capture;
use tenchu_kurenai::particles::render::{Blend, Primitive, Vertex};

fn sample(mesh: &mut Mesh, source: Capture, left: f32, right: f32, u: f32, alpha: u8) {
    let size = source.size();
    let vertices = [[left, 64.], [right, 64.], [left, 160.], [right, 160.]].map(|[x, y]| Vertex {
        position: Vec4::new(1792. + x, 1936. + y, 115000000., 1.),
        uv: [u, 112.],
        color: [128, 128, 128, alpha],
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
        if swap {
            gpu.set_samples(4);
        }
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
            sample(&mut mesh, Capture::Framebuffer, 164., 244., 24., 128);
            let second = mesh.screen_boundary();
            // All three cells of this grid should sample the first sprite.
            sample(&mut mesh, Capture::Distortion, 284., 324., 102., 128);
            sample(&mut mesh, Capture::Distortion, 324., 364., 102., 128);
            sample(&mut mesh, Capture::Distortion, 364., 388., 102., 176);
            let third = mesh.screen_boundary();
            sample(&mut mesh, Capture::Framebuffer, 396., 476., 340., 128);
            let captures = [
                (first, Capture::Framebuffer),
                (second, Capture::Distortion),
                (third, Capture::Framebuffer),
            ];
            mesh.upload(&gpu);
            gpu.layers(
                gpu::Frame {
                    lists: Some(gpu::DrawLists {
                        mist: None,
                        blades: None,
                        mesh: &mesh,
                        captures: &captures,
                        actors: 0..0,
                        camouflage: &[],
                        sprites: first..mesh.batches.len(),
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
        assert!(pixels.chunks_exact(4).all(|p| p[3] == 255));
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
                // Source alpha 176 times TEXA 112 gives 154. Apply
                // that to 195 from the accumulation copy.
                (376., 234),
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

fn pane(mesh: &mut Mesh, bounds: [f32; 2], y: f32, z: f32, color: [u8; 4]) {
    let mat = skin::Material {
        texture: None,
        alpha_test: 8,
        equal_depth: true,
        rgb_only: false,
        blend: false,
        cull: false,
        lit: false,
        scissor: false,
        flags: 0x20000,
        primitive: 3,
    };
    surface(mesh, bounds, y, z, color, mat);
}

fn surface(
    mesh: &mut Mesh,
    [x, end]: [f32; 2],
    y: f32,
    z: f32,
    color: [u8; 4],
    mat: skin::Material,
) {
    let light = tenchu_assets::kurenai::scenery::ModelLighting::default();
    let vertices = [[x, y], [end, y], [x, 224.], [end, 224.]].map(|[x, y]| skin::Vertex {
        position: glam::Vec3::new(x, y, z),
        color: color.map(|c| f32::from(c) / 255.),
        w: 1.,
        ..Default::default()
    });
    for strip in [[0, 1, 2], [2, 1, 3]] {
        mesh.triangle(
            0,
            &light,
            mat,
            strip.map(|i| vertices[i]),
            Default::default(),
        );
    }
}

#[test]
#[ignore = "requires a graphics adapter"]
fn kurenai_actor_depth_and_rigid_rgb() -> Result<()> {
    let mut gpu = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Gpu::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    let mut mesh = Mesh::default();
    let red = [255, 0, 0, 157];
    let blue = [0, 0, 255, 255];
    let green = [0, 255, 0, 255];
    let skin = skin::Material {
        texture: None,
        alpha_test: 192,
        equal_depth: true,
        rgb_only: true,
        blend: true,
        cull: false,
        lit: false,
        scissor: false,
        flags: 0,
        primitive: 0x25c,
    };
    let object = skin::Material {
        alpha_test: 2,
        equal_depth: false,
        blend: false,
        cull: true,
        flags: 1,
        primitive: 0x21c,
        ..skin
    };
    pane(&mut mesh, [0., 512.], 0., 0.5, red);
    // At equal Z only ZbuffNormal replaces the first surface.
    surface(&mut mesh, [0., 128.], 0., 0.5, blue, skin);
    surface(&mut mesh, [128., 256.], 0., 0.5, blue, object);
    // The reverse face stays suppressed even at a nearer depth.
    surface(&mut mesh, [256., 128.], 0., 0.9, green, object);
    // Alpha failure on a baked prop replaces RGB. A skin blends RGB.
    // Neither changes alpha or blocks the next triangle at Z=0.6.
    surface(&mut mesh, [256., 384.], 0., 0.8, [0, 0, 255, 0], object);
    surface(&mut mesh, [384., 512.], 0., 0.8, [0, 0, 255, 128], skin);
    pane(&mut mesh, [256., 512.], 112., 0.6, green);
    mesh.upload(&gpu);
    let target = gpu.capture_target([4, 2]);
    let mut view = gpu::SCREEN;
    view[..4].copy_from_slice(&[
        [1. / 256., 0., 0., 0.],
        [0., -1. / 112., 0., 0.],
        [0., 0., 1., 0.],
        [-1., 1., 0., 1.],
    ]);
    view[5][1] = 1.;
    gpu.draw(&target, &view, [0., 0., 4., 2.], true, |gpu, pass| {
        mesh.bind(pass);
        gpu.batch(pass, &mesh, 0..mesh.batches.len());
    });
    let pixels = crate::capture::read_pixels(&gpu.device, &gpu.queue, &target)?;
    let opaque_red = [255, 0, 0, 255];
    assert_eq!(
        &pixels[..16],
        [blue, opaque_red, blue, [127, 0, 128, 255]].as_flattened()
    );
    assert_eq!(
        &pixels[16..],
        [blue, opaque_red, green, green].as_flattened()
    );

    // The display forces opaque alpha. Sample the earlier destination
    // alpha through a green masked draw over the same red and blue row.
    mesh.rect([0., 0., 512., 224.], [0., 1., 0., 1.]);
    mesh.batches.last_mut().unwrap().mode = gpu::Mode::Masked;
    mesh.upload(&gpu);
    gpu.draw(&target, &view, [0., 0., 4., 2.], true, |gpu, pass| {
        mesh.bind(pass);
        gpu.batch(pass, &mesh, 0..mesh.batches.len());
    });
    let masked = crate::capture::read_pixels(&gpu.device, &gpu.queue, &target)?;
    assert_eq!(
        [masked[1], masked[5], masked[9], masked[13]],
        [255, 157, 157, 157]
    );

    // At x=5/8 Gouraud red is 159 while STQ still samples u=5/17.
    let texture = gpu.upload(&[tenchu_assets::pixels::Image {
        size: [4, 1],
        rgba: [[255, 255, 0, 255], [255, 255, 0, 255], [255; 4], [255; 4]]
            .as_flattened()
            .to_vec(),
    }]);
    mesh.clear();
    let light = tenchu_assets::kurenai::scenery::ModelLighting::default();
    let plane = [[0., 0.], [1., 0.], [0., 1.], [1., 1.]].map(|[x, y]| skin::Vertex {
        position: glam::Vec3::new(x * 512., y * 224., 0.5),
        color: [x, 0., 1., 1.],
        uv: [x, 0.5],
        w: 1. + x * 3.,
        ..Default::default()
    });
    for tri in [[0, 1, 2], [2, 1, 3]] {
        mesh.triangle(
            texture,
            &light,
            skin::Material {
                texture: Some(0),
                ..skin
            },
            tri.map(|i| plane[i]),
            Default::default(),
        );
    }
    mesh.upload(&gpu);
    gpu.draw(&target, &view, [0., 0., 4., 2.], true, |gpu, pass| {
        mesh.bind(pass);
        gpu.batch(pass, &mesh, 0..mesh.batches.len());
    });
    let pixels = crate::capture::read_pixels(&gpu.device, &gpu.queue, &target)?;
    assert_eq!(&pixels[8..16], [159, 0, 0, 255, 223, 0, 255, 255]);

    // The GS receives 64.5..448.5, not the continuous 64.54..448.54.
    // Its camera uses 400M depth but must still meet the host surface
    // between Z=.003 and .004. Exercise both the rigid and skin passes.
    let projection = Projection::player(
        tenchu_kurenai::player::View {
            target: glam::Vec3::Z,
            ..Default::default()
        },
        128.,
    );
    let camera = skin::ModelView::new(&projection, 400_000_000.);
    mesh.clear();
    pane(&mut mesh, [0., 512.], 0., 0.003, green);
    pane(&mut mesh, [200., 300.], 0., 0.004, blue);
    for (y, mat) in [(0., object), (112., skin)] {
        let plane = [[0., 0.], [384., 0.], [0., 112.], [384., 112.]].map(|[x, dy]| skin::Vertex {
            position: glam::Vec3::new(x + 64.54 - 256., (y + dy - 112.) / 0.625, 128.),
            color: [1., 0., 0., 1.],
            w: 1.,
            ..Default::default()
        });
        for tri in [[0, 1, 2], [2, 1, 3]] {
            mesh.model_triangle(
                &camera,
                0,
                &light,
                mat,
                tri.map(|i| plane[i]),
                Default::default(),
            );
        }
    }
    mesh.upload(&gpu);
    let target = gpu.capture_target([512, 2]);
    gpu.draw(&target, &view, [0., 0., 512., 2.], true, |gpu, pass| {
        mesh.bind(pass);
        gpu.batch(pass, &mesh, 0..mesh.batches.len());
    });
    let pixels = crate::capture::read_pixels(&gpu.device, &gpu.queue, &target)?;
    for (i, pixel) in pixels.chunks_exact(4).enumerate() {
        let expected = match i % 512 {
            200..300 => blue,
            64..448 => opaque_red,
            _ => green,
        };
        assert_eq!(pixel, expected, "column {}, row {}", i % 512, i / 512);
    }
    Ok(())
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
    test_camouflage(&mut gpu)?;
    gpu.set_samples(4);
    if gpu.samples() > 1 {
        test_camouflage(&mut gpu)?;
    }
    Ok(())
}

fn test_camouflage(gpu: &mut Gpu) -> Result<()> {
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
    mesh.upload(gpu);
    let range = start..end;
    gpu.layers(
        gpu::Frame {
            lists: Some(gpu::DrawLists {
                mist: None,
                blades: None,
                mesh: &mesh,
                actors: 0..mesh.batches.len(),
                camouflage: std::slice::from_ref(&range),
                sprites: 0..0,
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
