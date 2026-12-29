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
