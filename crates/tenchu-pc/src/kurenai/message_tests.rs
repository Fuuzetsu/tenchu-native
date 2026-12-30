use super::Assets;
use tenchu_assets::kurenai::{
    player::Hero,
    ui::{Blend, SOLID},
};
use tenchu_kurenai::{
    audio::Audio,
    cutscene::{Director, Phase},
    game::Screen,
    input::{CIRCLE, CROSS, DOWN, Port, START},
    items::Rack,
    messages,
    mission::{GameMode, Mission},
    pause::{Action, Pause},
    world::World,
};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_all_japanese_glyphs_have_texture_cells() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut totals = [0; 6];
    for episode in 0..18 {
        let textures = assets.scene_textures(episode).unwrap();
        let fonts: Vec<_> = textures
            .iter()
            .filter(|t| matches!(t.page, 34 | 35))
            .collect();
        let table = assets.messages(episode).unwrap();
        let program = assets.cutscenes(episode).unwrap();
        let mut codes = std::collections::BTreeSet::new();
        totals[0] += fonts.len();
        for line in &table.objectives {
            totals[1] += line.len();
            codes.extend(line.iter().copied());
        }
        for line in program.scenes.iter().flat_map(|s| &s.captions) {
            totals[2] += 1;
            totals[3] += line.len();
            codes.extend(line.iter().copied());
        }
        totals[4] += codes.len();
        for code in codes {
            let quad = messages::kanji(&[code], 0, 0, 3).next().unwrap();
            let texture = fonts
                .iter()
                .find(|t| usize::from(t.page) == quad.page)
                .unwrap();
            assert_eq!(texture.image.size, [256, 512]);
            let [u, v] = quad.uv[0].map(|n| n as usize);
            assert!(u + 24 <= 256 && v + 24 <= 512);
            let mut pixels = 0;
            for y in v..v + 24 {
                for x in u..u + 24 {
                    pixels += usize::from(texture.image.rgba[4 * (y * 256 + x) + 3] != 0);
                }
            }
            assert!(pixels > 0, "empty cell in episode {episode}, code {code}");
            totals[5] += pixels;
        }
    }
    assert_eq!(totals, [22, 826, 1119, 9917, 2767, 519805]);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_narration_and_final_cut_boards() {
    use tenchu_assets::kurenai::hud::HudData;

    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    for ep in [16, 17] {
        let hero = Hero::for_episode(ep).unwrap();
        let mut w = World::load(
            &assets,
            hero,
            0,
            Mission::new(ep.into(), 1),
            0,
            &Rack::from_save([-1; 100]),
        )
        .unwrap();
        let art = assets.messages(ep).unwrap();
        let textures = assets.scene_textures(ep).unwrap();
        let texture = HudData::texture(&textures, 27).unwrap();
        assert_eq!((texture.id, texture.image.size), (95, [512, 448]));
        let mut frames = Vec::new();
        let mut boards = Vec::new();
        w.mission.game.cutscene_status = 1;
        let director = &mut w.story.as_mut().unwrap().director;
        director.scene = 2;
        director.phase = Phase::Initialize;
        let frames_to_end = director
            .current()
            .cuts
            .iter()
            .map(|c| c.duration.max(1) as usize)
            .sum::<usize>();
        for _ in 0..frames_to_end + 3 {
            let d = &mut w.story.as_mut().unwrap().director;
            d.tick_playback(&mut w.mission, hero, &Port::default())
                .unwrap();
            let phase = d.phase;
            let time = (d.playback.cut, d.playback.frame);
            let batch = messages::prompts(&w, &art);
            if let Some(plate) = batch.iter().find(|q| q.page == 27) {
                assert_eq!(plate.xy[3], [512., 224.]);
                assert_eq!(plate.uv[3], [512., 448.]);
                assert_eq!(plate.blend, Blend::Alpha);
                frames.push(time);
            } else if batch.iter().any(|q| q.page == SOLID) {
                boards.push(phase);
            }
            if phase == Phase::Resume {
                break;
            }
        }
        assert_eq!(frames.len(), 134);
        assert_eq!((frames[0], frames[133]), ((7, 516), (8, 49)));
        assert_eq!(boards, [Phase::Playing, Phase::Finish, Phase::ReadStage]);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_subtitles_follow_the_system_track() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut m = Mission::new(0, 1);
    let mut d = Director::new(assets.cutscenes(0).unwrap(), &mut m).unwrap();
    d.phase = Phase::Initialize;
    m.in_cutscene = true;
    m.game.stage_read_status = 1;
    m.game.cutscene_status = 1;
    let mut port = Port::default();
    for _ in 0..600 {
        d.tick_playback(&mut m, Hero::Ayame, &port).unwrap();
        if (d.playback.cut, d.playback.frame) == (2, 118) {
            break;
        }
    }
    assert_eq!((d.playback.cut, d.playback.frame), (2, 118));
    let quads = messages::subtitles(&d, true);
    assert_eq!(quads.len(), 7);
    assert_eq!(quads[0].xy[0], [16.5, 184.5]);
    assert_eq!(quads[0].uv[0], [24.5, 96.5]);
    assert_eq!(quads[1].xy[0], [32.5, 184.5]);
    assert!(quads.iter().all(|q| q.page == 34 && q.blend == Blend::Add));
    assert!(messages::subtitles(&d, false).is_empty());
    port.digital.held = START;
    d.tick_playback(&mut m, Hero::Ayame, &port).unwrap();
    assert!(messages::subtitles(&d, true).is_empty());
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_pause_resume_confirmation_and_game_over() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let textures = assets.scene_textures(0).unwrap();
    for (slot, page, size) in [
        (100, 36, [512, 512]),
        (200, 36, [512, 256]),
        (201, 0, [256, 128]),
    ] {
        let tex = textures.iter().find(|t| t.slot == slot).unwrap();
        assert_eq!((tex.page, tex.image.size), (page, size));
    }
    let data = assets.messages(0).unwrap();
    let mut audio = Audio::load(&assets).unwrap();
    let mut world = World::load(
        &assets,
        Hero::Ayame,
        0,
        Mission::new(0, 1),
        0,
        &Rack::from_save([-1; 100]),
    )
    .unwrap();
    let mut pause = Pause::default();
    let mut port = Port::default();
    for _ in 0..4 {
        world.tick(&port, Default::default(), &mut || 7).unwrap();
    }
    world.mission.game.flags = 0;
    world.mission.game.stage_read_status = 4;
    port.digital.pressed = START;
    pause.tick(&mut world, &port, true);
    assert!(!world.mission.game.paused);
    world.mission.game.stage_read_status = 1;
    pause.tick(&mut world, &port, true);
    assert!(world.mission.game.paused);
    audio.tick(&assets, true).unwrap();
    let start = world.mission.stage_ticks;
    world.tick(&port, Default::default(), &mut || 7).unwrap();
    assert_eq!(world.mission.stage_ticks, start);
    let list = messages::quads(&world, &data, &pause, false);
    assert_eq!(list.len(), 56);
    assert_eq!(list[0].page, 200);
    assert_eq!(list[0].xy[0], [0., 140.5]);
    assert_eq!(list[0].uv[0], [0., 48.]);
    assert_eq!(list[1].color[0], [128, 128, 128, 64]);
    port.digital.pressed = DOWN;
    port.menu_repeat = DOWN;
    pause.tick(&mut world, &port, true);
    assert_eq!(pause.line, 1);
    assert_eq!(pause.sound, Some(6));
    audio.pause_sound(pause.sound.unwrap());
    let samples = audio.tick(&assets, true).unwrap();
    assert!(samples.iter().any(|v| *v != [0; 2]));
    port.digital.pressed = CIRCLE;
    port.menu_repeat = 0;
    assert_eq!(pause.tick(&mut world, &port, true), None);
    let confirm = messages::quads(&world, &data, &pause, true);
    assert_eq!(confirm.len(), 63);
    assert_eq!(confirm[0].page, SOLID);
    assert_eq!(confirm[0].color[0], [0, 0, 0, 38]);
    assert_eq!(confirm[10].uv[0], [56., 192.]);
    port.digital.pressed = CROSS;
    pause.tick(&mut world, &port, true);
    assert!(!pause.confirming);
    assert_eq!(pause.sound, Some(21));
    port.digital.pressed = CIRCLE;
    assert_eq!(pause.tick(&mut world, &port, true), None);
    assert_eq!(pause.tick(&mut world, &port, true), None);
    assert!(world.mission.game.paused);
    port.digital.pressed = 0;
    assert_eq!(pause.tick(&mut world, &port, true), Some(Action::Restart));
    assert!(!world.mission.game.paused);
    assert_eq!(pause.line, 0);
    pause.tick(&mut world, &port, false);
    assert!(world.mission.game.paused);
    port.digital.pressed = START;
    pause.tick(&mut world, &port, true);
    assert!(!world.mission.game.paused);

    world.mission.mode = GameMode::Tutorial;
    pause.tick(&mut world, &port, true);
    assert!(!world.mission.game.paused);
    world.mission.mode = GameMode::Story;
    port.digital.held = 0x90f;
    for _ in 0..31 {
        assert_eq!(pause.tick(&mut world, &port, true), None);
    }
    assert_eq!(pause.tick(&mut world, &port, true), Some(Action::Title));

    world.mission.game.screen = Screen::Continue;
    world.mission.game.prompt_alpha = 80.25;
    let quads = messages::prompts(&world, &data);
    assert_eq!(quads.len(), 2);
    assert_eq!(quads[0].xy[0], [128., 86.5]);
    assert_eq!(quads[0].color[0], [128, 128, 128, 80]);
    world.mission.game.screen = Screen::GameOver;
    world.mission.game.message_alpha = 64.;
    let quads = messages::prompts(&world, &data);
    assert_eq!(quads.len(), 3);
    assert_eq!(quads[2].uv[0], [0.5, 0.5]);
    assert_eq!(quads[2].color[0], [128, 128, 128, 64]);
}
