use super::*;
use crate::{
    Game, Pad, campaign,
    extra::{Prepared, source},
    fixtures,
};
use tenchu_assets::{
    game::GameAssets,
    script::{ActorCommand, Command, Language, Scripts},
    tenchu2::layout::Layout,
};

fn launch(map: Prepared) -> Result<()> {
    let name = map.name.clone();
    let start = map.start;
    let faces = map.surfaces.len();
    let actors = map.actors.len();
    let mut game = Game::open(
        disc("TENCHU_RFD_DISC")?,
        None,
        Box::new(fixtures::EndMovies),
    )?;
    game.advance_to_title()?;
    game.start_extra_stage(map, campaign::Hero::Rikimaru, 1)?;
    fixtures::wait_for_mission(
        &mut game,
        campaign::Mission {
            stage: 31,
            difficulty: 1,
            ..Default::default()
        },
    )?;
    assert_eq!(
        game.runtime.memory().read::<u16>(2_586_640 + 704)?,
        actors as u16,
        "{name}: roster was not allocated"
    );
    for _ in 0..60 {
        game.tick([Some(Pad::default()), None, None, None])
            .map_err(|e| format!("{name}: {e}"))?;
    }
    let p = game.state().players[0];
    eprintln!(
        "{name}: {faces} planes; start {start:?}; native position {:?}, health {}",
        p.position, p.health
    );
    if (p.position[1] - start[1]).abs() > 250. || p.health <= 0. {
        return Err(format!(
            "{name}: source start has not settled on its intended floor: {p:?}"
        ));
    }
    if !game
        .frame()
        .commands
        .iter()
        .any(|c| matches!(c, crate::Command::Draw(d) if d.layer == crate::EffectLayer::OpaqueStage))
    {
        return Err(format!("{name}: no native geometry submission"));
    }
    Ok(())
}

#[test]
#[ignore = "requires T1 and RFD discs; isolated floor/roster conversion, not complete missions"]
fn gaisen_floors_and_rosters_launch_in_native_rfd_for_every_layout() -> Result<()> {
    let game = GameAssets::open(disc("TENCHU_DISC")?)?;
    let mut failures = Vec::new();
    for stage in game.stages()? {
        let map = source::GaisenMap::load(&game, stage.id)?;
        // Test the authored scene's placement, since the boot position can be
        // outside the playable floor (notably Cross the Checkpoint).
        let scripts = Scripts::load(&game, stage.id, 0, Language::English)?;
        let mut start = stage.start;
        let mut facing = stage.facing;
        if let Some(event) = scripts.events.iter().find(|e| e.id == 0)
            && let Some((index, _)) = scripts.cutscenes.sequence(i16::from(event.sequence))
        {
            for command in &scripts.cutscenes.commands[index + 1..] {
                match command {
                    Command::Wait { until: 0 } | Command::Sequence { .. } => break,
                    Command::Actor {
                        id: 0,
                        action: ActorCommand::Activate { placement: Some(p) },
                    } => {
                        start = p.position.map(|v| i32::from(v) * 1000);
                        facing = i32::from(p.yaw);
                    }
                    _ => {}
                }
            }
        }
        let p = start.map(|v| v as f32 / 10.);
        let mut surfaces = source::gaisen_surfaces(&map.terrain, "")?;
        surfaces.extend(source::architecture_walls(&map.geometry(&game)?)?);
        eprintln!("T1 {} authored scene start {start:?}", stage.id);
        for variant in 1..=3 {
            let layout = tenchu_assets::stage::Layout::load(&game, &stage, variant)?;
            let population = source::gaisen_population(&layout)?;
            assert!(population.special.is_empty());
            assert_eq!(
                population.actors.len() + population.animals.len(),
                layout.enemies.len()
            );
            let result = launch(Prepared {
                name: format!(
                    "T1 {} {} layout {variant} floor/roster fixture",
                    stage.id, stage.name
                ),
                start: [
                    p[0],
                    p[1],
                    p[2],
                    facing as f32 * std::f32::consts::TAU / 4096.,
                ],
                surfaces: surfaces.clone(),
                animals: population.animals,
                texture_groups: Vec::new(),
                textures: Vec::new(),
                actors: population.actors,
            });
            if let Err(e) = result {
                failures.push(e);
            }
        }
    }
    if !failures.is_empty() {
        return Err(failures.join("\n"));
    }
    Ok(())
}

#[test]
#[ignore = "requires T2 and RFD discs; isolated floor/roster conversion, not complete missions"]
fn tenchu2_floors_and_rosters_launch_in_native_rfd_for_every_map_variant() -> Result<()> {
    let disc = disc("TENCHU2_DISC")?;
    let registry = tenchu_assets::tenchu2::registry::Registry::load(&disc)?;
    let mut failures = Vec::new();
    for layout in Layout::available(&disc)? {
        let map = source::tenchu2_gameplay(&disc, &layout)?;
        let p = layout.start.map(|v| v as f32 / 10.);
        let mut surfaces = source::tenchu2_surfaces(&map.collision, "");
        surfaces.extend(source::architecture_walls(&map.geometry(&disc)?)?);
        let population = source::tenchu2_population(&layout, &registry)?;
        assert_eq!(
            population.actors.len() + population.animals.len() + population.special.len(),
            layout.actors.len()
        );
        for special in &population.special {
            eprintln!(
                "T2 sequence {} special actor retained separately: {special:?}",
                layout.sequence
            );
        }
        let result = launch(Prepared {
            name: format!(
                "T2 sequence {} map {} floor fixture",
                layout.sequence, layout.map
            ),
            start: [
                p[0],
                p[1],
                p[2],
                f32::from(layout.facing) * std::f32::consts::TAU / 4096.,
            ],
            surfaces,
            animals: population.animals,
            texture_groups: Vec::new(),
            textures: Vec::new(),
            actors: population.actors,
        });
        if let Err(e) = result {
            failures.push(e);
        }
    }
    if !failures.is_empty() {
        return Err(failures.join("\n"));
    }
    Ok(())
}
