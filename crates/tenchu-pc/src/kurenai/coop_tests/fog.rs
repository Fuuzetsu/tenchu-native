use super::{
    Hero, Port, Vec3, World, party, place_hero,
    traps::{actor, advance, setup},
};
use crate::kurenai::checkpoint_tests::{compare, world_state};
use tenchu_assets::{Result, kurenai::scenery::Fog};
use tenchu_kurenai::{
    camera::Camera,
    checkpoint::WorldSnapshot,
    cutscene::Phase,
    game::Exit,
    input::{CIRCLE, START},
};

fn fog(w: &World) -> Fog {
    w.partner
        .as_ref()
        .map_or(w.display.fog.current, |p| p.fog.current)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_fog_setup_and_exit() -> Result<()> {
    let mut w = party(12, true, 0, Hero::for_episode(12).unwrap(), true);
    for _ in 0..4 {
        advance(&mut w, 0, &Port::default())?;
        assert_eq!(w.display.fog.current.rate, 32);
        assert_eq!(fog(&w).rate, 32);
    }
    advance(&mut w, 0, &Port::default())?;
    assert_eq!(w.display.fog.current.rate, 31);
    assert_eq!(fog(&w).rate, 31);
    // Fade-out finishes the existing blend. The camera going into
    // another region after the exit request cannot start a new one.
    w.mission.game.screen = tenchu_kurenai::game::Screen::Leaving(Exit::Results);
    advance(&mut w, 0, &Port::default())?;
    assert_eq!(w.display.fog.current.rate, 30);
    assert_eq!(fog(&w).rate, 30);
    w.display.fog = tenchu_kurenai::scenery::FogState::new(&w.display.environment);
    let initial = w.display.fog.current;
    let camera = w.camera.view().eye;
    assert_ne!(w.display.environment.fog(camera.into(), None), initial);
    advance(&mut w, 0, &Port::default())?;
    assert_eq!(w.display.fog.current, initial);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_fog_continue() -> Result<()> {
    for coop in [false, true] {
        let mut w = setup(0, coop)?;
        w.mission.difficulty = 0;
        let id = usize::from(coop);
        // Place the selected player's eye inside the STG00 lantern room.
        let (p, _) = actor(&w, id);
        let camera = w
            .partner
            .as_ref()
            .map_or(&w.data.camera, |p| &p.data.camera);
        let offset = p.actor.stage_position - Camera::new(p, camera).view().eye;
        let point = Vec3::new(4000., -1000., -10500.) + offset;
        let yaw = p.actor.rotation.y;
        place_hero(&mut w, id, point, yaw);
        if let Some(p) = &mut w.partner {
            p.camera = Camera::new(&p.player, &p.data.camera);
        } else {
            w.camera = Camera::new(&w.player, &w.data.camera);
        }
        let idle = Port::default();
        for _ in 0..12 {
            advance(&mut w, 0, &idle)?;
        }
        let held = fog(&w);
        assert_eq!(held.rate, 57);
        let c = w
            .partner
            .as_mut()
            .map_or(&mut w.player.actor, |p| &mut p.player.actor);
        c.life = 0.;
        c.flags |= 0x10000000;
        for _ in 0..200 {
            let mut port = Port::default();
            if w.mission.game.prompt_alpha == 128. {
                port.digital.pressed = CIRCLE;
            }
            advance(&mut w, 0, &port)?;
            assert_eq!(fog(&w), held);
            if w.mission.score.continues == 1 {
                break;
            }
        }
        assert_eq!(w.mission.game.step, 51);
        let checkpoint = world_state(&w)?;
        let resume = |w: &mut World| -> Result<()> {
            for _ in 0..29 {
                advance(w, 0, &idle)?;
                assert_eq!(fog(w), held);
            }
            advance(w, 0, &idle)?;
            assert!(w.playing());
            assert_eq!(fog(w).rate, 56);
            if coop {
                assert_eq!(w.display.fog.current.rate, 72);
            }
            Ok(())
        };
        resume(&mut w)?;
        let end = world_state(&w)?;
        w.restore(checkpoint.decode::<WorldSnapshot>()?)?;
        resume(&mut w)?;
        compare(&w, &end, 0, 30)?;
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_fog_handoff_to_scene_camera() -> Result<()> {
    for coop in [false, true] {
        let mut w = party(16, true, 0, Hero::for_episode(16).unwrap(), coop);
        let mut port = Port::default();
        let mut held = None;
        for t in 0..100 {
            port.digital.held = if t == 13 { START } else { 0 };
            advance(&mut w, 0, &port)?;
            if t == 28 {
                // Last field of the sound read. The preceding cut reset
                // both lenses, then started the slot-one blend again.
                assert_ne!(w.mission.game.cutscene_status & 1, 0);
                held = Some(w.display.fog.current.far_defocus);
            }
        }
        let held = held.unwrap();
        assert_eq!(held, 937.4997);
        assert_eq!(w.display.fog.current.far_defocus, 750.);
        let outside = world_state(&w)?;
        w.restore(outside.decode::<WorldSnapshot>()?)?;
        assert_eq!(w.mission.game.judgment, 1);
        assert_eq!(w.display.fog.current.rate, 32);
        assert_eq!(
            w.story
                .as_ref()
                .unwrap()
                .director
                .playback
                .screen
                .background,
            1
        );
        // The next marker asks for scene 5. Camera 7 takes over before
        // the sound bank finishes loading, four fields before frame zero.
        w.mission.game.stage_events |= 0x10;
        for _ in 0..25 {
            advance(&mut w, 0, &port)?;
            if w.mission.game.cutscene_status & 1 != 0 {
                break;
            }
        }
        let d = &w.story.as_ref().unwrap().director;
        assert_eq!(d.scene, 5);
        assert!(matches!(d.phase, Phase::ReadCutBank(_)));
        assert_eq!(d.playback.screen.background, 0);
        assert_eq!(w.display.fog.current.far_defocus, held);
        let saved = world_state(&w)?;
        let mut margin = held;
        for expected in [31, 30, 30, 29] {
            advance(&mut w, 0, &port)?;
            margin += (1000. - held) * (1. / 60.);
            assert_eq!(w.display.fog.current.far_defocus, margin);
            assert_eq!(w.display.fog.current.rate, expected);
            assert_eq!(fog(&w), w.display.fog.current);
        }
        assert_eq!(w.story.as_ref().unwrap().director.phase, Phase::Playing);
        let target = world_state(&w)?;
        w.restore(saved.decode::<WorldSnapshot>()?)?;
        for _ in 0..4 {
            advance(&mut w, 0, &port)?;
        }
        compare(&w, &target, 16, 4)?;
    }
    Ok(())
}
