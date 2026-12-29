use super::*;
use glam::Vec3;
use tenchu_kurenai::world::ActorEdit;

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_actor_edits() {
    let mut w = load(12);
    let id = w.player.actor.id;
    let step = |w: &mut World| {
        w.tick(&Default::default(), Default::default(), &mut || 4)
            .unwrap();
    };
    assert!(
        w.edit_actor(id, ActorEdit::Move(w.player.actor.position))
            .is_err()
    );
    for _ in 0..15 {
        step(&mut w);
    }
    assert!(w.edit_actor(id, ActorEdit::Defeat).is_err());
    assert!(
        w.edit_actor(id, ActorEdit::Move(Vec3::splat(300000.)))
            .is_err()
    );
    let from = w.player.actor.stage_position;
    let destination = w.floor_below(from + Vec3::X * 40.).unwrap();
    assert!((destination.y - from.y).abs() < 10.);
    w.edit_actor(id, ActorEdit::Move(destination)).unwrap();
    assert_eq!(w.player.model.position, destination);
    assert_eq!(
        w.mission.combat.object(Some(id)).unwrap().stage_position,
        destination
    );
    let e = (0..w.roster.slot_count())
        .filter_map(|i| w.roster.get(i))
        .find(|e| !e.state.sleep && e.unit.actor.life >= 1.)
        .unwrap();
    let id = e.unit.actor.id;
    let location = e.unit.actor.stage_position + Vec3::Z * 20.;
    let path = e.state.patrol.command;
    w.edit_actor(id, ActorEdit::Move(location)).unwrap();
    let moved = w.roster.get(id - 0x100).unwrap();
    assert_eq!(moved.unit.actor.stage_position, location);
    assert_eq!(moved.state.patrol.command, path);
    let before = w.mission.enemies.dead;
    w.edit_actor(id, ActorEdit::Defeat).unwrap();
    assert!(w.edit_actor(id, ActorEdit::Defeat).is_err());
    for _ in 0..6 {
        step(&mut w);
    }
    assert_eq!(w.mission.enemies.dead, before + 1);
    assert!(w.edit_actor(usize::MAX, ActorEdit::Remove).is_err());
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_teleports_across_prefetch_strips() {
    // Each destination is behind a dynamic-load strip on a different map.
    for (ep, position, bank, block) in [
        (0, [6850., -500., -4350.], 3, 5),
        (5, [7950., 0., -3250.], 0, 6),
        (9, [4950., -500., -1450.], 0, 4),
        (13, [6050., -500., -6450.], 0, 5),
    ] {
        let mut w = load(ep);
        for _ in 0..15 {
            w.tick(&Default::default(), Default::default(), &mut || 4)
                .unwrap();
        }
        assert_ne!(w.streaming.resident.block(bank), Some(block), "{ep}");
        let start = w.player.actor.position;
        let edit = ActorEdit::Move(Vec3::from(position));
        w.edit_actor(w.player.actor.id, edit).unwrap();
        assert_eq!(w.player.actor.position.to_array(), position);
        assert_ne!(w.player.actor.position, start);
        for _ in 0..3 {
            w.streaming
                .tick(&w.stage, &w.data, &mut w.player, &mut w.mission, false)
                .unwrap();
            assert!(w.streaming.event >= 100, "{ep}");
            assert_eq!(w.streaming.resident.block(bank), Some(block), "{ep}");
            assert!(!w.streaming.load_pause && !w.mission.game.paused, "{ep}");
        }
    }
}
