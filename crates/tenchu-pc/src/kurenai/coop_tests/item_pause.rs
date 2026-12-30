use super::{
    Control, Hero, Pad, Port, Vec3, World, party,
    pickup::dropped_weapon,
    place_hero,
    rounds::arena_with_hero,
    traps::{actor, advance},
};
use crate::kurenai::checkpoint_tests::{compare, world_state};
use tenchu_assets::Result;
use tenchu_kurenai::{
    combat::Hit,
    input::{SQUARE, START, TRIANGLE},
    math::wrap,
    pause::Pause,
};

fn sample(
    w: &mut World,
    owner: usize,
    ui: &mut Pause,
    port: &mut Port,
    buttons: u16,
) -> Result<()> {
    port.update(Pad {
        buttons,
        ..Pad::default()
    });
    assert_eq!(ui.tick(w, port, true), None);
    advance(w, owner, port)
}

fn equip(w: &mut World, owner: usize, code: i16) {
    let c = if owner == 0 {
        &mut w.player.actor
    } else {
        &mut w.partner.as_mut().unwrap().player.actor
    };
    let bag = &mut c.inventory;
    assert!(bag.add(code, 1));
    bag.selected = bag.active().iter().position(|s| s.item == code).unwrap() as i8;
    bag.last_cursor = bag.selected;
}

