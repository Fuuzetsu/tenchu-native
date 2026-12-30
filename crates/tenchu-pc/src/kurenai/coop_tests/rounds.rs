use super::{Assets, Control, Hero, Mission, Pad, Port, Vec3, World, place_hero, step};
use tenchu_kurenai::{math::wrap, mission::GameMode, results::RoundStatus, save::Save};

fn arena(episode: u8) -> World {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let save = Save::default();
    let loadout = save.loadout(Hero::Ayame);
    let mut m = Mission::new(i16::from(episode), 1);
    m.mode = GameMode::BossPractice;
    let mut w = loadout.load_world(&assets, 0, m, &save).unwrap();
    loadout.enable_partner(&assets, &mut w, &save).unwrap();
    for _ in 0..640 {
        step(&mut w, &Port::default());
        if w.round.as_ref().unwrap().status == RoundStatus::Fighting {
            return w;
        }
    }
    panic!("Arena {episode} did not enter combat");
}

fn face_boss(w: &mut World, hero: usize, distance: f32) {
    let boss = &w.roster.get(0).unwrap().unit;
    let yaw = wrap(boss.model.angles.y + std::f32::consts::PI);
    let (x, z) = yaw.sin_cos();
    let position = boss.actor.position + Vec3::new(x, 0., z) * distance;
    place_hero(w, hero, position, yaw);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_boss_grab_contacts() {
    // Put both heroes inside the same attack capsule. A regular strike
    // can hit both. A grab needs one target for the entire sequence.
    for (episode, victim) in [(21, None), (23, Some(0)), (23, Some(1))] {
        let mut w = arena(episode);
        face_boss(&mut w, 0, 128.);
        face_boss(&mut w, 1, 128.);
        w.roster.get_mut(0).unwrap().unit.actor.change_action(0x35);
        for t in 0..=371 {
            if t == 95 && victim == Some(1) {
                w.player.actor.damage.invulnerable = 3;
            }
            step(&mut w, &Port::default());
            let actors = [&w.player.actor, &w.partner.as_ref().unwrap().player.actor];
            let Some(victim) = victim else {
                if t == 30 {
                    assert!(actors.iter().all(|c| c.life < 100. && c.action == 0x2c));
                    break;
                }
                continue;
            };
            let c = &w.roster.get(0).unwrap().unit.actor;
            let caught = actors[victim];
            let free = actors[1 - victim];
            if (95..369).contains(&t) {
                assert_eq!((c.action, caught.action), (0x44, 0x45));
                assert_eq!(c.target, Some(caught.id));
                assert_eq!(c.damage.target, Some(caught.id));
                assert_eq!(c.offset_partner, Some(caught.id));
                assert_eq!(caught.offset_partner, Some(c.id));
                assert_eq!((free.action, free.offset_partner), (1, None));
            } else if t == 371 {
                assert!(caught.life < 100.);
                assert_eq!(caught.action, 0x2c);
                assert_eq!(free.life, 100.);
                assert_eq!((c.offset_partner, caught.offset_partner), (None, None));
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_boss_bowgun_support() {
    let mut w = arena(28);
    face_boss(&mut w, 1, 64.);
    let mut hits = Vec::new();
    for t in 0..=453 {
        if t == 20 {
            // Move P1 nearer the shooter just after BS04 seizes P2.
            let near = w.roster.get(1).unwrap().unit.actor.position - Vec3::X * 220.;
            place_hero(&mut w, 0, near, 0.);
        }
        let before = w.partner.as_ref().unwrap().player.actor.life;
        step(&mut w, &Port::default());
        let held = &w.partner.as_ref().unwrap().player.actor;
        let owner = &w.roster.get(0).unwrap().unit.actor;
        let shooter = &w.roster.get(1).unwrap().unit.actor;
        if held.life < before {
            assert_eq!(held.damage.owner, Some(shooter.id));
            hits.push(t);
        }
        match t {
            23 => {
                assert_eq!(owner.offset_partner, Some(held.id));
                assert_eq!(shooter.target, Some(w.player.actor.id));
            }
            94..=392 => {
                assert_eq!(w.mission.master.communication, 14);
                assert_eq!(shooter.target, Some(held.id));
                assert_eq!(held.hold_partner, Some(owner.id));
            }
            407 => {
                assert_eq!(w.mission.master.communication, 0);
                assert_eq!(shooter.target, Some(w.player.actor.id));
            }
            453 => assert_eq!(held.action, 1),
            _ => (),
        }
    }
    assert_eq!(hits, [171, 186, 201, 338, 353, 368]);
    assert_eq!(w.player.actor.life, 100.);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_retry_on_the_boss_grab_field() {
    use tenchu_kurenai::{
        input::{CIRCLE, DOWN, START},
        pause::{Action, Pause},
    };
    for victim in 0..2 {
        let mut w = arena(25);
        face_boss(&mut w, victim, 164.);
        let idle = Port::default();
        for _ in 0..93 {
            step(&mut w, &idle);
        }
        let mut menu = Pause::default();
        let mut port = Port::default();
        // This field can still pause. The pending strike will land as
        // soon as the confirmed retry gives control back to the world.
        for buttons in [START, DOWN, CIRCLE, 0, CIRCLE] {
            port.update(Pad {
                buttons,
                ..Pad::default()
            });
            assert_eq!(menu.tick(&mut w, &port, true), None);
            assert!(w.mission.game.paused);
            w.tick_coop([&port, &idle], [Control::default(); 2], &mut || 7)
                .unwrap();
        }
        port.update(Pad::default());
        assert_eq!(menu.tick(&mut w, &port, true), Some(Action::RestartRound));
        w.restart_round(true).unwrap();
        let boss = w.roster.get(0).unwrap().unit.actor.id;
        for t in 93..=355 {
            step(&mut w, &idle);
            let c = [&w.player.actor, &w.partner.as_ref().unwrap().player.actor][victim];
            match t {
                93 => assert_eq!(c.action, 0x45),
                125 => {
                    assert_eq!(w.roster.get(0).unwrap().unit.actor.action, -1);
                    assert!(w.mission.combat.target(Some(boss)).is_none());
                    assert!(w.mission.combat.poses.contains_key(&boss));
                }
                126 => assert_eq!((c.action, c.offset_partner), (0x2c, None)),
                127 => assert!(!w.mission.combat.poses.contains_key(&boss)),
                _ => (),
            }
        }
        assert_eq!(w.round.as_ref().unwrap().status, RoundStatus::Fighting);
        for c in [&w.player.actor, &w.partner.as_ref().unwrap().player.actor] {
            assert_eq!((c.life, c.offset_partner), (100., None));
        }
    }
}
