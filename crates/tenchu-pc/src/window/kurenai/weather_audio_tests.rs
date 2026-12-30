use super::super::{Campaign, Disc, Players, Settings, Storage, Store};
use super::*;
use crate::{
    audio::output::{Command, Output},
    rewind::Recorder,
    settings::{Weather, library::Manager},
    window::rewind::native::Target,
};
use tenchu_assets::Result;
use tenchu_kurenai::{audio::Audio, menu::Request, mission::GameMode, player::View};

fn disc() -> Result<Disc> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    Disc::open(crate::source::open_disc(path.as_ref())?)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_weather_audio_follows_local_camera_and_master() -> Result<()> {
    let disc = disc()?;
    let mut audio = Audio::load(&disc)?;
    for (level, gain) in [(50, 8200.), (0, 0.), (100, 16383.)] {
        audio.configure(level, 100, false);
        audio.tick(&disc, false)?;
        assert_eq!(audio.effects_level(), gain / 16384.);
    }
    let menu = Campaign::open(disc, Storage::volatile(), None, false)?;
    let mut campaign = menu.for_network(
        Request {
            mode: GameMode::AllMissions,
            episode: 13,
            hero: tenchu_assets::kurenai::player::Hero::for_episode(13).unwrap(),
            ..Default::default()
        },
        Default::default(),
    )?;
    let world = campaign.world_mut().unwrap();
    world.story = None;
    world.mission.game.cutscene_status = 0;
    world.mission.game.cutscene_mode = 0;
    world.mission.game.hidden = false;
    for _ in 0..3 {
        campaign.tick(&mut Default::default(), &mut || 7)?;
    }
    let world = campaign.world().unwrap();
    let roof = Vec3::new(800., -2300., -1800.);
    let outside = Vec3::new(502., -2300., -1954.);
    let camera = |eye| {
        Some((
            View {
                eye,
                target: eye + Vec3::X,
                yaw: 0.,
                direct: false,
            },
            400.,
        ))
    };
    let mut options = Options {
        cinematic: [camera(roof), camera(outside)],
        ..Default::default()
    };
    assert!(options.split(world));
    let bed = |settings: &Weather, options: &Options| {
        settings.ambience(|direction| exposed(&world.stage, listener(world, options), direction))
    };
    let rain = Weather {
        mode: WeatherMode::Rain,
        rain_volume: 60,
        amount: 50,
        wind: 0,
        ..Default::default()
    };
    assert_eq!(
        bed(&rain, &options),
        Ambience {
            rain: 0.3,
            wind: 0.,
            exposure: 0.
        }
    );
    options.network_view = Some(1);
    assert_eq!(bed(&rain, &options).exposure, 1.);
    let wind = Weather {
        mode: WeatherMode::Blizzard,
        wind: 55,
        heading: 240,
        ..rain
    };
    let sheltered = bed(&wind, &options);
    assert_eq!(sheltered.exposure, 0.);
    assert!(sheltered.wind > 0.5 && sheltered.rain == 0.);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_weather_audio_pause_mute_retro_and_rewind() -> Result<()> {
    let root =
        std::env::temp_dir().join(format!("tenchu-krn-weather-audio-{}", std::process::id()));
    let mut menu = Campaign::open(disc()?, Storage::volatile(), None, false)?;
    assert!(menu.weather_scene().is_none());
    assert!(menu.preview_weather(30).is_err());
    let mut campaign = menu.benchmark(3, 0)?;
    for _ in 0..120 {
        campaign.tick(&mut Default::default(), &mut || 7)?;
    }
    let (output, commands) = Output::recording();
    let mut s = Session::with_campaign(
        campaign,
        Settings::default(),
        Store {
            path: root.join("settings.json"),
        },
        Players::Solo,
        Some(Pcm::connect(output)),
        Manager::new(root.join("presets.json")),
    );
    assert!(matches!(commands.try_recv(), Ok(Command::Stream(_))));
    s.update_weather_audio(None);
    assert!(commands.try_recv().is_err());
    s.settings.graphics.weather = Weather {
        mode: WeatherMode::Rainstorm,
        lightning_interval: 8,
        rain_volume: 80,
        ..Default::default()
    };
    let snapshot = |s: &Session| {
        s.campaign
            .checkpoint(&s.pads, &s.settings, &mut Recorder::default())
    };
    let paused = || {
        commands
            .try_iter()
            .any(|c| matches!(c, Command::StopAmbience))
    };
    let rain = || {
        commands
            .try_iter()
            .any(|c| matches!(c, Command::Ambience(a) if a.rain > 0.))
    };
    let start = snapshot(&s)?.bytes()?;
    s.update_weather_audio(None);
    assert!(rain());
    s.update_weather_audio(s.weather_time());
    assert!(commands.try_recv().is_err());
    assert!(start == snapshot(&s)?.bytes()?);

    // Native pause still needs the PCM stream for the pause menu cursor.
    s.campaign.world_mut().unwrap().mission.game.paused = true;
    s.update_weather_audio(s.weather_time());
    assert!(paused());
    assert!(s.audio.as_ref().unwrap().game_audio());
    s.campaign.world_mut().unwrap().mission.game.paused = false;
    s.update_weather_audio(s.weather_time());
    assert!(rain());
    s.settings.retro = true;
    s.advance()?;
    assert!(paused());
    s.settings.retro = false;
    s.advance()?;
    assert!(rain());
    s.settings.volume = 0;
    s.advance()?;
    assert!(paused());
    s.settings.volume = 100;
    s.advance()?;
    assert!(rain());

    // Compare a delayed strike replayed from a checkpoint at a different
    // host cadence. This never derives thunder from a rendered frame.
    s.edit(crate::settings::overlay::Edit::WeatherPreview(300));
    assert!(paused());
    assert_eq!(s.weather_time().unwrap().1, 9000);
    let point = snapshot(&s)?;
    let next = |s: &mut Session, stride| -> Result<_> {
        for _ in 0..600 / stride {
            let before = s.weather_time();
            for _ in 0..stride {
                s.campaign.tick(&mut Default::default(), &mut || 7)?;
            }
            s.update_weather_audio(before);
            if let Some(cue) = commands.try_iter().find_map(|cmd| match cmd {
                Command::Thunder(cue) => cue,
                _ => None,
            }) {
                return Ok(cue);
            }
        }
        Err(format!(
            "No thunder at stride {stride} after {:?}",
            s.weather_time()
        ))
    };
    let first = next(&mut s, 3)?;
    s.restore_frame(&point, true, false)?;
    assert_eq!(s.weather_time().unwrap().1, 9000);
    let stops: Vec<_> = commands.try_iter().collect();
    assert!(stops.iter().any(|cmd| matches!(cmd, Command::StopAmbience)));
    assert!(
        stops
            .iter()
            .any(|cmd| matches!(cmd, Command::Thunder(None)))
    );
    s.advance()?;
    assert!(!rain());
    s.paused = false;
    s.advance()?;
    assert!(s.audio.as_ref().unwrap().game_audio());
    assert_eq!(next(&mut s, 1)?, first);
    s.settings.graphics.weather.thunder = 0;
    s.update_weather_audio(s.weather_time());
    assert!(
        commands
            .try_iter()
            .any(|cmd| matches!(cmd, Command::Thunder(None)))
    );
    s.settings.graphics.weather.rain_volume = 0;
    s.update_weather_audio(s.weather_time());
    assert!(paused());
    Ok(())
}
