use super::{Pad, Port, RoundStatus, Save, World, arena, face_opponent, place_hero, step};
use tenchu_core::game::bleeding::Settings;
use tenchu_kurenai::{input::TRIANGLE, results::RoundResult};

fn wound_test(episode: u8) -> World {
    let mut w = arena(episode);
    for (i, c) in [
        &mut w.player.actor,
        &mut w.partner.as_mut().unwrap().player.actor,
    ]
    .into_iter()
    .enumerate()
    {
        c.wound.configure(
            Settings {
                enabled: true,
                chance: 100,
                damage: 3,
                seconds: 30,
                bandages: 2 + i as u16,
                ..Default::default()
            },
            40,
        );
    }
    w
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_round_retry_clears_wounds() {
    for episode in [21, 33, 34] {
        let mut w = wound_test(episode);
        face_opponent(&mut w, 0, 0, 128.);
        face_opponent(&mut w, 1, 0, 128.);
        w.roster.get_mut(0).unwrap().unit.actor.change_action(0x35);
        for _ in 0..225 {
            step(&mut w, &Port::default());
        }
        for c in [&w.player.actor, &w.partner.as_ref().unwrap().player.actor] {
            assert_eq!(c.action, 1);
            assert!(c.life < c.maximum_life && c.wound.state().unwrap().active);
        }

        w.restart_round(true).unwrap();
        for _ in 0..640 {
            step(&mut w, &Port::default());
            if w.round.as_ref().unwrap().status == RoundStatus::Fighting {
                break;
            }
        }
        assert_eq!(w.round.as_ref().unwrap().status, RoundStatus::Fighting);
        let p = w.partner.as_ref().unwrap();
        for (c, hp, stock) in [
            (&w.player.actor, &w.mission.player_life, 2),
            (&p.player.actor, &p.player_life, 3),
        ] {
            let wound = c.wound.state().unwrap();
            assert!(!wound.active);
            assert_eq!(wound.bandages, stock);
            assert_eq!(c.life, c.maximum_life);
            assert_eq!(hp.current, c.life);
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_survival_partner_medicine() {
    let mut w = wound_test(34);
    let spawn = w.partner.as_ref().unwrap().player.actor.position;
    w.round.as_mut().unwrap().combo = 13;
    w.player.actor.life = 73.;
    w.mission.player_life.current = 73.;
    face_opponent(&mut w, 1, 0, 128.);
    w.roster.get_mut(0).unwrap().unit.actor.change_action(0x35);
    let mut pad = Port::default();
    for t in 0..=200 {
        if t == 35 {
            // Move P2 out of range of the next strike during the drink.
            place_hero(&mut w, 1, spawn, 0.);
        }
        if t == 80 {
            let c = &mut w.partner.as_mut().unwrap().player.actor;
            assert!(c.life < c.maximum_life && c.wound.state().unwrap().active);
            assert_eq!(w.round.as_ref().unwrap().combo, 0);
            c.inventory.selected = 1;
            c.inventory.cursor = 1;
        }
        pad.update(Pad {
            buttons: if t == 80 { TRIANGLE } else { 0 },
            ..Default::default()
        });
        step(&mut w, &pad);
    }
    let p = w.partner.as_ref().unwrap();
    assert_eq!(
        (w.player.actor.life, w.mission.player_life.current),
        (73., 73.)
    );
    assert_eq!((p.player.actor.life, p.player_life.current), (100., 100.));
    assert!(!p.player.actor.wound.state().unwrap().active);
    assert_eq!(w.player.actor.inventory.count(10001), 5);
    assert_eq!(p.player.actor.inventory.count(10001), 4);

    w.mission.game.mode_timer.start(1);
    for _ in 0..440 {
        step(&mut w, &Port::default());
        if w.round.as_ref().unwrap().record_ready() {
            break;
        }
    }
    let round = w.round.as_ref().unwrap();
    assert!(round.record_ready());
    let result = RoundResult::new(round, &w, &mut Save::default()).unwrap();
    assert!(!result.unused);
    assert_eq!(
        (result.items, result.total, result.rank),
        (5700, 5700, None)
    );
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_practice_item_transfer() -> tenchu_assets::Result<()> {
    use super::{Control, Hero, Vec3, arena_with_hero};
    use crate::kurenai::checkpoint_tests::{compare, world_state};
    use tenchu_kurenai::{
        checkpoint::WorldSnapshot,
        items::Rack,
        practice::{Counts, SUPPLIES},
        world::ActorEdit,
    };

    // A wall returns the rice to the user. In the open the other player
    // can collect it. Both routes call Player_GetItemSet.
    for (owner, recipient) in [(0, 0), (1, 1), (0, 1), (1, 0)] {
        let blocked = owner == recipient;
        let mut w = arena_with_hero(34, Hero::Rin);
        let mut counts = Counts::default();
        counts[SUPPLIES.binary_search(&8).unwrap()] = Some(1);
        let bag = if owner == 0 {
            &mut w.player.actor.inventory
        } else {
            &mut w.partner.as_mut().unwrap().player.actor.inventory
        };
        bag.edit_supplies([Hero::Rin, Hero::Ayame][owner], &counts)?;
        bag.selected = bag.active().iter().position(|s| s.item == 10008).unwrap() as i8;
        bag.cursor = bag.selected;
        let x = if blocked { 3506. } else { 4160. };
        place_hero(
            &mut w,
            owner,
            Vec3::new(x, -700., -4100.),
            std::f32::consts::FRAC_PI_2,
        );

        let mut ports = [Port::default(), Port::default()];
        for t in 0..150 {
            ports[owner].update(Pad {
                buttons: if t == 4 { TRIANGLE } else { 0 },
                ..Default::default()
            });
            w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)?;
            if t == 12 {
                assert!(
                    w.mission
                        .items
                        .items
                        .iter()
                        .any(|i| i.code == 10008 && i.owner == Some(owner))
                );
            }
            if !blocked && t == 58 {
                let item = w
                    .mission
                    .items
                    .items
                    .iter()
                    .find(|i| i.code == 10008)
                    .unwrap();
                w.edit_actor(recipient, ActorEdit::Move(item.body.position))?;
            }
            if t == if blocked { 54 } else { 93 } {
                let p = w.partner.as_ref().unwrap();
                let icons = [&w.mission.selection, &p.selection];
                assert!(icons[recipient].acquired.iter().any(|i| i.item == 10008));
            }
            if matches!(t, 12 | 93) {
                let saved = world_state(&w)?;
                w.restore(saved.decode::<WorldSnapshot>()?)?;
                compare(&w, &saved, 34, t)?;
            }
        }
        w.mission.game.mode_timer.start(1);
        for _ in 0..440 {
            step(&mut w, &Port::default());
            if w.round.as_ref().unwrap().record_ready() {
                break;
            }
        }
        let round = w.round.as_ref().unwrap();
        assert!(round.record_ready());
        let result = RoundResult::new(round, &w, &mut Save::default())?;
        assert!(!result.unused);
        assert_eq!(
            (result.items, result.total, result.rank),
            (6200, 6200, None)
        );

        let mut rack = Rack::from_save([-1; 100]);
        for (i, bag) in [
            &mut w.player.actor.inventory,
            &mut w.partner.as_mut().unwrap().player.actor.inventory,
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(bag.count(10008), u8::from(i == recipient));
            rack.store_remaining(bag, &mut [])?;
        }
        assert_eq!(rack.get(8), Some(-1));
    }
    Ok(())
}
