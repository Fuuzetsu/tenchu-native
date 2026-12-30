use super::Assets;
#[path = "checkpoint_tests/cloth.rs"]
mod cloth;
#[path = "checkpoint_tests/disguise.rs"]
mod disguise;
#[path = "checkpoint_tests/item_launch.rs"]
mod item_launch;
#[path = "checkpoint_tests/music.rs"]
mod music;
#[path = "checkpoint_tests/weapons.rs"]
mod weapons;
use crate::rewind::{Recorder, Snapshot};
use tenchu_assets::{
    Result,
    kurenai::{audio::HALF_FRAMES, player::Hero},
};
use tenchu_kurenai::{
    audio::{Audio, Event, Music},
    checkpoint::{AudioSnapshot, WorldSnapshot},
    input::{CIRCLE, DOWN, Port, START},
    items::Rack,
    mission::{GameMode, Mission},
    random::Random,
    world::World,
};

fn audio_state(audio: &Audio) -> Result<Snapshot> {
    let mut capture = Recorder::default();
    audio.capture(&mut capture)?;
    capture.finish()
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_checkpoint_audio() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut a = Audio::load(&assets)?;
    a.configure(85, 78, true);
    a.set_stereo(true);
    let mut random = Random::default();
    let mut timer = || 8723;
    a.events(
        &assets,
        [
            Event::Player(1),
            Event::Cutscene {
                block: 0,
                number: 0,
            },
            Event::Music(Music::Loop(55)),
        ],
        &mut random,
        &mut timer,
    )?;
    for _ in 0..3 {
        a.tick(&assets, false)?;
    }
    let mut pcm = vec![[0; 2]; HALF_FRAMES * 93 + 631];
    a.mix(&assets, &mut pcm)?;
    a.events(
        &assets,
        [
            Event::Voice(1001, 4),
            Event::SceneVoice(4001, 1),
            Event::Sound(22),
        ],
        &mut random,
        &mut timer,
    )?;
    a.tick(&assets, false)?;
    a.event(&assets, Event::Player(0), &mut random, &mut timer)?;
    a.pause_sound(3);
    let point = audio_state(&a)?;
    assert!(point.bytes()?.len() < 4096);
    let mut b = Audio::load(&assets)?;
    b.restore(&assets, point.decode::<AudioSnapshot>()?)?;
    assert_eq!(audio_state(&b)?.bytes()?, point.bytes()?);
    for n in 0..160 {
        let paused = (11..26).contains(&n);
        if n == 65 {
            a.music(Music::Once(55));
            b.music(Music::Once(55));
        }
        if matches!(n, 1 | 20 | 32 | 97) {
            let state = audio_state(&a)?;
            b.mix(&assets, &mut pcm[..HALF_FRAMES * 13])?;
            b.restore(&assets, state.decode()?)?;
        }
        assert!(
            a.tick(&assets, paused)? == b.tick(&assets, paused)?,
            "audio mismatch at {n}"
        );
    }
    assert_eq!(audio_state(&a)?.bytes()?, audio_state(&b)?.bytes()?);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_checkpoint_pending_music_volume() -> Result<()> {
    use tenchu_kurenai::audio::FRAMES;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let play = || -> Result<Audio> {
        let mut audio = Audio::load(&assets)?;
        audio.music(Music::Loop(7));
        for _ in 0..3 {
            audio.tick(&assets, false)?;
        }
        Ok(audio)
    };

    // Moving the options slider to zero leaves the remainder of this
    // transfer audible. A save made between the request and the interrupt
    // must retain both gains.
    let mut control = play()?;
    let mut audio = play()?;
    audio.configure(0, 0, false);
    let point = audio_state(&audio)?;
    let mut restored = Audio::load(&assets)?;
    restored.restore(&assets, point.decode()?)?;
    let mut original = vec![[0; 2]; 2 * HALF_FRAMES - FRAMES];
    let mut muted = original.clone();
    let mut resumed = original.clone();
    control.mix(&assets, &mut original)?;
    audio.mix(&assets, &mut muted)?;
    restored.mix(&assets, &mut resumed)?;
    let boundary = HALF_FRAMES - FRAMES;
    assert!(original[..boundary].iter().any(|&f| f != [0; 2]));
    assert!(original[boundary..].iter().any(|&f| f != [0; 2]));
    assert!(muted[..boundary] == original[..boundary]);
    assert!(muted[boundary..].iter().all(|&f| f == [0; 2]));
    assert!(resumed == muted);

    // Cancelling the pause before the next transfer restores the new
    // play volume immediately. Disable cue volume for this comparison.
    restored.configure(0, 100, false);
    control.tick(&assets, false)?;
    assert!(restored.tick(&assets, true)? == [[0; 2]; FRAMES]);
    let expected = control.tick(&assets, false)?;
    assert!(expected.iter().any(|&f| f != [0; 2]));
    assert!(restored.tick(&assets, false)? == expected);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_checkpoint_player_banks() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut w = World::load(
        &assets,
        Hero::Ayame,
        0,
        Mission::new(0, 1),
        0,
        &Rack::from_save([-1; 100]),
    )?;
    w.enable_coop(&assets, 0)?;
    w.partner.as_mut().unwrap().player.actor.position = w.player.actor.position;
    w.mission.game.requests.clear();
    w.mission.hit_events.clear();
    let mut clip = |primary: Hero, second: bool| -> Result<Vec<[i16; 2]>> {
        let mut a = Audio::load(&assets)?;
        a.begin_world(&assets, &w)?;
        let mut b = Audio::load(&assets)?;
        w.mission.random = Random::default();
        a.event(
            &assets,
            Event::Player(primary as u8),
            &mut w.mission.random,
            &mut || 8723,
        )?;
        let actor = if second {
            &w.partner.as_ref().unwrap().player.actor
        } else {
            &w.player.actor
        };
        w.mission.hit_events.clear();
        w.mission.hit_events.push(actor.sound_event(1001));
        a.world(&assets, &mut w, &mut || 8723)?;
        let mut samples = Vec::new();
        for frame in 0..16 {
            // Both the pending IOP command and its live sample survive rewind.
            if frame < 2 {
                b.restore(&assets, audio_state(&a)?.decode::<AudioSnapshot>()?)?;
            }
            let output = a.tick(&assets, false)?;
            assert!(output == b.tick(&assets, false)?);
            samples.extend(output);
        }
        Ok(samples)
    };
    let ayame = clip(Hero::Ayame, false)?;
    let rin = clip(Hero::Rin, false)?;
    let partner = clip(Hero::Ayame, true)?;
    assert!(partner.iter().any(|&s| s != [0; 2]));
    assert!(ayame != rin);
    assert!(partner == rin);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_local_player_voices() -> Result<()> {
    use Hero::{Ayame, Rin};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut world = World::load(
        &assets,
        Ayame,
        0,
        Mission::new(0, 1),
        0,
        &Rack::from_save([-1; 100]),
    )?;
    world.enable_coop(&assets, 0)?;
    let mut source = Audio::load(&assets)?;
    source.begin_world(&assets, &world)?;
    let silent = audio_state(&source)?;
    let mut local = Audio::load(&assets)?;
    let mut random = Random::default();
    // P1 is Ayame. A change to one bank cannot affect P2 or story dialogue.
    for (sound, swapped, different) in [
        (1001, [Rin, Rin], true),
        (2001, [Rin, Rin], false),
        (2003, [Ayame, Ayame], true),
        (1003, [Ayame, Ayame], false),
        (22, [Ayame, Rin], false),
        (4001, [Ayame, Rin], false),
    ] {
        // The IOP drains queued commands after the mixer starts.
        // Isolate each cue from the previous voice during that delay.
        source.restore(&assets, silent.decode::<AudioSnapshot>()?)?;
        if sound == 4001 {
            source.event(
                &assets,
                Event::Cutscene {
                    block: 0,
                    number: 0,
                },
                &mut random,
                &mut || 7,
            )?;
        }
        source.event(&assets, Event::Voice(sound, 4), &mut random, &mut || 7)?;
        local.set_player_voices(&assets, swapped)?;
        local.restore(&assets, audio_state(&source)?.decode::<AudioSnapshot>()?)?;
        let mut changed = false;
        for tick in 0..34 {
            if tick == 3 {
                local.restore(&assets, audio_state(&source)?.decode::<AudioSnapshot>()?)?;
            }
            let a = source.tick(&assets, false)?;
            let b = local.tick(&assets, false)?;
            changed |= a != b;
            assert!(audio_state(&source)?.bytes()? == audio_state(&local)?.bytes()?);
        }
        assert_eq!(changed, different, "cue {sound}");
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_custom_audio_preserves_the_source_timeline() -> Result<()> {
    use std::sync::Arc;
    use tenchu_assets::audio::stream::Clip;
    use tenchu_kurenai::audio::CustomAudio;

    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let clip = |value: i16| {
        Some(Arc::new(Clip {
            rate: 24000,
            frames: vec![[value, -value]; 29],
        }))
    };
    let clips = CustomAudio {
        block: clip(7000),
        clash: clip(-7000),
        mission: clip(8000),
        boss: clip(9000),
        finale: clip(10000),
    };
    for (request, expected) in [
        (Music::Loop(10), Some(8000)),
        (Music::Loop(21), Some(8000)),
        (Music::Loop(22), Some(9000)),
        (Music::Loop(23), Some(9000)),
        (Music::Loop(24), Some(10000)),
        (Music::Loop(25), Some(10000)),
        (Music::Loop(9), None),
        (Music::Loop(26), None),
        (Music::Once(10), None),
    ] {
        let mut disc = Audio::load(&assets)?;
        let mut custom = Audio::load(&assets)?;
        custom.set_custom_audio(clips.clone());
        disc.music(request);
        custom.music(request);
        for index in 0..9 {
            if index == 5 {
                custom.restore(&assets, audio_state(&disc)?.decode::<AudioSnapshot>()?)?;
            }
            if index == 8 {
                custom.set_custom_audio(CustomAudio::default());
            }
            let original = disc.tick(&assets, false)?;
            let output = custom.tick(&assets, false)?;
            if let Some(sample) = expected
                && (2..8).contains(&index)
            {
                assert!(output.iter().all(|&pair| pair == [sample - 1, -sample]));
                assert!(output != original);
            } else {
                assert!(output == original);
            }
            assert!(audio_state(&disc)?.bytes()? == audio_state(&custom)?.bytes()?);
        }
    }

    let mut world = World::load(
        &assets,
        Hero::Ayame,
        0,
        Mission::new(0, 1),
        0,
        &Rack::from_save([-1; 100]),
    )?;
    world.mission.game.requests.clear();
    world.mission.hit_events.clear();
    for (action, sound, sign) in [
        (0x1d, 38, 1),
        (0x1d, 41, 1),
        (0x1f, 39, 1),
        (0x4a, 38, -1),
        (0x4a, 40, -1),
    ] {
        let mut custom = Audio::load(&assets)?;
        custom.set_custom_audio(clips.clone());
        custom.begin_world(&assets, &world)?;
        world.player.actor.action = action;
        world.mission.hit_events.clear();
        world
            .mission
            .hit_events
            .push(world.player.actor.sound_event(sound));
        custom.world(&assets, &mut world, &mut || 8723)?;
        let checkpoint = audio_state(&custom)?;
        let mut disc = Audio::load(&assets)?;
        disc.restore(&assets, checkpoint.decode::<AudioSnapshot>()?)?;
        // A fresh F7 mixer receives local preferences after restoring the voices.
        let mut resumed = Audio::load(&assets)?;
        resumed.restore(&assets, checkpoint.decode::<AudioSnapshot>()?)?;
        resumed.set_custom_audio(clips.clone());
        let output = custom.tick(&assets, false)?;
        assert!(
            resumed.tick(&assets, false)? == output,
            "action {action:#x}, sound {sound}"
        );
        let original = disc.tick(&assets, false)?;
        let audible: Vec<_> = output.iter().filter(|&&v| v != [0, 0]).collect();
        assert_eq!(audible.len(), 58);
        assert!(
            audible
                .iter()
                .all(|v| v[0].signum() == sign && v[1].signum() == -sign)
        );
        assert!(original != output);
        assert!(audio_state(&disc)?.bytes()? == audio_state(&custom)?.bytes()?);
        custom.set_custom_audio(Default::default());
        assert!(custom.tick(&assets, false)? == disc.tick(&assets, false)?);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_checkpoint_partner_fog() -> Result<()> {
    use tenchu_kurenai::{player::Control, world::ActorEdit};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut w = World::load(
        &assets,
        Hero::Rin,
        0,
        Mission::new(0, 1),
        0,
        &Rack::from_save([-1; 100]),
    )?;
    w.enable_coop(&assets, 0)?;
    w.story = None;
    w.mission.game.cutscene_status = 0;
    w.mission.game.cutscene_mode = 0;
    w.mission.game.hidden = false;
    let step = |w: &mut World| {
        w.tick_coop(
            [&Port::default(), &Port::default()],
            [Control::default(); 2],
            &mut || 7,
        )
    };
    for _ in 0..12 {
        step(&mut w)?;
    }
    let inner = glam::Vec3::new(4000., -1000., -10500.);
    let outer = w.display.fog.current;
    let target = w.display.environment.fog(inner.into(), None);
    assert_ne!(target, outer);
    let p = w.partner.as_ref().unwrap();
    let camera = tenchu_kurenai::camera::Camera::new(&p.player, &p.data.camera);
    let point = inner + (p.player.actor.stage_position - camera.view().eye);
    w.edit_actor(1, ActorEdit::Move(point))?;
    let p = w.partner.as_ref().unwrap();
    assert_eq!(
        w.display.environment.fog(p.camera.view().eye.into(), None),
        target
    );
    let partner_fog = |w: &World| w.partner.as_ref().unwrap().fog.current;
    step(&mut w)?;
    assert_eq!(w.display.fog.current, outer);
    assert_eq!(partner_fog(&w).rate, 70);
    for _ in 1..23 {
        step(&mut w)?;
    }
    let mid = partner_fog(&w);
    assert_ne!(mid, outer);
    assert_ne!(mid, target);
    w.mission.game.paused = true;
    for _ in 0..4 {
        step(&mut w)?;
    }
    assert_eq!(partner_fog(&w), mid);
    w.mission.game.paused = false;
    let state = world_state(&w)?;
    for _ in 23..60 {
        step(&mut w)?;
    }
    assert_eq!(partner_fog(&w), target);
    assert_eq!(w.display.fog.current, outer);
    let end = world_state(&w)?;
    w.restore(state.decode::<WorldSnapshot>()?)?;
    assert_eq!(partner_fog(&w), mid);
    for _ in 23..60 {
        step(&mut w)?;
    }
    compare(&w, &end, 0, 60)?;
    w.mission.game.cutscene_status = 1;
    step(&mut w)?;
    assert!(!w.partner.as_ref().unwrap().visible);
    assert_eq!(partner_fog(&w), w.display.fog.current);
    w.mission.game.cutscene_status = 0;
    step(&mut w)?;
    assert!(w.partner.as_ref().unwrap().visible);
    assert_eq!(partner_fog(&w), w.display.fog.current);
    Ok(())
}

pub(super) fn world_state(world: &World) -> Result<Snapshot> {
    let mut capture = Recorder::default();
    world.capture(&mut capture)?;
    capture.finish()
}

pub(super) fn compare(world: &World, state: &Snapshot, episode: i16, tick: usize) -> Result<()> {
    let source = state.bytes()?;
    let restored = world_state(world)?.bytes()?;
    let diff = source.iter().zip(&restored).position(|(a, b)| a != b);
    assert!(
        source == restored,
        "Kurenai episode {episode}, tick {tick}, checkpoint mismatch at {diff:?} ({} / {} bytes)",
        source.len(),
        restored.len()
    );
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_checkpoint_replaced_scene_props() -> Result<()> {
    use tenchu_kurenai::{save::Save, skin::prop_matrix, world::Playhouse};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut gallery = Playhouse::load(&assets, &Save::default(), 14, 0, Default::default())?;
    for tick in 0..=5225 {
        assert!(!gallery.tick(&assets, &Port::default(), &mut || 7)?);
        let expected: &[u32] = match tick {
            5 | 3095 => &[2, 1, 7],
            3045 => &[2, 1, 2, 1, 7],
            5225 => &[2, 1],
            _ => continue,
        };
        let w = &mut gallery.world;
        if tick == 3045 {
            let state = world_state(w)?;
            w.restore(state.decode::<WorldSnapshot>()?)?;
            compare(w, &state, 7, tick)?;
        }
        let actor = w
            .story
            .as_ref()
            .unwrap()
            .cast
            .members
            .iter()
            .find(|m| m.track.index == 4)
            .unwrap();
        let models = actor
            .track
            .props
            .models()
            .filter_map(|p| {
                let matrix = prop_matrix(p, &actor.model)?;
                assert!(p.definition.stage);
                if p.definition.model == 1 {
                    assert_eq!(
                        matrix.w_axis.truncate().to_array(),
                        [13677., -2100., -1050.]
                    );
                }
                Some(p.definition.model)
            })
            .collect::<Vec<_>>();
        assert_eq!(models, expected, "scene prop tasks at tick {tick}");
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_checkpoint_world() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut previous: Option<Snapshot> = None;
    for (episode, mode, coop) in [
        (0, GameMode::Story, false),
        (1, GameMode::Story, true),
        (5, GameMode::Direct, false),
        (16, GameMode::Direct, false),
        (21, GameMode::BossPractice, false),
        (32, GameMode::Tutorial, false),
        (33, GameMode::Survival, false),
    ] {
        let load = || -> Result<World> {
            let mut mission = Mission::new(episode, 1);
            mission.mode = mode;
            let hero = Hero::for_episode(episode as u8).unwrap_or(Hero::Ayame);
            let mut world = World::load(&assets, hero, 0, mission, 0, &Rack::from_save([-1; 100]))?;
            if coop {
                world.enable_coop(&assets, 0)?;
            }
            Ok(world)
        };
        let mut a = load()?;
        let mut b = load()?;
        let initial = world_state(&a)?;
        if let Some(last) = previous {
            let other = last.decode::<WorldSnapshot>()?;
            assert!(!other.compatible(&a));
            assert!(a.restore(other).is_err());
            compare(&a, &initial, episode, 0)?;
        }
        let step = |w: &mut World, tick: usize| {
            let mut port = Port::default();
            if mode == GameMode::Tutorial {
                match tick {
                    46 | 47 => port.menu_repeat = DOWN,
                    48 => port.digital.pressed = CIRCLE,
                    113 => port.digital.pressed = START,
                    _ => (),
                }
            }
            w.tick(&port, Default::default(), &mut || 7)
        };
        let mut points = Vec::new();
        for tick in 0..152 {
            if matches!(tick, 0..=4 | 18 | 40 | 77 | 115)
                || (mode == GameMode::Tutorial && a.mission.game.stage_read_status != 1)
            {
                points.push((tick, world_state(&a)?));
            }
            step(&mut a, tick)?;
        }
        let target = world_state(&a)?;
        for (tick, point) in points.into_iter().rev() {
            let state = point.decode::<WorldSnapshot>()?;
            assert!(state.compatible(&b), "episode {episode}, tick {tick}");
            b.restore(state)?;
            compare(&b, &point, episode, tick)?;
            for frame in tick..152 {
                step(&mut b, frame)?;
            }
            compare(&b, &target, episode, 152)?;
        }
        // Stage emitters retain their independent clocks and pose before
        // motion. Keep the existing budget for all other mutable tasks.
        let stage = postcard::to_allocvec(&a.mission.particles.stage)
            .unwrap()
            .len();
        let size = target.bytes()?.len();
        assert!(size < 384 * 1024 && size - stage < 256 * 1024);
        previous = Some(target);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_checkpoint_collision() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut mission = Mission::new(7, 1);
    mission.mode = GameMode::Direct;
    let mut world = World::load(
        &assets,
        Hero::Rin,
        0,
        mission,
        0,
        &Rack::from_save([-1; 100]),
    )?;
    let closed = world_state(&world)?;
    let door = world
        .stage
        .groups
        .iter()
        .position(|g| g.flags & 0x40 != 0 && g.object == 0 && !g.faces.is_empty())
        .unwrap();
    let group = &mut world.stage.groups[door];
    let before = (group.flags, group.faces[0].flags);
    group.flags ^= 0x10;
    group.faces[0].flags ^= 0x1000000;
    let open = world_state(&world)?;
    assert!(open.bytes()? != closed.bytes()?);
    for (state, flags) in [
        (&closed, before),
        (&open, (before.0 ^ 0x10, before.1 ^ 0x1000000)),
    ] {
        world.restore(state.decode()?)?;
        let group = &world.stage.groups[door];
        assert_eq!((group.flags, group.faces[0].flags), flags);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_sound_library_tracks_voices_without_recording_restores() -> Result<()> {
    use std::{collections::BTreeMap, sync::Arc};
    use tenchu_assets::{audio::stream::Clip, kurenai::audio::Bank};
    use tenchu_audio::library::{Original, Rule, Selection, Shared, kurenai};
    use tenchu_kurenai::audio::CustomAudio;

    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let shared = Shared::default();
    let clip = |value: i16| {
        Arc::new(Clip {
            rate: 48000,
            frames: vec![[value, -value]; 1600],
        })
    };
    let rule = |value| Rule {
        clips: vec![clip(value)],
        selection: Selection::First,
        gain: 0.5,
        muted: false,
    };
    let install = |rules| shared.lock().unwrap().install(true, rules);
    let mut disc = Audio::load(&assets)?;
    let mut audio = Audio::load(&assets)?;
    let world = World::load(
        &assets,
        Hero::Rin,
        0,
        Mission::new(0, 1),
        0,
        &Rack::from_save([-1; 100]),
    )?;
    install(BTreeMap::from([
        (
            kurenai::episode(0),
            Rule {
                clips: vec![clip(12000), clip(-12000)],
                selection: Selection::Cycle,
                ..rule(0)
            },
        ),
        (kurenai::music(10), rule(10000)),
        (kurenai::MISSION.into(), rule(8000)),
    ]));
    audio.set_sound_library(shared.clone());
    audio.set_music_fallback(Some(clip(2000)));
    for mixer in [&mut audio, &mut disc] {
        mixer.begin_world(&assets, &world)?;
        mixer.music(Music::Loop(10));
    }
    for (n, expected) in [0, 0, 6000, 6000, 5000, 4000, 3000, 2000, -1]
        .into_iter()
        .enumerate()
    {
        match n {
            3 => {
                // F7 can enter an episode with its mission loop already playing.
                audio = Audio::load(&assets)?;
                audio.restore(&assets, audio_state(&disc)?.decode()?)?;
                audio.set_sound_library(shared.clone());
                audio.set_music_fallback(Some(clip(2000)));
            }
            4 => install(BTreeMap::from([(kurenai::music(10), rule(10000))])),
            5 => install(BTreeMap::from([(kurenai::MISSION.into(), rule(8000))])),
            6 => audio.set_custom_audio(CustomAudio {
                mission: Some(clip(3000)),
                ..Default::default()
            }),
            7 => {
                audio.set_custom_audio(CustomAudio::default());
                shared.lock().unwrap().install(false, BTreeMap::new());
            }
            8 => audio.set_music_fallback(None),
            _ => {}
        }
        let native = disc.tick(&assets, false)?;
        let output = audio.tick(&assets, false)?;
        if expected > 0 {
            assert!(
                output.iter().all(|&pair| pair == [expected - 1, -expected]),
                "step {n}"
            );
        } else {
            assert!(output == native);
        }
        assert!(audio_state(&disc)?.bytes()? == audio_state(&audio)?.bytes()?);
    }
    {
        let library = shared.lock().unwrap();
        assert_eq!(library.recent.len(), 2);
        assert!(
            library
                .recent
                .iter()
                .all(|row| row.count == 1 && matches!(row.original, Original::KurenaiMusic(10)))
        );
    }

    let (key, _) = kurenai::effect(Bank::Common, 38);
    install(BTreeMap::from([(
        key.clone(),
        Rule {
            clips: vec![clip(5000), clip(-5000)],
            selection: Selection::Cycle,
            ..rule(0)
        },
    )]));
    let mut audio = Audio::load(&assets)?;
    audio.set_sound_library(shared.clone());
    let mut disc = Audio::load(&assets)?;
    for direction in [1, -1] {
        for mixer in [&mut audio, &mut disc] {
            mixer.event(
                &assets,
                Event::Voice(38, 1),
                &mut Random::default(),
                &mut || 427,
            )?;
        }
        let output = audio.tick(&assets, false)?;
        disc.tick(&assets, false)?;
        assert_eq!(output[100][0].signum(), direction);
        let state = audio_state(&disc)?;
        assert!(state.bytes()? == audio_state(&audio)?.bytes()?);
        // Rewind can rebuild this active voice many times. It must not
        // advance a cycle or count as a new source play.
        for _ in 0..3 {
            audio.restore(&assets, state.decode()?)?;
            let resumed = audio.tick(&assets, false)?;
            assert_eq!(resumed[100][0].signum(), direction);
        }
        audio.restore(&assets, state.decode()?)?;
    }
    let recent = shared.lock().unwrap().recent.front().unwrap().clone();
    assert_eq!(recent.id, key);
    assert_eq!(recent.count, 2);
    let preview = recent.original.prepare_preview().unwrap();
    let sample = &assets.sound_bank(Bank::Common)?.samples[37];
    assert_eq!(preview.frames.len(), sample.frames.len());
    assert!(
        preview
            .frames
            .iter()
            .zip(&sample.frames)
            .all(|(&pair, &mono)| pair == [mono; 2])
    );
    install(BTreeMap::from([(
        key,
        Rule {
            muted: true,
            ..rule(0)
        },
    )]));
    assert!(
        audio
            .tick(&assets, false)?
            .iter()
            .all(|&pair| pair == [0; 2])
    );
    assert_eq!(shared.lock().unwrap().recent[0].count, 2);
    Ok(())
}
