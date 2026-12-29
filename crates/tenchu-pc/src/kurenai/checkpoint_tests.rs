use super::Assets;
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
        if second {
            w.partner.as_mut().unwrap().player.sounds.push(1001);
        } else {
            w.player.sounds.push(1001);
        }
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

fn world_state(world: &World) -> Result<Snapshot> {
    let mut capture = Recorder::default();
    world.capture(&mut capture)?;
    capture.finish()
}

fn compare(world: &World, state: &Snapshot, episode: i16, tick: usize) -> Result<()> {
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
