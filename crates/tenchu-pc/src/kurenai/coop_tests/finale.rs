use super::super::scoring::equip;
use super::{
    Hero, PI, Pad, Port, Result, TRIANGLE, Vec3, World, WorldSnapshot, actor, advance, equip_hook,
    opening_as, place, place_hero, scene_tick, world_state,
};
use tenchu_kurenai::{game::Exit, input::CIRCLE};

fn arena(ep: u8) -> Result<World> {
    let mut w = opening_as(ep, Hero::Rin, 0)?;
    for i in 0..2 {
        equip_hook(&mut w, i);
    }
    let mut port = Port::default();
    if ep == 16 {
        place(&mut w, 0, 89);
        for field in 0..43 {
            scene_tick(&mut w, &mut port, field)?;
        }
        let spy = w.objects.spy.as_ref().unwrap().model.translation;
        place_hero(&mut w, 0, spy, 0.);
        for field in 0..93 {
            scene_tick(&mut w, &mut port, field)?;
        }
        assert_eq!(w.mission.game.judgment, 2);
    }
    place(&mut w, 0, 93);
    for field in 0..180 {
        scene_tick(&mut w, &mut port, field)?;
        if w.mission.game.episode_step == 3 {
            break;
        }
    }
    assert_eq!(w.mission.game.episode_step, 3);
    Ok(w)
}

// Both blocks defer the victory scene. Near I's edge, face the
// opposite way to knock P1 out of the corner when P2 loses.
fn stand_at_gate(w: &mut World) {
    if matches!(w.mission.episode, 7 | 8) {
        let gate = Vec3::new(13914., -2000., -760.);
        assert_eq!(w.stage.events[1].lookup(gate.into()), b'I');
        place_hero(w, 0, gate, PI);
        place_hero(w, 1, gate + Vec3::Z * 78., 0.);
    } else {
        let gate = Vec3::from(w.streaming.plan.routes[13].warp.position);
        assert_eq!(w.stage.events[1].lookup(gate.into()), b'G');
        place_hero(w, 0, gate, 0.);
        place_hero(w, 1, gate - Vec3::Z * 78., PI);
    }
}

fn defeat(w: &mut World, slot: usize, at_gate: bool) -> Result<()> {
    w.mission.enemy_control = 1;
    let boss = &mut w.roster.get_mut(slot).unwrap().unit.actor;
    boss.life = 5.;
    let position = boss.position;
    place_hero(w, 0, position - Vec3::Z * 107., PI);
    equip(w, 0, 0x2738);
    let mut port = Port::default();
    for field in 1..480 {
        if at_gate && field == 275 {
            stand_at_gate(w);
        }
        port.update(Pad {
            buttons: if field == 10 { TRIANGLE } else { 0 },
            ..Pad::default()
        });
        advance(w, 0, &port)?;
        if w.mission.game.stage_events & (2 << slot) != 0 {
            break;
        }
    }
    assert_eq!(w.mission.game.stage_events, 2 << slot);
    Ok(())
}

