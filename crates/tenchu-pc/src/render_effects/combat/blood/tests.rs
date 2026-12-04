use crate::{render_effects, render_mesh, settings::BloodStyle};
use tenchu_core::{
    effects::{Environment, View},
    math::{Matrix, Position},
    terrain::Cursor,
};

fn geometry(
    game: &tenchu_core::game::Game,
    view: Matrix,
    style: BloodStyle,
) -> render_effects::Geometry {
    let style = render_effects::Style {
        blood: crate::settings::Blood {
            hit: style,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut surfaces = Vec::new();
    render_effects::world::sprites(&mut surfaces, game, view, style, None, None);
    super::super::draw(&mut surfaces, game, view, style, None);
    render_effects::surface_geometry(surfaces)
}

#[test]
#[ignore = "requires TENCHU_DISC; source impact lifetime, all blood styles, optional matched GPU captures"]
fn modern_hit_blood_keeps_the_authored_impact_texture() {
    let disc = std::env::var_os("TENCHU_DISC").unwrap();
    let assets =
        tenchu_assets::game::GameAssets::open(crate::source::open_disc(disc.as_ref()).unwrap())
            .unwrap();
    let mut game = crate::session::Options::default().load(&assets).unwrap();
    game.effects = Default::default();
    let owner = game.player().position;
    let position = owner.wrapping_sub(Position::new(0, 800, 0));
    let view = Matrix {
        translation: Position::new(-position.x, -position.y, 4000 - position.z),
        ..Default::default()
    };
    let mut cursor = Cursor::new(&game.mission.terrain);
    game.effects.impact(position, 24576, 2, &mut game.random);
    let output = std::env::var_os("TENCHU_IMPACT_REVIEW").map(std::path::PathBuf::from);
    let mut review = output.as_ref().map(|path| {
        std::fs::create_dir_all(path).unwrap();
        crate::capture::review::Review::new(&game.mission).unwrap()
    });
    let mut differences = 0;
    for tick in 0..18 {
        game.effects.begin_tick();
        game.effects
            .step(
                &mut game.random,
                View {
                    position: position.wrapping_sub(Position::new(0, 0, 4000)),
                    matrix: view,
                },
                &mut game.scene,
                &mut Environment {
                    terrain: &game.mission.terrain,
                    cursor: &mut cursor,
                    clock: tick,
                    owner_position: owner,
                    reference: position,
                },
            )
            .unwrap();
        let before = postcard::to_allocvec(&game).unwrap();
        let original_hd = geometry(&game, view, BloodStyle::OriginalHd);
        for style in BloodStyle::ALL {
            let geometry = geometry(&game, view, style);
            if style == BloodStyle::Modern {
                differences += usize::from(
                    bytemuck::cast_slice::<_, u8>(&geometry.vertices)
                        != bytemuck::cast_slice::<_, u8>(&original_hd.vertices),
                );
            }
            if style == BloodStyle::Off || tick >= 16 {
                assert!(geometry.vertices.is_empty(), "{style:?} at {tick}");
            }
            if let (Some(review), Some(output)) = (&mut review, &output)
                && matches!(tick, 0 | 5 | 10)
            {
                let mut graphics = crate::settings::Graphics::default();
                graphics.blood.hit = style;
                review.configure(graphics);
                let backdrop = review.backdrop(0.2);
                let effects = review.renderer.upload_effects(geometry);
                review
                    .capture(
                        crate::renderer::game_camera(view, 1280.0 / 720.0),
                        &[&backdrop],
                        Some(&effects),
                        false,
                        &output.join(format!("impact-{tick:02}-{style:?}.png")),
                    )
                    .unwrap();
            }
        }
        assert_eq!(postcard::to_allocvec(&game).unwrap(), before);
    }
    assert_eq!(differences, 0, "Modern omitted the source impact texture");
    // Ordinary spray remains Modern after retaining the separate emission-site sprite.
    game.effects.bleed(position, [15, -30, 40], 10, [128, 0, 0]);
    let spray = geometry(&game, view, BloodStyle::Modern);
    assert!(!spray.vertices.is_empty());
    assert!(
        spray
            .vertices
            .iter()
            .all(|v| v.flags & render_mesh::SOFT != 0)
    );
}
