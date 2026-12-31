use super::*;
use glam::Vec3;
use tenchu_assets::{
    kurenai::scenery::{AlphaTest, Batch, Vertex},
    pixels::Image,
};

pub(super) fn quad(z: f32, top: f32, color: [u8; 3]) -> Batch {
    let color = color.map(|c| f32::from(c) / 255.);
    Batch {
        texture: None,
        translucent: false,
        test: AlphaTest::Greater(0),
        vertices: [[-1., top], [1., top], [-1., -1.], [1., -1.]]
            .map(|[x, y]| Vertex {
                position: [x, y, z],
                uv: [(3. + 4. * x) / 6., 0.5],
                color: [color[0], color[1], color[2], 1.],
            })
            .into(),
        indices: vec![0, 1, 2, 2, 1, 3],
    }
}

#[test]
#[ignore = "requires a graphics adapter"]
fn kurenai_vertex_shades_and_texture_perspective() -> Result<()> {
    use glam::{Mat4, Vec4};
    let mut gpu = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Gpu::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    let texture = gpu.upload(&[Image {
        size: [2, 1],
        rgba: vec![255, 255, 255, 255, 0, 255, 255, 255],
    }]);
    let mut quad = quad(1., 1., [0, 255, 255]);
    quad.texture = Some(0);
    for v in &mut quad.vertices {
        let right = v.position[0] > 0.;
        if right {
            v.position = v.position.map(|p| p * 4.);
            v.color[0] = 240. / 255.;
        }
        v.uv[0] = if right { 1. } else { 0. };
    }
    let mut mesh = Mesh::default();
    mesh.scenery_batch(texture, &quad, 0x44, Vec3::ZERO, true);
    mesh.upload(&gpu);
    let mut view = gpu::SCREEN;
    let lens = Mat4::from_cols(Vec4::X, Vec4::Y, Vec4::W, Vec4::Z * 0.5);
    view[..4].copy_from_slice(&lens.to_cols_array_2d());
    view[5][1] = 1.;
    let target = gpu.capture_target([81, 8]);
    gpu.draw(&target, &view, [0., 0., 81., 8.], true, |gpu, pass| {
        mesh.bind(pass);
        gpu.batch(pass, &mesh, 0..1);
    });
    let bytes = crate::capture::read_pixels(&gpu.device, &gpu.queue, &target)?;
    // The far edge has four times the clip W. Halfway across the
    // screen the red shade is 120, but the texture U is only 0.2.
    for row in bytes.chunks_exact(81 * 4) {
        assert_eq!(&row[40 * 4..][..3], [120, 255, 255]);
        assert_eq!(&row[77 * 4..][..3], [0, 255, 255]);
    }
    Ok(())
}

