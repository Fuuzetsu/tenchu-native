use super::*;
use tenchu_kurenai::{
    items::Rack,
    world::{Phase, World},
};

fn load(episode: u8) -> World {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    World::load(
        &assets,
        Hero::for_episode(episode).unwrap(),
        0,
        Mission::new(episode.into(), 1),
        0,
        &Rack::from_save([-1; 100]),
    )
    .unwrap()
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_world_startup() {
    let mut w = load(0);
    let mut draws = 0;
    let step = |w: &mut World, draws: &mut usize| {
        w.tick(
            &Default::default(),
            Default::default(),
            Default::default(),
            &mut || {
                *draws += 1;
                7
            },
        )
        .unwrap();
    };
    step(&mut w, &mut draws);
    assert_eq!(w.phase(), Phase::Enemies);
    assert_eq!((draws, w.mission.game.fade.remaining), (0, 59));
    assert_eq!(w.mission.combat.poses.len(), 1);
    assert_eq!(w.mission.enemies.alive, 0);
    step(&mut w, &mut draws);
    assert_eq!(w.phase(), Phase::Objects);
    assert_eq!((draws, w.mission.enemies.alive), (14, 14));
    assert!(w.mission.combat.targets.is_empty());
    assert!(w.roster.semimaru.is_none());
    assert_eq!(w.mission.items.phase, 0);
    step(&mut w, &mut draws);
    assert_eq!(w.phase(), Phase::Running);
    assert!(w.roster.semimaru.is_some());
    assert_eq!(w.mission.combat.targets[0].id, 0x10d);
    assert_eq!(w.mission.combat.poses.len(), 15);
    assert_eq!(w.mission.items.items.len(), 1);
    assert_eq!(w.mission.score.enemies, 13);

    let frame = w.player.model.frame;
    w.mission.game.paused = true;
    for _ in 0..16 {
        step(&mut w, &mut draws);
    }
    assert_eq!(draws, 14);
    assert_eq!(w.player.model.frame, frame);
    assert_eq!(
        (
            w.mission.total_count,
            w.mission.items.phase,
            w.mission.game.fade.remaining
        ),
        (19, 1, 57)
    );
    w.mission.game.paused = false;
    step(&mut w, &mut draws);
    assert_eq!(w.mission.combat.poses.len(), 5);
    assert_eq!(
        (
            w.mission.total_count,
            w.mission.items.phase,
            w.mission.game.fade.remaining
        ),
        (20, 2, 56)
    );
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_world_combat() {
    let mut w = load(12);
    let mut alert = None;
    let mut damage = None;
    for tick in 1..=540 {
        w.tick(
            &Default::default(),
            Default::default(),
            Default::default(),
            &mut || 7,
        )
        .unwrap();
        if w.mission.master.precaution == 17 {
            alert.get_or_insert(tick);
        }
        if w.player.actor.life < 100. {
            damage.get_or_insert(tick);
        }
    }
    assert!(alert.unwrap() < damage.unwrap());
    assert_eq!(w.player.actor.life, w.mission.player_life.current);
    assert!((w.player.actor.life - 73.932976).abs() < 0.001);
    assert_eq!(w.mission.items.items.len(), 3);
    assert!(w.mission.game.fade.finished());
}
