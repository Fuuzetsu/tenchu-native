use super::{Assets, Hero};
use tenchu_kurenai::{
    cutscene::{Caption, Director, Phase},
    game::Exit,
    input::{Port, START},
    mission::{GameMode, Mission},
};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC"]
fn kurenai_disc_cutscene_system() {
    use tenchu_kurenai::{audio::Event, game::Request};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let (mut ticks, mut waits, mut chains, mut results, mut battles) = (0, 0, 0, 0, 0);
    for ep in 0..18 {
        let hero = Hero::for_episode(ep).unwrap();
        let mut m = Mission::new(i16::from(ep), 1);
        let mut d = Director::new(assets.cutscenes(ep).unwrap(), &mut m).unwrap();
        for scene in 0..d.program.scenes.len() {
            for run in 0..3 {
                let mut port = Port::default();
                m = Mission::new(i16::from(ep), 1);
                if run == 1 {
                    port.digital.held = START;
                } else if run == 2 {
                    m.mode = GameMode::AllMissions;
                }
                m.stage_ticks = 719;
                m.in_cutscene = true;
                m.game.stage_read_status = 1;
                m.game.cutscene_status = 1;
                m.game.timer_stopped = true;
                d.scene = scene;
                d.flags = 2;
                d.next_flags = 0;
                d.phase = Phase::Initialize;
                let def = d.current().definition;
                let prior_cut = d.playback.actors.0;
                d.tick_playback(&mut m, hero, &port).unwrap();
                assert_eq!(d.playback.actors, (prior_cut, -1));
                if (ep, scene) == (0, 0) {
                    assert_eq!(d.playback.eye.to_array(), [7639.96, -1496.2917, -6361.948]);
                }
                let mut elapsed = 0;
                while d.phase == Phase::Playing {
                    if d.wait_flags & 4 != 0 {
                        let position = (d.playback.cut, d.playback.frame);
                        assert!(
                            m.game.requests.windows(2).any(|p| p
                                == [Request::Audio(Event::StopSceneVoices), Request::StopMusic])
                        );
                        m.game.requests.clear();
                        assert_eq!(m.game.stage_events, if ep < 16 { 128 } else { 8 });
                        d.tick_playback(&mut m, hero, &port).unwrap();
                        assert_eq!((d.playback.cut, d.playback.frame), position);
                        m.game.stage_events = 0;
                        m.game.stage_read_status = 2;
                        d.tick_playback(&mut m, hero, &port).unwrap();
                        assert_eq!((d.playback.cut, d.playback.frame), position);
                        assert!(m.game.requests.is_empty());
                        m.game.stage_read_status = 1;
                        waits += 1;
                    }
                    m.game.requests.clear();
                    d.tick_playback(&mut m, hero, &port).unwrap();
                    let p = &mut d.playback;
                    p.screen.tick_layers(p.cut, m.game.cutscene_status);
                    assert!(p.eye.is_finite() && p.target.is_finite() && p.roll.is_finite());
                    if run == 0 {
                        ticks += 1;
                        match (ep, scene, p.cut, p.frame) {
                            (0, 0, 2, 118) => assert_eq!(
                                p.captions[0],
                                Some(Caption {
                                    index: 0,
                                    x: 20,
                                    y: 184
                                })
                            ),
                            (0, 0, 14, 10) => assert_eq!(
                                p.screen.curtains[0].as_ref().unwrap().edges,
                                [-34, 0, 222, 224]
                            ),
                            (0, 0, 14, 19) => {
                                assert!(!p.screen.curtains[0].as_ref().unwrap().visible())
                            }
                            (7 | 8, 2, 48, 0) => assert_eq!(p.actors, (47, 219)),
                            _ => (),
                        }
                    } else if elapsed == 0 {
                        assert_eq!(p.actors, (0, -1));
                        if matches!((ep, scene), (7 | 8, 2)) {
                            assert_eq!(p.cut, 49);
                        }
                    }
                    m.game.fade.tick(false);
                    elapsed += 1;
                    assert!(elapsed < if run == 0 { 60_000 } else { 10 });
                }
                assert_eq!(d.phase, Phase::Finish);
                for _ in 0..3 {
                    d.tick_playback(&mut m, hero, &port).unwrap();
                }
                if matches!(d.phase, Phase::ReadStageBank(_)) {
                    assert!(m.game.requests.contains(&Request::Audio(Event::Stage {
                        episode: ep,
                        offset: def.stage_sound as u8
                    })));
                    // Stage voice and exchange table reads each cross two
                    // dispatch boundaries. Ambient resumes on the last one.
                    for step in 1..=4 {
                        assert!(m.in_cutscene && m.game.hidden && m.game.timer_stopped);
                        m.game.requests.clear();
                        d.tick_playback(&mut m, hero, &port).unwrap();
                        assert_eq!(
                            m.game
                                .requests
                                .contains(&Request::Audio(Event::Ambient(true))),
                            step == 4
                        );
                        assert_eq!(d.phase == Phase::Waiting, step == 4);
                    }
                }
                assert_eq!(m.game.judgment, def.judgment);
                assert_eq!(
                    m.cutscene_unlock[usize::from(def.gallery_index)],
                    if run == 2 { -1 } else { 0 }
                );
                match d.phase {
                    Phase::Destroy => {
                        assert!(m.game.skip_exit_fade);
                        assert_eq!(m.game.end, Some(Exit::Results));
                        assert_eq!(m.evaluation.stage_clear_ticks, 719);
                        results += 1;
                    }
                    Phase::ReadScene => {
                        assert_eq!(d.scene, def.next as usize);
                        assert!(m.in_cutscene);
                        chains += 1;
                    }
                    Phase::Waiting => {
                        assert!(!m.in_cutscene && !m.game.hidden && !m.game.timer_stopped);
                        assert_eq!(m.game.fade.remaining, 30);
                        if m.game.cutscene_status & 4 != 0 {
                            battles += 1;
                        }
                    }
                    phase => panic!("Unexpected end of scene {ep}/{scene} in {phase:?}"),
                }
            }
        }
    }
    assert_eq!(
        (ticks, waits, chains, results, battles),
        (292118, 12, 8, 48, 51)
    );
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_cutscene_substitution_restores_equipment_in_command_order() {
    use tenchu_kurenai::{
        cutscene::cast::Cast,
        player::{Player, Resources},
    };
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    // Track 1 clears bit 0 before command 40 in episode 0, but clears
    // bit 7 after it in episode 9. Inspect before priority 101 runs.
    for (ep, hero, cut, parts, weapon) in [
        (0, Hero::Rin, 26, 0x81, 0),
        (9, Hero::Rin, 13, 0x01, 0),
        (1, Hero::Ayame, 20, 0, 1),
    ] {
        let data = Resources::load(&assets, hero).unwrap();
        let mut p = Player::new(&data, assets.stage(ep).unwrap().start).unwrap();
        let mut m = Mission::new(i16::from(ep), 1);
        m.mode = GameMode::AllMissions;
        let mut d = Director::new(assets.cutscenes(ep).unwrap(), &mut m).unwrap();
        let mut cast = Cast::load(&assets, &d.program, [0; 2]).unwrap();
        d.scene = 0;
        d.flags = 2;
        d.phase = Phase::Initialize;
        m.game.cutscene_status = 1;
        m.game.stage_read_status = 1;
        p.model.parts = (p.model.parts & !1) | u32::from(hero == Hero::Rin);
        cast.start_player(&mut p, &data).unwrap();
        for _ in 0..3 {
            d.tick_playback(&mut m, hero, &Port::default()).unwrap();
            cast.tick_player(&mut p, &data, &d, &mut m).unwrap();
        }
        assert!(cast.player.restoring);
        assert_eq!(d.playback.actors, (cut, 0));
        assert_eq!(p.model.parts & 0x81, parts, "episode {ep}");
        assert_eq!(p.weapons.flags & 1, weapon);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC"]
fn kurenai_disc_cutscene_actors() {
    use tenchu_kurenai::{
        cutscene::cast::{Cast, Cue},
        player::{Player, Resources},
    };
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut cast_count = 0;
    for ep in 0..18 {
        let hero = Hero::for_episode(ep).unwrap();
        let data = Resources::load(&assets, hero).unwrap();
        let start = assets.stage(ep).unwrap().start;
        let mut m = Mission::new(i16::from(ep), 1);
        let mut d = Director::new(assets.cutscenes(ep).unwrap(), &mut m).unwrap();
        let mut cast = Cast::load(&assets, &d.program, [1, 3]).unwrap();
        cast_count += cast.members.len();
        if ep == 17 {
            assert_eq!(d.program.cast[4].selector, Some(26));
        }
        for scene in 0..d.program.scenes.len() {
            let mut p = Player::new(&data, start).unwrap();
            let mut port = Port::default();
            m.game.stage_read_status = 1;
            m.game.cutscene_status = 1;
            m.game.slots[0].active = false;
            d.scene = scene;
            d.next_flags = 0;
            d.phase = Phase::Initialize;
            d.flags = 2;
            cast.start_player(&mut p, &data).unwrap();
            cast.tick_members(&mut p, &d, &mut m).unwrap();
            let mut spoken = false;
            for tick in 0..400 {
                if tick >= if ep == 0 && scene == 0 { 310 } else { 2 } {
                    port.digital.held = START;
                }
                m.game.stage_events = 0;
                d.tick_playback(&mut m, hero, &port).unwrap();
                cast.tick_player(&mut p, &data, &d, &mut m).unwrap();
                cast.tick_members(&mut p, &d, &mut m).unwrap();
                cast.tick_objects(&p, &data, &m);
                if ep == 0 && scene == 0 {
                    let actor = &cast.members[2];
                    match d.playback.actors {
                        (1, 0) => {
                            assert!(actor.track.visible);
                            assert_eq!(
                                actor.model.translation.to_array(),
                                [7492.826, -1412.6929, -6489.7744]
                            );
                            assert_eq!(actor.model.frame, 1.);
                        }
                        (1, 190) => {
                            assert!(matches!(actor.track.cues.as_slice(), [Cue::Voice(4016)]));
                            spoken = true;
                        }
                        _ => (),
                    }
                }
                if matches!(d.phase, Phase::Waiting | Phase::ReadScene | Phase::Destroy) {
                    break;
                }
            }
            if (ep, scene) == (0, 0) {
                assert!(spoken);
                assert_eq!(m.game.slots[0].point.position, [8736., -1399., -6592.]);
                assert!(m.game.slots[0].active);
            }
            if (ep, scene) == (14, 3) {
                assert!(!m.game.slots[0].active);
                assert_eq!(p.actor.position.to_array(), start.position);
            }
            if matches!((ep, scene), (7 | 8, 2)) {
                assert_eq!(p.actor.position.to_array(), [3514., -1300., -2226.]);
            }
            if d.phase == Phase::Waiting {
                assert!(!cast.player.active);
                let warp = cast.player.warp.unwrap();
                assert_eq!(p.actor.stage_position.to_array(), warp.position);
            } else {
                assert!(matches!(d.phase, Phase::ReadScene | Phase::Destroy));
            }
            cast = Cast::load(&assets, &d.program, [0; 2]).unwrap();
        }
    }
    assert_eq!(cast_count, 99);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_gallery_chained_environment() -> tenchu_assets::Result<()> {
    use tenchu_kurenai::{save::Save, world::Playhouse};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut p = Playhouse::load(&assets, &Save::default(), 13, 0, Default::default())?;
    let start = p.world.display.fog.current;
    assert_eq!(start.depth, 90_000_000.);
    let mut aged = false;
    // The unskipped route through cut 48 requests scene 6. Skipping to
    // cut 49 would instead return to the thumbnail after scene 2.
    for _ in 0..11_000 {
        assert!(!p.tick(&assets, &Port::default(), &mut || 7)?);
        let w = &p.world;
        if w.story.as_ref().unwrap().director.scene == 6 {
            break;
        }
        aged |= w.display.sky.frame > 10_000
            && w.display.wind.speed != glam::Vec3::ZERO
            && w.mission.particles.stage.weather_fields() > 10_000;
    }
    assert!(aged);
    let w = &p.world;
    let d = &w.story.as_ref().unwrap().director;
    assert_eq!((d.scene, d.phase), (6, Phase::ReadSound));
    assert_eq!(w.display.fog.current, start);
    assert_eq!(w.display.wind.speed, glam::Vec3::ZERO);
    assert_eq!(w.display.sky.frame, 0);
    assert_eq!(w.display.sky.scroll, [0.; 2]);
    assert_eq!(w.mission.particles.stage.weather_fields(), 0);
    // The second scene reuses its voice bank and changes to
    // background slot 2, starting with the cleared camera margins.
    for _ in 0..4 {
        assert!(!p.tick(&assets, &Port::default(), &mut || 7)?);
    }
    let w = &p.world;
    let d = &w.story.as_ref().unwrap().director;
    assert_eq!((d.phase, d.playback.frame), (Phase::Playing, 0));
    assert_eq!(d.playback.screen.background, 2);
    assert_eq!(w.display.fog.current.depth, start.depth);
    assert_eq!(w.display.fog.current.far_defocus, 0.);
    for _ in 0..60 {
        assert!(!p.tick(&assets, &Port::default(), &mut || 7)?);
    }
    let w = &p.world;
    assert_eq!(w.display.fog.current.depth, 232_000_000.);
    assert_eq!(w.display.fog.current.far_defocus, 750.);
    assert_eq!(w.display.sky.frame, 64);
    assert_eq!(w.mission.particles.stage.weather_fields(), 64);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_gallery_and_story_use_the_previous_cut_for_rooms() {
    use tenchu_kurenai::{save::Save, world::Playhouse};

    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    for (unlock, judgment) in [(39, 5), (40, 4)] {
        let mut p =
            Playhouse::load(&assets, &Save::default(), unlock, 0, Default::default()).unwrap();
        let director = &p.world.story.as_ref().unwrap().director;
        assert_eq!(director.scene, 4);
        let duration = director.current().cuts[..3]
            .iter()
            .map(|c| c.duration.max(1) as usize)
            .sum::<usize>();
        let mut switches = Vec::new();
        for _ in 0..duration + 10 {
            p.tick(&assets, &Port::default(), &mut || 7).unwrap();
            let w = &mut p.world;
            let play = &w.story.as_ref().unwrap().director.playback;
            if play.cut == 3 {
                // The room changes behind an opaque field. Check the actual
                // submission as well as both unmasked room selections.
                let submitted = w.background_mask([0.; 3]);
                let fade = std::mem::take(&mut w.mission.game.fade);
                let mask = w.background_mask([0.; 3]);
                assert_eq!(submitted, if fade.models_hidden() { 0 } else { mask });
                switches.push((play.frame, w.objects.cut, mask));
                w.mission.mode = GameMode::Story;
                w.mission.game.judgment = judgment;
                assert_eq!(w.background_mask([0.; 3]), mask);
                w.mission.mode = GameMode::Preview;
                w.mission.game.fade = fade;
                if play.frame == 1 {
                    break;
                }
            }
        }
        assert_eq!(switches, [(0, 2, 0x103), (1, 3, 0xc483c)]);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_cutscene_release_stops_voices_once_while_waiting_for_music() {
    use tenchu_kurenai::{audio::Event, game::Request};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    for (phase, next) in [
        (Phase::ReadStage, Phase::Resume),
        (Phase::Final, Phase::Destroy),
    ] {
        let mut m = Mission::new(0, 1);
        let mut d = Director::new(assets.cutscenes(0).unwrap(), &mut m).unwrap();
        d.phase = phase;
        m.game.stage_read_status = 1;
        m.game.cutscene_status = 9;
        m.game.music_busy = true;
        for held in 0..4 {
            m.game.requests.clear();
            d.tick_playback(&mut m, Hero::Ayame, &Port::default())
                .unwrap();
            assert_eq!(d.phase, phase);
            assert_eq!(m.game.end, None);
            assert_eq!(
                m.game
                    .requests
                    .contains(&Request::Audio(Event::StopSceneVoices)),
                held == 0
            );
        }
        m.game.music_busy = false;
        if phase == Phase::ReadStage {
            m.game.stage_read_status = 4;
            d.tick_playback(&mut m, Hero::Ayame, &Port::default())
                .unwrap();
            assert_eq!(d.phase, Phase::WaitStage);
            // Once case 2 passed, case 3 tests only the stage read.
            m.game.music_busy = true;
            m.game.stage_read_status = 1;
        }
        d.tick_playback(&mut m, Hero::Ayame, &Port::default())
            .unwrap();
        assert_eq!(d.phase, next);
        assert_eq!(m.game.end, (phase == Phase::Final).then_some(Exit::Results));
    }
}
