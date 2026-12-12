use super::*;
use std::sync::Arc;

#[test]
#[ignore = "requires a GPU; PS2 scenery must retain continuous texture opacity rather than PS1 blend classes"]
fn wrath_scenery_keeps_soft_texture_alpha() {
    let (mut renderer, target) = fixture(&Vram::default());
    for alpha in [0, 3, 32, 64, 100, 128, 190, 222, 255] {
        let material = renderer.bind_material(&crate::visuals::models::Material {
            id: "soft-scenery".into(),
            region: None,
            image: Arc::new(crate::visuals::pixels::Image {
                size: [4, 4],
                rgba: [255, 0, 0, alpha].repeat(16),
            }),
            animation: None,
        });
        let mut vertices = render_effects::quad(
            [
                [-0.8, -0.8, 0.5],
                [0.8, -0.8, 0.5],
                [-0.8, 0.8, 0.5],
                [0.8, 0.8, 0.5],
            ],
            [[1.0; 3]; 4],
            None,
            5,
        );
        for vertex in &mut vertices {
            vertex.flags = render_mesh::TEXTURED
                | render_mesh::TRANSLUCENT
                | render_mesh::ALPHA
                | render_mesh::TEXTURE_ALPHA
                | render_mesh::DOUBLE_SIDED
                | render_mesh::UNLIT;
            vertex.uv = [0.0; 2];
            vertex.material = material;
        }
        assert_eq!(vertices[0].blend(), 5);
        let effects = renderer.upload_effects(render_effects::Geometry {
            vertices,
            batches: vec![render_effects::Batch {
                blend: 5,
                range: 0..6,
            }],
        });
        for filtering in [0, 2] {
            let mut graphics = crate::settings::Graphics::default();
            graphics.set_filtering(filtering);
            renderer.configure(&graphics);
            renderer
                .draw(
                    &target.create_view(&Default::default()),
                    Mat4::IDENTITY,
                    &[],
                    Some(&effects),
                )
                .unwrap();
            let pixel = read_pixel(&renderer, &target);
            assert!(
                pixel[0].abs_diff(alpha) <= 1,
                "alpha {alpha}, filtering {filtering}: {pixel:?}"
            );
            assert_eq!(&pixel[1..3], &[0, 0]);
        }
    }
}
