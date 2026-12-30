use super::*;
use tenchu_kurenai::game::{Exit, Screen};

pub(super) fn running(episode: u8) -> World {
    let mut w = load(episode);
    for _ in 0..4 {
        w.tick(&Default::default(), Default::default(), &mut || 7)
            .unwrap();
    }
    w
}

fn next(w: &World) -> u8 {
    w.mission
        .next_episode(&w.roster, &w.player.actor, w.partner.as_deref())
        .unwrap()
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_story_routes() {
    let mut w = running(0);
    assert_eq!(next(&w), 1);
    for i in 0..w.roster.slot_count() {
        if let Some(e) = w.roster.get_mut(i)
            && e.unit.actor.model_resource != 16
        {
            e.unit.actor.life = 0.;
        }
    }
    assert_eq!(next(&w), 2);
    w.mission.game.end = Some(Exit::Results);
    w.tick(&Default::default(), Default::default(), &mut || 7)
        .unwrap();
    assert_eq!(w.mission.game.screen, Screen::Leaving(Exit::Results));
    assert_eq!(w.mission.game.next_episode, Some(2));

    let mut w = running(6);
    w.mission.score.undetected = false;
    assert_eq!(next(&w), 7);
    w.mission.score.undetected = true;
    assert_eq!(next(&w), 8);
    for id in [7, 8] {
        let mut w = running(id);
        assert_eq!(next(&w), 9);
        assert!(w.player.actor.inventory.add(0x277e, 1));
        assert_eq!(next(&w), 10);
    }
    for (id, alive, dead) in [(12, 14, 13), (15, 16, 17)] {
        let mut w = running(id);
        let slot = if id == 12 {
            0
        } else {
            (0..w.roster.slot_count())
                .find(|&i| {
                    w.roster
                        .get(i)
                        .is_some_and(|e| e.unit.actor.model_resource == 13)
                })
                .unwrap()
        };
        w.roster.get_mut(slot).unwrap().unit.actor.life = 0.;
        assert_eq!(next(&w), alive);
        w.roster.get_mut(slot).unwrap().unit.actor.action_flags |= 0x20;
        assert_eq!(next(&w), dead);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_boss_continue() {
    let mut w = running(15);
    let slot = (0..w.roster.slot_count())
        .find(|&i| {
            w.roster
                .get(i)
                .is_some_and(|e| e.unit.actor.model_resource == 13)
        })
        .unwrap();
    let e = w.roster.get_mut(slot).unwrap();
    let c = &mut e.unit.actor;
    let point = tenchu_assets::kurenai::Start {
        position: c.position.into(),
        yaw: e.unit.model.angles.y,
    };
    let health = c.life;
    assert_ne!(health, w.player.actor.life);
    let m = &mut w.mission;
    m.difficulty = 0;
    m.game.cutscene_status = 4;
    m.game.save(0, w.player.actor.id, w.stage.start);
    m.game.save(1, c.id, point);
    c.life = 2.;
    c.position.x += 500.;
    e.state.think_time = 37;
    e.state.sleep = true;
    w.player.actor.life = 0.;
    w.player.actor.flags |= 0x10000000;
    m.tick_story_control(&w.stage, &w.data, &mut w.player, &Default::default())
        .unwrap();
    m.game.step = 50;
    m.game.fade.remaining = -1;
    w.tick(&Default::default(), Default::default(), &mut || 7)
        .unwrap();
    let e = w.roster.get(slot).unwrap();
    assert_eq!(e.unit.actor.life, health);
    assert_eq!(e.unit.actor.position.to_array(), point.position);
    assert_eq!(e.state.think_time, 0);
    assert_eq!(w.mission.score.continues, 1);
    assert!(!w.mission.game.slots[1].active);
}

fn advance(w: &mut World) {
    w.tick(&Default::default(), Default::default(), &mut || 7)
        .unwrap();
}

fn start_battle(episode: u8) -> World {
    let mut w = running(episode);
    assert_eq!(w.mission.game.episode_step, 2, "episode {episode}");
    let slot = w.mission.game.targets[0].unwrap();
    assert!(w.roster.get(slot).unwrap().state.sleep);
    w.mission.game.cutscene_status = 4;
    w.mission.game.flags &= !9;
    w.mission.enemy_control &= !1;
    w.mission.game.judgment = if episode == 16 { 3 } else { 2 };
    advance(&mut w);
    assert!(!w.roster.get(slot).unwrap().state.sleep);
    assert_eq!(w.mission.game.battle_step, 2);
    assert!(w.mission.game.slots[1].active);
    w
}

fn boss(w: &mut World, n: usize) -> &mut tenchu_kurenai::character::Character {
    let slot = w.mission.game.targets[n].unwrap();
    &mut w.roster.get_mut(slot).unwrap().unit.actor
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_battle_ends() {
    let mut w = start_battle(0);
    assert_eq!(w.mission.boss_status[0], 0);
    boss(&mut w, 0).life = 30.;
    advance(&mut w);
    assert_eq!(w.mission.game.stage_events, 0);
    w.mission.game.shift_locks = 1;
    boss(&mut w, 0).life = 29.;
    advance(&mut w);
    assert_eq!(w.mission.game.stage_events, 0);
    w.mission.game.shift_locks = 0;
    advance(&mut w);
    assert_eq!(w.mission.game.stage_events, 1);
    w.mission.game.cutscene_status = 0;
    advance(&mut w);
    assert_eq!(w.mission.game.episode_step, 5);
    assert_ne!(boss(&mut w, 0).action_flags2 & 0x800000000, 0);

    for id in [13, 14] {
        let mut w = start_battle(id);
        assert_eq!(w.mission.boss_status[7], 0);
        assert!(w.mission.game.slots[2].active);
        boss(&mut w, 0).action_flags |= 0x20;
        advance(&mut w);
        assert_eq!(w.mission.game.stage_events, 0);
        boss(&mut w, 1).action_flags |= 0x20;
        advance(&mut w);
        assert_eq!(w.mission.game.stage_events, 1);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_timed_battle() {
    for defeated in [true, false] {
        let mut w = start_battle(15);
        let g = &mut w.mission.game;
        assert_eq!((g.mode_timer.tenths, g.mode_timer.frames), (600, 1));
        g.paused = true;
        g.mode_timer.tenths = 1;
        g.mode_timer.frames = 5;
        advance(&mut w);
        assert_eq!(w.mission.game.mode_timer.frames, 5);
        w.mission.game.paused = false;
        if defeated {
            boss(&mut w, 0).life = 0.;
        }
        advance(&mut w);
        assert_eq!(w.mission.game.mode_timer.tenths, 0);
        assert_eq!(w.mission.game.episode_step, if defeated { 5 } else { 50 });
        if defeated {
            boss(&mut w, 0).action_flags |= 0x20;
        }
        advance(&mut w);
        assert_eq!(w.mission.game.stage_events, if defeated { 2 } else { 1 });
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_battle_branches() {
    for episode in [7, 8] {
        let mut w = start_battle(episode);
        assert!(!w.mission.game.slots[2].active);
        boss(&mut w, 0).life = 29.;
        advance(&mut w);
        assert_eq!(w.mission.game.stage_events, 1);
        w.mission.game.cutscene_status = 0;
        w.mission.game.judgment = if episode == 7 { 4 } else { 6 };
        advance(&mut w);
        assert!(!w.mission.game.slots[1].active);
        if episode == 7 {
            assert_eq!(w.mission.game.episode_step, 6);
            w.mission.game.cutscene_status = 4;
            advance(&mut w);
            assert!(w.mission.game.slots[2].active);
            assert_eq!(w.mission.game.battle_step, 6);
            boss(&mut w, 1).action_flags |= 0x20;
            advance(&mut w);
            assert_eq!(w.mission.game.stage_events, 3);
            w.mission.game.cutscene_status = 0;
            advance(&mut w);
        }
        assert_eq!(w.mission.game.episode_step, 50);
        w.mission.game.judgment = 7;
        advance(&mut w);
        assert_eq!(
            (w.mission.game.episode_step, w.mission.game.fade.remaining),
            (51, 14)
        );
        for _ in 0..15 {
            advance(&mut w);
        }
        assert_eq!(w.mission.game.screen, Screen::Playing);
        advance(&mut w);
        assert_eq!(w.mission.game.screen, Screen::Leaving(Exit::Results));
    }
    for episode in [16, 17] {
        let mut w = start_battle(episode);
        assert_eq!(w.mission.boss_status[9], 0);
        boss(&mut w, 0).action_flags |= 0x20;
        advance(&mut w);
        assert_eq!(w.mission.game.stage_events, 2);
        w.mission.game.cutscene_status = 0;
        advance(&mut w);
        assert_eq!(w.mission.game.episode_step, 6);
        w.mission.game.judgment += 1;
        advance(&mut w);
        assert_eq!(w.mission.boss_status[10], 0);
        assert_eq!(w.mission.game.battle_step, 6);
        assert!(!w.mission.game.slots[1].active);
        assert!(w.mission.game.slots[2].active);
        boss(&mut w, 1).action_flags |= 0x20;
        advance(&mut w);
        assert_eq!(w.mission.game.stage_events, 6);
        assert_eq!(w.mission.game.episode_step, 10);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_elimination() {
    let mut w = running(2);
    assert_eq!(w.mission.game.episode_step, 2);
    let count = w.mission.game.elimination.count;
    assert!(count > 1);
    w.mission.game.paused = true;
    for i in 0..w.roster.slot_count() {
        if let Some(enemy) = w.roster.get_mut(i) {
            enemy.unit.actor.life = 0.;
            enemy.state.sleep = true;
        }
    }
    advance(&mut w);
    assert_eq!(w.mission.game.judgment, 2);
    assert_eq!(w.mission.game.episode_step, 3);
    assert_eq!(w.mission.game.elimination.fading, Some(count - 1));
    for i in 0..w.roster.slot_count() {
        if let Some(enemy) = w.roster.get_mut(i) {
            enemy.unit.actor.action_flags |= 0x20;
        }
    }
    advance(&mut w);
    assert_eq!(w.mission.game.elimination.delay, 180);
    w.mission.game.paused = false;
    for _ in 0..180 {
        advance(&mut w);
    }
    assert_eq!(w.mission.game.elimination.delay, 0);
    assert_eq!(w.mission.game.episode_step, 4);
    let start = w.player.actor.position;
    w.player.actor.position = glam::Vec3::new(4750., -500., -1350.);
    w.streaming
        .tick(&w.stage, &w.data, &mut w.player, &mut w.mission, false)
        .unwrap();
    w.player.actor.position = start;
    assert_eq!(w.mission.game.stage_read_status, 4);
    advance(&mut w);
    assert_eq!(w.mission.game.episode_step, 5);
    assert_eq!(w.mission.game.stage_events, 0);
    for _ in 0..50 {
        advance(&mut w);
        if w.mission.game.stage_events != 0 {
            break;
        }
    }
    assert_eq!(w.mission.game.stage_events & 1, 1);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_three_bosses() {
    for all in [true, false] {
        let mut w = running(12);
        assert_eq!(w.mission.game.targets[..3], [Some(0), Some(1), Some(2)]);
        assert_eq!(w.mission.game.episode_step, 3);
        assert!(w.mission.game.slots[..4].iter().all(|s| s.active));
        for i in 3..w.roster.slot_count() {
            if let Some(e) = w.roster.get(i) {
                assert!(e.state.sleep);
            }
        }
        for i in usize::from(!all)..3 {
            let c = boss(&mut w, i);
            c.life = 0.;
            c.action_flags |= 0x20;
            w.roster.get_mut(i).unwrap().state.sleep = true;
        }
        advance(&mut w);
        assert_eq!(w.mission.game.episode_step, if all { 10 } else { 4 });
        advance(&mut w);
        if all {
            assert_eq!(w.mission.game.episode_step, 11);
            assert_eq!(w.mission.game.judgment, 1);
            assert_eq!(w.mission.game.cutscene_status & 4, 0);
            assert_eq!(w.player.actor.position.to_array(), w.stage.start.position);
        }
        for _ in 0..16 {
            advance(&mut w);
        }
        if !all {
            assert_eq!(w.mission.game.episode_step, 6);
            assert_eq!(w.mission.game.stage_events, 1);
            w.mission.game.cutscene_status = 0;
            advance(&mut w);
        }
        assert_eq!(w.mission.game.episode_step, 100);
        assert!(w.mission.game.slots[1..4].iter().all(|s| !s.active));
        for i in 3..w.roster.slot_count() {
            if let Some(e) = w.roster.get(i) {
                assert!(!e.state.sleep);
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_pursuit_camera() {
    let mut w = running(3);
    assert_eq!(w.mission.game.episode_step, 3);
    w.mission.game.judgment = 1;
    let slot = w.mission.game.targets[1].unwrap();
    boss(&mut w, 1).status_time = 1;
    advance(&mut w);
    assert_eq!(w.mission.game.episode_step, 4);
    assert_eq!(w.mission.game.prompt_flags, 3);
    assert_eq!(w.mission.game.message_alpha, 25.6);
    let a = &mut w.roster.get_mut(slot).unwrap().unit;
    let point = glam::Vec3::new(4145., -1010., -6340.);
    a.model.set_position(point);
    a.actor.position = point;
    a.actor.stage_position = point;
    let observer = point - glam::Vec3::Z * 220.;
    w.player.actor.position = observer;
    w.player.actor.stage_position = observer;
    w.player.model.set_position(observer);
    assert!(w.stage.object_visible(observer.into(), point.into()));
    advance(&mut w);
    assert_eq!(w.mission.game.episode_step, 5);
    assert_eq!(w.mission.game.flags & 9, 9);
    advance(&mut w);
    assert!(w.mission.game.event_active);
    assert_eq!(w.mission.game.event_slot, Some(slot));
    assert!(w.camera.scripted());
    let frame = w.player.model.frame;
    let target_frame = w.roster.get(slot).unwrap().unit.model.frame;
    let eye = w.camera.view().eye;
    for i in 1..=121 {
        advance(&mut w);
        assert_eq!(w.player.model.frame, frame);
        assert_eq!(w.camera.scripted(), i < 121);
        if i == 5 {
            assert_ne!(w.camera.view().eye, eye);
            assert_ne!(w.roster.get(slot).unwrap().unit.model.frame, target_frame);
        }
    }
    advance(&mut w);
    assert!(!w.mission.game.event_active);
    assert_eq!(w.mission.game.judgment, 2);
    assert_eq!(
        boss(&mut w, 1).position.to_array(),
        [4351., -1010., -5945.3]
    );
    assert!(w.roster.get(slot).unwrap().state.sleep);
    advance(&mut w);
    assert_eq!(w.mission.game.event_slot, None);
    assert_eq!(w.mission.game.episode_step, 8);
    w.mission.game.cutscene_status = 4;
    advance(&mut w);
    assert_eq!(w.mission.game.episode_step, 9);
    boss(&mut w, 0).action_flags |= 0x20;
    advance(&mut w);
    assert_eq!(w.mission.game.stage_events, 2);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_cutscene_wait() {
    use tenchu_kurenai::cutscene::{Director, Phase};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut w = running(0);
    let m = &mut w.mission;
    let mut task = Director::new(assets.cutscenes(0).unwrap(), m).unwrap();
    let mut step = |t: &mut Director, m: &mut Mission| {
        t.tick_start(m, &mut w.roster, &w.stage, &w.player, None, false)
            .unwrap()
    };
    assert_eq!(task.phase, Phase::Waiting);
    m.game.cutscene_mode = 1;
    m.game.judgment = 1;
    m.game.stage_events = 1;
    m.game.shift_locks = 1;
    step(&mut task, m);
    assert_eq!(m.game.stage_events, 0);
    assert_eq!(task.scene, 1);
    assert_eq!((task.wait_flags, m.game.cutscene_status), (1, 0x200));
    m.game.shift_locks = 0;
    step(&mut task, m);
    assert_eq!((task.wait_flags, m.game.cutscene_status), (0, 0));
    assert!(m.in_cutscene && m.game.timer_stopped);
    assert_eq!(m.game.flags & 9, 9);
    assert_eq!(task.phase, Phase::Fade);
    for _ in 0..16 {
        step(&mut task, m);
        assert_eq!(task.phase, Phase::Fade);
        m.game.fade.tick(false);
    }
    step(&mut task, m);
    assert_eq!(task.phase, Phase::ReadScene);
    step(&mut task, m);
    m.game.stage_read_status = 2;
    step(&mut task, m);
    assert_eq!(task.phase, Phase::ReadVoice);
    assert_eq!(m.game.cutscene_status, 1);
    m.game.stage_read_status = 1;
    m.game.music_busy = true;
    for index in 0..2 {
        m.game.requests.clear();
        step(&mut task, m);
        assert!(matches!(task.phase, Phase::ReadCutBank(_)));
        assert_eq!(
            m.game.requests.iter().any(|r| matches!(
                r,
                tenchu_kurenai::game::Request::Audio(tenchu_kurenai::audio::Event::Cutscene { .. })
            )),
            index == 0
        );
    }
    m.game.requests.clear();
    step(&mut task, m);
    assert_eq!(
        m.game.requests,
        [tenchu_kurenai::game::Request::Audio(
            tenchu_kurenai::audio::Event::BeginScene
        )]
    );
    assert_eq!(task.phase, Phase::PrepareMusic);
    assert_eq!(task.music, None);
    m.game.music_busy = false;
    step(&mut task, m);
    assert_eq!(task.music, Some(28));
    assert_eq!(task.phase, Phase::WaitMusic);
    m.game.music_busy = true;
    m.game.requests.clear();
    step(&mut task, m);
    assert_eq!(task.phase, Phase::WaitMusic);
    assert!(m.game.requests.is_empty());
    m.game.music_busy = false;
    step(&mut task, m);
    assert_eq!(task.phase, Phase::Initialize);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_exit_freezes_score_then_waits_for_stage_event_and_camera() {
    use tenchu_kurenai::mission::HitEvent;

    let mut w = running(0);
    let tick = |w: &mut World| {
        w.tick(&Default::default(), Default::default(), &mut || 7)
            .unwrap();
    };
    assert!(w.player.actor.inventory.add(10008, 1));
    w.mission.stage_ticks = 958;
    w.mission.score.start_detection(0, 0);
    w.mission.game.end = Some(Exit::Results);
    tick(&mut w);
    assert_eq!(w.mission.game.screen, Screen::Leaving(Exit::Results));
    assert_eq!((w.mission.stage_ticks, w.mission.score.elapsed), (959, 0));
    w.player.actor.poison_duration = 160;
    w.player.actor.poison_flags = 3;
    tick(&mut w);
    let m = &w.mission;
    assert_eq!(m.game.fade.remaining, 59);
    assert_eq!(m.game.flags & 9, 9);
    assert_eq!(
        (m.score.elapsed, m.score.detected, m.score.penalty_seconds),
        (960, 960, 1)
    );
    assert_eq!(
        (w.player.actor.poison_duration, w.player.actor.poison_flags),
        (0, 0)
    );

    w.mission.game.player_pauses = 2;
    for _ in 0..60 {
        tick(&mut w);
        assert_eq!(w.mission.game.player_pauses, 0);
        assert_eq!(w.mission.game.step, 200);
    }
    assert!(w.mission.game.fade.finished());
    assert_eq!(w.mission.game.fade.alpha, 128.);
    // STG00 event 1 queues a read of the already resident block in bank 2.
    let start = w.player.actor.position;
    w.player.actor.position = glam::Vec3::new(3150., -500., -11050.);
    w.streaming
        .tick(&w.stage, &w.data, &mut w.player, &mut w.mission, false)
        .unwrap();
    w.player.actor.position = start;
    w.streaming
        .tick(&w.stage, &w.data, &mut w.player, &mut w.mission, false)
        .unwrap();
    assert_eq!(w.mission.game.stage_read_status, 2);
    tick(&mut w);
    assert_eq!(w.mission.game.step, 200);
    assert_eq!(w.mission.game.stage_read_status, 1);
    w.mission.game.event_active = true;
    tick(&mut w);
    assert_eq!(w.mission.game.step, 200);
    w.mission.game.event_active = false;

    w.mission.hit_events.push(HitEvent::EventCamera {
        owner: None,
        scene: 1,
        event_group: false,
        auto_finish: false,
    });
    camera_step(&mut w);
    tick(&mut w);
    assert_eq!(w.mission.game.step, 200);
    // Switching the same camera task to TechCam changes cameraKind to 0.
    w.mission.hit_events.push(HitEvent::TechCamera {
        actor: w.player.actor.id,
        target: Some(0x101),
        action: w.player.actor.action,
        mode: 0,
    });
    camera_step(&mut w);
    assert!(w.camera.scripted());
    tick(&mut w);
    assert_eq!(w.mission.game.step, 201);
    assert_eq!(w.mission.game.flags & 9, 0);
    assert_eq!(w.player.actor.inventory.count(10008), 1);
    tick(&mut w);
    assert_eq!(w.player.actor.inventory.count(10008), 0);
    assert_eq!(
        w.mission.game.requests,
        [tenchu_kurenai::game::Request::StopMusic]
    );
    let frame = w.player.model.frame;
    tick(&mut w);
    assert!(w.mission.game.requests.is_empty());
    assert_eq!(w.mission.game.completed_exit(), None);
    tick(&mut w);
    assert_eq!(w.player.model.frame, frame);
    assert_eq!(w.mission.stage_ticks, 960);
    assert_eq!(w.mission.game.completed_exit(), Some(Exit::Results));
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_exit_keeps_pending_fade_on_skip_and_discards_no_items() {
    let mut w = running(0);
    assert!(w.player.actor.inventory.add(10008, 1));
    let g = &mut w.mission.game;
    g.screen = Screen::Leaving(Exit::ItemSelect);
    g.step = 107;
    g.skip_exit_fade = true;
    g.timer_stopped = true;
    g.fade.start(2, 0x40000000, 0);
    for step in [200, 200, 200, 201, 202, 203, 204] {
        w.tick(&Default::default(), Default::default(), &mut || 7)
            .unwrap();
        assert_eq!(w.mission.game.step, step);
        assert!(!w.mission.game.skip_exit_fade);
        assert_eq!(w.mission.stage_ticks, 1);
        assert_eq!(w.player.actor.inventory.count(10008), 1);
    }
    assert_eq!(w.mission.game.completed_exit(), Some(Exit::ItemSelect));
}
