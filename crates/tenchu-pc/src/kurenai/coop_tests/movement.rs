use super::{Control, Hero, Pad, Port, World, arena_players, face_opponent};
use tenchu_assets::Result;

fn super_jump(mut w: World, slot: usize, timer: u16, previous: i32, forward: bool) -> Result<()> {
    let target = usize::from(w.partner.is_some());
    let tick = |w: &mut World| w.tick(&Port::default(), Control::default(), &mut || timer);
    let mut last = w.roster.get(slot).unwrap().unit.actor.action;
    for _ in 0..550 {
        tick(&mut w)?;
        let c = &w.roster.get(slot).unwrap().unit.actor;
        if c.action == 0x16 && c.step == 2 {
            break;
        }
        if !matches!(c.action, 1 | 0x16) {
            last = c.action;
        }
    }
    let c = &w.roster.get(slot).unwrap().unit.actor;
    assert_eq!(
        (last, c.action, c.step, c.motion),
        (previous, 0x16, 2, 0x4c)
    );
    assert_eq!(c.target, Some(target));
    assert_eq!(c.command_speed, if forward { 20. - 3.6 } else { 0. });
    let start = c.position;
    for frame in 1..=50 {
        tick(&mut w)?;
        let c = &w.roster.get(slot).unwrap().unit.actor;
        if frame == 12 {
            let travel = (c.position - start).with_y(0.).length();
            let expected = if forward { 209.27 } else { 41.90 };
            assert!((travel - expected).abs() < 0.1, "{travel}");
        }
        if c.step == 4 {
            assert_eq!((c.action, c.motion), (0x16, 0x4d));
            assert_eq!(c.action_flags2 & 0x10 != 0, forward);
            return Ok(());
        }
    }
    panic!("Slot {slot} did not land");
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_boss_super_jump() -> Result<()> {
    // BS09 runs then backsteps. BS08 switches strafe direction. The third
    // fighter in episode 27 comes straight out of a run.
    for (episode, slot, timer, action) in [(24, 0, 38, 0xc), (25, 0, 17, 2), (27, 2, 6, 3)] {
        super_jump(
            arena_players(episode, Hero::Ayame, false),
            slot,
            timer,
            action,
            true,
        )?;
    }
    // In range already, BS08 can jump at Rin before taking a single step.
    let mut standing = arena_players(25, Hero::Rin, false);
    face_opponent(&mut standing, 0, 0, 370.);
    super_jump(standing, 0, 10, 5, false)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_boss_jump_follow_up() -> Result<()> {
    // Both BS09 chains start with a step which clears movementMotion.
    // The dash attack restores a forward jump even after returning to idle.
    super_jump(arena_players(24, Hero::Ayame, false), 0, 31, 0x34, true)?;

    // Run past the shuriken during the roll to stay in jump range.
    let mut w = arena_players(24, Hero::Ayame, false);
    let mut pad = Port::default();
    for field in 0..197 {
        pad.update(Pad {
            left: if field >= 147 { [127, 0] } else { [127; 2] },
            ..Pad::default()
        });
        w.tick(&pad, Control::default(), &mut || 16)?;
    }
    let boss = &w.roster.get(0).unwrap().unit;
    assert_eq!((boss.actor.action, boss.item.code), (0x61, 0x2713));
    assert_eq!(w.player.actor.life, 100.);
    super_jump(w, 0, 7, 0x61, true)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_boss_super_jump() -> Result<()> {
    let mut running = arena_players(25, Hero::Rin, true);
    face_opponent(&mut running, 1, 0, 470.);
    super_jump(running, 0, 3, 3, true)?;
    // At the authored positions BS08 first chases Rin, turns towards
    // Ayame and misses the quick draw. The miss clears the running start.
    super_jump(arena_players(25, Hero::Rin, true), 0, 53, 0x35, false)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_boss_rolling_shuriken() -> Result<()> {
    // Both timers give BS09 a backstep and roll at the authored distance.
    // Ayame is the target in both runs, playing on different sides.
    for (hero, coop, timer, impact) in [(Hero::Ayame, false, 16, 201), (Hero::Rin, true, 34, 200)] {
        let mut w = arena_players(24, hero, coop);
        let mut shot = None;
        for field in 0..=impact {
            w.tick(&Port::default(), Control::default(), &mut || timer)?;
            let boss = &w.roster.get(0).unwrap().unit;
            let c = &boss.actor;
            let state = (c.action, c.step, c.motion);
            match field {
                139 => {
                    assert_eq!(state, (0x41, 1, 0x70));
                    assert_eq!(c.inventory.count(0x276b), 5);
                }
                140 => {
                    assert_eq!(state, (0x61, 1, 0x78));
                    assert_eq!(c.target, Some(usize::from(coop)));
                    assert_eq!(c.inventory.count(0x276b), 4);
                    shot = boss.item.held;
                    let item = w.mission.items.item(shot.unwrap()).unwrap();
                    assert_eq!((item.owner, item.code), (Some(c.id), 0x2713));
                }
                141..=176 => assert_eq!(boss.item.held, shot),
                177 => {
                    assert_eq!(state, (0x61, 5, 0x79));
                    assert!(boss.item.held.is_none());
                    assert!(
                        w.mission
                            .items
                            .item(shot.unwrap())
                            .unwrap()
                            .body
                            .velocity
                            .length()
                            > 23.
                    );
                }
                _ => (),
            }
            let ayame = if let Some(p) = &w.partner {
                assert_eq!(w.player.actor.life, 100.);
                &p.player
            } else {
                &w.player
            };
            assert_eq!(ayame.actor.life < 100., field == impact);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_boss_spread_shuriken() -> Result<()> {
    let mut w = arena_players(24, Hero::Ayame, false);
    for field in 0..=63 {
        if field == 21 {
            let a = &mut w.roster.get_mut(0).unwrap().unit.actor;
            a.change_action(0x35);
            a.update_contact(&mut w.mission.combat, false);
        }
        w.tick(&Port::default(), Control::default(), &mut || 7)?;
        let boss = &w.roster.get(0).unwrap().unit;
        if field == 21 {
            assert_eq!((boss.actor.action, boss.actor.motion), (0x61, 0x78));
            assert_eq!(boss.item.code, 0x2742);
        }
        assert_eq!(boss.item.held.is_some(), (21..47).contains(&field));
        assert_eq!(w.player.actor.life < 100., field == 63);
    }
    Ok(())
}
