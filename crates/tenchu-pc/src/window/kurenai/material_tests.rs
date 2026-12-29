use super::*;
use glam::Vec3;
use tenchu_assets::{
    kurenai::scenery::{AlphaTest, Batch, Vertex},
    pixels::Image,
};

fn quad(z: f32, top: f32, color: [u8; 3]) -> Batch {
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
