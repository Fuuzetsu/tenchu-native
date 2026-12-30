use super::{
    Control, Hero, Pad, Port, RoundStatus, Save, World, arena, arena_players, face_opponent,
    place_hero, step,
};
use tenchu_core::game::bleeding::Settings;
use tenchu_kurenai::{input::TRIANGLE, results::RoundResult};

fn finish(w: &mut World) -> tenchu_assets::Result<RoundResult> {
    w.mission.game.mode_timer.start(1);
    for _ in 0..440 {
        w.tick(&Port::default(), Control::default(), &mut || 7)?;
        let round = w.round.as_ref().unwrap();
        if round.record_ready() {
            return RoundResult::new(round, w, &mut Save::default());
        }
    }
    panic!("Survival result did not open");
}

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

    let result = finish(&mut w).unwrap();
    assert!(!result.unused);
    assert_eq!(
        (result.items, result.total, result.rank),
        (5700, 5700, None)
    );
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_practice_item_transfer() -> tenchu_assets::Result<()> {
    use super::{Vec3, arena_with_hero};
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
        let result = finish(&mut w)?;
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

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_survival_smoke_recovery() -> tenchu_assets::Result<()> {
    use tenchu_kurenai::world::ActorEdit;

    for (lead, owner, recipient, coop, dropped) in [
        (Hero::Ayame, 0, 1, true, 86),
        (Hero::Ayame, 1, 1, true, 86),
        (Hero::Rin, 1, 0, true, 86),
        (Hero::Rin, 0, 1, true, 86),
        (Hero::Rin, 0, 0, false, 94),
    ] {
        let mut w = arena_players(34, lead, coop);
        let c = if owner == 0 {
            &mut w.player.actor
        } else {
            &mut w.partner.as_mut().unwrap().player.actor
        };
        let spawn = c.position;
        assert_eq!(c.inventory.active()[3].item, 10019);
        c.inventory.selected = 3;
        c.inventory.cursor = 3;
        face_opponent(&mut w, owner, 0, 128.);
        w.roster.get_mut(0).unwrap().unit.actor.change_action(0x35);

        // Let the strike interrupt the throw, then move out of range.
        // This timer sample leaves the dropped smoke bomb intact.
        let mut ports = [Port::default(), Port::default()];
        for t in 0..190 {
            if t == 35 {
                place_hero(&mut w, owner, spawn, 0.);
            }
            ports[owner].update(Pad {
                buttons: if t == 19 { TRIANGLE } else { 0 },
                ..Default::default()
            });
            if coop {
                w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || {
                    u16::MAX
                })?;
            } else {
                w.tick(&ports[0], Control::default(), &mut || u16::MAX)?;
            }
            if t == 27 {
                let c = if owner == 0 {
                    &w.player.actor
                } else {
                    &w.partner.as_ref().unwrap().player.actor
                };
                assert!(c.life < c.maximum_life);
                assert_eq!((c.action, c.inventory.count(10019)), (0x24, 2));
            }
            if t == dropped {
                let item = w
                    .mission
                    .items
                    .items
                    .iter()
                    .find(|i| i.code == 10019 && i.body.flags & 4 != 0)
                    .unwrap();
                w.edit_actor(recipient, ActorEdit::Move(item.body.position))?;
            }
        }
        let bag = if recipient == 0 {
            &w.player.actor.inventory
        } else {
            &w.partner.as_ref().unwrap().player.actor.inventory
        };
        assert_eq!(bag.count(10019), 3 + u8::from(owner != recipient));
        assert_eq!(bag.count(10016), 0);
        let result = finish(&mut w)?;
        assert!(!result.unused);
        let score = if coop { 6200 } else { 3100 };
        assert_eq!(
            (result.items, result.total, result.rank),
            (score, score, (!coop).then_some(0))
        );
    }
    Ok(())
}
