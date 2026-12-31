use super::*;
#[path = "world/edits.rs"]
mod edits;
#[path = "world/progression.rs"]
mod progression;
#[path = "world/streaming.rs"]
mod streaming;
use tenchu_kurenai::{
    items::Rack,
    world::{Phase, World},
};

fn load(episode: u8) -> World {
    // Isolate the game tasks in the progression and combat fixtures. These
    // set judgments and battle flags directly instead of running CUTMAN.
    let mut world = story(episode);
    world.story = None;
    world.mission.game.cutscene_status = 0;
    world.mission.game.cutscene_mode = 0;
    world.mission.game.hidden = false;
    world
}

fn story(episode: u8) -> World {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    World::load(
        &assets,
        Hero::for_episode(episode).unwrap(),
        0,
        Mission::new(episode.into(), 1),
        0,
        &Rack::from_save([-1; 100]),
    )
    .unwrap()
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_world_enemy_bow_restore() {
    let mut w = load(0);
    w.mission.practice.keep_active = true;
    for _ in 0..3 {
        w.tick(&Default::default(), Default::default(), &mut || 0)
            .unwrap();
    }
    assert_eq!(w.phase(), Phase::Running);
    let e = &mut w.roster.get_mut(1).unwrap().unit;
    let weapon = e.weapons.primary.kind;
    assert_ne!(weapon, 20);
    e.actor.flags |= 0x80008000;
    e.actor.think(6);
    e.actor.change_action(0x61);
    e.item.code = 0x2765;
    w.tick(&Default::default(), Default::default(), &mut || 0)
        .unwrap();
    assert_eq!(w.roster.get(1).unwrap().unit.weapons.primary.kind, 20);

    w.roster.get_mut(1).unwrap().unit.actor.change_action(1);
    w.roster.get_mut(1).unwrap().state.sleep = true;
    w.mission.game.paused = true;
    w.tick(&Default::default(), Default::default(), &mut || 0)
        .unwrap();
    assert_eq!(w.roster.get(1).unwrap().unit.weapons.primary.kind, 20);
    w.mission.game.paused = false;
    w.tick(&Default::default(), Default::default(), &mut || 0)
        .unwrap();
    assert_eq!(w.roster.get(1).unwrap().unit.weapons.primary.kind, weapon);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_world_cockpit_activation() {
    let mut w = load(0);
    let field = |w: &mut World| {
        w.tick(&Default::default(), Default::default(), &mut || 7)
            .unwrap();
        w.display.hud.quads(&w.mission, &w.player)
    };
    // Priority 10 creates the sensor and life tasks before player_init
    // supplies HP and resets its provisional 0-distance enemy reading.
    let first = field(&mut w);
    assert_eq!(w.mission.player_life.current, 100.);
    assert_eq!(w.mission.master.distance, 2000.);
    assert!(
        first
            .iter()
            .any(|q| q.xy[0] == [138., 200.] && q.color[0][3] == 120)
    );
    assert!(first.iter().any(|q| q.uv[0] == [0.5, 192.5]));
    assert!(!first.iter().any(|q| q.xy[0] == [75., 193.]));
    for age in 1..=100 {
        let quads = field(&mut w);
        let bar = quads.iter().find(|q| q.xy[0] == [75., 193.]).unwrap();
        assert_eq!(bar.xy[1][0], 75. + (age as f32 * 0.704).trunc().max(1.));
        assert_eq!(quads.iter().any(|q| q.xy[0] == [16., 181.]), age >= 2);
        if age == 1 {
            assert!(!quads.iter().any(|q| q.uv[0] == [0.5, 192.5]));
            assert!(
                quads
                    .iter()
                    .any(|q| q.xy[0] == [43., 201.] && q.color[0][3] == 112)
            );
        }
    }
    // An opening that needs the CUTMAN bank suppresses the whole startup animation.
    let mut w = story(1);
    assert!(field(&mut w).is_empty());
    assert!(field(&mut w).is_empty());
    w.story = None;
    w.mission.game.cutscene_status = 0;
    w.mission.game.hidden = false;
    assert!(
        field(&mut w)
            .iter()
            .any(|q| q.xy[0] == [75., 193.] && q.xy[1][0] == 145.)
    );
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_world_startup() {
    let mut w = load(0);
    let mut draws = 0;
    let step = |w: &mut World, draws: &mut usize| {
        w.tick(&Default::default(), Default::default(), &mut || {
            *draws += 1;
            7
        })
        .unwrap();
    };
    step(&mut w, &mut draws);
    assert_eq!(w.phase(), Phase::Enemies);
    assert!(w.player.model.skipped_request);
    // The two stage particle batches initialize before the first actor.
    let setup = 8528 + 3120;
    assert_eq!((draws, w.mission.game.fade.remaining), (setup + 8, 59));
    assert_eq!(w.mission.combat.poses.len(), 1);
    assert_eq!(w.mission.enemies.alive, 0);
    step(&mut w, &mut draws);
    assert_eq!(w.phase(), Phase::Objects);
    // CreateEffect adds 52 weather particles with 17 random draws each.
    assert_eq!((draws, w.mission.enemies.alive), (setup + 30 + 52 * 17, 14));
    assert!(!w.player.model.skipped_request);
    assert_eq!(w.player.model.render_flags & 0x4100, 0x100);
    assert!(w.mission.combat.targets.is_empty());
    assert!(w.roster.semimaru.is_none());
    assert_eq!(w.mission.items.phase, 0);
    step(&mut w, &mut draws);
    assert_eq!(w.phase(), Phase::Running);
    assert!(w.roster.semimaru.is_some());
    let targets = &w.mission.combat.targets;
    assert_eq!(targets[0].category, 0x2788);
    assert_eq!(targets[0].strike.id, 55000);
    assert_eq!(targets[1].id, 0x10d);
    assert_eq!(w.mission.combat.poses.len(), 15);
    assert_eq!(w.mission.items.items.len(), 1);
    assert_eq!(w.mission.score.enemies, 13);
    // The first 43 panels become visible with stage objects. Each
    // adds seven wind samples per column before the first active hair pass.
    assert_eq!(draws, setup + 30 + 52 * 17 + 511 + 43 * 14);

    assert_eq!(w.streaming.animations.water(8).len(), 112);
    let before = draws;
    let frame = w.player.model.frame;
    w.mission.game.paused = true;
    for _ in 0..16 {
        step(&mut w, &mut draws);
    }
    // Frame water continues sampling distorted source lines while paused.
    assert_eq!(draws - before, 7219);
    assert_eq!(w.display.highlight, [96; 4]);
    assert_eq!(w.player.model.frame, frame);
    assert_eq!(
        (
            w.mission.total_count,
            w.mission.items.phase,
            w.mission.game.fade.remaining
        ),
        (19, 1, 57)
    );
    w.mission.game.paused = false;
    step(&mut w, &mut draws);
    assert_eq!(w.mission.combat.poses.len(), 5);
    assert_eq!(
        (
            w.mission.total_count,
            w.mission.items.phase,
            w.mission.game.fade.remaining
        ),
        (20, 2, 56)
    );
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_world_combat() {
    for (enabled, no_blood, expected_draws, life) in [
        (true, true, 85981, 77.27916),
        (false, true, 85791, 76.72963),
        (true, false, 88142, 69.006355),
        (false, false, 87148, 79.61764),
    ] {
        let mut w = load(12);
        w.mission.tech_camera_enabled = enabled;
        w.mission.particles.no_blood = no_blood;
        let mut alert = None;
        let mut damage = None;
        let mut draws = 0;
        for tick in 1..=540 {
            w.tick(&Default::default(), Default::default(), &mut || {
                draws += 1;
                // Selects a technique with both a scripted camera and a directional hit burst.
                146
            })
            .unwrap();
            // Cloth, stage emitters, weather, the repeating indicator, foot
            // contacts and hit spray share the RNG with camera and damage.
            if tick == 200 {
                use tenchu_kurenai::particles::Task;
                let bursts = w
                    .mission
                    .particles
                    .tasks
                    .iter()
                    .filter_map(|task| match task {
                        Task::Animation(a) if (341..=346).contains(&a.kind) => Some(a.kind),
                        _ => None,
                    })
                    .collect::<std::collections::BTreeSet<_>>();
                assert_eq!(bursts.len(), if no_blood { 0 } else { 6 });
            }
            let scripted = (101..321).contains(&tick);
            assert_eq!(w.camera.scripted(), enabled && scripted, "tick {tick}");
            if tick == 321 && enabled {
                assert_eq!(
                    (w.mission.game.fade.mode, w.mission.game.fade.remaining),
                    (0x20000000, 14)
                );
            }
            if w.mission.master.precaution == 17 {
                alert.get_or_insert(tick);
            }
            if w.player.actor.life < 100. {
                damage.get_or_insert(tick);
            }
        }
        assert_eq!((alert, damage), (Some(15), Some(196)));
        assert_eq!(w.player.actor.life, w.mission.player_life.current);
        assert!((w.player.actor.life - life).abs() < 0.001);
        assert_eq!(draws, expected_draws);
        assert_eq!(w.mission.items.items.len(), 3);
        assert!(w.mission.game.fade.finished());
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_camera_modes() {
    use tenchu_kurenai::input::Port;
    for (episode, height) in [(0, 140.), (1, 145.)] {
        let mut w = load(episode);
        let p = &mut w.player;
        let view = w.camera.view();
        assert_eq!(view.target.y, p.actor.position.y - height + 41.);
        assert_eq!(view.eye.y, p.actor.position.y - height - 135.);
        let mut draws = 0;
        for action in 0..39 {
            p.camera_action = action;
            p.quake_requests = u8::from(action == 16);
            for _ in 1..=20 {
                w.camera
                    .tick(
                        (p, &w.roster),
                        &w.data.camera,
                        &w.stage,
                        &Port::default(),
                        &mut w.mission,
                        &mut || {
                            draws += 1;
                            7
                        },
                    )
                    .unwrap();
                let view = w.camera.view();
                assert_eq!(w.camera.mode, usize::from(action));
                assert!(
                    view.eye.is_finite() && view.target.is_finite(),
                    "{episode} {action}"
                );
                assert!(view.eye.distance(view.target) > 0.);
            }
        }
        assert_eq!(draws, 2);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_camera_zoom() {
    use tenchu_kurenai::input::{L1, Pad, Port};
    let mut w = load(0);
    let mut port = Port::default();
    w.tick(&port, Default::default(), &mut || 7).unwrap();
    w.player.actor.abilities |= 0x100;
    for tick in 1..=40 {
        port.update(Pad {
            buttons: L1,
            right: [127, 0],
            ..Default::default()
        });
        w.tick(&port, Default::default(), &mut || 7).unwrap();
        assert_eq!(w.camera.view().direct, tick >= 9);
        match tick {
            8 => assert_eq!(w.camera.focal_length, 450.),
            9 => assert_eq!(w.camera.focal_length, 456.),
            40 => assert_eq!(w.camera.focal_length, 3000.),
            _ => (),
        }
    }
    port.update(Pad::default());
    w.tick(&port, Default::default(), &mut || 7).unwrap();
    assert!(!w.camera.view().direct);
    assert_eq!(w.camera.focal_length, 450.);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_enemy_bar_request() {
    use tenchu_kurenai::mission::ActorResponse;
    let mut w = load(12);
    for _ in 0..12 {
        w.tick(&Default::default(), Default::default(), &mut || 7)
            .unwrap();
    }
    let id = w
        .mission
        .combat
        .targets
        .iter()
        .find(|o| (1000..10000).contains(&o.category) && o.life >= 1.)
        .unwrap()
        .id;
    let slot = id - 0x100;
    w.roster.get_mut(slot).unwrap().unit.actor.previous_life = 1.;
    w.mission.combat.poses.get_mut(&id).unwrap().poisoned = true;
    w.mission.hit_events.clear();
    w.mission.apply_response(
        &mut w.player.actor,
        &mut w.player.model,
        ActorResponse::Counter {
            defender: id,
            flags: 0x2040,
        },
    );
    w.roster
        .apply_responses(&w.data, &mut w.mission, 0)
        .unwrap();
    let c = &mut w.roster.get_mut(slot).unwrap().unit.actor;
    assert_eq!(c.previous_life, c.life);
    let width = (71. / c.maximum_life * c.life.trunc()).trunc();
    // Later actor writes cannot turn the queued green hit into a KO.
    c.life = 0.;
    c.poison_flags = 0;
    let hud = &mut w.display.hud;
    hud.queue(&w.mission, &w.roster);
    hud.tick(&mut w.mission, true, &mut || 7);
    let quads = hud.quads(&w.mission, &w.player);
    let bar = quads.iter().find(|q| q.uv[0] == [6., 116.]).unwrap();
    assert_eq!(bar.color[0], [0, 240, 0, 128]);
    assert_eq!(bar.xy[1][0] - bar.xy[0][0], width);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_lock_gauge() {
    use tenchu_kurenai::input::{Pad, Port, R2};
    let mut w = load(12);
    let mut port = Port::default();
    for _ in 0..540 {
        port.update(Pad {
            buttons: R2,
            ..Default::default()
        });
        w.tick(&port, Default::default(), &mut || 7).unwrap();
        if w.player.lock_target.is_some() {
            break;
        }
    }
    let target = w.player.lock_target.unwrap().id;
    assert_eq!(w.mission.lock_gauge.alpha, 0);
    port.update(Pad::default());
    w.tick(&port, Default::default(), &mut || 7).unwrap();
    assert!(w.player.lock_target.is_none());
    assert_eq!(w.mission.lock_gauge.alpha, 0);
    let enemy = &w.roster.get(target - 0x100).unwrap().unit;
    let (life, root) = (enemy.actor.life, enemy.model.bone(0));
    let mut seen = false;
    for age in 0..=32 {
        let mut view = w.projection();
        let unit = &w.roster.get(target - 0x100).unwrap().unit;
        let poison = unit.actor.poison_flags & 3 != 0;
        view.matrix *= unit.model.bone(0);
        let marker = view.project(glam::Vec3::new(0., -180., 0.));
        port.update(Pad::default());
        w.tick(&port, Default::default(), &mut || 7).unwrap();
        let gauge = &w.mission.lock_gauge;
        assert_eq!(
            (gauge.target, gauge.alpha, gauge.life),
            (Some(target), 128 - age * 4, life)
        );
        if age == 0 {
            assert_eq!(gauge.matrix, root);
        }
        let quads = w.display.hud.quads(&w.mission, &w.player);
        let index = quads.iter().position(|q| q.uv[0] == [32., 64.]);
        if let Some(point) = marker.filter(|_| age != 32) {
            let index = index.unwrap();
            seen = true;
            let x = ((point.x * 16.) as i32 - 0x7000) as f32 / 16.;
            let y = ((point.y * 16.) as i32 - 0x7900) as f32 / 16.;
            assert_eq!(quads[index].xy[0], [x - 18.75, y - 1.25]);
            assert_eq!(quads[index + 1].color[0][1], if poison { 32 } else { 0 });
            let layout = tenchu_kurenai::hud::Layout {
                margin: 96.,
                scale: 1.5,
                ..Default::default()
            };
            let wide = w.display.hud.placed(&w.mission, &w.player, layout);
            assert_eq!(wide[index].xy[0], [x - 28.125, y - 1.875]);
            let c = &mut w.roster.get_mut(target - 0x100).unwrap().unit.actor;
            c.poison_flags ^= 2;
            assert_eq!(quads, w.display.hud.quads(&w.mission, &w.player));
            c.poison_flags ^= 2;
        } else {
            assert!(index.is_none());
        }
    }
    assert!(seen);
}

fn camera_step(w: &mut World) -> usize {
    let mut draws = 0;
    w.camera
        .tick(
            (&w.player, &w.roster),
            &w.data.camera,
            &w.stage,
            &Default::default(),
            &mut w.mission,
            &mut || {
                draws += 1;
                7
            },
        )
        .unwrap();
    w.mission.hit_events.clear();
    let view = w.camera.view();
    assert!(view.eye.is_finite() && view.target.is_finite() && w.camera.focal().is_finite());
    draws
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_technique_camera() {
    use tenchu_kurenai::mission::HitEvent;
    let mut w = load(0);
    for _ in 0..4 {
        w.tick(&Default::default(), Default::default(), &mut || 7)
            .unwrap();
    }
    let data = &w.data.camera.techniques;
    assert_eq!(
        (data.scenes.len(), data.cuts.len(), data.patterns.len()),
        (73, 152, 605)
    );
    for mode in 0..73 {
        let data = &w.data.camera.techniques;
        let frames: Vec<_> = data.scenes[mode]
            .clone()
            .map(|i| data.cuts[i].frames)
            .collect();
        w.mission.camera_flags |= 4;
        w.mission.hit_events.push(HitEvent::TechCamera {
            actor: w.player.actor.id,
            target: Some(0x101),
            action: w.player.actor.action,
            mode: mode as u8,
        });
        for n in frames {
            assert_eq!(camera_step(&mut w), 1);
            for _ in 1..n {
                assert_eq!(camera_step(&mut w), 0);
            }
        }
        let eye = w.camera.view().eye;
        for _ in 0..2 {
            assert_eq!(camera_step(&mut w), 0);
            assert!(w.camera.scripted());
            assert_eq!(w.camera.view().eye, eye);
        }
    }
    w.player.actor.action += 1;
    camera_step(&mut w);
    assert!(!w.camera.scripted());
    assert_eq!(
        (w.mission.game.fade.mode, w.mission.game.fade.remaining),
        (0x20000000, 15)
    );
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_event_camera() {
    use glam::Vec3;
    use tenchu_kurenai::mission::HitEvent;
    let mut w = load(0);
    let events = &w.data.camera.events;
    assert_eq!((events.scenes.len(), events.cuts.len()), (27, 52));
    for scene in 0..27 {
        let cuts = w.data.camera.events.scenes[scene].clone();
        w.mission.hit_events.push(HitEvent::EventCamera {
            owner: None,
            scene: scene as u8,
            event_group: false,
            auto_finish: scene != 1,
        });
        for index in cuts {
            let (frames, shot) = w.data.camera.events.cuts[index];
            assert_eq!(camera_step(&mut w), 0);
            let start = w.camera.view();
            assert_eq!(start.eye, Vec3::from(shot.start.eye));
            assert_eq!(start.target, Vec3::from(shot.start.target));
            for _ in 1..frames {
                assert_eq!(camera_step(&mut w), 0);
            }
            let end = w.camera.view();
            match shot.movement {
                0 => assert_eq!(end.eye, start.eye),
                1..=3 => assert!(end.eye.distance(shot.end.eye.into()) < 0.01),
                5 => {
                    assert_eq!(start.target, end.target);
                    let distance = start.eye.distance(start.target) + shot.radius_delta;
                    assert!((distance.abs() - end.eye.distance(end.target)).abs() < 0.01);
                    assert!((w.mission.quake.roll - shot.end.eye[2].to_radians()).abs() < 0.0001);
                }
                _ => (),
            }
        }
        camera_step(&mut w);
        assert!(w.camera.scripted());
        if scene == 1 {
            camera_step(&mut w);
            assert!(w.camera.scripted());
            w.mission.hit_events.push(HitEvent::KillEventCamera(0));
        }
        camera_step(&mut w);
        assert!(!w.camera.scripted());
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_world_opening() {
    use tenchu_kurenai::{
        cutscene::Phase as Cut,
        input::{Port, START},
    };
    // The final cut requests a boss battle. Both skip and normal playback
    // must execute its commands before releasing actors and the camera.
    // The cut bank adds two dispatches before the first frame, and
    // the stage bank and exchange table add four before the battle.
    for (skip, ticks) in [(false, 3099), (true, 20)] {
        let mut w = story(6);
        let mut port = Port::default();
        for tick in 1..=ticks {
            if skip && tick == 11 {
                port.digital.held = START;
            }
            w.tick(&port, Default::default(), &mut || 7).unwrap();
            let story = w.story.as_ref().unwrap();
            if tick == 10 {
                assert!(story.cast.player.active && !w.mission.game.hidden);
                assert_eq!(story.director.phase, Cut::Playing);
                assert_eq!(w.projection().eye, story.director.playback.eye);
            }
            if tick == ticks - 5 {
                assert!(w.mission.game.hidden);
                assert_eq!(story.director.phase, Cut::Resume);
            }
            if (ticks - 4..ticks).contains(&tick) {
                assert!(w.mission.game.hidden && story.reading());
                assert!(matches!(story.director.phase, Cut::ReadStageBank(_)));
            }
        }
        let story = w.story.as_ref().unwrap();
        let g = &w.mission.game;
        assert_eq!(story.director.phase, Cut::Waiting);
        assert!(!story.cast.player.active && !g.hidden);
        assert_eq!((g.judgment, g.cutscene_status, g.episode_step), (1, 4, 3));
        assert_eq!(w.player.actor.position.to_array(), [13370., -2700., -1934.]);
        assert_eq!(
            w.projection().eye,
            w.camera.projection(&w.mission.quake).eye
        );
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_kaiden_display() {
    use tenchu_kurenai::{
        audio::Event,
        game::Request,
        input::{Pad, Port, SELECT},
    };
    let mut w = load(0);
    let mut port = Port::default();
    for _ in 0..8 {
        w.tick(&port, Default::default(), &mut || 7).unwrap();
    }
    w.player.actor.kaiden_points = 2;
    let mut sounds = Vec::new();
    for tick in 0..=390 {
        port.update(Pad {
            buttons: if tick == 0 || tick == 40 { SELECT } else { 0 },
            ..Default::default()
        });
        w.tick(&port, Default::default(), &mut || 7).unwrap();
        if w.mission
            .game
            .requests
            .contains(&Request::Audio(Event::Sound(21)))
        {
            sounds.push(tick);
        }
        if matches!(tick, 2 | 3 | 32 | 33 | 62 | 63 | 250 | 390) {
            let quads = w.display.hud.quads(&w.mission, &w.player);
            let digits = quads
                .iter()
                .filter(|q| q.page == 0 && q.uv[0][1] == 228.5)
                .map(|q| q.uv[0][0])
                .collect::<Vec<_>>();
            match tick {
                2 | 390 => assert!(digits.is_empty()),
                3 | 32 => assert_eq!(digits, [0.5]),
                33 | 62 => assert_eq!(digits, [14.5]),
                _ => assert_eq!(digits, [28.5]),
            }
        }
    }
    assert_eq!(sounds, [32, 62]);
}
