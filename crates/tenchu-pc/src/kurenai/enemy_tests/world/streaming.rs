use super::{World, load};
use glam::Vec3;

fn tick(w: &mut World) {
    let m = &mut w.mission;
    w.streaming
        .tick(&w.stage, &w.data, &mut w.player, m, false)
        .unwrap();
    m.game.fade.tick(m.game.paused);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC"]
fn kurenai_disc_warp_direction_and_timing() {
    let mut w = load(0);
    let p = &mut w.player.actor;
    p.position = Vec3::new(5750., -500., -11250.);
    p.rotation.y = std::f32::consts::FRAC_PI_4;
    w.player.model.set_direction(p.rotation);
    tick(&mut w);
    assert_eq!(w.streaming.entered, 90);
    assert_eq!(w.mission.game.stage_read_status, 1);
    w.player.actor.rotation.y = -std::f32::consts::FRAC_PI_4;
    w.player.model.set_direction(w.player.actor.rotation);
    w.mission.game.cutscene_status = 4;
    tick(&mut w);
    assert_eq!(w.streaming.entered, -1);
    assert_eq!(w.mission.game.stage_read_status, 1);
    w.mission.game.cutscene_status = 0;
    for _ in 0..16 {
        tick(&mut w);
        assert_eq!(w.streaming.resident.block(2), Some(0));
        assert_eq!(w.mission.game.stage_read_status, 4);
        assert!(w.mission.game.timer_stopped);
    }
    tick(&mut w);
    assert_eq!(w.streaming.resident.block(2), Some(3));
    assert_eq!(w.streaming.resident.block(8), None);
    tick(&mut w);
    assert_eq!(w.streaming.resident.block(8), Some(103));
    tick(&mut w);
    assert_eq!(w.streaming.resident.block(9), Some(113));
    tick(&mut w);
    assert_eq!(w.streaming.resident.block(10), Some(123));
    assert_eq!(w.player.actor.position.to_array(), [6150., -1802., -11320.]);
    assert_eq!(w.mission.game.stage_read_status, 0x4000);
    for _ in 0..16 {
        tick(&mut w);
    }
    assert_eq!(w.mission.game.stage_read_status, 1);
    assert_eq!(w.mission.game.flags & 9, 0);
    assert!(!w.mission.game.timer_stopped);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_cutscene_fade_finishes_during_dynamic_prefetch() {
    use tenchu_kurenai::cutscene::Phase;

    for mode in [1, 2] {
        let mut w = super::story(0);
        let m = &mut w.mission;
        let s = w.story.as_mut().unwrap();
        m.game.cutscene_mode = mode;
        m.game.fade.remaining = -1;
        s.director.phase = Phase::Fade;
        // STG00 event 1 queues a prefetch of the resident bank-2 block.
        let start = w.player.actor.position;
        w.player.actor.position = Vec3::new(3150., -500., -11050.);
        w.streaming
            .tick(&w.stage, &w.data, &mut w.player, m, s.reading())
            .unwrap();
        w.player.actor.position = start;
        assert_eq!(w.streaming.event, 1);
        for field in 0..6 {
            s.director
                .tick_start(m, &mut w.roster, &w.stage, &w.player, None, false)
                .unwrap();
            w.streaming
                .tick(&w.stage, &w.data, &mut w.player, m, s.reading())
                .unwrap();
            assert_eq!(m.game.stage_read_status, if field == 0 { 2 } else { 1 });
            assert_eq!(
                matches!(s.director.phase, Phase::ReadCutBank(_)),
                matches!(field, 2 | 3)
            );
            if matches!(field, 2 | 3) {
                assert!(s.reading());
            }
        }
        assert_eq!(s.director.phase, Phase::Initialize);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC"]
fn kurenai_disc_cutscene_room_changes() {
    for (ep, mask, duration) in [(7, 128, 6), (8, 128, 6), (16, 8, 5), (17, 8, 5)] {
        let mut w = load(ep);
        w.mission.game.cutscene_status = 1;
        w.mission.game.stage_events = mask;
        w.mission.game.fade.remaining = -1;
        w.player.actor.position = Vec3::ZERO;
        for _ in 0..duration - 1 {
            tick(&mut w);
            assert_eq!(w.mission.game.stage_read_status, 4);
            assert_eq!(w.mission.game.stage_events, 0);
        }
        tick(&mut w);
        let g = &w.mission.game;
        assert_eq!(g.stage_read_status, 1);
        assert!(g.timer_stopped);
        assert_eq!(g.flags & 9, 9);
        assert_eq!(w.player.actor.position, Vec3::ZERO);
        if ep < 16 {
            assert_eq!(w.streaming.resident.file(16), Some(6));
            assert_eq!(w.streaming.resident.block(6), Some(7));
        } else {
            assert_eq!(w.streaming.resident.file(8), Some(7));
            assert_eq!(w.streaming.resident.block(2), Some(8));
        }
    }
}