fn restart(w: &mut World, slot: usize, victim: usize) -> Result<()> {
    let judgment = w.mission.game.judgment;
    let (fight, scene) = if matches!(w.mission.episode, 7 | 8) {
        // The second boss occupies roster slot 0, but uses checkpoint 2.
        (1, 4)
    } else {
        (slot, 2 + slot)
    };
    let continues = w.mission.score.continues;
    if victim == 0 {
        w.player.actor.life = 1.;
    } else {
        w.partner.as_mut().unwrap().player.actor.life = 1.;
    }
    equip(w, victim, 0x2736);
    let mut port = Port::default();
    for field in 1..800 {
        let g = &w.mission.game;
        if g.step == 2 && g.prompt_alpha >= 128. {
            assert_eq!(actor(w, victim).0.actor.life, 0.);
            if victim == 0 {
                assert_eq!(g.stage_events, 2 << slot);
            } else {
                // P2's mouse knocks P1 out of the block. The selected scene now
                // waits for P2, even though the stage flag is gone.
                let d = &w.story.as_ref().unwrap().director;
                assert_eq!(d.scene, scene);
                assert_eq!(d.wait_flags & 1, 1);
                assert_eq!(g.stage_events, 0);
            }
            let state = world_state(w)?;
            w.restore(state.decode::<WorldSnapshot>()?)?;
            port.update(Pad {
                buttons: CIRCLE,
                ..Pad::default()
            });
            advance(w, 0, &port)?;
        } else {
            port.update(Pad {
                buttons: if field == 2 { TRIANGLE } else { 0 },
                ..Pad::default()
            });
            advance(w, victim, &port)?;
        }
        if w.mission.score.continues != continues {
            break;
        }
    }
    assert_eq!(w.mission.score.continues, continues + 1);
    assert_eq!(w.mission.game.stage_events, 0);
    assert_eq!(w.mission.game.cutscene_status, 4);
    assert_eq!(w.story.as_ref().unwrap().director.wait_flags, 0);
    // 30 fields of Continue, then SetBossBattleStatus.
    for _ in 0..31 {
        advance(w, 0, &Port::default())?;
    }
    let g = &w.mission.game;
    assert_eq!(g.episode_step, 3 + 4 * fight as i32);
    assert_eq!(g.judgment, judgment);
    assert!(g.slots[fight + 1].active);
    assert!(!g.slots[2 - fight].active);
    let boss = &w.roster.get(slot).unwrap().unit.actor;
    assert_eq!(boss.life, boss.maximum_life);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_continue_at_final_gate() -> Result<()> {
    for (ep, first) in [(16, 0), (17, 1)] {
        let mut w = arena(ep)?;
        let mut port = Port::default();
        for slot in 0..2 {
            defeat(&mut w, slot, true)?;
            restart(&mut w, slot, first ^ slot)?;
            defeat(&mut w, slot, false)?;
            for field in 0..210 {
                scene_tick(&mut w, &mut port, field)?;
                let g = &w.mission.game;
                if slot == 0 && g.episode_step == 7 || g.completed_exit().is_some() {
                    break;
                }
            }
            if slot == 0 {
                assert_eq!(w.mission.game.episode_step, 7);
            }
        }
        assert_eq!(w.mission.score.boss_kills, 2);
        assert_eq!(w.story.as_ref().unwrap().director.scene, 4);
        assert_eq!(w.mission.game.next_episode, Some(100));
        assert_eq!(w.mission.game.completed_exit(), Some(Exit::Results));
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_continue_at_second_battle_exit() -> Result<()> {
    for (ep, victim) in [(7, 0), (8, 1)] {
        let mut w = opening_as(ep, Hero::Rin, 0)?;
        equip_hook(&mut w, 0);
        equip_hook(&mut w, 1);
        if ep == 8 {
            let pin = w
                .mission
                .items
                .items
                .iter()
                .find(|i| i.code == 10110)
                .unwrap()
                .body
                .position;
            w.edit_actor(1, tenchu_kurenai::world::ActorEdit::Move(pin))?;
            for _ in 0..100 {
                advance(&mut w, 1, &Port::default())?;
                if actor(&w, 1).0.actor.inventory.count(10110) != 0 {
                    break;
                }
            }
            assert_ne!(actor(&w, 1).0.actor.inventory.count(10110), 0);
        }

        // Cross G, bring the first boss under 30 HP and take H to
        // reach the second fight instead of the bypass on I.
        let mut port = Port::default();
        place_hero(&mut w, 0, Vec3::new(2650., -1350., -7950.), 0.);
        for field in 0..120 {
            scene_tick(&mut w, &mut port, field)?;
            if w.mission.game.episode_step == 3 {
                break;
            }
        }
        assert_eq!(w.mission.game.episode_step, 3);
        w.roster.get_mut(1).unwrap().unit.actor.life = 23.;
        for field in 0..55 {
            scene_tick(&mut w, &mut port, field)?;
        }
        place_hero(&mut w, 0, Vec3::new(14550., -1400., -950.), 0.);
        for field in 0..47 {
            scene_tick(&mut w, &mut port, field)?;
        }
        assert_eq!(w.mission.game.episode_step, 7);
        defeat(&mut w, 0, true)?;
        restart(&mut w, 0, victim)?;
        defeat(&mut w, 0, false)?;
        for field in 0..72 {
            scene_tick(&mut w, &mut port, field)?;
        }
        assert_eq!(w.mission.game.episode_step, 50);
        place_hero(&mut w, 0, Vec3::new(12250., -1400., -2350.), 0.);
        for field in 0..110 {
            scene_tick(&mut w, &mut port, field)?;
            if w.mission.game.completed_exit().is_some() {
                break;
            }
        }
        assert!(w.mission.score.undetected);
        assert_eq!(w.mission.score.boss_kills, 1);
        assert_eq!(
            w.mission.game.next_episode,
            Some(if ep == 8 { 10 } else { 9 })
        );
        assert_eq!(w.mission.game.completed_exit(), Some(Exit::Results));
    }
    Ok(())
}
