use super::*;
use crate::{
    settings::BloodStyle,
    visuals::surfaces::{Stamp, Surfaces},
};
use glam::Vec3;
use std::sync::Arc;

#[test]
#[ignore = "requires TENCHU2_DISC and GPU; mixed blood matches the source red in direct, composite and cached rendering"]
fn mixed_blood_palette_matches_source_and_preserves_original() {
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let session = crate::tenchu2::native::Session::load(&disc, 119, 1).unwrap();
    let sprites = &session.assets.sprites;
    let (mut renderer, target) = fixture(&sprites.vram);
    let view = target.create_view(&Default::default());
    renderer.original_blood =
        crate::settings::blood_palette::source(&sprites.vram, sprites.effects[1]);
    let opacity = 1.0 - 0.08_f32.powi(4);
    let expected_color = renderer
        .original_blood
        .map(|v| ((v * opacity + 0.5 * (1.0 - opacity)) * 255.0).round() as u8);
    assert!(expected_color[0] > 60);
    let camera = Mat4::orthographic_rh(-2000.0, 2000.0, -2000.0, 2000.0, 1.0, 15000.0)
        * Mat4::look_at_rh(Vec3::new(0.0, -5000.0, 0.0), Vec3::ZERO, Vec3::Z);
    let quad = |left, right, y, image: Option<tenchu_assets::texture::Image>| {
        let mut vertices = render_effects::quad(
            [
                [left, y, -1000.0],
                [right, y, -1000.0],
                [left, y, 1000.0],
                [right, y, 1000.0],
            ],
            [[if image.is_some() { 1.0 } else { 0.5 }; 3]; 4],
            image,
            0,
        );
        for v in &mut vertices {
            v.flags = (v.flags & render_mesh::TEXTURED)
                | render_mesh::DOUBLE_SIDED
                | render_mesh::SCENERY;
            if image.is_some() {
                v.flags |= render_mesh::STAIN | render_mesh::UNLIT;
            }
            v.normal = [0.0, -1.0, 0.0];
        }
        vertices
    };
    let floor = quad(-2000.0, 2000.0, 0.0, None);
    let ground = renderer.upload(&floor);
    let original = renderer.upload(&quad(-1900.0, -100.0, -1.0, Some(sprites.effects[1])));
    let projected = Surfaces::new(&floor).project_decal(&Stamp {
        center: Vec3::new(900.0, 0.0, 0.0),
        normal: Vec3::NEG_Y,
        radius: 800.0,
        depth: 500.0,
        seed: 1,
        shape: None,
    });
    let pages: Vec<_> = (0..4)
        .map(|_| Arc::new(projected.vertices.clone()))
        .collect();
    let mut options = crate::settings::Graphics {
        fog: false,
        samples: 1,
        blood: crate::settings::Blood {
            hit: BloodStyle::Original,
            ..crate::settings::Blood::modern()
        },
        ..Default::default()
    };
    let capture = |renderer: &mut Renderer| {
        renderer
            .draw_lit(
                &view,
                camera,
                SceneMeshes::new(&[&ground, &original], &[]),
                None,
                &[],
                &[],
            )
            .unwrap();
        read_pixels(renderer, &target)
    };
    for post in [false, true] {
        options.post.enabled = post;
        options.lighting.enabled = post;
        options.lighting.shadows = false;
        let mut matched = None;
        let mut previous = None;
        for (cached, composite) in [(false, false), (false, true), (true, false)] {
            if !post && (cached || composite) {
                continue;
            }
            options.rendering.cached_blood = cached;
            renderer.force_blood_composite = Some(composite);
            renderer.set_projected_decals(
                pages
                    .iter()
                    .map(|page| (page, projected.sources.as_slice())),
            );
            for palette in [2, 0, 1, 3] {
                options.blood.palette = palette;
                options.blood.color = [0, 40, 220];
                renderer.configure(&options);
                let pixels = capture(&mut renderer);
                assert_eq!(pixels, capture(&mut renderer));
                if composite {
                    assert!(renderer.composite.as_ref().unwrap().targets.is_some());
                }
                if cached {
                    assert!(renderer.blood_cache.as_ref().unwrap().useful(camera));
                }
                if !cached && !composite {
                    if palette == 2 {
                        previous = Some(pixels.clone());
                    }
                    if palette == 0 {
                        matched = Some(pixels.clone());
                    }
                }
                if palette == 0 || palette == 1 {
                    let expected = matched.as_ref().unwrap();
                    assert!(
                        pixels
                            .iter()
                            .zip(expected)
                            .all(|(&a, &b)| a.abs_diff(b) <= 6)
                    );
                    let red_pixels = pixels
                        .chunks_exact(4)
                        .filter(|p| {
                            p[..3]
                                .iter()
                                .zip(expected_color)
                                .all(|(&a, b)| a.abs_diff(b) <= 2)
                        })
                        .count();
                    if !post {
                        assert!(red_pixels > 30, "missing source-red pool: {red_pixels}");
                    }
                }
                let baseline = previous.as_ref().unwrap();
                let changed = pixels
                    .chunks_exact(4)
                    .zip(baseline.chunks_exact(4))
                    .filter(|(a, b)| a != b)
                    .count();
                if palette == 0 || palette == 3 {
                    assert!(changed > 80);
                }
            }
        }
    }
    renderer.set_projected_decals(std::iter::empty());
    options.blood.palette = 0;
    renderer.configure(&options);
    let original_only = capture(&mut renderer);
    options.blood.palette = 3;
    renderer.configure(&options);
    assert_eq!(
        original_only,
        capture(&mut renderer),
        "original source artwork changed"
    );
    renderer.set_projected_decals(
        pages
            .iter()
            .map(|page| (page, projected.sources.as_slice())),
    );
    options.blood.hit = BloodStyle::Modern;
    options.blood.palette = 0;
    renderer.configure(&options);
    let modern = capture(&mut renderer);
    options.blood.palette = 2;
    renderer.configure(&options);
    assert_eq!(
        modern,
        capture(&mut renderer),
        "modern-only defaults changed"
    );
}
