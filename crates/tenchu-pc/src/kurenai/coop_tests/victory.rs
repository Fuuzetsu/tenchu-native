use super::{Control, Hero, Pad, Port, RoundStatus, SQUARE, Vec3, World, arena, face_opponent};
use crate::kurenai::checkpoint_tests::world_state;
use tenchu_assets::Result;
use tenchu_kurenai::{checkpoint::WorldSnapshot, mission::HitEvent, world::ActorEdit};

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
fn kurenai_disc_boss_victory_camera() -> Result<()> {
    for (episode, victim, pose, end) in [(16, 0, 283, 438), (16, 1, 464, 619), (28, 1, 353, 532)] {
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
        for _ in 0..=273 {
            w.tick(&Port::default(), Control::default(), &mut || 7)?;
        }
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