#[test]
#[ignore = "requires a graphics adapter"]
fn kurenai_background_alpha_write_masks_and_clamp() -> Result<()> {
    use AlphaTest::*;
    let mut gpu = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Gpu::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    let texture = gpu.upload(&[Image {
        size: [6, 1],
        rgba: [0, 128, 130, 192, 194, 255]
            .into_iter()
            .flat_map(|a| [152, 64, 48, a])
            .collect(),
    }]);
    let target = gpu.capture_target([8, 2]);
    let mut view = gpu::SCREEN;
    view[..4].copy_from_slice(&glam::Mat4::IDENTITY.to_cols_array_2d());
    view[5][1] = 1.;
    let mut draw = |test, blend: Option<u8>, clamp| -> Result<Vec<[u8; 3]>> {
        let mut mesh = Mesh::default();
        mesh.scenery_batch(0, &quad(0.1, 1., [32; 3]), 0x44, Vec3::ZERO, true);
        let mut face = quad(0.7, 1., [255; 3]);
        face.texture = Some(0);
        face.translucent = blend.is_some();
        face.test = test;
        mesh.scenery_batch(texture, &face, blend.unwrap_or(0x44), Vec3::ZERO, clamp);
        // Later, more distant geometry can cover every pixel that failed
        // alpha, including those with a color-only write.
        mesh.scenery_batch(0, &quad(0.3, 0., [0, 255, 0]), 0x44, Vec3::ZERO, true);
        mesh.upload(&gpu);
        gpu.draw(&target, &view, [0., 0., 8., 2.], true, |gpu, pass| {
            mesh.bind(pass);
            gpu.batch(pass, &mesh, 0..mesh.batches.len());
        });
        Ok(
            crate::capture::read_pixels(&gpu.device, &gpu.queue, &target)?
                .chunks_exact(4)
                .map(|c| [c[0], c[1], c[2]])
                .collect(),
        )
    };
    let red = [152, 64, 48];
    let green = [0, 255, 0];
    let opaque = draw(Greater(64), None, true)?;
    assert_eq!(opaque[..3], [[32; 3]; 3]);
    assert_eq!(opaque[3..8], [red; 5]);
    assert_eq!(opaque[8..11], [green; 3]);
    assert_eq!(opaque[11..], [red; 5]);
    let repeat = draw(Greater(64), None, false)?;
    assert_eq!(repeat[0], red);
    assert_eq!(repeat[7], [32; 3]);
    let fringe = draw(RgbOnly(96), None, true)?;
    assert_eq!(fringe[..8], [red; 8]);
    assert_eq!(fringe[8..13], [green; 5]);
    assert_eq!(fringe[13..], [red; 3]);
    for (alpha, full) in [
        (0x44, red),
        (0x48, [184, 96, 80]),
        (0x49, [64; 3]),
        (0x42, [0; 3]),
    ] {
        let mixed = draw(FramebufferOnly, Some(alpha), true)?;
        assert_eq!(mixed[0], [32; 3]);
        assert_eq!(mixed[6], full);
        assert_eq!(mixed[8..], [green; 8]);
    }
    Ok(())
}

#[test]
#[ignore = "requires a graphics adapter"]
fn kurenai_water_uses_both_masks_and_preserves_depth() -> Result<()> {
    let mut gpu = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Gpu::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    test_water(&mut gpu)?;
    water_edges(&mut gpu)?;
    gpu.set_samples(4);
    if gpu.samples() > 1 {
        test_water(&mut gpu)?;
        water_edges(&mut gpu)?;
    }
    Ok(())
}

fn water_edges(gpu: &mut Gpu) -> Result<()> {
    use tenchu_kurenai::scenery::WaterRow;
    let target = gpu.capture_target([512, 224]);
    let mut view = gpu::SCREEN;
    view[..4].copy_from_slice(&glam::Mat4::IDENTITY.to_cols_array_2d());
    view[5][1] = 1.;
    let mut mesh = Mesh::default();
    // These strips cross two different regions of the reduced image.
    // No line reference or initial sprite sample hits the single wet
    // column at x=101. The wider band has both dry and wet texels.
    for (left, right) in [(101., 102.), (140., 300.)] {
        for (lower, upper, rgb) in [(0., 1., [220, 45, 90]), (-1., 0., [10, 92, 205])] {
            let mut band = quad(0.7, upper, rgb);
            for v in &mut band.vertices {
                let x = if v.position[0] < 0. { left } else { right };
                v.position[0] = x / 256. - 1.;
                v.position[1] = v.position[1].max(lower);
            }
            mesh.scenery_batch(0, &band, 0x44, Vec3::ZERO, true);
        }
    }
    let rows = vec![
        WaterRow {
            uv: [[0., 168.], [512., 168.]]
        };
        112
    ];
    let surface = gpu::Surface {
        batches: 0..4,
        lines: mesh.water_rows(&rows, gpu::Water::STAGE),
    };
    mesh.upload(gpu);
    gpu.layers(
        gpu::Frame {
            lists: None,
            water: Some(gpu::Water {
                mesh: &mesh,
                rows: &mesh,
                surfaces: &[surface],
                size: gpu::Water::STAGE,
            }),
            materials: None,
            effect: Default::default(),
            view: &view,
            target: &target,
            rect: [0., 0., 512., 224.],
            clear: true,
        },
        None,
        |_, _| {},
        |_, _, _, _| {},
        |_, _| {},
    );
    let pixels = crate::capture::read_pixels(&gpu.device, &gpu.queue, &target)?;
    let at = |x: usize| &pixels[(56 * 512 + x) * 4..][..4];
    assert_eq!(at(101), [220, 45, 90, 255]);
    // x=143 partially samples the first valid reduced texel. It passes
    // DATE but does not pass the final GEQUAL 128 source alpha test.
    assert_eq!(at(143), [220, 45, 90, 255]);
    assert_eq!(at(160), [10, 92, 205, 255]);
    Ok(())
}

