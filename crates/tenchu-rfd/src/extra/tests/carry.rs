use super::*;
use crate::{
    Game, Pad,
    campaign::Hero,
    extra::{catalog, source, tenchu2},
    fixtures::EndMovies,
    tests::Source,
};
use tenchu_assets::tenchu2::{campaign::Kind, layout::Layout, registry::Registry};

const INPUT: [Option<Pad>; 4] = [
    Some(Pad {
        buttons: 0,
        left: [0; 2],
        right: [0; 2],
    }),
    None,
    None,
    None,
];
const STATS: u32 = 21_241_856 + 6720;

fn area(
    game: &mut Game<Source>,
    disc: &Disc<Source>,
    catalog: &catalog::Tenchu2,
    sequence: usize,
    hero: Hero,
) -> Result<()> {
    let layout = Layout::load(disc, sequence)?;
    let structure = source::tenchu2_gameplay(disc, &layout)?;
    let cast = source::tenchu2_population(&layout, &Registry::load(disc)?)?;
    let [x, y, z] = layout.start.map(|v| v as f32 / 10.);
    let mut map = floor();
    map.start = [
        x,
        y,
        z,
        f32::from(layout.facing) * std::f32::consts::TAU / 4096.,
    ];
    map.surfaces = source::tenchu2_surfaces(&structure.collision, "");
    map.actors = cast.actors;
    map.animals = cast.animals;
    game.start_extra_tenchu2_mission(map, &catalog.campaign, sequence, hero, 1)?;
    for _ in 0..2400 {
        game.tick(INPUT)?;
        if game.state().mode == 3
            && game.state().phase == 5
            && game.state().players[0].maximum > 0.
            && game
                .host
                .extra_route
                .as_ref()
                .is_some_and(|r| !r.restore_pending)
        {
            return Ok(());
        }
    }
    Err("T2 native area did not become ready".into())
}

#[test]
#[ignore = "requires T2/RFD discs; native health, item wheel, weapon and statistics across area cleanup"]
fn tenchu2_area_transition_keeps_native_player_state() -> Result<()> {
    use tenchu_assets::tenchu2::campaign::Objective;
    let disc2 = disc("TENCHU2_DISC")?;
    let catalog = catalog::Tenchu2::load(&disc2)?;
    let mut game = Game::open(disc("TENCHU_RFD_DISC")?, None, Box::new(EndMovies))?;
    game.advance_to_title()?;
    game.start_extra_tenchu2_route(tenchu2::Route::new(&catalog, 0, 0, Some(1))?)?;
    area(&mut game, &disc2, &catalog, 1, Hero::Rikimaru)?;
    let Objective::Reach { region, .. } = game
        .host
        .extra
        .as_ref()
        .unwrap()
        .mission
        .as_ref()
        .unwrap()
        .mission
        .objective
    else {
        panic!("Training exit must be a region");
    };
    let mut counts = [0; 60];
    counts[0] = 255;
    counts[3] = 4;
    counts[5] = 9;
    {
        let mut ram = game.runtime.memory();
        let actor = ram.read::<u32>(game.host.layout.players)?;
        crate::items::edit_bag(&mut ram, actor, &counts)?;
        // Isolated loadout fixture: carry an already equipped sword through
        // teardown; the next area must restore its native model and motion bank.
        ram.write(actor + crate::items::BAG + 16, &10032i32.to_le_bytes())?;
        ram.write(actor + 72, &43.5f32.to_le_bytes())?;
        ram.write(STATS + 8, &3u16.to_le_bytes())?;
        crate::actors::position::place(
            &mut ram,
            actor,
            region.center.map(|v| f32::from(v) * 100.),
        )?;
    }
    for _ in 0..2400 {
        game.tick(INPUT)?;
        assert!(!game.take_save_change());
        if game.extra_tenchu2_request().is_some() {
            break;
        }
    }
    // Scene timelines have separate coverage. Select their skip edges here
    // while retaining the native mission route and its carried player state.
    let next = loop {
        let Some(tenchu2::Destination::Sequence(id, row)) = game.extra_tenchu2_request() else {
            panic!("Route lost its next area");
        };
        if matches!(row.kind, Kind::Gameplay(_)) {
            break id;
        }
        let route = game.host.extra_route.as_mut().unwrap();
        route.advance(true)?;
        assert!(route.cleanup());
    };
    assert_ne!(next, 1);
    area(&mut game, &disc2, &catalog, next, Hero::Rikimaru)?;
    let player = game.state().players[0];
    assert_eq!(player.health, 43.5);
    assert_eq!((player.items[3], player.items[5]), (4, 9));
    let ram = game.runtime.memory();
    let actor = ram.read::<u32>(game.host.layout.players)?;
    assert_eq!(ram.read::<u16>(STATS + 8)?, 3);
    assert_eq!(ram.read::<i32>(actor + crate::items::BAG + 16)?, 10032);
    assert_eq!(ram.read::<u16>(ram.read::<u32>(actor + 876)? + 164)?, 17);
    assert_eq!(ram.read::<f32>(21_241_856 + 1472)?, player.health);
    assert_eq!(ram.read::<f32>(21_241_856 + 1536)?, player.health);
    assert!(!ram.read::<[u32; 2]>(actor + 1172)?.contains(&0));
    Ok(())
}

#[test]
#[ignore = "requires T2/RFD discs; native playable Tatsumaru, not a Rikimaru skin"]
fn tenchu2_tatsumaru_route_loads_the_native_playable_fighter() -> Result<()> {
    let disc2 = disc("TENCHU2_DISC")?;
    let catalog = catalog::Tenchu2::load(&disc2)?;
    let entry = catalog.missions.iter().find(|m| m.hero == 2).unwrap();
    let sequence = *entry
        .sequences
        .iter()
        .find(|&&id| matches!(catalog.campaign.sequences[id].kind, Kind::Gameplay(_)))
        .unwrap();
    let mut game = Game::open(disc("TENCHU_RFD_DISC")?, None, Box::new(EndMovies))?;
    game.advance_to_title()?;
    game.start_extra_tenchu2_route(tenchu2::Route::new(
        &catalog,
        2,
        entry.slot,
        Some(sequence),
    )?)?;
    area(&mut game, &disc2, &catalog, sequence, Hero::Rikimaru)?;
    for _ in 0..60 {
        game.tick(INPUT)?;
    }
    let ram = game.runtime.memory();
    let actor = ram.read::<u32>(game.host.layout.players)?;
    let kind = ram.read::<u32>(actor + 816)?;
    assert_eq!(ram.read::<u8>(kind)?, 86);
    assert!(!ram.read::<[u32; 2]>(actor + 1172)?.contains(&0));
    assert!(game.state().players[0].health > 0.);
    Ok(())
}
