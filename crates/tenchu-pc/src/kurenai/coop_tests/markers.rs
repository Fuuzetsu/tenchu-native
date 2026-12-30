//! Episode 14 marker tasks run after the story and the stage callbacks.
use super::{
    Assets, Hero, Port, World, party,
    traps::{advance, face},
};
use std::f32::consts::FRAC_PI_2;
use tenchu_assets::Result;
use tenchu_kurenai::{cutscene::Phase, input::START, mission::GameMode, world::ActorEdit};

fn skip(w: &mut World) -> Result<()> {
    let mut port = Port::default();
    port.digital.held = START;
    advance(w, 0, &port)
}

fn opening(hero: Hero, coop: bool) -> Result<World> {
    let mut w = party(14, true, 0, hero, coop);
    if hero != Hero::for_episode(14).unwrap() {
        w.mission.mode = GameMode::AllMissions;
    }
    for _ in 0..40 {
        skip(&mut w)?;
    }
    assert_eq!(w.mission.game.judgment, 1);
    assert_eq!(w.streaming.event, b'G' as i8);
    assert_eq!(w.streaming.markers_left, 6);
    Ok(w)
}

fn markers() -> Result<Vec<[f32; 3]>> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    Ok(assets
        .placements(14)?
        .markers
        .iter()
        .map(|m| m.position)
        .collect())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_distant_markers_and_boss_gate() -> Result<()> {
    let markers = markers()?;
    for hero in [Hero::Ayame, Hero::Rin] {
        let mut w = opening(hero, true)?;
        for (i, &position) in markers.iter().enumerate() {
            w.mission.enemy_control = 1;
            if i == 5 {
                // The lead is looking into the boss room while the last
                // marker is still guarded by the completion check.
                let gate = [5440., -3100., -10240.];
                assert_eq!(w.stage.events[1].lookup(gate), 90);
                w.edit_actor(0, ActorEdit::Move(gate.into()))?;
                face(&mut w, 0, FRAC_PI_2);
                skip(&mut w)?;
                assert_eq!(w.streaming.event, 90);
                assert_eq!(w.mission.game.stage_read_status, 1);
            } else {
                assert_eq!(w.streaming.event, b'G' as i8);
            }
            assert!(!matches!(w.stage.events[1].lookup(position), b'F' | b'G'));
            w.edit_actor(1, ActorEdit::Move(position.into()))?;
            skip(&mut w)?;
            assert_eq!(w.streaming.markers_left as usize, 5 - i);
            assert_eq!(w.mission.game.stage_events, 4 << i);
            if i == 0 {
                w.mission.game.shift_locks = 1;
                skip(&mut w)?;
                assert_eq!(w.mission.game.stage_events, 0);
                assert_ne!(w.mission.game.cutscene_status & 0x200, 0);
                w.mission.game.shift_locks = 0;
            }
            let mut played = false;
            for _ in 0..120 {
                skip(&mut w)?;
                let d = &w.story.as_ref().unwrap().director;
                assert_eq!(d.scene, i + 3);
                if d.phase == Phase::Waiting && played {
                    break;
                }
                assert_eq!(w.mission.game.stage_read_status, 1);
                played |= d.phase == Phase::Playing;
            }
            assert!(played);
            assert_eq!(w.story.as_ref().unwrap().director.phase, Phase::Waiting);
            assert_eq!(w.mission.game.stage_events, 0);
            assert!(w.partner.as_ref().unwrap().visible);
        }
        assert_eq!(w.mission.game.stage_read_status, 4);
        for _ in 0..160 {
            skip(&mut w)?;
            if w.mission.game.episode_step == 3 {
                break;
            }
        }
        let g = &w.mission.game;
        assert_eq!((g.judgment, g.episode_step, g.stage_read_status), (2, 3, 1));
        assert_ne!(g.cutscene_status & 4, 0);
        assert_eq!(w.story.as_ref().unwrap().director.scene, 0);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_lead_marker_matches_solo() -> Result<()> {
    let position = markers()?[0];
    for coop in [false, true] {
        let mut w = opening(Hero::for_episode(14).unwrap(), coop)?;
        w.edit_actor(0, ActorEdit::Move(position.into()))?;
        skip(&mut w)?;
        assert_eq!(w.mission.game.stage_events, 4);
        skip(&mut w)?;
        let d = &w.story.as_ref().unwrap().director;
        assert_eq!((d.scene, d.phase), (3, Phase::Fade));
        assert_eq!(w.mission.game.stage_events, 0);
    }
    Ok(())
}
