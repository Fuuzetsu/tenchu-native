use super::Assets;
use crate::rewind::Recorder;
use glam::Vec3;
use tenchu_assets::{ReadAt, Result, kurenai::player::Hero};
use tenchu_kurenai::{
    audio::{Audio, Event},
    game::Request,
    input::Port,
    items::Rack,
    mission::{HitEvent, Mission},
    player::Control,
    save::Save,
    world::{ActorEdit, Playhouse, World},
};

fn party(assets: &Assets<impl ReadAt>, ep: u8) -> Result<(World, Audio)> {
    let mut w = World::load(
        assets,
        Hero::for_episode(ep).unwrap(),
        0,
        Mission::new(i16::from(ep), 1),
        0,
        &Rack::from_save([-1; 100]),
    )?;
    w.story = None;
    w.mission.game.cutscene_status = 0;
    w.mission.game.cutscene_mode = 0;
    w.mission.game.hidden = false;
    w.mission.in_cutscene = false;
    w.enable_coop(assets, 0)?;
    for _ in 0..6 {
        w.tick_coop([&Port::default(); 2], [Control::default(); 2], &mut || 7)?;
    }
    w.mission.game.flags = 0;
    w.mission.game.requests.clear();
    w.mission.hit_events.clear();
    let mut audio = Audio::load(assets)?;
    audio.configure(100, 0, false);
    audio.begin_world(assets, &w)?;
    Ok((w, audio))
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_stage_door_pan_and_falloff() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let approach = |opener, leave| -> Result<Vec<[i16; 2]>> {
        let (mut w, mut audio) = party(&assets, 7)?;
        // EP7 normally reads its opening scene first. Install the stage
        // effects but keep SeEvent paused so the only sounds are the panels.
        audio.event(
            &assets,
            Event::Stage {
                episode: 7,
                offset: 0,
            },
            &mut w.mission.random,
            &mut || 7,
        )?;
        let door = Vec3::new(13730., -2000., -970.);
        let start = w.player.actor.position;
        assert!(door.distance(start) > 9000.);
        w.edit_actor(opener, ActorEdit::Move(door))?;
        let p = if opener == 0 {
            &mut w.player
        } else {
            &mut w.partner.as_mut().unwrap().player
        };
        p.actor.rotation.y = std::f32::consts::FRAC_PI_2;
        p.model.set_direction(p.actor.rotation);
        let mut cues = vec![];
        let mut samples = vec![];
        for field in 0..16 {
            if leave && field == 4 {
                w.edit_actor(opener, ActorEdit::Move(start))?;
            }
            let before = audio.tick_world(
                &assets,
                &mut w,
                [&Port::default(); 2],
                [Control::default(); 2],
                &mut || 7,
            )?;
            for hit in &w.mission.hit_events {
                if let HitEvent::PositionSound(id, _) = hit {
                    cues.push((field, *id));
                }
            }
            let out = audio.tick_after_tasks(&assets, before, false)?;
            if field == 1 {
                assert!(out.iter().any(|[left, right]| left != right));
            }
            if leave && field > 4 {
                assert!(out.iter().all(|s| *s == [0; 2]));
            }
            samples.extend(out);
        }
        assert_eq!(cues[0], (0, 3153));
        if !leave {
            assert_eq!(cues[1], (13, 3154));
        }
        Ok(samples)
    };
    // Both heroes reach the panel with the same eye and heading. The
    // other camera remains on the far side of the stage in each case.
    let lead = approach(0, false)?;
    assert!(lead == approach(1, false)?);
    let _ = approach(1, true)?;
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_stage_torch_and_camera_handoff() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let (mut w, mut audio) = party(&assets, 11)?;
    // An isolated flame in the third voice row, beside neither of
    // the two emitters at the opening player position.
    let source = assets.ambient_sounds(5)?[2][0];
    assert_eq!(
        (source.sound, source.position),
        (3135, [3687., -950., -10697.])
    );
    assert!(
        w.display
            .environment
            .lights(source.position, u32::MAX)
            .iter()
            .any(|l| l.position == source.position && l.flags & 0x8000 != 0)
    );
    let active = |audio: &Audio| {
        audio
            .emitters()
            .any(|(e, on)| on && e.position == source.position)
    };
    let step = |audio: &mut Audio, w: &mut World| {
        audio.world(&assets, w, &mut || {
            panic!("no pitch variation on a JP torch")
        })?;
        audio.tick(&assets, w.mission.game.paused)
    };
    let other = &mut w.partner.as_mut().unwrap().player.actor;
    let start = other.position;
    let near = Vec3::from(source.position) - Vec3::Y * other.height;
    other.position = near;
    for _ in 0..4 {
        step(&mut audio, &mut w)?;
    }
    assert!(active(&audio));
    assert_eq!(audio.emitters().filter(|(_, on)| *on).count(), 3);
    let mut record = Recorder::default();
    audio.capture(&mut record)?;
    let mut restored = Audio::load(&assets)?;
    restored.restore(&assets, record.finish()?.decode()?)?;
    let compare = |audio: &mut Audio, other: &mut Audio, w: &mut World| -> Result<()> {
        assert!(step(audio, w)? == step(other, w)?);
        assert_eq!(active(audio), active(other));
        Ok(())
    };
    w.mission.game.paused = true;
    w.partner.as_mut().unwrap().player.actor.position = start;
    compare(&mut audio, &mut restored, &mut w)?;
    assert!(active(&audio));
    w.mission.game.paused = false;
    compare(&mut audio, &mut restored, &mut w)?;
    assert!(!active(&audio));
    // Walking back immediately leaves a distance delay. The next
    // ResumeSeEvent remeasures the remote hero and restarts the channel.
    w.partner.as_mut().unwrap().player.actor.position = near;
    compare(&mut audio, &mut restored, &mut w)?;
    assert!(!active(&audio));
    w.mission
        .game
        .requests
        .push(Request::Audio(Event::Ambient(true)));
    compare(&mut audio, &mut restored, &mut w)?;
    assert!(active(&audio));
    w.mission.game.requests.clear();
    w.mission.in_cutscene = true;
    w.mission.game.cutscene_status = 1;
    compare(&mut audio, &mut restored, &mut w)?;
    assert!(!active(&audio));

    audio.end_world();
    let mut gallery = Playhouse::load(&assets, &Save::default(), 0, 0, Default::default())?;
    for _ in 0..16 {
        gallery.tick(&assets, &Port::default(), &mut || 7)?;
        audio.world(&assets, &mut gallery.world, &mut || 7)?;
        audio.tick(&assets, false)?;
        assert!(!audio.emitters().any(|(_, on)| on));
    }
    Ok(())
}
