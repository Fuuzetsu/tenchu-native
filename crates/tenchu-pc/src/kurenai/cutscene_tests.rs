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
                d.tick_playback(&mut m, hero, &port).unwrap();
                assert_eq!(d.playback.actors, (0, -1));
                if (ep, scene) == (0, 0) {
                    assert_eq!(d.playback.eye.to_array(), [7639.96, -1496.2917, -6361.948]);
                }
                let mut elapsed = 0;
                while d.phase == Phase::Playing {
                    if d.wait_flags & 4 != 0 {
                        let position = (d.playback.cut, d.playback.frame);
                        assert_eq!(m.game.stage_events, if ep < 16 { 128 } else { 8 });
                        d.tick_playback(&mut m, hero, &port).unwrap();
                        assert_eq!((d.playback.cut, d.playback.frame), position);
                        m.game.stage_events = 0;
                        m.game.stage_read_status = 2;
                        d.tick_playback(&mut m, hero, &port).unwrap();
                        assert_eq!((d.playback.cut, d.playback.frame), position);
                        m.game.stage_read_status = 1;
                        waits += 1;
                    }
                    d.tick_playback(&mut m, hero, &port).unwrap();
                    let p = &mut d.playback;
                    p.screen.tick_curtains(p.cut, m.game.cutscene_status);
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
