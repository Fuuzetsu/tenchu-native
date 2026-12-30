use super::{Control, Hero, Pad, Port, SQUARE, World, arena_players, face_opponent, place_hero};
use tenchu_assets::Result;
use tenchu_kurenai::{
    camera::Camera,
    input::{R2, TRIANGLE},
    math::wrap,
};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_boss_guard_boundaries() -> Result<()> {
    // Ayame's first attack reaches the boss on two consecutive fields.
    // BS00 counters without recording the attack ID. If the second field
    // lands outside the window, it still damages him during her recoil.
    // BS04's frontal guard records the ID before his counter window opens.
    for (hero, lead) in [(0, Hero::Ayame), (1, Hero::Rin)] {
        for (episode, start, counter, wound) in [
            (31, 3, false, Some(14)),
            (31, 4, true, Some(15)),
            (31, 5, true, None),
            (28, -38, false, None),
            (28, -39, true, None),
        ] {
            let mut w = arena_players(episode, lead, hero == 1);
            let (action, distance) = if episode == 31 {
                (0x33, 115.)
            } else {
                (0x37, 55.)
            };
            face_opponent(&mut w, hero, 0, distance);
            let hp = w.roster.get(0).unwrap().unit.actor.life;
            let mut pads = [Port::default(), Port::default()];
            let mut strike = None;
            for t in start.min(0)..=15 {
                if t == start {
                    let c = &mut w.roster.get_mut(0).unwrap().unit.actor;
                    c.flags |= 0x80008000;
                    c.target = Some(hero);
                    c.behavior_state = 17;
                    c.change_action(action);
                    c.update_contact(&mut w.mission.combat, false);
                }
                pads[hero].update(Pad {
                    buttons: R2 | if t == 0 { SQUARE } else { 0 },
                    ..Default::default()
                });
                if hero == 0 {
                    w.tick(&pads[0], Control::default(), &mut || 7)?;
                } else {
                    w.tick_coop([&pads[0], &pads[1]], [Control::default(); 2], &mut || 7)?;
                }
                if t < 14 {
                    continue;
                }
                let a = &w.partner.as_ref().map_or(&w.player, |p| &p.player).actor;
                let b = &w.roster.get(0).unwrap().unit.actor;
                assert_eq!(a.strike.hit_object, Some(b.id));
                assert_eq!(a.strike.id, *strike.get_or_insert(a.strike.id));
                assert_eq!(a.action, if counter { 0x1f } else { 0x33 });
                if let Some(tick) = wound.filter(|&tick| t >= tick) {
                    assert!(b.life < hp);
                    assert_eq!((b.action, b.damage.owner), (0x24, Some(a.id)));
                    assert_eq!(b.damage.invulnerable, 4 - (t - tick));
                } else {
                    assert_eq!((b.action, b.life), (action, hp));
                }
                if let Some(partner) = &w.partner {
                    assert_eq!(partner.player.actor.id, hero);
                    assert!(w.player.actor.damage.owner.is_none());
                }
            }
        }
    }
    Ok(())
}

fn face_boss(w: &mut World, hero: usize, distance: f32, straight: bool) {
    face_opponent(w, hero, 0, distance);
    if !straight {
        let c = if hero == 0 {
            &w.player.actor
        } else {
            &w.partner.as_ref().unwrap().player.actor
        };
        let (point, yaw) = (c.position, wrap(c.rotation.y + std::f32::consts::FRAC_PI_2));
        place_hero(w, hero, point, yaw);
    }
}

fn shoot(dual: bool, shooter: usize, straight: bool, code: i16, distance: f32) -> Result<World> {
    let mut w = arena_players(31, Hero::Ayame, dual);
    let target = if dual { 1 - shooter } else { shooter };
    let spread = code == 0x2742;
    let range = if spread { 200. } else { 115. };
    if dual {
        face_boss(&mut w, target, range, !straight);
    }
    face_boss(&mut w, shooter, distance, straight);
    let (player, camera, data) = if shooter == 0 {
        (&mut w.player, &mut w.camera, &w.data)
    } else {
        let p = w.partner.as_mut().unwrap();
        (&mut p.player, &mut p.camera, &p.data)
    };
    if !spread {
        *camera = Camera::new(player, &data.camera);
    }
    let bag = &mut player.actor.inventory;
    if bag.count(code) == 0 {
        assert!(bag.add(code, 1));
    }
    bag.selected = bag
        .active()
        .iter()
        .position(|slot| slot.item == code)
        .unwrap() as i8;
    bag.last_cursor = bag.selected;

    // Let BS00 make a fresh decision as the thrower sends message 15.
    // The other hero is closer and looking in a different direction.
    w.mission.enemy_control |= 1;
    let release = if spread { 13 } else { 32 };
    let mut pads: [Port; 2] = Default::default();
    for t in 0..=release {
        if t == release {
            let c = &mut w.roster.get_mut(0).unwrap().unit.actor;
            c.flags = (c.flags | 0x80008000) & !0x30000;
            c.target = Some(target);
            c.target_distance = if dual { range } else { distance };
            c.behavior_state = 17;
            c.behavior_step = 1;
            c.change_action(1);
            c.think(0);
            c.update_contact(&mut w.mission.combat, false);
            w.mission.enemy_control &= !1;
        }
        let held = if spread { t == 0 } else { t < release };
        pads[shooter].update(Pad {
            buttons: if held { TRIANGLE } else { 0 },
            ..Default::default()
        });
        if dual {
            w.tick_coop([&pads[0], &pads[1]], [Control::default(); 2], &mut || 7)?;
        } else {
            w.tick(&pads[0], Control::default(), &mut || 7)?;
        }
    }
    let m = &w.mission.master;
    assert_eq!(
        (m.communication, m.communication_sender),
        (15, Some(shooter))
    );
    assert_eq!(w.roster.get(0).unwrap().unit.actor.target, Some(target));
    Ok(w)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_boss_shield_warning() -> Result<()> {
    for (dual, shooter) in [(false, 0), (true, 0), (true, 1)] {
        for straight in [true, false] {
            let mut w = shoot(dual, shooter, straight, 0x2742, 560.)?;
            let c = &w.roster.get(0).unwrap().unit.actor;
            assert_eq!(c.action == 0x41, straight);
            if straight {
                let hp = c.life;
                for _ in 0..28 {
                    w.tick(&Port::default(), Control::default(), &mut || 7)?;
                }
                let c = &w.roster.get(0).unwrap().unit.actor;
                assert_eq!(c.life, hp);
                assert_ne!(c.action_flags & 0x400000000000, 0);
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_boss_shield_sight_camera() -> Result<()> {
    // The default sight line for this shot passes within the guard's
    // 100-unit radius at 260 units, then below it at 560. Both throws
    // have the same horizontal heading.
    for shooter in 0..2 {
        for distance in [260., 560.] {
            let w = shoot(true, shooter, true, 0x2713, distance)?;
            assert_eq!(
                w.roster.get(0).unwrap().unit.actor.action == 0x41,
                distance == 260.
            );
        }
    }
    // When the selected hero aims at BS00, his normal sidestep
    // decision still takes precedence over the warning.
    let solo = shoot(false, 0, true, 0x2713, 260.)?;
    assert_eq!(solo.roster.get(0).unwrap().unit.actor.action, 2);
    Ok(())
}
