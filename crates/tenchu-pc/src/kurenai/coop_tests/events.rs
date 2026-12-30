use super::{Control, Pad, Port, Vec3, World, load, place_hero, step};
use tenchu_kurenai::{input::CIRCLE, math::wrap};

pub(super) fn grab(w: &mut World, owner: usize, slot: usize) {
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
fn kurenai_disc_coop_semimaru_retirement() {
    use super::{Hero, active_guard, layout_hero};
    use tenchu_kurenai::{input::TRIANGLE, world::ActorEdit};

    for (owner, lead) in [(0, Hero::Ayame), (1, Hero::Rin)] {
        let mut w = layout_hero(0, false, 0, lead);
        for _ in 0..12 {
            step(&mut w, &Port::default());
        }
        let (template, _, _) = active_guard(&w);
        let hero = if owner == 0 {
            &mut w.player
        } else {
            &mut w.partner.as_mut().unwrap().player
        };
        assert!(hero.actor.inventory.add(0x274b, 1));
        let point = hero.actor.position + Vec3::X * 250.;
        let id = w.spawn_actor(template, point, 0, &mut || 7).unwrap();
        let mut ports = [Port::default(), Port::default()];
        for t in 0..=117 {
            ports[owner].update(Pad {
                buttons: if t == 0 { TRIANGLE } else { 0 },
                ..Pad::default()
            });
            w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)
                .unwrap();
            let dog = &w.roster.semimaru.as_ref().unwrap().unit.actor;
            match t {
                105 => {
                    assert_eq!(dog.target, Some(id));
                    assert_eq!(dog.behavior_state, 17);
                    w.edit_actor(id, ActorEdit::Remove).unwrap();
                }
                108 => {
                    assert!(w.roster.get(id - 0x100).is_none());
                    if owner == 1 {
                        // Reusing the same actor ID cannot transfer the lock.
                        assert_eq!(w.spawn_actor(template, point, 0, &mut || 7).unwrap(), id);
                    }
                }
                109..=116 => {
                    assert_eq!(dog.target, Some(owner));
                    assert_eq!(dog.flags & 0x80000000, 0);
                }
                117 => {
                    // The regularly scheduled search finds the patrol guard.
                    assert_eq!(dog.target, Some(0x101));
                    assert_ne!(dog.flags & 0x80000000, 0);
                }
                _ => (),
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_battle_event_grab() {
    for episode in [0, 15] {
        for owner in 0..2 {
            let mut w = load(episode, false);
            for _ in 0..12 {
                step(&mut w, &Port::default());
            }
            let slot = w.mission.game.targets[0].unwrap();
            w.mission.game.cutscene_status = 4;
            w.mission.game.flags &= !9;
            w.mission.game.hidden = false;
            w.mission.enemy_control &= !1;
            w.mission.game.judgment = 2;
            let center = w.roster.get(slot).unwrap().unit.actor.position;
            place_hero(&mut w, 0, center - Vec3::X * 440., 0.);
            place_hero(&mut w, 1, center - Vec3::Z * 200., 0.);
            for _ in 0..6 {
                step(&mut w, &Port::default());
            }
            // This event must wait for a completed throw, so exclude an
            // early reversal or escape regardless of earlier AI draws.
            for data in [&mut w.data, &mut w.partner.as_mut().unwrap().data] {
                data.rates.level[1].offset_reversal = 0.;
                data.rates.level[1].offset_escape = 0.;
            }
            grab(&mut w, owner, slot);
            if episode == 0 {
                // The first throw hit will lower the boss below 30 HP.
                w.roster.get_mut(slot).unwrap().unit.actor.life = 35.;
            } else {
                w.mission.game.mode_timer.tenths = 1;
                w.mission.game.mode_timer.frames = 5;
            }
            for _ in 0..80 {
                step(&mut w, &Port::default());
            }
            let g = &w.mission.game;
            if episode == 0 {
                assert!(w.roster.get(slot).unwrap().unit.actor.life < 30.);
                assert_eq!(g.episode_step, 3);
            } else {
                assert_eq!(g.mode_timer.tenths, 0);
                assert_eq!(g.episode_step, 50);
            }
            assert_eq!(g.stage_events, 0);
            assert_eq!(g.flags & 9, 0);
            for _ in 0..120 {
                step(&mut w, &Port::default());
                if w.mission.game.stage_events != 0 {
                    break;
                }
            }
            let heroes = [&w.player.actor, &w.partner.as_ref().unwrap().player.actor];
            assert_eq!(heroes[owner].action, 1);
            let g = &w.mission.game;
            assert_eq!(g.stage_events, 1);
            assert_eq!(g.episode_step, if episode == 0 { 4 } else { 100 });
            assert_eq!(g.flags & 9, if episode == 0 { 0 } else { 9 });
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

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_paused_three_bosses_warp() {
    use tenchu_kurenai::{input::START, pause::Pause, world::ActorEdit};

    for disconnected in [false, true] {
        let mut w = load(12, true);
        for _ in 0..12 {
            step(&mut w, &Port::default());
        }
        let far = w.player.actor.position + Vec3::X * 330.;
        w.edit_actor(1, ActorEdit::Move(far)).unwrap();
        for slot in 0..3 {
            let id = w.roster.get(slot).unwrap().unit.actor.id;
            w.edit_actor(id, ActorEdit::Defeat).unwrap();
        }
        // Pause between completion of the three death motions and the
        // priority 150 callback's next check of their shared flags.
        for _ in 0..240 {
            step(&mut w, &Port::default());
            if (0..3).all(|slot| w.roster.get(slot).unwrap().unit.actor.action_flags & 0x20 != 0) {
                break;
            }
        }
        assert_eq!(w.mission.game.episode_step, 3);
        if disconnected {
            // Rejoining is still required when P1 already occupies the warp point.
            let start = w.stage.start;
            place_hero(&mut w, 0, start.position.into(), start.yaw);
        }
        let mut pause = Pause::default();
        let mut port = Port::default();
        let mut frame = |w: &mut World, buttons, connected| {
            port.update(Pad {
                buttons,
                ..Default::default()
            });
            assert_eq!(pause.tick(w, &port, connected), None);
            w.tick_coop(
                [&port, &Port::default()],
                [Control::default(); 2],
                &mut || 7,
            )
            .unwrap();
        };
        frame(&mut w, if disconnected { 0 } else { START }, !disconnected);
        assert!(w.mission.game.paused);
        assert_eq!(w.mission.game.episode_step, 10);
        assert!(
            w.player
                .actor
                .position
                .distance(w.partner.as_ref().unwrap().player.actor.position)
                > 300.
        );
        frame(&mut w, 0, true);
        assert!(w.mission.game.paused);
        assert_eq!(w.mission.game.episode_step, 11);
        assert_eq!(w.player.actor.position.to_array(), w.stage.start.position);
        let p = w.partner.as_ref().unwrap();
        assert!(p.visible);
        assert!(w.player.actor.position.distance(p.player.actor.position) < 110.);
        let rejoined = p.player.actor.position;
        // Map control is disabled during this fade. Confirm Resume on
        // the pause menu to release it, even after reconnecting.
        frame(&mut w, START, true);
        assert!(w.mission.game.paused);
        frame(&mut w, CIRCLE, true);
        assert!(w.mission.game.paused);
        for _ in 0..20 {
            frame(&mut w, 0, true);
        }
        assert!(!w.mission.game.paused);
        assert_eq!(w.mission.game.episode_step, 100);
        assert_eq!(w.mission.game.flags & 9, 0);
        assert!(
            w.partner
                .as_ref()
                .unwrap()
                .player
                .actor
                .position
                .distance(rejoined)
                < 20.
        );
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_poison_during_route_change() {
    for (event, destination) in [
        (90, [5750., -1400., -11250.]),
        (105, [6850., -500., -4350.]),
        (1, [3150., -500., -11050.]),
    ] {
        let mut w = load(0, false);
        for _ in 0..12 {
            step(&mut w, &Port::default());
        }
        // Keep the guard active in the old area while the lead crosses
        // the gate, a completion cell or a normal prefetch strip.
        let (slot, _, _) = super::active_guard(&w);
        let start = w.roster.get(slot).unwrap().unit.actor.stage_position;
        place_hero(&mut w, 1, start + Vec3::X * 200., 0.);
        place_hero(
            &mut w,
            0,
            Vec3::from(destination),
            -std::f32::consts::FRAC_PI_4,
        );
        if event == 1 {
            step(&mut w, &Port::default());
        }
        let guard = &mut w.roster.get_mut(slot).unwrap().unit;
        let life = guard.actor.life;
        w.mission
            .poison(&mut guard.actor, &guard.model, 20, 0, 2, Some(1));

        step(&mut w, &Port::default());
        assert_eq!(w.streaming.event, event);
        if event == 105 {
            assert!(w.streaming.load_pause && w.mission.game.paused);
            let c = &w.roster.get(slot).unwrap().unit.actor;
            assert_eq!(
                (c.life, c.poison_duration, c.poison_interval),
                (life, 1319, 0)
            );
            continue;
        }
        if event == 90 {
            for field in 0..19 {
                assert_eq!(w.mission.game.stage_read_status, 4);
                let c = &w.roster.get(slot).unwrap().unit.actor;
                assert_eq!(
                    (c.life, c.poison_duration, c.poison_interval),
                    (life, 1319 - field, 0)
                );
                step(&mut w, &Port::default());
            }
            assert_eq!(w.mission.game.stage_read_status, 0x4000);
        } else {
            assert_eq!(w.mission.game.stage_read_status, 2);
        }
        let c = &w.roster.get(slot).unwrap().unit.actor;
        assert_eq!((c.action, c.poison_interval), (0x26, 179));
        assert!(c.life < life);
    }
}
