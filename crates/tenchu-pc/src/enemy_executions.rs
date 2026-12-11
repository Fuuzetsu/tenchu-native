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
    settings.decapitation = settings.decapitation.min(100);
    settings.range_percent = settings.range_percent.clamp(25, 500);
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
    if settings.chance > 0
        && settings.animations != tenchu_core::game::executions::Animations::Tenchu1
        && (0..2).any(|family| {
            let hero = settings.animations.hero(family).unwrap();
            game.mission.characters.iter().any(|c| {
                self::family(c.kind) == Some(family)
                    && !c.motions.iter().any(|m| {
                        m.action
                            == MOT_ATTACK_ENEMY_T2
                                + tenchu_core::game::moveset::stealth::enemy_offset(hero, 6)
                    })
            })
        })
    {
        install_tenchu2(game)?;
    }
    game.combat.executions.settings = settings;
    Ok(())
}

pub fn restore(
    game: &mut Game,
    assets: &GameAssets<DiscSource>,
    mut settings: Settings,
) -> Result<()> {
    if let Err(error) = configure(game, assets, settings) {
        if settings.animations == tenchu_core::game::executions::Animations::Tenchu1 {
            return Err(error);
        }
        eprintln!("Enemy executions: {error}; using T1 animations");
        settings.animations = tenchu_core::game::executions::Animations::Tenchu1;
        configure(game, assets, settings)?;
    }
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
fn install_tenchu2(game: &mut Game) -> Result<()> {
    let disc = crate::tenchu2::menu::known_discs().iter().rev()
        .find_map(|(_, path)| crate::source::open_disc(path).ok())
        .ok_or("Import a Tenchu 2 Japan or Europe disc in the Tenchu 2 menu to use its enemy execution animations")?;
    for (hero, source) in crate::visuals::appearance::library::load_execution_sources(&disc)? {
        tenchu_core::game::executions::install_imported(&mut game.mission, &source, hero)?;
    }
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn install_tenchu2(_game: &mut Game) -> Result<()> {
    Err("Import Tenchu 2 execution animations in the desktop or Android version first".into())
}

#[test]
#[ignore = "requires TENCHU_EXECUTION_REVIEW states from the core enemy_execution fixture and a GPU"]
fn enemy_execution_pair_captures() {
    use crate::{render_mesh, settings, visuals::models::Models};
    use glam::Vec3;
    let path = std::path::PathBuf::from(std::env::var_os("TENCHU_EXECUTION_REVIEW").unwrap());
    let mut files = std::fs::read_dir(&path)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|p| p.extension().is_some_and(|ext| ext == "json"))
        .collect::<Vec<_>>();
    files.sort();
    for file in files {
        let name = file.file_stem().unwrap().to_str().unwrap();
        let game: Game =
            serde_json::from_slice(&std::fs::read(path.join(format!("{name}.json"))).unwrap())
                .unwrap();
        let graphics = settings::Graphics::default();
        let models = Models::build(&game.mission, &Default::default(), &graphics).unwrap();
        let mut review = crate::capture::review::Review::new(&game.mission).unwrap();
        review.configure(graphics);
        let center =
            Vec3::from(game.player().position.map(|v| v as f32).to_array()) - Vec3::Y * 600.0;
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

#[cfg(test)]
mod tests;
