use super::*;
use tenchu_kurenai::{input::Port, mission::ActorResponse};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_hit_tracks_root_turn() {
    use tenchu_kurenai::{math::wrap, player::Effect};

    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut stage = assets.stage(0).unwrap();
    stage.start.yaw = 0.;
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    let (mut p, mut m, mut roster) = attacking_guard(&assets, &stage, &mut data, 15, 0x34, -100.);
    m.enemy_control = 1;
    for field in 0..=43 {
        m.combat.contacts(0);
        m.hit_events.clear();
        p.tick(
            &data,
            &stage,
            &Port::default(),
            Default::default(),
            &mut m,
            &mut || 0,
        )
        .unwrap();
        if field < 43 {
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
        }
    }
    let guard = &roster.get(1).unwrap().unit;
    assert_eq!(guard.actor.motion, 94);
    assert_eq!(p.actor.damage.owner, Some(guard.actor.id));
    let root = guard.model.rotation.y;
    assert!((root - guard.actor.rotation.y).abs() > 0.05);
    let direction = p
        .effects
        .iter()
        .find_map(|effect| match effect {
            Effect::Hit { direction, .. } => *direction,
            _ => None,
        })
        .unwrap();
    assert_eq!(direction.y, wrap(std::f32::consts::PI + root));
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_throw_tracks_root_turn() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut stage = assets.stage(0).unwrap();
    stage.start.yaw = 0.;
    let mut data = Resources::load(&assets, Hero::Rin).unwrap();
    let (mut p, mut m, mut roster) = attacking_guard(&assets, &stage, &mut data, 15, 1, -120.);
    m.enemy_control = 1;
    p.actor.change_action(0x3e);
    for _ in 0..25 {
        p.tick(
            &data,
            &stage,
            &Port::default(),
            Default::default(),
            &mut m,
            &mut || 0,
        )
        .unwrap();
    }
    let root = p.model.rotation.y;
    assert_eq!(p.actor.motion, 115);
    assert!((root - p.actor.rotation.y).abs() > 0.25);

    // Isolate the alignment callback with Rin's turning pose still live.
    // Step one tells the guard that its receiver is ready.
    let guard = &mut roster.get_mut(1).unwrap().unit;
    let source = guard.actor.id;
    let target = p.actor.id;
    let response = |other| ActorResponse::Grapple {
        source,
        target,
        other,
        special: false,
    };
    m.apply_response(
        &mut guard.actor,
        &mut guard.model,
        response(p.actor.definition),
    );
    m.apply_response(&mut p.actor, &mut p.model, response(guard.actor.definition));
    p.actor.step = 1;
    p.actor.update_contact(&mut m.combat, true);
    guard.actor.update_contact(&mut m.combat, false);
    roster
        .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
        .unwrap();
    let c = &roster.get(1).unwrap().unit.actor;
    assert_eq!((c.motion, c.offset_partner), (186, Some(target)));
    assert_eq!(c.rotation.y, root);
}
