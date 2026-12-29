use super::{Control, Pad, Port, Vec3, World, load, place_hero, step};
use tenchu_kurenai::{input::CIRCLE, math::wrap};

fn grab(w: &mut World, owner: usize, slot: usize) {
    let boss = &w.roster.get(slot).unwrap().unit;
    let yaw = wrap(boss.model.angles.y + std::f32::consts::PI);
    let (x, z) = yaw.sin_cos();
    let start = boss.actor.position + Vec3::new(x, 0., z) * 64.;
    place_hero(w, owner, start, yaw);
    w.mission.master.precaution = 17;
    w.mission.pending_precaution = 17;
    let cameras = [&w.camera, &w.partner.as_ref().unwrap().camera];
    let (x, y) = (cameras[owner].view().yaw - yaw).sin_cos();
    let mut ports = [Port::default(), Port::default()];
    let pad = Pad {
        buttons: CIRCLE,
        left: [(127. + 127. * x) as u8, (127. + 127. * y) as u8],
        ..Pad::default()
    };
    for input in [pad, Pad::default()] {
        ports[owner].update(input);
        w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)
            .unwrap();
    }
    let boss = &w.roster.get(slot).unwrap().unit.actor;
    let heroes = [&w.player.actor, &w.partner.as_ref().unwrap().player.actor];
    assert_eq!(heroes[owner].action, 0x42);
    assert_eq!(heroes[owner].offset_partner, Some(boss.id));
    assert_eq!(boss.offset_partner, Some(heroes[owner].id));
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_three_bosses_grab() {
    for owner in 0..2 {
        let mut w = load(12, true);
        for _ in 0..12 {
            step(&mut w, &Port::default());
        }
        assert_eq!(w.mission.game.episode_step, 3);
        grab(&mut w, owner, 0);
        for _ in 0..2 {
            step(&mut w, &Port::default());
        }
        // The other two enemies finish dying while boss 31 is held.
        for slot in [1, 2] {
            let e = w.roster.get_mut(slot).unwrap();
            e.unit.actor.life = 0.;
            e.unit.actor.action_flags |= 0x20;
            e.state.sleep = true;
        }
        for _ in 0..20 {
            step(&mut w, &Port::default());
        }
        let boss = w.roster.get(0).unwrap();
        assert!(boss.unit.actor.offset_partner.is_some());
        assert!(!boss.state.sleep);
        assert_eq!(w.mission.game.episode_step, 3);
        for _ in 0..200 {
            step(&mut w, &Port::default());
            if w.mission.game.episode_step == 100 {
                break;
            }
        }
        let boss = w.roster.get(0).unwrap();
        assert!(boss.unit.actor.offset_partner.is_none());
        assert!(boss.state.sleep);
        assert_eq!(w.mission.game.episode_step, 100);
        assert!(w.mission.game.slots[1..4].iter().all(|s| !s.active));
    }
}