fn spawned(w: &World, code: i16) -> usize {
    w.mission
        .items
        .items
        .iter()
        .filter(|i| i.code == code)
        .count()
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_paused_bow_pickup() -> Result<()> {
    for owner in [0, 1] {
        let (mut w, _, slot) = dropped_weapon(3, 2, 0x2765, &[owner], owner == 1)?;
        let start = world_state(&w)?;
        for duration in [0, 2, 3, 4] {
            w.restore(start.decode()?)?;
            let mut ui = Pause::default();
            let mut pad = Port::default();
            let phase = w.mission.items.phase;
            assert_eq!(w.mission.items.hit_phase & 3, 1);
            for t in 1..=duration {
                sample(
                    &mut w,
                    owner,
                    &mut ui,
                    &mut pad,
                    if t == 1 { START } else { 0 },
                )?;
                assert!(w.mission.game.paused);
                assert_eq!(w.mission.items.phase, phase);
                let drop = w.mission.combat.object(Some(slot)).unwrap();
                assert_eq!(matches!(drop.body, Hit::Cylinder { .. }), t == 3);
                assert_eq!(actor(&w, owner).0.actor.action, 1);
                if duration == 3 && t == 2 {
                    let paused = world_state(&w)?;
                    w.restore(paused.decode()?)?;
                    compare(&w, &paused, 3, t)?;
                }
            }

            // Only the third pause field leaves the cylinder enabled
            // when the hit task runs on the first field back.
            let take = if duration == 3 { 1 } else { 4 };
            for t in 1..=take {
                let buttons = if t == 1 && duration != 0 { START } else { 0 };
                sample(&mut w, owner, &mut ui, &mut pad, buttons)?;
                assert!(!w.mission.game.paused);
                assert_eq!(actor(&w, owner).0.actor.action == 0x62, t == take);
            }
            assert_eq!(w.mission.items.item(slot).unwrap().owner, Some(owner));
            for _ in 0..35 {
                advance(&mut w, owner, &Port::default())?;
            }
            assert_eq!(actor(&w, owner).0.actor.inventory.count(0x2765), 3);
            assert!(w.mission.items.item(slot).is_none());
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_paused_spread_and_caltrops() -> Result<()> {
    for (owner, code, group_pause) in [(0, 0x2742, false), (1, 0x2742, true), (0, 0x2714, true)] {
        let mut w = party(
            7,
            false,
            0,
            if owner == 0 { Hero::Rin } else { Hero::Ayame },
            owner == 1,
        );
        for _ in 0..8 {
            advance(&mut w, owner, &Port::default())?;
        }
        w.mission.enemy_control = 1;
        w.mission.game.flags = 0;
        equip(&mut w, owner, code);
        let mut ui = Pause::default();
        let mut pad = Port::default();
        sample(&mut w, owner, &mut ui, &mut pad, TRIANGLE)?;
        assert_eq!(spawned(&w, code), 2);
        let phase = w.mission.items.phase;
        let hit = w.mission.items.hit_phase;
        let active = world_state(&w)?;

        // An event suppresses both callbacks for the group 17 item manager.
        w.mission.game.event_active = true;
        advance(&mut w, owner, &Port::default())?;
        assert_eq!(spawned(&w, code), 2);
        w.restore(active.decode()?)?;

        if group_pause {
            w.mission.game.player_pauses = 1;
        }
        let blades = code == 0x2742;
        let count = if blades { 8 } else { 4 };
        for t in 1..=9 {
            let buttons = if !group_pause && t == 1 { START } else { 0 };
            sample(&mut w, owner, &mut ui, &mut pad, buttons)?;
            let m = &w.mission;
            assert_eq!(m.game.paused, !group_pause);
            assert_eq!((m.items.phase, m.items.hit_phase), (phase, hit));
            assert_eq!(actor(&w, owner).0.model.index, 1);
            let new = if blades { t } else { t / 2 };
            assert_eq!(spawned(&w, code), (2 + new).min(count + 1));
            if t == 3 {
                // Two more stage placements initialize during the pause.
                assert_eq!(m.items.items.len() - spawned(&w, code), 9);
                let paused = world_state(&w)?;
                w.restore(paused.decode()?)?;
                compare(&w, &paused, 7, t)?;
            }
        }
        w.mission.game.player_pauses = 0;
        sample(
            &mut w,
            owner,
            &mut ui,
            &mut pad,
            if group_pause { 0 } else { START },
        )?;
        let held = w
            .mission
            .items
            .items
            .iter()
            .filter(|i| i.code == code && i.body.flags & 0x1000 != 0)
            .count();
        assert_eq!(held, count);
        assert_eq!(actor(&w, owner).0.actor.inventory.count(code), 0);
        if blades {
            for _ in 0..25 {
                sample(&mut w, owner, &mut ui, &mut pad, 0)?;
            }
            assert_eq!(spawned(&w, code), count);
            let first = w
                .mission
                .items
                .items
                .iter()
                .find(|i| i.code == code)
                .unwrap();
            let (id, position) = (first.id, first.body.position);
            assert_ne!(first.body.velocity.length_squared(), 0.);
            for buttons in [START, 0, 0] {
                sample(&mut w, owner, &mut ui, &mut pad, buttons)?;
                assert_eq!(w.mission.items.item(id).unwrap().body.position, position);
            }
            sample(&mut w, owner, &mut ui, &mut pad, START)?;
            assert_ne!(w.mission.items.item(id).unwrap().body.position, position);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_paused_items_during_boss_counter() -> Result<()> {
    // BS08 counters one hero as the other throws a spread or caltrops.
    // The manager runs even on the first field of the slash, before
    // the next player update.
    for (caught, slash, code) in [(0, 67, 0x2742), (1, 69, 0x2714)] {
        let mut w = arena_with_hero(25, Hero::Ayame);
        let enemy = &w.roster.get(0).unwrap().unit;
        let yaw = wrap(enemy.model.angles.y + std::f32::consts::PI);
        let (x, z) = yaw.sin_cos();
        let center = enemy.actor.position + Vec3::new(x, 0., z) * 88.;
        let side = Vec3::new(z, 0., -x) * 16.;
        place_hero(&mut w, 0, center + side, yaw);
        place_hero(&mut w, 1, center - side, yaw);
        equip(&mut w, 1 - caught, code);
        let mut ports = [Port::default(), Port::default()];
        let mut before = (0, 0);
        for t in 0..=slash + 33 {
            for (i, port) in ports.iter_mut().enumerate() {
                port.update(Pad {
                    buttons: match (i == caught, t) {
                        (true, 52) => SQUARE,
                        (false, 64) => TRIANGLE,
                        _ => 0,
                    },
                    ..Pad::default()
                });
            }
            w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 0)?;
            let m = &w.mission;
            let clocks = (m.items.phase, m.particles.stage.weather_fields());
            if t + 1 == slash {
                before = clocks;
                assert_eq!(m.game.player_pauses, 0);
            }
            if t >= 64 {
                let children = if caught == 0 {
                    (t - 63).min(8)
                } else {
                    ((t - 64) / 2 + 1).min(4)
                };
                assert_eq!(spawned(&w, code), children + 1, "field {t}");
            }
            if (slash..=slash + 32).contains(&t) {
                let boss = &w.roster.get(0).unwrap().unit;
                assert_eq!(
                    (boss.actor.action, boss.actor.motion, boss.model.index),
                    (0x46, 190, 1)
                );
                assert_eq!(actor(&w, caught).0.actor.action, 0x47);
                assert_eq!(m.game.player_pauses, i16::from(t < slash + 32));
                assert_eq!(clocks, before);
            } else if t == slash + 33 {
                assert_eq!(m.items.phase, before.0.wrapping_add(1));
            }
        }
    }
    Ok(())
}
