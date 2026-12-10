use crate::source::DiscSource;
use tenchu_assets::{Result, game::GameAssets};
use tenchu_core::{
    game::{
        Game,
        executions::{Settings, family},
    },
    ids::*,
};

pub fn configure(
    game: &mut Game,
    assets: &GameAssets<DiscSource>,
    mut settings: Settings,
) -> Result<()> {
    settings.chance = settings.chance.min(100);
    if settings.chance > 0 {
        for hero in 0..=1 {
            if !game.mission.characters.iter().any(|c| {
                family(c.kind) == Some(hero)
                    && !c
                        .motions
                        .iter()
                        .any(|m| m.action == MOT_ATTACK_STEALTH_BACK + hero * 3 && m.clip >= 0)
            }) {
                continue;
            }
            let source = tenchu_assets::stage::MissionAssets::load(assets, 0, hero, 1)?;
            tenchu_core::game::executions::install(&mut game.mission, &source, hero)?;
        }
    }
    game.combat.executions.settings = settings;
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_EXECUTION_REVIEW states from the core enemy_execution fixture and a GPU"]
fn enemy_execution_pair_captures() {
    use crate::{render_mesh, settings, visuals::models::Models};
    use glam::Vec3;
    let path = std::path::PathBuf::from(std::env::var_os("TENCHU_EXECUTION_REVIEW").unwrap());
    for hero in 0..=1 {
        for family in 0..=1 {
            for variant in 0..3 {
                let name = format!("pair-{hero}-{family}-{variant}");
                let game: Game = serde_json::from_slice(
                    &std::fs::read(path.join(format!("{name}.json"))).unwrap(),
                )
                .unwrap();
                let graphics = settings::Graphics::default();
                let models = Models::build(&game.mission, &Default::default(), &graphics).unwrap();
                let mut review = crate::capture::review::Review::new(&game.mission).unwrap();
                review.configure(graphics);
                let center = Vec3::from(game.player().position.map(|v| v as f32).to_array())
                    - Vec3::Y * 600.0;
                let eye = center + Vec3::new(2200.0, -1100.0, 1500.0);
                let delta = center - eye;
                let camera = crate::debug::camera::Camera {
                    position: eye,
                    yaw: delta.x.atan2(delta.z),
                    pitch: (-delta.y).atan2(delta.x.hypot(delta.z)),
                    fov: 50.0,
                };
                let actors = review.renderer.upload(&render_mesh::characters_presented(
                    &game,
                    Some(&models),
                    true,
                    None,
                ));
                review
                    .capture(
                        camera.matrix(1280.0 / 720.0),
                        &[&actors],
                        None,
                        false,
                        &path.join(format!("{name}.png")),
                    )
                    .unwrap();
            }
        }
    }
}
