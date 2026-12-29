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

fn at_gate(w: &mut World) {
    place_hero(
        w,
        0,
        Vec3::new(5750., -1400., -11250.),
        -std::f32::consts::FRAC_PI_4,
    );
    step(w, &Port::default());
    assert_eq!(w.streaming.event, 90);
    assert_eq!(w.mission.game.stage_read_status, 1);
    assert_eq!(w.mission.game.flags & 9, 0);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_route_grab() {
    let mut w = load(0, false);
    for _ in 0..12 {
        step(&mut w, &Port::default());
    }
    let (slot, _, _) = super::active_guard(&w);
    grab(&mut w, 1, slot);
    at_gate(&mut w);
    for _ in 0..220 {
        step(&mut w, &Port::default());
        if w.mission.game.stage_read_status == 4 {
            break;
        }
    }
    assert_eq!(w.mission.game.stage_read_status, 4);
    let hero = &w.partner.as_ref().unwrap().player.actor;
    assert_eq!(hero.action, 1);
    assert!(hero.offset_partner.is_none());
    assert!(
        w.roster
            .get(slot)
            .unwrap()
            .unit
            .actor
            .offset_partner
            .is_none()
    );
    for _ in 0..40 {
        step(&mut w, &Port::default());
    }
    assert_eq!(w.streaming.event, 91);
    assert_eq!(w.mission.game.stage_read_status, 1);
    let hero = &w.partner.as_ref().unwrap().player.actor;
    assert!(hero.position.distance(w.player.actor.position) < 120.);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_route_defeat() {
    use tenchu_kurenai::game::Screen;
    for medicine in [false, true] {
        let mut w = load(0, false);
        for _ in 0..12 {
            step(&mut w, &Port::default());
        }
        let c = &mut w.partner.as_mut().unwrap().player.actor;
        if medicine {
            assert!(c.inventory.add(10036, 1));
        }
        c.life = 0.;
        c.change_action(0x20);
        at_gate(&mut w);
        let mut revival = false;
        for _ in 0..550 {
            step(&mut w, &Port::default());
            revival |= w.partner.as_ref().unwrap().player.actor.action == 0x65;
            if w.mission.game.screen == Screen::GameOver || w.streaming.event == 91 {
                break;
            }
        }
        let c = &w.partner.as_ref().unwrap().player.actor;
        assert_eq!(revival, medicine);
        assert_eq!(c.inventory.count(10036), 0);
        if medicine {
            assert_eq!(w.streaming.event, 91);
            assert_eq!(c.life, c.maximum_life);
        } else {
            assert_eq!(w.mission.game.screen, Screen::GameOver);
            assert_eq!(c.life, 0.);
        }
    }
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