fn test_water(gpu: &mut Gpu) -> Result<()> {
    use tenchu_kurenai::particles::render;
    let target = gpu.capture_target([192, 112]);
    let texture = gpu.upload(&[Image {
        size: [6, 1],
        rgba: [0, 255, 255, 255, 255, 255]
            .into_iter()
            .flat_map(|a| [255, 255, 255, a])
            .collect(),
    }]);
    let mut view = gpu::SCREEN;
    view[..4].copy_from_slice(&glam::Mat4::IDENTITY.to_cols_array_2d());
    view[5][1] = 1.;
    let mut mesh = Mesh::default();
    let mut near = quad(0.9, 0., [0, 255, 0]);
    for v in &mut near.vertices {
        v.position[0] = v.position[0].max(0.5);
    }
    mesh.scenery_batch(0, &near, 0x44, Vec3::ZERO, true);
    let mut top = quad(0.7, 1., [255, 0, 0]);
    let mut bottom = quad(0.7, 0., [0, 0, 255]);
    for v in &mut top.vertices {
        v.position[1] = v.position[1].max(0.);
    }
    top.texture = Some(0);
    bottom.texture = Some(0);
    mesh.scenery_batch(texture, &top, 0x44, Vec3::ZERO, true);
    mesh.scenery_batch(texture, &bottom, 0x44, Vec3::ZERO, true);
    mesh.scenery_batch(0, &quad(0.6, 1., [72, 81, 36]), 0x44, Vec3::ZERO, true);

    let rows: Vec<_> = (0..112)
        .map(|i| {
            let y = if i < 56 { 168. } else { 56. };
            tenchu_kurenai::scenery::WaterRow {
                uv: [[0., y], [512., y]],
            }
        })
        .collect();
    let surface = gpu::Surface {
        batches: 1..3,
        lines: mesh.water_rows(&rows, gpu::Water::STAGE),
    };
    // Read the bottom wet row from a particle covering the dry hole.
    // At the point of the read the red upper pixels have been displaced
    // downwards and the tan geometry behind the hole has been drawn.
    let sprite = mesh.screen_boundary();
    let vertices = [[0., 48.], [64., 48.], [0., 176.], [64., 176.]].map(|[x, y]| render::Vertex {
        position: glam::Vec4::new(1792. + x, 1936. + y, 218500000., 1.),
        uv: [240., 180.],
        color: [128; 4],
    });
    mesh.effect(
        Page {
            size: gpu::Capture::Framebuffer.size(),
            ..Page::SOLID
        },
        render::Blend::Alpha,
        render::Primitive::Quad(vertices),
    );
    mesh.upload(gpu);
    gpu.draw(&target, &view, [0., 0., 64., 112.], true, |gpu, pass| {
        mesh.bind(pass);
        gpu.batch(pass, &mesh, 3..4);
    });
    gpu.layers(
        gpu::Frame {
            lists: Some(gpu::DrawLists {
                mist: None,
                blades: None,
                mesh: &mesh,
                actors: 0..0,
                camouflage: &[],
                sprites: sprite..sprite + 1,
                captures: &[(sprite, gpu::Capture::Framebuffer)],
            }),
            water: Some(gpu::Water {
                mesh: &mesh,
                rows: &mesh,
                surfaces: &[surface],
                size: gpu::Water::STAGE,
            }),
            materials: None,
            effect: Default::default(),
            view: &view,
            target: &target,
            rect: [64., 0., 128., 112.],
            clear: false,
        },
        None,
        |gpu, pass| {
            mesh.bind(pass);
            gpu.batch(pass, &mesh, 0..1);
        },
        |gpu, pass, _, part| {
            if part == 1 {
                mesh.bind(pass);
                gpu.batch(pass, &mesh, 3..4);
            }
        },
        |_, _| {},
    );
    let pixels = crate::capture::read_pixels(&gpu.device, &gpu.queue, &target)?;
    let at = |x: usize, y: usize| {
        let offset = (x + y * 192) * 4;
        &pixels[offset..offset + 3]
    };
    if let Some(path) = std::env::var_os("TENCHU_MODEL_REVIEW") {
        crate::capture::read_image(
            &gpu.device,
            &gpu.queue,
            &target,
            &Path::new(&path).join("kurenai-water-feedback.png"),
        )?;
    }
    // Untouched partner, alpha-rejected hole, two displaced source rows.
    assert_eq!(at(32, 25), [72, 81, 36]);
    assert_eq!(at(72, 12), [72, 81, 36]);
    assert_eq!(at(124, 25), [0, 0, 255]);
    assert_eq!(at(124, 90), [255, 0, 0]);
    // The near green object is dry. The top-right jitter sample hits it
    // and fails AREF=128, leaving the unperturbed red sample intact.
    assert_eq!(at(180, 90), [0, 255, 0]);
    assert_eq!(at(180, 25), [255, 0, 0]);
    // PSMCT24 reads supply TEXA=112, leaving one eighth of the tan behind.
    let sampled = at(72, 56);
    assert!(
        sampled
            .iter()
            .zip([232, 10, 5])
            .all(|(c, n)| c.abs_diff(n) <= 1),
        "{sampled:?}"
    );
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_water_and_monzen() -> Result<()> {
    use tenchu_kurenai::{mission::GameMode, player::View, results::Results};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut graphics = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Graphics::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    let target = graphics.gpu.capture_target([320, 240]);
    let pixels = |graphics: &Graphics| {
        crate::capture::read_pixels(&graphics.gpu.device, &graphics.gpu.queue, &target)
    };
    let changed = |a: &[u8], b: &[u8]| {
        a.chunks_exact(4)
            .zip(b.chunks_exact(4))
            .filter(|(a, b)| a[..3] != b[..3])
            .count()
    };
    let review = |graphics: &Graphics, tag: &str| -> Result<()> {
        if let Some(path) = std::env::var_os("TENCHU_MODEL_REVIEW") {
            crate::capture::read_image(
                &graphics.gpu.device,
                &graphics.gpu.queue,
                &target,
                &Path::new(&path).join(format!("kurenai-water-{tag}.png")),
            )?;
        }
        Ok(())
    };
    let mut save = Save::default();
    let mut wet = Vec::new();
    for episode in [0, 22] {
        let loadout = save.loadout(Hero::Ayame);
        let mut world = loadout.load_world(&assets, 0, Mission::new(episode, 1), &save)?;
        world.story = None;
        world.mission.mode = GameMode::Preview;
        world.mission.game.hidden = false;
        world.mission.game.cutscene_status = 0;
        world.mission.game.fade.alpha = 0.;
        let scene = assets.scenery(&world.stage)?;
        for chunk in &scene.chunks {
            if chunk.flags & 0x8000_0000 == 0 {
                continue;
            }
            assert!(chunk.late());
            assert_eq!(chunk.batches.len(), 1);
            let face = &chunk.batches[0];
            wet.push((episode, chunk.file, chunk.model, face.indices.len() / 3));
            // Look down onto the largest triangle of each mapped wet
            // surface. Use an isolated slot with the preview mask.
            let [a, b, c] = face
                .indices
                .chunks_exact(3)
                .map(|tri| {
                    std::array::from_fn(|i| Vec3::from(face.vertices[tri[i] as usize].position))
                })
                .max_by_key(|&[a, b, c]| (b - a).cross(c - a).length_squared().to_bits())
                .unwrap();
            let aim = (a + b + c) / 3.;
            let radius = (a - b).length().max(200.);
            graphics.options.camera = Some(View {
                eye: aim + Vec3::new(0., -0.65, -0.25) * radius,
                target: aim,
                ..Default::default()
            });
            graphics.options.focal = 360.;
            let entry = scene
                .layout
                .entries(chunk.file)
                .iter()
                .find(|m| m.model == chunk.model)
                .unwrap();
            let stream = &mut world.streaming;
            stream.resident = Default::default();
            stream.resident.install(entry);
            stream.animations.install(entry);
            let mut random = world.mission.random;
            stream
                .animations
                .tick(&stream.layout, &stream.resident, u32::MAX, false, |n| {
                    random.integer(n, 7)
                });
            assert_eq!(stream.animations.water(chunk.model).len(), 112);
            let rng = world.mission.random;
            graphics.draw(&assets, &world, &target)?;
            let with = pixels(&graphics)?;
            review(&graphics, &format!("{episode}-{}-on", chunk.file))?;
            graphics.draw(&assets, &world, &target)?;
            assert_eq!(changed(&with, &pixels(&graphics)?), 0);
            graphics.options.water.enabled = true;
            graphics.options.water.reflections = 100;
            graphics.draw(&assets, &world, &target)?;
            let modern = pixels(&graphics)?;
            let count = changed(&with, &modern);
            assert!(count > 100, "{wet:?} -> {count} shaded water pixels");
            review(&graphics, &format!("{episode}-{}-waves", chunk.file))?;
            graphics.options.water.reflective = true;
            graphics.draw(&assets, &world, &target)?;
            let reflective = pixels(&graphics)?;
            assert!(changed(&modern, &reflective) > 100);
            review(&graphics, &format!("{episode}-{}-reflective", chunk.file))?;
            graphics.options.water.ripples = 0;
            graphics.draw(&assets, &world, &target)?;
            assert!(changed(&reflective, &pixels(&graphics)?) > 100);
            graphics.options.water.reflections = 0;
            graphics.draw(&assets, &world, &target)?;
            let still = pixels(&graphics)?;
            graphics.options.water = Default::default();
            graphics.draw(&assets, &world, &target)?;
            assert!(with == pixels(&graphics)?);
            assert_eq!(rng, world.mission.random);
            let stream = &mut world.streaming;
            stream.animations.tick(
                &stream.layout,
                &stream.resident,
                0,
                true,
                |_| unreachable!(),
            );
            graphics.draw(&assets, &world, &target)?;
            let without = pixels(&graphics)?;
            review(&graphics, &format!("{episode}-{}-off", chunk.file))?;
            // With highlights off, Modern water retains the full-size model.
            // Only the final framebuffer copy should differ from Original.
            assert!(still == without);
            let count = changed(&with, &without);
            assert!(count > 100, "{wet:?} -> {count} changed pixels");
        }
    }
    assert_eq!(
        wet,
        [
            (0, 0, 8, 133),
            (0, 3, 9, 105),
            (0, 5, 11, 84),
            (0, 7, 9, 243),
            (22, 0, 8, 292)
        ]
    );
    let loadout = save.loadout(Hero::Ayame);
    let mut world = loadout.load_world(&assets, 0, Mission::new(0, 2), &save)?;
    world.mission.mode = GameMode::AllMissions;
    world.mission.game.next_episode = Some(1);
    world.mission.score.secret = -450;
    world.mission.score.scrolls[2] = 1;
    let mut result = Results::new(&mut world, 0, loadout, &mut save)?;
    assert_eq!(result.score.rank(), 0);
    let art = assets.menu_art(result.screen(0))?;
    let tables = assets.save_tables()?;
    for _ in 0..800 {
        result.tick(&mut save, &tables, &art, &Default::default(), &mut || 7)?;
        if result.panel.awaiting_input() {
            break;
        }
    }
    let preview = result.preview().unwrap();
    assert_eq!(preview.water.len(), 224);
    let rng = result.random;
    let render = |graphics: &mut Graphics, water: bool| -> Result<_> {
        let mut preview = result.preview().unwrap();
        if !water {
            preview.water = &[];
        }
        graphics.menu(
            &art,
            &result.draw(&art),
            &result.fade,
            Some(preview),
            &target,
        )?;
        pixels(graphics)
    };
    let still = render(&mut graphics, false)?;
    review(&graphics, "monzen-off")?;
    let warped = render(&mut graphics, true)?;
    review(&graphics, "monzen-on")?;
    let count = changed(&still, &warped);
    assert!(count > 100, "{count} changed Monzen pixels");
    assert_eq!(changed(&warped, &render(&mut graphics, true)?), 0);
    graphics.options.water.enabled = true;
    assert!(warped == render(&mut graphics, true)?);
    assert_eq!(result.random, rng);
    let old = preview.water.to_vec();
    // Isolate the display-list clients of the random stream. The
    // background's first row precedes the character attachment update.
    result.panel.effects.clear();
    let mut calls = 0;
    result.tick(&mut save, &tables, &art, &Default::default(), &mut || {
        calls += 1;
        7
    })?;
    let next = result.preview().unwrap().water;
    assert_ne!(next, old);
    let mut expected = rng;
    // Four weapon highlights, two Y samples at row zero, then two low edge repairs.
    for _ in 0..8 {
        expected.draw(7);
    }
    let u = [
        expected.integer(7 << 4, 7),
        0x1ff8 - expected.integer(7 << 4, 7),
    ];
    assert_eq!(next[0].uv, u.map(|x| [x as f32 / 16., 1.]));
    let repairs = next
        .iter()
        .flat_map(|r| r.uv)
        .filter(|uv| uv[1] == 1.)
        .count();
    assert_eq!(calls, 4 + 4 * 224 + repairs + 1);
    Ok(())
}

#[test]
#[ignore = "requires a graphics adapter"]
fn kurenai_delta_blends_use_the_full_alpha_byte() -> Result<()> {
    use glam::Vec4;
    use tenchu_kurenai::particles::render::{Blend, Primitive, Vertex};

    let mut gpu = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Gpu::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    let texture = gpu.upload(&[
        Image {
            size: [1; 2],
            rgba: vec![48, 63, 224, 255],
        },
        Image {
            size: [1; 2],
            rgba: vec![9, 13, 17, 128],
        },
    ]);
    let mut mesh = Mesh::default();
    mesh.rect(
        [0., 0., 512., 224.],
        [31. / 255., 32. / 255., 33. / 255., 1.],
    );
    for (i, (image, blend, color)) in [
        (0, Blend::Alpha, [120, 66, 255, 128]),
        (0, Blend::Add, [59, 64, 240, 255]),
        (texture, Blend::Add, [128, 128, 255, 255]),
        (texture + 1, Blend::Subtract, [128, 128, 128, 255]),
        (0, Blend::Subtract, [9, 13, 17, 228]),
        (texture, Blend::Add, [255, 255, 255, 64]),
        (texture + 1, Blend::Add, [128, 128, 128, 255]),
    ]
    .into_iter()
    .enumerate()
    {
        let x = i as f32 * 64.;
        let corners = [[x, 0.], [x + 64., 0.], [x, 224.], [x + 64., 224.]].map(|[x, y]| Vertex {
            position: Vec4::new(1792. + x, 1936. + y, 115000000., 1.),
            uv: [0.; 2],
            color,
        });
        mesh.effect(
            Page {
                image,
                ..Page::SOLID
            },
            blend,
            Primitive::Quad(corners),
        );
    }
    let image = gpu.capture_target([32, 8]);
    mesh.upload(&gpu);
    gpu.draw(
        &image,
        &gpu::SCREEN,
        [0., 0., 32., 8.],
        true,
        |gpu, pass| {
            mesh.bind(pass);
            gpu.batch(pass, &mesh, 0..mesh.batches.len());
        },
    );
    let rgba = crate::capture::read_pixels(&gpu.device, &gpu.queue, &image)?;
    let pixel = |i: usize| &rgba[16 * i + 8..16 * i + 12];
    assert_eq!(pixel(0), [120, 66, 255, 255]);
    assert_eq!(pixel(1), [148, 159, 255, 255]);
    assert_eq!(pixel(2), [126, 157, 255, 255]);
    // Alpha 64 modulated by 255 truncates to 127. The negative
    // product then rounds down, including when it is between -1 and 0.
    assert_eq!(pixel(3), [22, 19, 16, 255]);
    assert_eq!(pixel(4), [14, 8, 2, 255]);
    // Clamp the modulated source blue to 255 before halving it.
    assert_eq!(pixel(5), [78, 94, 160, 255]);
    assert_eq!(pixel(6), [39, 44, 49, 255]);
    assert_eq!(pixel(7), [31, 32, 33, 255]);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC and a graphics adapter"]
fn kurenai_disc_particle_alpha_above_unity() -> Result<()> {
    use glam::Vec4;
    use tenchu_kurenai::particles::render::{Blend, Primitive, Vertex};

    fn expected(dst: [u8; 3], src: [u8; 4]) -> [u8; 3] {
        std::array::from_fn(|i| {
            let d = i32::from(dst[i]);
            let amount = (i32::from(src[i]) - d) * i32::from(src[3]);
            (d + (amount >> 7)).clamp(0, 255) as u8
        })
    }

    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let recipes = assets.effects()?;
    let recipe = &recipes[255];
    assert_eq!((recipe.blend, recipe.primitive), (1, 2));
    let image = assets
        .scene_textures(0)?
        .into_iter()
        .find(|t| t.page == u16::from(recipe.environment))
        .unwrap()
        .image;
    let [u, v] = recipe.texture.uv.map(usize::from);
    let [w, h] = recipe.texture.extent.map(usize::from);
    let (x, y, texel) = (v..v + h)
        .flat_map(|y| (u..u + w).map(move |x| (x, y)))
        .map(|(x, y)| {
            let i = (x + y * image.size[0] as usize) * 4;
            (x, y, <[u8; 4]>::try_from(&image.rgba[i..i + 4]).unwrap())
        })
        .max_by_key(|p| p.2[3])
        .unwrap();
    let color = recipe.colors[0];
    let source = std::array::from_fn(|i| {
        let value = if i == 3 {
            texel[3].div_ceil(2)
        } else {
            texel[i]
        };
        ((u16::from(value) * u16::from(color[i])) >> 7).min(255) as u8
    });
    assert_eq!(source[3], 191);
    let mut gpu = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Gpu::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    let size = image.size;
    let page = Page {
        image: gpu.upload(&[image]),
        size,
        ..Page::SOLID
    };
    let mut mesh = Mesh::default();
    let bg = [2, 248, 100];
    mesh.rect(
        [0., 0., 512., 224.],
        [2. / 255., 248. / 255., 100. / 255., 1.],
    );
    let mut sprite = |left: f32, page, color, uv| {
        let quad = [
            [left, 0.],
            [left + 100., 0.],
            [left, 224.],
            [left + 100., 224.],
        ]
        .map(|[x, y]| Vertex {
            position: Vec4::new(x + 1792., y + 1936., 115000000., 1.),
            color,
            uv,
        });
        mesh.effect(page, Blend::Alpha, Primitive::Quad(quad));
    };
    let saturated = [200, 30, 200, 192];
    let mid = [48, 160, 84, 208];
    let low = [100, 110, 120, 64];
    let next = [140, 112, 144, 180];
    sprite(0., Page::SOLID, saturated, [0.; 2]);
    sprite(100., Page::SOLID, mid, [0.; 2]);
    // Overlap in one image batch with alpha on both sides of 128.
    for color in [mid, low, next] {
        sprite(200., Page::SOLID, color, [0.; 2]);
    }
    sprite(300., page, color, [x as f32 + 0.5, y as f32 + 0.5]);
    mesh.effect(
        Page::SOLID,
        Blend::Alpha,
        Primitive::Line([400., 500.].map(|x| Vertex {
            position: Vec4::new(x + 1792., 2048.5, 115000000., 1.),
            color: mid,
            uv: [0.; 2],
        })),
    );
    mesh.upload(&gpu);
    let target = gpu.capture_target([512, 224]);
    for samples in [1, 4] {
        gpu.set_samples(samples);
        if samples > 1 && gpu.samples() == 1 {
            break;
        }
        gpu.draw(
            &target,
            &gpu::SCREEN,
            [0., 0., 512., 224.],
            true,
            |gpu, pass| {
                mesh.bind(pass);
                gpu.batch(pass, &mesh, 0..mesh.batches.len());
            },
        );
        let pixels = crate::capture::read_pixels(&gpu.device, &gpu.queue, &target)?;
        let pixel = |x: usize| &pixels[(112 * 512 + x) * 4..][..4];
        assert_eq!(&pixel(50)[..2], &[255, 0]);
        for (x, target) in [
            (50, expected(bg, saturated)),
            (150, expected(bg, mid)),
            (250, expected(expected(expected(bg, mid), low), next)),
            (350, expected(bg, source)),
            (450, expected(bg, mid)),
        ] {
            let p = pixel(x);
            assert_eq!(p[3], 255);
            for (i, want) in target.iter().enumerate() {
                assert!(
                    p[i].abs_diff(*want) <= 2,
                    "samples={samples} x={x}, {p:?} vs {target:?}"
                );
            }
        }
    }
    Ok(())
}
