use super::super::{
    gates::scene_tick,
    mission_party,
    scoring::equip,
    traps::{actor, advance},
    traversal::equip_hook,
};
use super::{
    Control, Hero, Mission, Pad, Port, RoundStatus, SQUARE, Vec3, World, arena, face_opponent,
    place_hero,
};
use crate::kurenai::checkpoint_tests::world_state;
use std::f32::consts::PI;
use tenchu_assets::Result;
use tenchu_kurenai::input::{CIRCLE, TRIANGLE};
use tenchu_kurenai::{checkpoint::WorldSnapshot, mission::HitEvent, world::ActorEdit};

fn mouse_at_boss(ep: u8, coop: bool, owner: usize) -> Result<World> {
    let hero = Hero::for_episode(ep).unwrap();
    let mut w = mission_party(Mission::new(ep.into(), 0), true, 0, hero, coop);
    let mut port = Port::default();
    for field in 0..44 {
        scene_tick(&mut w, &mut port, field)?;
    }
    equip_hook(&mut w, 0);
    if coop {
        equip_hook(&mut w, 1);
    }
    if ep == 4 {
        // Approach the boss through route 92 and play the opening of the fight.
        place_hero(&mut w, 0, Vec3::new(4410., -1150., -6340.), PI);
        advance(&mut w, 0, &Port::default())?;
        for field in 0..140 {
            if w.mission.game.episode_step == 3 {
                break;
            }
            scene_tick(&mut w, &mut port, field)?;
        }
    }
    assert_eq!(w.mission.game.episode_step, 3);
    assert!(w.mission.game.slots[1].active);
    let boss = &mut w.roster.get_mut(0).unwrap().unit.actor;
    let target = boss.position;
    boss.life = 5.;
    w.player.actor.life = 1.;
    place_hero(&mut w, owner, target - Vec3::Z * 78., PI);
    if let Some(p) = w.partner.as_mut() {
        p.player.actor.life = 1.;
        place_hero(&mut w, 1 - owner, target + Vec3::X * 68., PI);
    }
    equip(&mut w, owner, 0x2736);
    Ok(w)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_boss_and_player_defeat() -> Result<()> {
    for (ep, coop, owner) in [(4, false, 0), (4, true, 0), (4, true, 1), (6, false, 0)] {
        let mut w = mouse_at_boss(ep, coop, owner)?;
        let mut port = Port::default();
        let mut poses = Vec::new();
        let mut returns = Vec::new();
        for t in 0..800 {
            port.update(Pad {
                buttons: if t == 10 {
                    TRIANGLE
                } else if w.mission.game.step == 2 && w.mission.game.prompt_alpha >= 128. {
                    CIRCLE
                } else {
                    0
                },
                ..Pad::default()
            });
            advance(&mut w, if t == 10 { owner } else { 0 }, &port)?;
            poses.extend(shots(&w, 42).into_iter().map(|id| (t, id)));
            returns.extend(shots(&w, 41).into_iter().map(|id| (t, id)));
            if t == 45 {
                assert_eq!(w.roster.get(0).unwrap().unit.actor.life, 0.);
                assert_eq!(w.player.actor.life, 0.);
                if let Some(p) = &w.partner {
                    assert_eq!(p.player.actor.life, 0.);
                }
            }
            if ep == 4 && t == 320 {
                // The attack list no longer includes BS07. Its action and
                // the heroes' wait for it survive a save during the pose.
                assert!(w.mission.combat.object(Some(0x100)).is_none());
                assert_eq!(w.roster.get(0).unwrap().unit.actor.action, 0x59);
                assert_eq!(w.mission.enemies.win_pose, Some(0x100));
                let state = world_state(&w)?;
                w.restore(state.decode::<WorldSnapshot>()?)?;
            }
            if w.mission.score.continues == 1 {
                break;
            }
        }
        assert_eq!(w.mission.score.continues, 1);
        for _ in 0..38 {
            port.update(Pad::default());
            advance(&mut w, 0, &port)?;
        }
        let boss = &w.roster.get(0).unwrap().unit.actor;
        if ep == 4 {
            if coop {
                assert_eq!(poses, [(242, 0x100)]);
                assert_eq!(returns, [(478, 0), (478, 1)]);
            } else {
                assert_eq!(poses, [(288, 0x100)]);
                assert_eq!(returns, [(524, 0)]);
            }
            // The restored boss can be captured alive by either hero.
            assert_eq!(boss.life, 20.);
            assert!(w.mission.game.slots[1].active);
            face_opponent(&mut w, owner, 0, 64.);
            let (hero, camera) = actor(&w, owner);
            let (x, y) = (camera.view().yaw - hero.actor.rotation.y).sin_cos();
            port.update(Pad {
                buttons: CIRCLE,
                left: [(127. + 127. * x) as u8, (127. + 127. * y) as u8],
                ..Pad::default()
            });
            advance(&mut w, owner, &port)?;
            assert_eq!(actor(&w, owner).0.actor.action, 0x44);
        } else {
            // EP6 released the battle checkpoint while the player was dying.
            assert!(poses.is_empty());
            assert_eq!(returns, [(287, 0)]);
            assert_eq!(boss.life, 0.);
            assert!(!w.mission.game.slots[1].active);
            place_hero(&mut w, 0, Vec3::new(600., -500., -7800.), 0.);
        }
        for field in 0..350 {
            scene_tick(&mut w, &mut port, field)?;
            if w.mission.game.next_episode.is_some() {
                break;
            }
        }
        if ep == 4 {
            assert_eq!(w.story.as_ref().unwrap().director.scene, 2);
        }
        assert_eq!(
            w.mission.game.next_episode,
            Some(if ep == 4 { 5 } else { 8 })
        );
        assert_eq!(w.mission.score.boss_kills, 1);
        assert_eq!(w.mission.evaluation.combat_kills, 1);
    }
    Ok(())
}

pub(super) fn shots(w: &World, mode: u8) -> Vec<usize> {
    w.mission
        .hit_events
        .iter()
        .filter_map(|event| match *event {
            HitEvent::TechCamera {
                actor, mode: id, ..
            } if mode == id => Some(actor),
            _ => None,
        })
        .collect()
}

// On these two boss transitions only TechCam adds a Timer 0 read. Compare
// the same field with its request disabled, then restore and run both views.
pub(super) fn shared_shot(w: &mut World, second: &Port) -> Result<()> {
    let counts = |w: &mut World| -> Result<usize> {
        let mut reads = 0;
        w.tick_coop(
            [&Port::default(), second],
            [Control::default(); 2],
            &mut || {
                reads += 1;
                7
            },
        )?;
        Ok(reads)
    };
    let before = world_state(w)?;
    w.mission.tech_camera_enabled = false;
    let ordinary = counts(w)?;
    w.restore(before.decode::<WorldSnapshot>()?)?;
    assert_eq!(counts(w)?, ordinary + 1);
    let p = w.partner.as_ref().unwrap();
    assert!(w.camera.scripted() && p.camera.scripted());
    assert_eq!(w.camera.view().eye, p.camera.view().eye);
    assert_eq!(w.camera.view().target, p.camera.view().target);
    Ok(())
}

fn victory(w: &World, slot: usize) {
    let c = &w.roster.get(slot).unwrap().unit.actor;
    assert_eq!(w.mission.current_boss().unwrap().id, c.id);
    assert_eq!(w.mission.enemies.win_pose, Some(c.id));
    assert_eq!((c.action, c.motion), (0x59, 2));
    assert_eq!(shots(w, 42), [c.id]);
    assert!(w.camera.scripted());
    if let Some(p) = &w.partner {
        assert!(p.camera.scripted());
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_bowgun_bolt_during_boss_camera() -> Result<()> {
    for victim in 0..2 {
        for loss in [49, 136] {
            let mut w = arena(28);
            let pos = w.roster.get(1).unwrap().unit.actor.stage_position;
            let floor = w.floor_below(pos + Vec3::new(150., -180., -160.)).unwrap();
            w.edit_actor(victim, ActorEdit::Move(floor))?;
            face_opponent(&mut w, 1 - victim, 0, 110.);
            [&mut w.player, &mut w.partner.as_mut().unwrap().player][victim]
                .actor
                .life = 1.;

            // BS05 fires overhead. BS04 tracks the other hero as the bolt falls.
            let gunner = &mut w.roster.get_mut(1).unwrap().unit.actor;
            gunner.flags |= 0x80008000;
            gunner.target = Some(victim);
            gunner.behavior_state = 17;
            gunner.change_action(0x38);
            w.mission.enemy_control |= 1;
            let mut cameras = Vec::new();
            let early = loss == 49;
            for t in 0..=if early { 499 } else { 139 } {
                if t == loss {
                    w.edit_actor(0x101, ActorEdit::Defeat)?;
                    w.mission.enemy_control &= !1;
                }
                w.tick(&Port::default(), Control::default(), &mut || 7)?;
                for event in &w.mission.hit_events {
                    if let HitEvent::TechCamera { actor, mode, .. } = *event {
                        cameras.push((t, actor, mode));
                    }
                }
                let p = w.partner.as_ref().unwrap();
                let heroes = [&w.player, &p.player];
                let hidden = early && (59..=325).contains(&t);
                assert_eq!(heroes.map(|hero| hero.model.skipped_request), [hidden; 2]);
                if t == 128 {
                    assert_eq!(heroes[victim].actor.life, 0.);
                    assert_eq!(w.round.as_ref().unwrap().status, RoundStatus::Defeated);
                    let snap = world_state(&w)?;
                    w.restore(snap.decode::<WorldSnapshot>()?)?;
                } else if early && t == 326 {
                    // Victory interrupts the reserved shot before its last cut.
                    assert_eq!(w.mission.enemies.win_pose, Some(0x100));
                    assert_eq!(w.mission.game.flags & 1, 0);
                    assert!(!w.camera.scripted() && !p.camera.scripted());
                }
            }
            if early {
                assert_eq!(cameras, [(58, 0x100, 53), (499, victim, 41)]);
                bowgun_rematch(&mut w, victim)?;
            } else {
                // The actor has already died. BS04 must wait for that camera.
                assert_eq!(cameras, [(128, victim, 36)]);
                assert_eq!(w.mission.enemy_control & 0x30, 0x10);
            }
        }
    }
    Ok(())
}

fn bowgun_rematch(w: &mut World, victim: usize) -> Result<()> {
    let mut port = Port::default();
    for _ in 0..640 {
        if w.mission.game.episode_step == 700 {
            port.digital.pressed = tenchu_kurenai::input::START;
        }
        w.tick(&port, Control::default(), &mut || 7)?;
        let round = w.round.as_ref().unwrap();
        if round.loss_choice(&w.mission).is_some() {
            w.restart_round(false)?;
            port = Port::default();
        } else if round.status == RoundStatus::Fighting {
            break;
        }
    }
    assert_eq!(w.round.as_ref().unwrap().status, RoundStatus::Fighting);
    face_opponent(w, victim, 1, 64.);
    for t in 0..=17 {
        if t == 16 {
            w.edit_actor(0x101, ActorEdit::Defeat)?;
        }
        w.tick(&port, Control::default(), &mut || 7)?;
    }
    // A discarded second-player death camera cannot block this match.
    assert_eq!(shots(w, 53), [0x100]);
    assert!(w.camera.scripted() && w.partner.as_ref().unwrap().camera.scripted());
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_teleport_during_boss_event() -> Result<()> {
    for (moved, target, coop) in [(0, 0, false), (1, 1, true), (1, 0, true), (0, 1, true)] {
        let mut w = super::arena_players(28, Hero::Ayame, coop);
        face_opponent(&mut w, target, 1, 64.);
        let pos = w.roster.get(1).unwrap().unit.actor.position;
        let at = w.floor_below(pos + Vec3::new(80., -120., -75.)).unwrap();
        w.edit_actor(0x101, ActorEdit::Defeat)?;
        let view = |w: &World| {
            let (hero, camera) = if moved == 0 {
                (&w.player, &w.camera)
            } else {
                let p = w.partner.as_ref().unwrap();
                (&p.player, &p.camera)
            };
            (
                camera.scripted(),
                hero.model.skipped_request,
                camera.view().eye,
            )
        };
        for t in 0..=490 {
            if t == 80 {
                let before = view(&w);
                assert!(before.0 && before.1);
                w.edit_actor(moved, ActorEdit::Move(at))?;
                assert_eq!(view(&w), before);
                let snap = world_state(&w)?;
                w.restore(snap.decode::<WorldSnapshot>()?)?;
                assert_eq!(view(&w), before);
            } else if t == 490 {
                // A stale reservation blocks all later local techniques.
                let hero = if moved == 0 {
                    &mut w.player
                } else {
                    &mut w.partner.as_mut().unwrap().player
                };
                hero.actor.life = 0.;
                hero.actor.change_action(0x20);
            }
            w.tick(&Port::default(), Control::default(), &mut || 7)?;
            if t == 481 {
                assert_eq!(w.mission.game.fade.view_alpha(moved).round(), 119.);
            } else if t == 482 {
                let (script, skipped, _) = view(&w);
                assert!(!script && !skipped);
            }
        }
        assert_eq!(shots(&w, 34), [moved]);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_boss_event_with_f1_copies() -> Result<()> {
    enum Original {
        Waiting,
        Attacking,
        Finished,
        Retired,
    }
    use Original::*;

    for original in [Waiting, Attacking, Finished, Retired] {
        let mut w = arena(28);
        let boss = w.roster.get(0).unwrap();
        let template = boss.state.placement;
        let pos = boss.unit.actor.position;
        let at = w.floor_below(pos + Vec3::new(150., -120., -15.)).unwrap();
        let copy = w.spawn_actor(template, at, 0, &mut || 7)?;
        face_opponent(&mut w, 1, 1, 64.);
        let mut requests = Vec::new();
        let owner = if matches!(original, Waiting | Attacking) {
            0x100
        } else {
            copy
        };
        for t in 0..=210 {
            match t {
                10 => match original {
                    Waiting => (),
                    Attacking => w.roster.get_mut(0).unwrap().unit.actor.change_action(0x35),
                    Finished => w.roster.get_mut(0).unwrap().unit.actor.guard.mode = 46,
                    Retired => assert!(w.roster.kill_enemy(0)),
                },
                16 => w.edit_actor(0x101, ActorEdit::Defeat)?,
                48 => w.edit_actor(copy, ActorEdit::Remove)?,
                _ => (),
            }
            w.tick(&Port::default(), Control::default(), &mut || 7)?;
            requests.extend(shots(&w, 53));
            if w.mission.enemy_control & 0x20 != 0 {
                assert_eq!(w.mission.master.play_stop, Some((owner, 0x41)));
            }
            if t == 47 {
                let snap = world_state(&w)?;
                w.restore(snap.decode::<WorldSnapshot>()?)?;
            }
            if t == 49 && owner == copy {
                // Retirement changes the action, then the master releases
                // the stop before the retired slot leaves the roster.
                assert_eq!(w.mission.enemy_control & 0x20, 0);
                assert_eq!(w.mission.game.flags & 1, 0);
                assert!(!w.camera.scripted() && !w.player.model.skipped_request);
                assert!(w.roster.get(copy - 0x100).is_some());
            }
        }
        assert_eq!(requests, [owner]);
        assert!(w.roster.get(copy - 0x100).is_none());
        let playing = owner == 0x100;
        assert_eq!(w.mission.game.flags & 1 != 0, playing);
        assert_eq!(w.camera.scripted(), playing);
        assert_eq!(w.partner.as_ref().unwrap().camera.scripted(), playing);
        assert_eq!(w.player.model.skipped_request, playing);
        assert_eq!(
            w.partner.as_ref().unwrap().player.model.skipped_request,
            playing
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_boss_victory_camera() -> Result<()> {
    for (episode, victim, pose, end) in [(16, 0, 283, 438), (16, 1, 464, 619), (28, 1, 307, 486)] {
        let mut w = if episode == 16 {
            let mut w = super::super::party(
                episode,
                false,
                0,
                Hero::for_episode(episode).unwrap(),
                victim == 1,
            );
            for _ in 0..4 {
                w.tick(&Port::default(), Control::default(), &mut || 7)?;
            }
            w.mission.game.cutscene_status = 4;
            w.mission.game.flags &= !9;
            w.mission.enemy_control &= !1;
            w.mission.game.judgment = 3;
            w.tick(&Port::default(), Control::default(), &mut || 7)?;
            let pos = w.roster.get(0).unwrap().unit.actor.position;
            w.edit_actor(victim, ActorEdit::Move(pos + Vec3::X * 150.))?;
            w
        } else {
            arena(episode)
        };
        face_opponent(&mut w, victim, 0, 128.);
        let hero = if victim == 0 {
            &mut w.player
        } else {
            &mut w.partner.as_mut().unwrap().player
        };
        hero.actor.life = 1.;
        let boss = &mut w.roster.get_mut(0).unwrap().unit.actor;
        boss.target = Some(victim);
        if episode == 28 {
            // The archer has more HP than the boss landing the lethal blow.
            boss.life = 20.;
            boss.update_contact(&mut w.mission.combat, false);
        }
        for t in 0..=end {
            w.tick(&Port::default(), Control::default(), &mut || 7)?;
            if t == pose {
                victory(&w, usize::from(episode == 28));
                let hero = if victim == 0 {
                    &w.player
                } else {
                    &w.partner.as_ref().unwrap().player
                };
                assert_eq!(hero.actor.damage.owner, Some(0x100));
                let snap = world_state(&w)?;
                w.restore(snap.decode::<WorldSnapshot>()?)?;
            } else {
                assert!(shots(&w, 42).is_empty());
            }
            if t < end {
                assert!(shots(&w, 41).is_empty());
            }
        }
        assert_eq!(shots(&w, 41), [victim]);
        assert_eq!(w.mission.enemies.win_pose, None);
        assert_eq!(w.camera.scripted(), victim == 0);
        if let Some(p) = &w.partner {
            assert!(p.camera.scripted());
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_boss_victory_and_interruption() -> Result<()> {
    for (victim, both) in [(0, false), (1, false), (0, true)] {
        let mut w = arena(21);
        for i in 0..2 {
            if i == victim || both {
                face_opponent(&mut w, i, 0, 128.);
                [&mut w.player, &mut w.partner.as_mut().unwrap().player][i]
                    .actor
                    .life = 1.;
            }
        }
        let boss = &mut w.roster.get_mut(0).unwrap().unit.actor;
        boss.target = Some(victim);
        boss.change_action(0x35);
        for _ in 0..273 {
            w.tick(&Port::default(), Control::default(), &mut || 7)?;
        }
        shared_shot(&mut w, &Port::default())?;
        victory(&w, 0);
        let before = world_state(&w)?;
        let survivor = 1 - victim;
        let start = [&w.player, &w.partner.as_ref().unwrap().player][survivor]
            .actor
            .position;
        let mut ports = [Port::default(), Port::default()];
        for t in 1..=270 {
            ports[survivor].update(Pad {
                left: if (2..=16).contains(&t) {
                    [127, 0]
                } else {
                    [127, 127]
                },
                buttons: if t == 19 { SQUARE } else { 0 },
                ..Default::default()
            });
            w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)?;
            assert!(shots(&w, 42).is_empty());
            let p = w.partner.as_ref().unwrap();
            if t == 20 && !both {
                let c = &([&w.player, &p.player][survivor].actor);
                assert!(c.position.distance(start) > 20.);
                assert_eq!(c.action, 0x33);
                assert!(p.camera.scripted() && w.camera.scripted());
            }
            if t == 269 {
                let owners = if both { vec![0, 1] } else { vec![victim] };
                assert_eq!(shots(&w, 41), owners);
                assert_eq!(w.camera.scripted(), both || victim == 0);
                assert_eq!(p.camera.scripted(), both || victim == 1);
            }
        }
        assert_eq!(w.mission.game.episode_step, 700);
        if both {
            continue;
        }

        // A strike during the pose ends the wait early. The team has
        // already lost and cannot convert that hit into a clear.
        w.restore(before.decode::<WorldSnapshot>()?)?;
        let mut ports = [Port::default(), Port::default()];
        for t in 1..=37 {
            if t == 19 {
                let boss = &mut w.roster.get_mut(0).unwrap().unit.actor;
                boss.life = 1.2;
                boss.guard.enabled = false;
                boss.update_contact(&mut w.mission.combat, false);
                face_opponent(&mut w, survivor, 0, 64.);
            }
            ports[survivor].update(Pad {
                buttons: if t == 19 { SQUARE } else { 0 },
                ..Default::default()
            });
            w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)?;
        }
        assert_eq!(w.roster.get(0).unwrap().unit.actor.life, 0.);
        assert_eq!(w.mission.enemies.win_pose, None);
        assert_eq!(w.mission.game.episode_step, 700);
        assert_eq!(w.round.as_ref().unwrap().status, RoundStatus::Defeated);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_staggered_boss_loss() -> Result<()> {
    for episode in [21, 27] {
        for first in 0..2 {
            let second = 1 - first;
            let mut w = arena(episode);
            face_opponent(&mut w, first, 0, 128.);
            face_opponent(&mut w, second, usize::from(episode == 27), 128.);
            w.player.actor.life = 1.;
            w.partner.as_mut().unwrap().player.actor.life = 1.;
            let boss = &mut w.roster.get_mut(0).unwrap().unit.actor;
            boss.target = Some(first);
            let (pose, restore, loss) = if episode == 21 {
                boss.change_action(0x35);
                (273, 273, 543)
            } else {
                w.roster.get_mut(1).unwrap().unit.actor.target = Some(second);
                (257, 447, 451)
            };
            let mut poses = Vec::new();
            let mut returns = Vec::new();
            for t in 0..=loss {
                if episode == 21 && t == 30 {
                    // One sweep catches the second hero a field later.
                    let heroes = [&mut w.player, &mut w.partner.as_mut().unwrap().player];
                    heroes[second].actor.damage.invulnerable = 2;
                }
                w.tick(&Port::default(), Control::default(), &mut || 7)?;
                poses.extend(shots(&w, 42).into_iter().map(|id| (t, id)));
                returns.extend(shots(&w, 41).into_iter().map(|id| (t, id)));
                if t == restore {
                    // The second callback can arrive during the pose or
                    // after the first hero has left the shared view.
                    let save = world_state(&w)?;
                    w.restore(save.decode::<WorldSnapshot>()?)?;
                }
            }
            assert_eq!(poses, [(pose, 0x100)]);
            if episode == 21 {
                assert_eq!(returns, [(542, 0), (542, 1)]);
            } else {
                assert_eq!(returns, [(436, first), (450, second)]);
            }
            assert_eq!(w.mission.game.episode_step, 700);
            assert!(w.camera.scripted() && w.partner.as_ref().unwrap().camera.scripted());
        }
    }
    Ok(())
}
