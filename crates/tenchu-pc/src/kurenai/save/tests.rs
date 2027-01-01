use super::*;
use std::fs;
use tenchu_kurenai::particles::render::{Blend, Primitive, Vertex};
use tenchu_kurenai::save::{CARD_FILE, CARD_SIZE};

#[test]
fn clock_bytes_and_campaign_summary() {
    let when = chrono::NaiveDate::from_ymd_opt(2026, 12, 29)
        .unwrap()
        .and_hms_opt(23, 58, 41)
        .unwrap();
    assert_eq!(clock(when), [0, 0x41, 0x58, 0x23, 0, 0x29, 0x12, 0x26]);
    let mut save = Save::default();
    save.game.characters[0].unlocks = 0x109;
    save.game.missions[4].available = 1;
    save.game.missions[4].rank[0][1] = [3, 4, 4];
    let lines = summary(&save.encode()).unwrap();
    assert_eq!(lines[0], "1 / 18 episodes cleared");
    assert!(lines[1].contains("3 / 13 abilities · Top rank in 1 / 18"));
    assert!(lines[2].contains("0 / 13 abilities · Top rank in 0 / 18"));
}

#[test]
fn volatile_slots_keep_room_state_independent_of_other_rooms_and_wall_time() {
    let room = Storage::volatile();
    let other = Storage::volatile();
    let mut save = Save::default();
    let clock = save.game.time;
    assert!(room.load().unwrap().is_none());
    save.game.characters[1].stock[32] = 6;
    room.write(&mut save).unwrap();
    assert_eq!(save.game.time, clock);
    save.game.characters[1].stock[32] = 0;
    assert!(other.load().unwrap().is_none());
    other.write(&mut save).unwrap();
    assert_eq!(
        room.load().unwrap().unwrap().game.characters[1].stock[32],
        6
    );
    assert_eq!(other.load().unwrap().unwrap(), save);
}

#[test]
fn bound_slots_round_trip_and_protect_unreadable_campaigns() {
    let root = std::env::temp_dir().join(format!(
        "tenchu-kurenai-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let path = root.join(CARD_FILE);
    let main = Storage::at(path.clone());
    assert!(main.load().unwrap().is_none());
    let mut save = Save::default();
    save.game.characters[0].stock[31] = 1;
    main.write(&mut save).unwrap();
    assert_ne!(save.game.time, Save::default().game.time);
    let bytes = fs::read(&path).unwrap();
    assert_eq!(bytes.len(), CARD_SIZE);
    let mut catalog = Catalog::load(path.clone()).unwrap();
    let copy = catalog.create("Ayame", Some(0)).unwrap();
    catalog.select(copy).unwrap();
    let second = Storage::at(Catalog::active_path(path.clone()).unwrap());
    assert_eq!(second.load().unwrap().unwrap(), save);
    save.game.characters[0].stock[31] = 0;
    second.write(&mut save).unwrap();
    assert_eq!(fs::read(&path).unwrap(), bytes);
    assert_eq!(second.load().unwrap().unwrap(), save);
    fs::write(&path, b"damaged").unwrap();
    let mut fresh = Save::default();
    assert!(main.load().is_err());
    assert!(main.write(&mut fresh).is_err());
    assert_eq!(fs::read(&path).unwrap(), b"damaged");
    assert_eq!(fresh, Save::default());
    fs::remove_dir_all(root).unwrap();
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_save_defaults() {
    use tenchu_assets::ReadAt;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let disc = crate::source::open_disc(path.as_ref()).unwrap();
    let entry = disc.find("SLPS_253.84").unwrap();
    let template = disc
        .file(&entry)
        .read(0x2c0180 - 0x100000 + 128, CARD_SIZE)
        .unwrap();
    let mut bytes = Save::default().encode();
    bytes[CARD_SIZE - 2..].fill(0);
    assert_eq!(bytes, template);
}

fn disc() -> tenchu_kurenai::Assets<impl tenchu_assets::ReadAt> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    tenchu_kurenai::Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap()
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_progress_and_extras() {
    use tenchu_assets::kurenai::player::Hero;
    let t = disc().save_tables().unwrap();
    let mut p = Save::default().game;
    assert_eq!(p.completion(&t), (0, 0));
    p.bosses[7].status = 0;
    p.characters[0].points = 999;
    p.characters[1].points = 550;
    assert!(p.check_gallery(&t));
    assert_eq!(&p.gallery[5..9], &[-1, 0, 0, -1]);
    assert!(p.gallery[11..19].iter().all(|&v| v == 0));
    assert!(!p.select_costume(Hero::Ayame, 2));
    p.characters[1].points = 551;
    p.check_gallery(&t);
    assert!(p.select_costume(Hero::Ayame, 2));
    assert_eq!(p.costumes(), [0, 3]);
    assert!(p.view_gallery(6));
    p.narration(7);
    assert_eq!(p.view_movie(&t, 6), Some(28));
    p.narration(8);
    assert_eq!(p.movies[6], 1);
    assert_eq!(p.view_movie(&t, 31), None);
    for m in &mut p.missions {
        m.available = 1;
        m.rank = [[[0; 3]; 3]; 2];
    }
    assert_eq!(p.max_layout(7), 2);
    p.missions[17].rank[1][2] = [-1; 3];
    p.check_gallery(&t);
    assert_eq!(p.movies[31], -1);
    p.missions[17].rank[1][2] = [1; 3];
    for c in &mut p.characters {
        c.points = 800;
        c.stock.fill(0);
        c.unlocks = 0x1fff;
    }
    p.survival[1..].iter_mut().for_each(|s| s.status = 1);
    assert_eq!(p.completion(&t), (1000, 1000));
    assert_eq!(p.view_movie(&t, 31), Some(56));
    assert_eq!(p.gallery[6], 1);
    p.characters[0].stock[80] = -1;
    assert_eq!(p.completion(&t), (1000, 997));
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_loadout_world() {
    use tenchu_assets::kurenai::player::Hero;
    use tenchu_kurenai::{mission::Mission, save::CarryError};
    let assets = disc();
    let items = &assets.save_tables().unwrap().item_menu;
    let mut save = Save::default();
    save.game.characters[1].unlocks = 1 << 11;
    save.game.characters[1].stock[35] = 2;
    save.game.cutscenes[9] = 1;
    let mut chosen = save.loadout(Hero::Ayame);
    assert_eq!(chosen.take(items, 10034), Err(CarryError::Unavailable));
    chosen.take(items, 10035).unwrap();
    assert_eq!(chosen.take(items, 10035), Err(CarryError::ItemLimit));
    chosen.take(items, 10001).unwrap();
    for _ in 0..5 {
        chosen.take(items, 10008).unwrap();
    }
    assert_eq!(chosen.take(items, 10003), Err(CarryError::Capacity));
    assert!(chosen.put_back(10001));
    assert_eq!(chosen.chosen[2].item, 10008);
    assert_eq!(chosen.rack.get(10008), Some(1));
    assert_eq!(chosen.take(items, 10008), Err(CarryError::ItemLimit));
    let world = chosen
        .load_world(&assets, 0, Mission::new(0, 1), &save)
        .unwrap();
    assert_eq!(world.player.actor.inventory.count(10035), 0);
    assert_eq!(world.player.actor.inventory.count(10008), 5);
    assert_eq!(world.player.actor.abilities, 0x40);
    assert_ne!(world.player.actor.status & 1, 0);
    assert!(!world.mission.score.no_items);
    assert_eq!(world.mission.cutscene_unlock[9], 1);
    assert_eq!(save.loadout(Hero::Ayame).rack.get(10008), Some(6));
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_item_choice_uses_buffered_diagonals_and_a_copy_of_stock() {
    use tenchu_assets::kurenai::player::Hero;
    use tenchu_kurenai::{
        input::{CIRCLE, CROSS, DOWN, LEFT, Pad, Port, START, UP},
        random::Random,
        save::{ItemChoice, ItemSelect},
    };
    let t = disc().save_tables().unwrap();
    let mut rng = Random::default();
    let mut calls = 0;
    let mut port = Port::default();
    let save = Save::default();
    let mut screen = ItemSelect::new(save.loadout(Hero::Rin));
    let mut flags = 0;
    let mut tick = |ui: &mut ItemSelect, buttons, flags: &mut u32| {
        port.update(Pad {
            buttons,
            ..Default::default()
        });
        ui.tick(&t.item_menu, &port, flags, &mut rng, &mut || {
            calls += 1;
            7
        })
        .unwrap()
    };
    for field in 1..=42 {
        let buttons = if field == 12 { START } else { 0 };
        assert_eq!(tick(&mut screen, buttons, &mut flags), None);
        assert!(!screen.active());
    }
    tick(&mut screen, 0, &mut flags);
    assert!(screen.active());
    assert_eq!((screen.cursor, screen.item, screen.stock[31]), (31, 1, 2));
    tick(&mut screen, CIRCLE, &mut flags);
    assert_eq!(screen.loadout.remaining, 6);
    assert_eq!(screen.stock[31], 1);
    tick(&mut screen, CROSS, &mut flags);
    assert_eq!(screen.loadout.remaining, 7);
    assert_eq!(screen.stock[31], 2);
    tick(&mut screen, UP, &mut flags);
    for _ in 0..3 {
        tick(&mut screen, 0, &mut flags);
    }
    assert_eq!(screen.cursor, 31);
    tick(&mut screen, 0, &mut flags);
    assert_eq!((screen.cursor, screen.item), (32, 4));
    tick(&mut screen, LEFT | DOWN, &mut flags);
    for _ in 0..4 {
        tick(&mut screen, 0, &mut flags);
    }
    assert_eq!((screen.cursor, screen.item), (31, 1));
    flags = 0xe0;
    tick(&mut screen, CIRCLE, &mut flags);
    assert_eq!(flags, 0x80);
    assert_eq!(screen.loadout.remaining, 0x7ff8);
    assert_eq!(screen.loadout.rack.get(10001), Some(11));
    assert_eq!(screen.loadout.rack.get(10009), Some(10));
    assert_eq!(save.game.characters[0].stock[9], -1);
    tick(&mut screen, START, &mut flags);
    for _ in 0..62 {
        assert_eq!(tick(&mut screen, 0, &mut flags), None);
    }
    flags |= 0x40;
    assert_eq!(tick(&mut screen, 0, &mut flags), None);
    assert_eq!(tick(&mut screen, 0, &mut flags), Some(ItemChoice::Play));
    assert_eq!(flags, 0xc0);
    assert_eq!(screen.loadout.rack.get(10001), Some(11));
    assert!(calls >= 48 + 2 * 76);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_supply_guide_on_unlimited_carry() {
    use tenchu_kurenai::{
        input::{CIRCLE, CROSS, Port},
        menu::{Menu, Tick},
    };
    let assets = disc();
    let tables = assets.save_tables().unwrap();
    let mut save = Save::default();
    let mut menu = Menu::items(Default::default(), &save);
    let art = assets.menu_art(menu.screen()).unwrap();
    let mut random = Default::default();
    let mut flags = 0x80;
    let mut update = |buttons| {
        let mut port = Port::default();
        port.digital.pressed = buttons;
        menu.tick(&mut Tick {
            music: tenchu_kurenai::audio::Status::Playing,
            save: &mut save,
            tables: &tables,
            art: &art,
            port: &port,
            flags: &mut flags,
            random: &mut random,
            timer: &mut || 7,
            events: &mut Vec::new(),
        })
        .unwrap();
        menu.guide(&save, false).and_then(|guide| guide.objective)
    };
    for _ in 0..64 {
        update(0);
    }
    let initial = update(0);
    assert_eq!(
        initial.as_deref(),
        Some("0 in bag   /   2 in stock   /   No total limit")
    );
    update(CIRCLE);
    assert_eq!(
        update(CIRCLE).as_deref(),
        Some("2 in bag   /   0 in stock   /   No total limit")
    );
    update(CROSS);
    assert_eq!(update(CROSS), initial);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_route_item_survives_results_in_all_six_layouts() {
    use tenchu_assets::kurenai::player::Hero;
    use tenchu_kurenai::{
        game::Exit,
        mission::Mission,
        results::Results,
        world::{ActorEdit, World},
    };
    let assets = disc();
    let tick = |w: &mut World| {
        w.tick(&Default::default(), Default::default(), &mut || 7)
            .unwrap()
    };
    for episode in [7, 8] {
        for layout in 0..3 {
            let mut save = Save::default();
            let loadout = save.loadout(Hero::Rin);
            let mut w = loadout
                .load_world(&assets, layout, Mission::new(episode, 1), &save)
                .unwrap();
            w.story = None;
            w.mission.game.cutscene_status = 0;
            w.mission.game.cutscene_mode = 0;
            w.mission.game.hidden = false;
            for _ in 0..30 {
                tick(&mut w);
            }
            w.mission.game.flags = 0;
            assert_eq!(
                w.mission
                    .next_episode(&w.roster, &w.player.actor, None)
                    .unwrap(),
                9
            );
            let object = w
                .mission
                .items
                .items
                .iter()
                .find(|i| i.code == 10110 || i.stored_code == 10110)
                .unwrap();
            assert_eq!(object.code == 10110, episode == 8 && layout == 0);
            w.edit_actor(0, ActorEdit::Move(object.body.position))
                .unwrap();
            for _ in 0..100 {
                tick(&mut w);
                if w.player.actor.inventory.count(10110) != 0 {
                    break;
                }
            }
            assert_eq!(
                w.player.actor.inventory.count(10110),
                if episode == 7 && layout == 0 { 5 } else { 1 }
            );
            w.mission.game.end = Some(Exit::Results);
            tick(&mut w);
            assert_eq!(w.mission.game.next_episode, Some(10));
            let results = Results::new(&mut w, layout, loadout, &mut save).unwrap();
            assert_eq!(results.next_episode, 10);
            assert!(w.player.actor.inventory.active().is_empty());
            assert_eq!(w.mission.selection.acquired[0].item, 10110);
        }
    }
}

fn menu_effects(
    preview: &tenchu_kurenai::menu::Preview,
    art: &tenchu_assets::kurenai::menu::Art,
) -> Vec<(usize, Blend, [Vertex; 4])> {
    let mut effects = Vec::new();
    preview.effects(art, |page, blend, primitive| {
        let Primitive::Quad(vertices) = primitive else {
            panic!()
        };
        assert!(page < art.pages.len());
        assert!(vertices.iter().all(|v| v.position.is_finite()));
        effects.push((page, blend, vertices));
    });
    effects
}

fn assert_quads(
    r: &tenchu_kurenai::results::Results,
    art: &tenchu_assets::kurenai::menu::Art,
) -> usize {
    use tenchu_assets::kurenai::ui::SOLID;
    let quads = r.draw(art);
    assert!(
        !quads
            .iter()
            .any(|q| (q.page != SOLID && q.page >= art.pages.len())
                || q.xy.iter().chain(&q.uv).flatten().any(|v| !v.is_finite()))
    );
    quads.len()
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_kaiden_rewards_use_the_presentation_stream_and_commit_in_order() {
    use tenchu_assets::kurenai::player::Hero;
    use tenchu_kurenai::{
        input::{CIRCLE, DOWN, Port, RIGHT},
        mission::Mission,
        random::Random,
        results::{Ability, Destination, Event, Phase, Results},
    };
    let assets = disc();
    let t = assets.save_tables().unwrap();
    assert_eq!(
        t.results.heroes.each_ref().map(|h| h.camera.len()),
        [301, 275]
    );
    assert_eq!(t.results.monzen_camera.len(), 360);
    let mut save = Save::default();
    let mut loadout = save.loadout(Hero::Ayame);
    loadout.take(&t.item_menu, 10008).unwrap();
    let mut world = loadout
        .load_world(&assets, 0, Mission::new(0, 1), &save)
        .unwrap();
    world.mission.game.next_episode = Some(1);
    world.mission.score.scrolls = [1, 2, 2, 1, 3];
    world.mission.random = Random::default();
    world.mission.stage_ticks = 3599;
    let mut r = Results::new(&mut world, 0, loadout, &mut save).unwrap();
    assert_eq!(r.score.rank(), 4);
    assert_eq!(r.score.time, [0, 59, 9]);
    let mut calls = 0;
    let mut art = assets.menu_art(r.screen(0)).unwrap();
    let mut p = Port::default();
    assert_eq!(art.results.scene_textures, 14);
    for field in 1..=81 {
        p.digital.pressed = if matches!(field, 33 | 37 | 39) {
            CIRCLE
        } else {
            0
        };
        p.menu_repeat = if field == 38 { RIGHT } else { 0 };
        assert_eq!(
            r.tick(&mut save, &t, &art, &p, &mut || {
                calls += 1;
                7
            })
            .unwrap(),
            None
        );
        assert_eq!(r.panel.active, field >= 34);
        if field <= 34 {
            assert_eq!(calls, field * 4);
        }
        if field == 38 {
            assert!(assert_quads(&r, &art) > 75);
            assert_eq!(r.panel.camera.unwrap().fov, 50.);
            let scene = r.preview().unwrap();
            assert_eq!(scene.behind, 5);
            assert_eq!(scene.actors.len(), 1);
            assert_eq!(scene.actors[0].slot, 5);
            assert_eq!(scene.actors[0].lighting.colors, [[0.; 3]; 3]);
            assert!(scene.actors[0].model.frame > 0.);
            assert!((scene.projection.focal_length - 480.3695).abs() < 0.01);
            assert_eq!(r.panel.arrows, 0x25);
            assert!(r.panel.detail);
            assert_eq!(r.panel.letters.len(), 64);
        }
        if field == 80 {
            // Letters start after 136 highlights. Thirteen reach 128
            // within 46 fields. Mist begins on field 37, the attachment on 40.
            assert_eq!(calls, 80 * 4 + 64 * 9 + 13 + 44 * 4 + 41);
        }
    }
    assert_eq!(r.phase(), Phase::Items);
    // Four more letters peak and the mist takes four draws. The lottery
    // then needs 35 samples before the highlights and attachment.
    assert_eq!(calls, 1134 + 35 + 5);
    let awards = r
        .rewards
        .groups
        .each_ref()
        .map(|g| g.iter().map(|s| s.item - 10000).collect::<Vec<_>>());
    assert_eq!(
        awards,
        [
            vec![3, 8, 4, 1],
            vec![20, 6, 19, 9, 10, 17, 18, 5, 2],
            vec![62, 52, 53, 59, 61, 51],
            vec![31]
        ]
    );
    assert_eq!(save.game.characters[1].stock[31], -1);
    let mut voices = Vec::new();
    let mut submitted = None;
    let mut reading = None;
    let mut voice_delays = Vec::new();
    for frame in 0..800 {
        p.menu_repeat = DOWN;
        p.digital.pressed = if r.phase() == Phase::Items || r.abilities.awaiting_input() {
            CIRCLE
        } else {
            0
        };
        r.tick(&mut save, &t, &art, &p, &mut || 7).unwrap();
        if art.screen != r.screen(0) {
            art = assets.menu_art(r.screen(0)).unwrap();
        }
        let size = assert_quads(&r, &art);
        if r.abilities.explaining {
            assert!(size >= 10);
        }
        for event in &r.events {
            if let Event::LoadAbility(_) = event {
                reading = Some(frame);
            } else if let Event::AbilityVoice(id) = event {
                // Seven callbacks for two explanation textures, then
                // one field to dispatch the bank request.
                assert_eq!(frame - reading.take().unwrap(), 8);
                submitted = Some(frame);
                voices.push(*id);
            } else if matches!(event, Event::Sound(4001, 1)) {
                voice_delays.push(frame - submitted.take().unwrap());
            }
        }
        if r.phase() == Phase::Destination {
            break;
        }
        assert_eq!(save.game.missions[1].available, -1);
    }
    assert_eq!(r.phase(), Phase::Destination);
    assert!(r.improved);
    assert_eq!(voices, [19, 21]);
    // The bank poll and the 60-field fade follow independently.
    assert_eq!(voice_delays, [63, 63]);
    assert_eq!(r.abilities.counted, [1, 2, 2, 1, 3]);
    assert_eq!(r.abilities.earned, 30);
    assert_eq!(
        r.abilities.list[..3],
        [Ability::New, Ability::New, Ability::Locked]
    );
    assert_eq!(save.game.characters[1].stock[31], 1);
    assert_eq!(save.game.characters[1].stock[50], -1);
    assert!(save.game.characters[1].stock[51] > 0);
    assert_eq!(save.game.characters[1].stock[8], 8);
    assert_eq!(save.game.characters[1].unlocks, 0x140);
    assert_eq!(save.game.characters[1].points, 0);
    assert_eq!(save.game.missions[0].time[1][0][1], 3594);
    assert_eq!(save.game.missions[1].available, 0);
    p.digital.pressed = CIRCLE;
    let next = (0..100).find_map(|_| r.tick(&mut save, &t, &art, &p, &mut || 7).unwrap());
    assert_eq!(next, Some(Destination::NextEpisode(1)));
    assert_eq!(save.game.characters[1].points, 30);
    assert_eq!(Save::decode(&save.encode()).unwrap(), save);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_result_panels_and_replay_records() {
    use tenchu_assets::kurenai::player::Hero;
    use tenchu_kurenai::{
        input::{CIRCLE, CROSS, DOWN, Port, RIGHT, START, TRIANGLE},
        mission::{GameMode, Mission},
        random::Random,
        results::{Destination, Phase, Results},
    };
    let assets = disc();
    let t = assets.save_tables().unwrap();
    for (rank, points) in [0, 1, 100, 200, 300].into_iter().enumerate() {
        let mut save = Save::default();
        save.game.characters[1].stock[31] = 0;
        save.game.characters[1].unlocks = 0x1fff;
        save.game.characters[1].points = 99998;
        let loadout = save.loadout(Hero::Ayame);
        let mut world = loadout
            .load_world(&assets, 0, Mission::new(0, 2), &save)
            .unwrap();
        world.mission.mode = if rank == 4 {
            GameMode::Story
        } else {
            GameMode::AllMissions
        };
        world.mission.game.next_episode = Some(if rank == 4 { 100 } else { 1 });
        world.mission.random = Random::default();
        world.mission.score.secret = points - 450;
        world.mission.score.scrolls[2] = 1;
        let mut r = Results::new(&mut world, 2, loadout, &mut save).unwrap();
        assert_eq!(r.score.rank() as usize, rank);
        let mut port = Port::default();
        let mut art = assets.menu_art(r.screen(0)).unwrap();
        // The high-rank case is the Story ending. Staff Roll already
        // dispatched ProcessResult step 0 before releasing the screen.
        let first = [26, 41, 41, 41, 33][rank];
        for field in 1..=800 {
            r.tick(&mut save, &t, &art, &port, &mut || 7).unwrap();
            assert_eq!(r.panel.active, field >= first);
            if rank == 0 && matches!(field, 45 | 245 | 425) {
                let effects = menu_effects(&r.preview().unwrap(), &art);
                let lens = effects
                    .iter()
                    .filter(|e| e.2[0].position.z == 0xffc00 as f32)
                    .count();
                assert_eq!(lens, if field == 245 { 0 } else { 13 });
                if field == 45 {
                    assert_eq!(effects.len() - lens, 8);
                    assert!(
                        effects
                            .iter()
                            .all(|e| e.0 == art.page(4) && e.1 == Blend::Add)
                    );
                }
            }
            if r.panel.awaiting_input() {
                break;
            }
        }
        assert!(r.panel.awaiting_input());
        assert!(assert_quads(&r, &art) > 36);
        let banner = r
            .draw(&art)
            .into_iter()
            .find(|q| q.page == art.extra(2))
            .unwrap();
        let top = [192., 144., 96., 48., 0.][rank];
        assert_eq!(banner.uv[0], [0., top]);
        assert_eq!(banner.uv[3], [511., top + 47.]);
        if rank == 0 {
            assert_eq!(r.panel.effects.len(), 9);
            let scene = r.preview().unwrap();
            assert_eq!(scene.behind, 0);
            assert_eq!(scene.actors.len(), 2);
            assert_eq!(scene.actors[0].slot, 5);
            assert_eq!(scene.actors[1].slot, 50);
            assert_eq!(scene.actors[0].lighting.colors[2], [0.6; 3]);
            assert_eq!(art.backdrops.len(), 2);
            for bg in &art.backdrops {
                assert!(!bg.follow_eye);
                assert!(!bg.batches.is_empty());
                assert!(
                    bg.batches
                        .iter()
                        .all(|batch| batch.texture.unwrap() < art.pages.len())
                );
            }
            assert_eq!(r.panel.effects[8].flare, 1.);
        }
        port.menu_repeat = RIGHT;
        r.tick(&mut save, &t, &art, &port, &mut || 7).unwrap();
        port.menu_repeat = DOWN;
        for _ in 0..20 {
            r.tick(&mut save, &t, &art, &port, &mut || 7).unwrap();
        }
        assert_eq!(r.panel.scroll_y, -(r.panel.row_count - 4) * 32);
        assert_eq!(r.panel.arrows, 0x49);
        let mut leaves = false;
        let mut drawn = false;
        port.menu_repeat = 0;
        for _ in 0..600 {
            port.digital.pressed =
                if r.panel.awaiting_input() || r.rewards.awaiting_input() || r.abilities.counting()
                {
                    CIRCLE
                } else {
                    0
                };
            r.tick(&mut save, &t, &art, &port, &mut || 7).unwrap();
            leaves |= r.rewards.leaves.len() == 60;
            if art.screen != r.screen(0) {
                art = assets.menu_art(r.screen(0)).unwrap();
            }
            let size = assert_quads(&r, &art);
            if r.rewards.active && r.rewards.leaves.iter().any(|l| l.visible) {
                drawn |= size > 8;
            }
            if r.phase() == Phase::Destination {
                assert!(size > 60);
            }
            if r.phase() == Phase::Destination {
                break;
            }
        }
        assert_eq!(r.phase(), Phase::Destination);
        assert!(leaves && drawn);
        assert!(r.rewards.groups[3].is_empty());
        assert_eq!(save.game.missions[0].rank[1][2][2], rank as i8);
        assert_eq!(save.game.missions[1].available, -1);
        if rank == 4 {
            port.digital.pressed = CIRCLE | START | TRIANGLE;
            r.tick(&mut save, &t, &art, &port, &mut || 7).unwrap();
            assert_eq!(r.phase(), Phase::Destination);
        }
        port.digital.pressed = [CIRCLE, START, TRIANGLE, CROSS, CROSS][rank];
        let next = (0..100).find_map(|_| r.tick(&mut save, &t, &art, &port, &mut || 7).unwrap());
        assert_eq!(
            next,
            Some(
                [
                    Destination::PlayerSelect,
                    Destination::ItemSelect,
                    Destination::MissionSelect,
                    Destination::TitleMovie,
                    Destination::TitleMovie
                ][rank]
            )
        );
        assert_eq!(save.game.characters[1].points, 99999);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_frontend_textures_and_title() {
    use tenchu_assets::kurenai::{menu::Screen, player::Hero, ui::SOLID};
    use tenchu_kurenai::{
        input::{CIRCLE, DOWN, Port, START},
        menu::{Choice, Event, Tick, Title},
        random::Random,
    };
    let assets = disc();
    let t = assets.save_tables().unwrap();
    for screen in [
        Screen::Options,
        Screen::Players,
        Screen::Missions,
        Screen::Items,
    ] {
        let art = assets.menu_art(screen).unwrap();
        assert!(!art.pages.is_empty());
    }
    for hero in [Hero::Rin, Hero::Ayame] {
        for (rank, costume) in [(0, 0), (1, 0), (2, 1), (3, 2), (4, 0)] {
            let art = assets
                .menu_art(Screen::Results {
                    hero,
                    rank,
                    costume,
                })
                .unwrap();
            assert_eq!(art.pages[art.extra(5)].size, [512, 448]);
        }
        for id in 0..15 {
            let art = assets.menu_art(Screen::Abilities { hero, id }).unwrap();
            assert_eq!(art.pages[art.extra(0)].size, [256, 256]);
        }
    }
    for episode in 0..18 {
        let loading = assets.menu_art(Screen::Loading(episode)).unwrap();
        assert_eq!(loading.pages[loading.page(8)].size, [512, 448]);
        assert_eq!(loading.pages[loading.page(12)].size, [512, 256]);
        let mut screen = tenchu_kurenai::menu::Loading::default();
        for _ in 0..67 {
            screen.tick(false);
        }
        for (hero, uv) in [(Hero::Rin, [224.5, 70.5]), (Hero::Ayame, [56.5, 0.5])] {
            let quads = screen.draw(&loading, hero);
            let runner = quads.last().unwrap();
            assert_eq!(runner.uv[0], uv);
            assert_eq!(runner.xy[0], [187., 177.]);
        }
    }
    assert!(assets.menu_art(Screen::Loading(18)).is_err());
    let art = assets.menu_art(Screen::Title).unwrap();
    assert_eq!(art.pages[art.page(28)].size, [512, 512]);
    let mut save = Save::default();
    let mut rng = Random::default();
    let mut events = Vec::new();
    let mut flags = 0;
    let mut port = Port::default();
    let mut title = Title::new(false);
    let music = std::cell::Cell::new(tenchu_kurenai::audio::Status::Idle);
    let mut calls = 0;
    let mut tick = |title: &mut Title, port: &Port, events: &mut Vec<Event>| {
        title.tick(&mut Tick {
            music: music.get(),
            save: &mut save,
            tables: &t,
            art: &art,
            port,
            flags: &mut flags,
            random: &mut rng,
            timer: &mut || {
                calls += 1;
                7
            },
            events,
        })
    };
    port.menu_repeat = START;
    for _ in 0..20 {
        assert_eq!(tick(&mut title, &port, &mut events), None);
        assert!(events.is_empty());
    }
    tick(&mut title, &port, &mut events);
    music.set(tenchu_kurenai::audio::Status::Ready);
    for _ in 0..3 {
        tick(&mut title, &port, &mut events);
    }
    assert_eq!(events.len(), 1);
    assert_eq!(title.fade.alpha, 128.);
    port.menu_repeat = 0;
    music.set(tenchu_kurenai::audio::Status::Playing);
    for _ in 0..429 {
        assert_eq!(tick(&mut title, &port, &mut events), None);
    }
    assert_eq!(
        events,
        [
            Event::Music {
                id: 0,
                repeat: false
            },
            Event::Sound(19, 2),
            Event::Sound(20, 2)
        ]
    );
    port.menu_repeat = START;
    tick(&mut title, &port, &mut events);
    port.menu_repeat = DOWN;
    port.digital.pressed = CIRCLE;
    tick(&mut title, &port, &mut events);
    assert!(events.contains(&Event::Sound(24, 2)));
    tick(&mut title, &port, &mut events);
    let result = (0..40).find_map(|_| tick(&mut title, &port, &mut events));
    assert_eq!(result, Some(Choice::Tutorial));
    assert_eq!(calls, 120 * 12 + 400 * 9);
    let mut quads = Vec::new();
    title.draw(&mut quads, &save, &art);
    assert!(
        quads
            .iter()
            .all(|q| (q.page == SOLID || q.page < art.pages.len())
                && q.xy.iter().flatten().all(|v| v.is_finite()))
    );
}

fn check_item_command(
    tables: &tenchu_assets::kurenai::input::InputTables,
    contexts: &[tenchu_kurenai::input::Context],
) {
    use tenchu_kurenai::input::{Pad, Pads};
    let sequence = &tables.cheats[6];
    let finish_on = |field: usize| {
        let mut pads = Pads::default();
        let press = |buttons| {
            [
                Some(Pad {
                    buttons,
                    ..Pad::default()
                }),
                None,
            ]
        };
        let start = field - sequence.len();
        pads.read(press(sequence[0].held), Some(contexts[start - 1]), tables);
        let mut matched = 0;
        for (s, &context) in sequence.iter().zip(&contexts[start..field]) {
            matched |= pads.read(press(s.held | s.pressed), Some(context), tables);
        }
        matched
    };
    // PadRead precedes ProcessGame step 0, but by the first game
    // task the application has already left Item Select.
    assert_eq!(finish_on(132), 0x40);
    assert_eq!(finish_on(133), 0);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_first_options_to_story_loadout() {
    use tenchu_assets::kurenai::{menu::Screen, player::Hero, ui::SOLID};
    use tenchu_kurenai::{
        input::{CIRCLE, CROSS, Port, R1, START},
        menu::{Action, Event, Menu, Request, Tick},
        random::Random,
    };
    let assets = disc();
    let tables = assets.save_tables().unwrap();
    let mut save = Save::default();
    let mut rng = Random::default();
    let mut menu = Menu::title(true);
    let mut flags = 0;
    let mut events = Vec::new();
    let mut maxima = [0; 4];
    let mut item_contexts = Vec::new();
    let mut item_cues = Vec::new();
    let mut selections = Vec::new();
    let mut petals = 0;
    let mut resident = None;
    let mut tick = |menu: &mut Menu, buttons| {
        if resident
            .as_ref()
            .is_none_or(|a: &tenchu_assets::kurenai::menu::Art| a.screen != menu.screen())
        {
            resident = Some(assets.menu_art(menu.screen()).unwrap());
        }
        let art = resident.as_ref().unwrap();
        if art.screen == Screen::Items {
            item_contexts.push(menu.input_context());
        }
        let mut port = Port::default();
        port.digital.pressed = buttons;
        port.menu_repeat = buttons;
        let action = menu
            .tick(&mut Tick {
                music: tenchu_kurenai::audio::Status::Playing,
                save: &mut save,
                tables: &tables,
                art,
                port: &port,
                flags: &mut flags,
                random: &mut rng,
                timer: &mut || 0,
                events: &mut events,
            })
            .unwrap();
        if let Some(hint) = menu.guide(&save, false)
            && selections.last() != Some(&hint.selection)
        {
            selections.push(hint.selection);
        }
        let quads = menu.draw(&save, art);
        assert!(
            quads
                .iter()
                .all(|q| (q.page == SOLID || q.page < art.pages.len())
                    && q.xy.iter().flatten().all(|v| v.is_finite()))
        );
        if art.screen == Screen::Options
            && let Some(preview) = menu.preview()
        {
            petals += 1;
            assert_eq!(preview.behind, 2);
            let effects = menu_effects(&preview, art);
            assert_eq!(effects.len(), (1 + petals / 25).min(8));
            for (page, blend, vertices) in effects {
                assert_eq!((page, blend), (art.page(28), Blend::Alpha));
                // The last texel of the 256-unit cell on a 64-pixel page.
                assert_eq!(vertices[3].uv, [63.75; 2]);
            }
        }
        let idx = match art.screen {
            Screen::Title => 0,
            Screen::Options => 1,
            Screen::Missions => 2,
            Screen::Items => {
                for &event in &events {
                    if matches!(event, Event::Music { .. } | Event::StopMusic) {
                        item_cues.push((item_contexts.len(), event));
                    }
                }
                3
            }
            _ => unreachable!(),
        };
        maxima[idx] = maxima[idx].max(quads.len());
        action
    };
    for _ in 0..23 {
        tick(&mut menu, 0);
    }
    tick(&mut menu, CIRCLE);
    for _ in 0..326 {
        tick(&mut menu, 0);
    }
    assert_eq!(menu.screen(), Screen::Options);
    tick(&mut menu, START);
    for _ in 0..13 {
        tick(&mut menu, 0);
    }
    tick(&mut menu, CIRCLE);
    for _ in 0..18 {
        tick(&mut menu, 0);
    }
    tick(&mut menu, CROSS);
    tick(&mut menu, 0);
    tick(&mut menu, CROSS);
    tick(&mut menu, 0);
    tick(&mut menu, 0);
    assert_eq!(menu.screen(), Screen::Options);
    tick(&mut menu, 0);
    assert_eq!(menu.screen(), Screen::Missions);
    for _ in 0..58 {
        tick(&mut menu, 0);
    }
    tick(&mut menu, R1);
    tick(&mut menu, CIRCLE);
    for _ in 0..44 {
        tick(&mut menu, 0);
    }
    tick(&mut menu, CIRCLE);
    let narration = (0..60).find_map(|_| tick(&mut menu, 0));
    assert!(matches!(narration, Some(Action::Narration(0))));
    assert_eq!(menu.screen(), Screen::Items);
    for _ in 0..64 {
        tick(&mut menu, 0);
    }
    tick(&mut menu, CIRCLE);
    tick(&mut menu, START);
    let Some(Action::Play(request, loadout)) = (0..68).find_map(|_| tick(&mut menu, 0)) else {
        panic!()
    };
    // Start on field 66. The second tnTaskItemReset callback stops
    // the track and posts the result, three fields before directgame_init.
    assert_eq!(
        item_cues,
        [
            (
                42,
                Event::Music {
                    id: 4,
                    repeat: true
                }
            ),
            (130, Event::StopMusic),
        ]
    );
    assert_eq!(item_contexts.len(), 133);
    check_item_command(&assets.input_tables().unwrap(), &item_contexts);
    assert_eq!(
        request,
        Request {
            hero: Hero::Ayame,
            difficulty: 2,
            ..Default::default()
        }
    );
    assert_eq!(loadout.chosen[1].item, 10001);
    assert_eq!(loadout.chosen[1].count, 1);
    // The host has not issued the narration movie request in this menu-only fixture.
    assert_eq!(save.game.movies[1], -1);
    assert!(!save.settings.show_initial_options && !save.settings.show_initial_mission_select);
    assert!(maxima.iter().all(|&n| n > 8), "{maxima:?}");
    assert!(petals > 200);
    assert_eq!(
        selections,
        [
            "Story",
            "Options   /   Sound",
            "Finish setup?",
            "Save settings?",
            "Start training?",
            "Mission selection",
            "Mission 1   /   Ayame   /   Hard",
            "Ayame   /   Healing potion   /   0 packed",
            "Ayame   /   Healing potion   /   1 packed",
        ]
    );
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_player_switch_and_camera() {
    use tenchu_assets::kurenai::{menu::Screen, player::Hero};
    use tenchu_kurenai::{
        input::{CIRCLE, Port, RIGHT},
        menu::{Menu, Request, Tick},
        mission::GameMode,
        random::Random,
    };
    let assets = disc();
    let art = assets.menu_art(Screen::Players).unwrap();
    let tables = assets.save_tables().unwrap();
    let mut save = Save::default();
    let mut rng = Random::default();
    let mut menu = Menu::players(Request {
        mode: GameMode::AllMissions,
        ..Default::default()
    });
    let mut tick = |menu: &mut Menu, buttons| {
        let mut draws = 0;
        let mut port = Port::default();
        port.digital.pressed = buttons;
        port.menu_repeat = buttons;
        menu.tick(&mut Tick {
            music: tenchu_kurenai::audio::Status::Playing,
            save: &mut save,
            tables: &tables,
            art: &art,
            port: &port,
            flags: &mut 0,
            random: &mut rng,
            timer: &mut || {
                draws += 1;
                32767
            },
            events: &mut Vec::new(),
        })
        .unwrap();
        assert!(
            menu.draw(&save, &art)
                .iter()
                .all(|q| q.page < art.pages.len())
        );
        draws
    };
    for _ in 0..35 {
        assert_eq!(tick(&mut menu, 0), 4);
        assert!(menu.selected_player().is_none());
    }
    for frame in 1..=42 {
        let draws = tick(&mut menu, 0);
        match frame {
            1..=21 => assert_eq!(draws, 4),
            22 => assert_eq!(draws, 465),
            _ => (),
        }
    }
    assert_eq!(menu.selected_player().unwrap().0, Hero::Rin);
    assert_eq!(art.backdrops.len(), 2);
    assert!(art.backdrops[0].follow_eye);
    assert!(!art.backdrops[1].follow_eye);
    let preview = menu.preview().unwrap();
    assert_eq!(preview.behind, 0);
    assert_eq!(preview.actors.len(), 1);
    assert_eq!(preview.actors[0].slot, 0);
    assert_eq!(preview.actors[0].lighting.colors[2], [0.5; 3]);
    let effects = menu_effects(&preview, &art);
    assert_eq!(effects.len(), 3 + 16 + 8);
    assert_eq!(effects, menu_effects(&preview, &art));
    assert_eq!(effects[0].2[0].color, [28, 26, 24, 64]);
    assert_eq!(effects[0].2[0].uv, [128.5; 2]);
    assert!(
        effects[3..19]
            .iter()
            .all(|e| e.0 == art.page(5) && e.1 == Blend::Add)
    );
    assert_eq!(effects[19].1, Blend::Alpha);
    assert_eq!(effects[23].1, Blend::Add);
    tick(&mut menu, RIGHT);
    for frame in 44..=163 {
        let draws = tick(&mut menu, 0);
        if frame == 44 {
            assert_eq!(draws, 1177);
        }
        let shots = menu_effects(&menu.preview().unwrap(), &art);
        let fresh = shots
            .iter()
            .filter(|e| matches!(e.2[0].color, [255, _, _, 0]))
            .count();
        assert_eq!(fresh, if matches!(frame, 45 | 64 | 84) { 20 } else { 0 });
        if frame == 163 {
            assert!(shots.iter().all(|e| e.2[0].color[0] < 200));
        }
    }
    assert_eq!(menu.selected_player().unwrap().0, Hero::Ayame);
    let preview = menu.preview().unwrap();
    assert_eq!(preview.actors[0].slot, 5);
    let eye = menu.selected_player().unwrap().2.eye;
    tick(&mut menu, CIRCLE);
    for _ in 0..12 {
        tick(&mut menu, 0);
    }
    assert_ne!(menu.selected_player().unwrap().2.eye, eye);
    for _ in 0..150 {
        if menu.screen() != Screen::Players {
            break;
        }
        tick(&mut menu, 0);
    }
    assert_eq!(menu.screen(), Screen::Missions);
    assert_eq!(menu.request.hero, Hero::Ayame);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_survival_hits_retirement_replacement_and_records() {
    use tenchu_assets::kurenai::player::Hero;
    use tenchu_kurenai::{
        enemy::Roster,
        input::{CIRCLE, Port, START},
        mission::{GameMode, Mission},
        player::Target,
        results::{Round, RoundChoice, RoundResult, RoundStatus},
    };
    let assets = disc();
    let mut save = Save::default();
    let mut m = Mission::new(34, 1);
    m.mode = GameMode::Survival;
    let mut world = save
        .loadout(Hero::Rin)
        .load_world(&assets, 0, m, &save)
        .unwrap();
    let mut round = Round::new(&mut world, assets.round_tables().unwrap()).unwrap();
    let art = assets.menu_art(round.screen()).unwrap();
    let mut timer = || 7;
    world.roster = Roster::make(
        assets.enemy_layout(34, 0).unwrap(),
        &mut world.mission,
        &mut timer,
    )
    .unwrap();
    for _ in 0..2 {
        world
            .roster
            .initialize(
                &world.data,
                &world.stage,
                &mut world.mission,
                |_| true,
                &mut timer,
            )
            .unwrap();
    }
    assert_eq!(world.roster.active_count(), 2);
    assert_eq!(world.player.actor.inventory.count(10001), 5);
    assert_eq!(round.hud(&art, 1200).len(), 11);
    assert_eq!(round.hud(&art, 300)[6].color[0], [64, 0, 0, 128]);
    assert!(RoundResult::new(&round, &world, &mut save).is_err());
    world.mission.score.enemy_hits = 3;
    round.tick(&mut world, &mut timer).unwrap();
    assert_eq!((round.score, round.combo), (370, 3));
    world.mission.score.player_damage();
    world.mission.score.enemy_hits = 1;
    let c = &mut world.roster.get_mut(0).unwrap().unit.actor;
    let id = c.id;
    let value = round
        .tables
        .enemy_score
        .iter()
        .find(|pair| pair.0 == c.definition)
        .unwrap()
        .1;
    c.life = 0.;
    c.action_flags |= 0x20;
    round.tick(&mut world, &mut timer).unwrap();
    assert_eq!(round.score, 490 + i32::from(value) * 11 / 10);
    assert_eq!((round.kills, round.combo), (1, 1));
    world.player.lock_target = Some(Target {
        id,
        position: Default::default(),
    });
    world.mission.master.combat_slots[1] = Some(0);
    round.tick(&mut world, &mut timer).unwrap();
    for step in 0..3 {
        world
            .roster
            .tick_enemy(
                0,
                &world.data,
                &world.stage,
                &mut world.player,
                &mut world.mission,
                &mut timer,
            )
            .unwrap();
        assert!(world.player.lock_target.is_none());
        assert_eq!(world.mission.master.combat_slots, [None; 3]);
        assert_eq!(world.roster.get(0).is_none(), step == 2);
    }
    assert_eq!(world.roster.active_count(), 1);
    round.tick(&mut world, &mut timer).unwrap();
    assert_eq!(world.roster.active_count(), 2);
    assert_eq!(round.kills, 1);
    world.mission.game.mode_timer.start(1);
    for _ in 0..6 {
        round.tick(&mut world, &mut timer).unwrap();
    }
    assert_eq!(round.status, RoundStatus::Clear);
    let mut result = RoundResult::new(&round, &world, &mut save).unwrap();
    assert_eq!(result.items, 3100);
    assert_eq!(result.total, (round.score + 3100) * 15 / 10);
    assert_eq!(result.rank, Some(0));
    assert_eq!(save.game.survival[1].status, 1);
    assert_eq!(save.game.survival[1].scores[0], [result.total, 10, 5]);
    let mut port = Port::default();
    port.digital.pressed = CIRCLE;
    assert_eq!(result.tick(&port), None);
    assert_eq!(result.draw(&art).len(), 28);
    port.digital.pressed = START;
    let next = (0..124).find_map(|_| result.tick(&port));
    assert_eq!(next, Some(RoundChoice::Retry));
    assert_eq!(Save::decode(&save.encode()).unwrap(), save);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_practice_time_and_hidden_boss() {
    use tenchu_assets::kurenai::player::Hero;
    use tenchu_kurenai::{
        enemy::Roster,
        input::Port,
        mission::{GameMode, Mission},
        results::{Round, RoundResult, RoundStatus},
    };
    let assets = disc();
    let mut save = Save::default();
    let mut timer = || 1;
    let mut m = Mission::new(21, 2);
    m.mode = GameMode::BossPractice;
    let mut world = save
        .loadout(Hero::Ayame)
        .load_world(&assets, 0, m, &save)
        .unwrap();
    world.roster = Roster::make(
        assets.enemy_layout(21, 0).unwrap(),
        &mut world.mission,
        &mut timer,
    )
    .unwrap();
    for _ in 0..2 {
        world
            .roster
            .initialize(
                &world.data,
                &world.stage,
                &mut world.mission,
                |_| true,
                &mut timer,
            )
            .unwrap();
    }
    let mut round = Round::new(&mut world, assets.round_tables().unwrap()).unwrap();
    for _ in 0..67 {
        round.tick(&mut world, &mut timer).unwrap();
    }
    assert_eq!(world.mission.game.mode_timer.tenths, 11);
    let boss = &mut world.roster.get_mut(0).unwrap().unit.actor;
    boss.action_flags |= 0x2000000000;
    assert_eq!(
        round.tick(&mut world, &mut timer).unwrap(),
        RoundStatus::Finishing
    );
    world.roster.get_mut(0).unwrap().unit.actor.action_flags |= 0x20;
    assert_eq!(
        round.tick(&mut world, &mut timer).unwrap(),
        RoundStatus::Clear
    );
    let mut result = RoundResult::new(&round, &world, &mut save).unwrap();
    assert_eq!(save.game.bosses[0].times[1][2], [66, 359994, 359994]);
    let art = assets.menu_art(result.screen()).unwrap();
    for _ in 0..45 {
        result.tick(&Port::default());
    }
    assert_eq!(result.draw(&art).len(), 9);
    // Ties keep their order. The same clear can displace slower times
    // without moving ahead of an existing 1.1-second finish.
    for rank in [Some(1), Some(2), None] {
        let tie = RoundResult::new(&round, &world, &mut save).unwrap();
        assert_eq!(tie.rank, rank);
    }
    assert_eq!(save.game.bosses[0].times[1][2], [66; 3]);
    assert_eq!(save.game.bosses[0].times[0][2], [359994; 3]);
    let mut m = Mission::new(33, 1);
    m.mode = GameMode::Survival;
    let mut world = save
        .loadout(Hero::Ayame)
        .load_world(&assets, 0, m, &save)
        .unwrap();
    let mut round = Round::new(&mut world, assets.round_tables().unwrap()).unwrap();
    for elapsed in [6000, 5999] {
        round.boss_index = 10;
        round.status = RoundStatus::Finishing;
        world.mission.game.mode_timer.start(1);
        world.mission.game.mode_timer.elapsed = elapsed;
        round.tick(&mut world, &mut timer).unwrap();
        if elapsed == 6000 {
            assert_eq!(round.status, RoundStatus::Clear);
        } else {
            assert_eq!(round.status, RoundStatus::LoadingBoss);
        }
    }
    assert_eq!(world.mission.game.mode_timer.tenths, 1801);
    round.tick(&mut world, &mut timer).unwrap();
    assert_eq!(world.roster.active_count(), 2);
    for _ in 0..2 {
        world
            .roster
            .initialize(
                &world.data,
                &world.stage,
                &mut world.mission,
                |_| true,
                &mut timer,
            )
            .unwrap();
    }
    for slot in 0..2 {
        let c = &mut world.roster.get_mut(slot).unwrap().unit.actor;
        c.life = 0.;
        c.action_flags |= 0x20;
    }
    round.tick(&mut world, &mut timer).unwrap();
    round.tick(&mut world, &mut timer).unwrap();
    assert_eq!(round.boss_index, 12);
    assert_eq!(round.status, RoundStatus::Clear);
    let result = RoundResult::new(&round, &world, &mut save).unwrap();
    assert_eq!(result.rank, Some(0));
    assert_eq!(&save.game.characters[1].costumes[2..], [0, 0]);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_rounds_in_the_running_world() {
    use tenchu_assets::kurenai::player::Hero;
    use tenchu_kurenai::{
        input::Port,
        mission::{GameMode, Mission},
        player::Control,
        results::RoundStatus,
        world::Phase,
    };
    let assets = disc();
    let save = Save::default();
    for (episode, mode, start) in [
        (21, GameMode::BossPractice, 0),
        (33, GameMode::Survival, 1800),
        (34, GameMode::Survival, 1200),
    ] {
        let mut m = Mission::new(episode, 1);
        m.mode = mode;
        let mut world = save
            .loadout(Hero::Rin)
            .load_world(&assets, 0, m, &save)
            .unwrap();
        let mut timer = || 0;
        let input = Port::default();
        let control = Control::default();
        while world.phase() != Phase::Running {
            world.tick(&input, control, &mut timer).unwrap();
            assert_eq!(world.mission.game.mode_timer.tenths, start);
        }
        let art = assets
            .menu_art(world.round.as_ref().unwrap().screen())
            .unwrap();
        let mut saw_title = false;
        let mut saw_camera = false;
        for _ in 0..1200 {
            world.tick(&input, control, &mut timer).unwrap();
            let round = world.round.as_ref().unwrap();
            if round.status == RoundStatus::Fighting {
                break;
            }
            assert_eq!(world.mission.game.mode_timer.tenths, start);
            saw_camera |= world.camera.scripted();
            saw_title |= round
                .overlay(&art, start, false)
                .iter()
                .any(|q| q.page == art.extra(1) && q.color[0][3] == 128);
        }
        assert!(saw_title);
        assert_eq!(saw_camera, episode != 21);
        assert_eq!(world.round.as_ref().unwrap().status, RoundStatus::Fighting);
        assert_eq!(world.mission.game.flags & 9, 0);
        assert_eq!(world.mission.enemy_control & 1, 0);
        world.mission.game.paused = true;
        for _ in 0..6 {
            world.tick(&input, control, &mut timer).unwrap();
        }
        assert_eq!(world.mission.game.mode_timer.tenths, start);
        world.mission.game.paused = false;
        for _ in 0..5 {
            world.tick(&input, control, &mut timer).unwrap();
        }
        let tenths = world.mission.game.mode_timer.tenths;
        assert_eq!(tenths, if episode == 21 { 1 } else { start - 1 });
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_round_selector_records_locks_and_reentry() {
    use tenchu_assets::kurenai::{menu::Screen, player::Hero};
    use tenchu_kurenai::{
        input::{CIRCLE, CROSS, Context, LEFT, Port, R1, RIGHT},
        menu::{Action, Event, Menu, Tick},
        mission::GameMode,
        random::Random,
    };
    let assets = disc();
    let tables = assets.save_tables().unwrap();
    let mut save = Save::default();
    save.game.characters[1].selected_costume = 3;
    save.game.bosses[10].status = 0;
    save.game.bosses[10].times[1][2][0] = 3600 + 3 * 60 + 12;
    save.game.survival[0].status = 0;
    save.game.survival[0].scores[1][0] = 654321;
    for mut menu in [Menu::practice(), Menu::survival()] {
        let practice = menu.screen() == Screen::Practice;
        let art = assets.menu_art(menu.screen()).unwrap();
        let mut rng = Random::default();
        let mut tick = |menu: &mut Menu, buttons| {
            let mut port = Port::default();
            port.digital.pressed = buttons;
            port.menu_repeat = buttons;
            let mut events = Vec::new();
            let action = menu
                .tick(&mut Tick {
                    music: tenchu_kurenai::audio::Status::Playing,
                    save: &mut save,
                    tables: &tables,
                    art: &art,
                    port: &port,
                    flags: &mut 0,
                    random: &mut rng,
                    timer: &mut || 0,
                    events: &mut events,
                })
                .unwrap();
            let quads = menu.draw(&save, &art);
            assert!(quads.iter().all(|q| q.page < art.pages.len()));
            (action, events, quads)
        };
        let waits = if practice { 43 } else { 35 };
        for field in 0..waits {
            assert_eq!(
                menu.input_context() == Context::Title,
                practice && field == 0
            );
            let (action, events, quads) = tick(&mut menu, CIRCLE);
            assert!(action.is_none() && events.is_empty() && quads.is_empty());
        }
        let (_, events, quads) = tick(&mut menu, RIGHT | R1);
        assert_eq!(
            events[0],
            Event::Music {
                id: 8,
                repeat: true
            }
        );
        assert_eq!(menu.request.hero, Hero::Ayame);
        let opponent = if practice { 9 } else { 5 };
        assert_eq!(quads[opponent].color[0], [0, 0, 0, 64]);
        assert!(
            quads
                .iter()
                .any(|q| q.page == art.extra(if practice { 6 } else { 7 }))
        );
        tick(&mut menu, CIRCLE);
        let (_, events, quads) = tick(&mut menu, CIRCLE);
        assert_eq!(events, [Event::Sound(24, 2)]);
        assert_eq!(quads[opponent].color[0], [0, 0, 0, 128]);
        let (_, _, quads) = tick(&mut menu, LEFT);
        assert_eq!(quads[opponent].color[0], [128; 4]);
        if practice {
            assert_eq!(menu.request.episode, 31);
            assert_eq!(menu.request.difficulty, 2);
            let numbers: Vec<_> = quads
                .iter()
                .filter(|q| {
                    q.xy[0][1] == 96. && q.uv[0][1] == 276.5 && q.xy[1][0] - q.xy[0][0] == 8.
                })
                .map(|q| q.uv[0][0])
                .collect();
            assert_eq!(numbers, [128.5, 136.5, 208.5, 128.5, 152.5, 216.5, 144.5]);
        } else {
            assert_eq!(menu.request.episode, 33);
            assert_eq!(menu.request.difficulty, 1);
            let numbers: Vec<_> = quads
                .iter()
                .filter(|q| {
                    q.xy[0][1] == 78. && q.uv[0][1] == 204.5 && q.xy[1][0] - q.xy[0][0] == 8.
                })
                .map(|q| q.uv[0][0])
                .collect();
            assert_eq!(numbers, [184.5, 176.5, 168.5, 160.5, 152.5, 144.5]);
        }
        let (_, events, _) = tick(&mut menu, CIRCLE);
        assert_eq!(events, [Event::Sound(22, 2), Event::StopMusic]);
        for field in 1..=80 {
            let (action, events, _) = tick(&mut menu, 0);
            assert!(action.is_none());
            assert_eq!(events.contains(&Event::StopMusic), field == 77);
        }
        let (Some(Action::Play(request, loadout)), _, _) = tick(&mut menu, 0) else {
            panic!()
        };
        assert_eq!(
            request.mode,
            if practice {
                GameMode::BossPractice
            } else {
                GameMode::Survival
            }
        );
        assert_eq!(request.hero, loadout.hero);
        let mut menu = Menu::round(request);
        assert_eq!(menu.request, request);
        assert_eq!(menu.input_context(), Context::Other);
        for _ in 0..waits {
            tick(&mut menu, 0);
        }
        tick(&mut menu, CROSS);
        let mut action = None;
        for _ in 0..24 {
            action = tick(&mut menu, 0).0;
            if menu.screen() == Screen::Title {
                break;
            }
        }
        assert_eq!(menu.screen(), Screen::Title);
        assert_eq!(matches!(action, Some(Action::Gallery)), !practice);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_gallery_pages_preserve_transitions_and_save_flags() {
    use tenchu_assets::kurenai::{
        menu::{GalleryPage, Screen},
        player::Hero,
    };
    use tenchu_kurenai::{
        audio,
        input::{CIRCLE, CROSS, DOWN, LEFT, Port, R1, RIGHT, UP},
        menu::{Action, Event, Menu, Tick},
        random::Random,
    };
    let assets = disc();
    let tables = assets.save_tables().unwrap();
    let mut art = assets.menu_art(Screen::Gallery(GalleryPage::Menu)).unwrap();
    assert_eq!(art.pages.len(), 19);
    let mut menu = Menu::gallery(false);
    let mut save = Save::default();
    let music = std::cell::Cell::new(audio::Status::Playing);
    let mut tick = |menu: &mut Menu, save: &mut Save, key, frames| {
        let mut events = Vec::new();
        let mut action = None;
        let mut quads = Vec::new();
        for frame in 0..frames {
            let mut port = Port::default();
            if frame == 0 {
                port.menu_repeat = key;
                port.digital.pressed = key;
            }
            let mut sounds = Vec::new();
            let next = menu
                .tick(&mut Tick {
                    save,
                    music: music.get(),
                    tables: &tables,
                    art: &art,
                    port: &port,
                    flags: &mut 0,
                    random: &mut Random::default(),
                    timer: &mut || 0,
                    events: &mut sounds,
                })
                .unwrap();
            events.extend(sounds);
            if next.is_some() {
                assert!(action.is_none());
                action = next;
            }
            if menu.screen() != art.screen {
                art = assets.menu_art(menu.screen()).unwrap();
            }
            quads = menu.draw(save, &art);
            assert!(quads.iter().all(|q| q.page < art.pages.len()));
        }
        (action, events, quads)
    };

    // The locked Survival entry uses the disabled title and comment.
    assert!(tick(&mut menu, &mut save, 0, 42).1.is_empty());
    assert_eq!(tick(&mut menu, &mut save, 0, 1).1, [Event::PlayerBank(0)]);
    assert!(tick(&mut menu, &mut save, 0, 1).1.is_empty());
    let (_, events, q) = tick(&mut menu, &mut save, 0, 62);
    assert_eq!(
        events,
        [Event::Music {
            id: 9,
            repeat: true
        }]
    );
    assert_eq!(q.len(), 17);
    let (_, events, q) = tick(&mut menu, &mut save, UP | CIRCLE, 1);
    assert_eq!(events, [Event::Sound(24, 2)]);
    assert_eq!(q[15].uv[0], [0.5, 380.]);
    tick(&mut menu, &mut save, DOWN, 1);

    let m = &mut save.game.missions[0];
    m.available = 1;
    m.rank[0][1][1] = 0;
    m.score[0][1][1] = -253;
    m.time[0][1][1] = 504;
    let (_, _, q) = tick(&mut menu, &mut save, CIRCLE, 66);
    assert_eq!(
        q.iter()
            .filter(|q| q.color[0] == [128, 16, 16, 128])
            .count(),
        4
    );
    assert!(tick(&mut menu, &mut save, DOWN, 1).1.is_empty());
    save.game.missions[17].available = 1;
    assert_eq!(
        tick(&mut menu, &mut save, DOWN | RIGHT | R1, 1).1,
        [Event::Sound(21, 3)]
    );
    assert!(tick(&mut menu, &mut save, CROSS, 108).0.is_none());

    // Ayame's first listed ability is index 6, scene 8, voice 19.
    tick(&mut menu, &mut save, DOWN | CIRCLE, 66);
    tick(&mut menu, &mut save, DOWN | CIRCLE, 1);
    assert_eq!(
        tick(&mut menu, &mut save, CIRCLE, 1).1,
        [Event::Sound(24, 2)]
    );
    save.game.characters[1].unlocks = 1 << 6;
    let (_, mut events, _) = tick(&mut menu, &mut save, CIRCLE, 35);
    assert_eq!(events, [Event::Sound(22, 2), Event::AbilityVoice(19)]);
    assert!(tick(&mut menu, &mut save, 0, 1).1.is_empty());
    let (_, cue, q) = tick(&mut menu, &mut save, 0, 1);
    events.extend(cue);
    assert!(q.len() >= 10);
    assert_eq!(
        menu.screen(),
        Screen::Gallery(GalleryPage::Ability {
            hero: Hero::Ayame,
            id: 8
        })
    );
    assert_eq!(
        events,
        [
            Event::Sound(22, 2),
            Event::AbilityVoice(19),
            Event::Sound(4001, 1)
        ]
    );
    assert!(matches!(
        audio::Event::from(events[1]),
        audio::Event::Cutscene {
            block: 18,
            number: 19
        }
    ));
    let (_, events, _) = tick(&mut menu, &mut save, CROSS, 108);
    assert_eq!(events, [Event::Sound(22, 2), Event::StopVoice]);
    assert!(matches!(
        audio::Event::from(events[1]),
        audio::Event::StopVoice(1)
    ));
    tick(&mut menu, &mut save, CROSS, 1);
    tick(&mut menu, &mut save, CROSS, 108);

    // Picture page 19 is locked. The old thumbnail stays inside the scissor.
    tick(&mut menu, &mut save, DOWN | CIRCLE, 66);
    assert_eq!(menu.screen(), Screen::Gallery(GalleryPage::Pictures));
    let (_, _, q) = tick(&mut menu, &mut save, LEFT, 2);
    let thumb = q
        .iter()
        .find(|q| q.page == 19 && q.xy[0][1] == 78.)
        .unwrap();
    assert_eq!(thumb.xy[0], [160., 78.]);
    assert_eq!(thumb.xy[3], [364., 157.]);
    tick(&mut menu, &mut save, 0, 38);
    assert_eq!(
        tick(&mut menu, &mut save, CIRCLE, 1).1,
        [Event::Sound(24, 2)]
    );
    tick(&mut menu, &mut save, RIGHT, 39);
    let (_, _, q) = tick(&mut menu, &mut save, CIRCLE, 3);
    assert_eq!(q.last().unwrap().color[0], [128, 128, 128, 6]);
    assert_eq!(save.game.gallery[0], 1);
    let (_, _, q) = tick(&mut menu, &mut save, 0, 21);
    assert_eq!(q.last().unwrap().color[0], [128; 4]);
    tick(&mut menu, &mut save, CROSS, 10);
    assert!(matches!(
        tick(&mut menu, &mut save, CROSS, 108).0,
        Some(Action::Save)
    ));

    tick(&mut menu, &mut save, DOWN | CIRCLE, 66);
    assert_eq!(menu.screen(), Screen::Gallery(GalleryPage::Movies));
    let (action, events, _) = tick(&mut menu, &mut save, CIRCLE, 53);
    assert!(action.is_none());
    assert_eq!(save.game.movies[0], 1);
    assert_eq!(events, [Event::Sound(22, 2), Event::StopMusic]);
    music.set(audio::Status::Idle);
    assert!(tick(&mut menu, &mut save, 0, 20).0.is_none());
    assert!(matches!(
        tick(&mut menu, &mut save, 0, 1).0,
        Some(Action::Movie(1))
    ));
    tick(&mut menu, &mut save, 0, 86);
    assert!(tick(&mut menu, &mut save, CROSS, 1).1.is_empty());
    music.set(audio::Status::Playing);
    tick(&mut menu, &mut save, 0, 68);
    assert!(matches!(
        tick(&mut menu, &mut save, CROSS, 108).0,
        Some(Action::Save)
    ));

    save.game.cutscenes[40] = 0;
    tick(&mut menu, &mut save, DOWN | CIRCLE, 66);
    assert_eq!(menu.screen(), Screen::Gallery(GalleryPage::Cutscenes));
    tick(&mut menu, &mut save, LEFT, 39);
    let (action, events, _) = tick(&mut menu, &mut save, CIRCLE, 32);
    assert!(action.is_none());
    assert!(matches!(
        tick(&mut menu, &mut save, 0, 1).0,
        Some(Action::Cutscene(40))
    ));
    assert_eq!(save.game.cutscenes[40], 1);
    assert_eq!(events, [Event::StopMusic, Event::Sound(22, 2)]);
    tick(&mut menu, &mut save, 0, 70);
    assert!(matches!(
        tick(&mut menu, &mut save, CROSS, 108).0,
        Some(Action::Save)
    ));

    // Re-entry from survival starts on row six. The original EXTRA.BIN texture
    // list stores Ayame's second alternate outfit before her first one.
    for m in &mut save.game.missions {
        for hero in &mut m.rank {
            hero[0][1] = 1;
        }
    }
    save.game.characters[1].points = 1000;
    menu = Menu::gallery(true);
    tick(&mut menu, &mut save, 0, 106);
    tick(&mut menu, &mut save, UP | CIRCLE, 65);
    tick(&mut menu, &mut save, RIGHT | CIRCLE, 1);
    assert_eq!(
        tick(&mut menu, &mut save, UP | CIRCLE, 1).1,
        [Event::Sound(24, 2), Event::Sound(21, 3)]
    );
    let (_, events, q) = tick(&mut menu, &mut save, UP | CIRCLE, 1);
    assert_eq!(q[6].page, 11);
    assert_eq!(events, [Event::Sound(22, 2), Event::Sound(21, 3)]);
    assert_eq!(save.game.characters[1].selected_costume, 2);
    assert_eq!(save.game.costumes(), [0, 3]);
    assert_eq!(save.game.characters[1].costumes[2], 1);
    assert!(tick(&mut menu, &mut save, CROSS, 16).1.is_empty());
    assert!(matches!(
        tick(&mut menu, &mut save, CROSS, 108).0,
        Some(Action::Save)
    ));
    tick(&mut menu, &mut save, DOWN | CIRCLE, 33);
    assert_eq!(menu.screen(), Screen::Survival);
    assert_eq!(Save::decode(&save.encode()).unwrap(), save);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_live_round_restarts_keep_world_and_rebuild_slots() {
    round_restarts(false);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_round_restarts_after_partner_defeat() {
    round_restarts(true);
}

fn round_restarts(coop: bool) {
    use tenchu_assets::kurenai::player::Hero;
    use tenchu_kurenai::{
        input::{Port, START},
        mission::{GameMode, Mission},
        player::Control,
        results::{RoundChoice, RoundStatus},
    };
    let assets = disc();
    let save = Save::default();
    for (episode, mode, start) in [
        (27, GameMode::BossPractice, 0),
        (33, GameMode::Survival, 1800),
        (34, GameMode::Survival, 1200),
    ] {
        let mut mission = Mission::new(episode, 1);
        mission.mode = mode;
        let mut world = save
            .loadout(Hero::Ayame)
            .load_world(&assets, 0, mission, &save)
            .unwrap();
        if coop {
            world.enable_coop(&assets, 0).unwrap();
        }
        fn subject(w: &mut tenchu_kurenai::world::World) -> &mut tenchu_kurenai::player::Player {
            if let Some(p) = &mut w.partner {
                &mut p.player
            } else {
                &mut w.player
            }
        }
        let tick = |world: &mut tenchu_kurenai::world::World| {
            world
                .tick(&Port::default(), Control::default(), &mut || 7)
                .unwrap()
        };
        for _ in 0..1200 {
            tick(&mut world);
            if world.round.as_ref().unwrap().status == RoundStatus::Fighting {
                break;
            }
        }
        assert_eq!(world.round.as_ref().unwrap().status, RoundStatus::Fighting);
        let initial = world.roster.active_count();
        let preset = world.player.actor.inventory.active().to_vec();
        let layout = world.roster.layout.placements.as_ptr();
        for paused in [true, false] {
            if paused {
                subject(&mut world).actor.life = 30.;
                subject(&mut world).actor.action_flags2 |= 0x1000000000;
                subject(&mut world).input.lock_on = true;
                world.round.as_mut().unwrap().score = 999;
                world.mission.game.mode_timer.start(65);
                subject(&mut world)
                    .actor
                    .inventory
                    .preset(&Default::default());
            } else {
                // Time expiration is a loss in boss survival, and an ordinary stage
                // starts its loss title without waiting for the player death action.
                if episode == 33 && !coop {
                    world.mission.game.mode_timer.start(1);
                } else {
                    subject(&mut world).actor.life = 0.;
                }
                let mut port = Port::default();
                port.digital.pressed = START;
                let mut choice = None;
                for i in 0..400 {
                    if (episode == 27 || episode == 33 && coop) && i == 12 {
                        // Signal the end of the death animation after a delay.
                        assert_eq!(
                            world.mission.game.episode_step,
                            if episode == 27 { 100 } else { 200 }
                        );
                        let actor = &mut subject(&mut world).actor;
                        actor.change_action(0x20);
                        actor.step = 4;
                        actor.time = 7;
                        actor.action_flags |= 0x20;
                    }
                    world.tick(&port, Control::default(), &mut || 7).unwrap();
                    let round = world.round.as_ref().unwrap();
                    if i == 8 {
                        assert_eq!(
                            round.status,
                            if episode == 33 && !coop {
                                RoundStatus::Timeout
                            } else {
                                RoundStatus::Defeated
                            }
                        );
                    }
                    choice = round.loss_choice(&world.mission);
                    if choice.is_some() {
                        assert!(i >= 330);
                        break;
                    }
                }
                assert_eq!(
                    choice,
                    Some(RoundChoice::Retry),
                    "episode {episode} control {}, death flags {:#x}",
                    world.mission.game.episode_step,
                    world.player.actor.action_flags
                );
                assert!(!world.round.as_ref().unwrap().record_ready());
            }
            world.restart_round(paused).unwrap();
            assert_eq!(
                world.mission.game.episode_step,
                if paused { 600 } else { 700 }
            );
            world.mission.game.music_busy = paused && episode != 27;
            let mut deleted = false;
            let mut camera = false;
            let mut empty = false;
            for i in 0..1500 {
                tick(&mut world);
                if !paused && i == 0 {
                    let step = match episode {
                        27 => 503,
                        33 => 500,
                        _ => 501,
                    };
                    assert_eq!(world.mission.game.episode_step, step);
                }
                if world.mission.game.music_busy && i == 40 {
                    let held = if episode == 33 { 500 } else { 504 };
                    assert_eq!(world.mission.game.episode_step, held);
                    world.mission.game.music_busy = false;
                }
                if paused && i == 0 {
                    assert!(world.mission.lock_gauge.disabled);
                    assert_eq!(subject(&mut world).actor.action_flags2 & 0x1000000000, 0);
                    assert!(!subject(&mut world).input.lock_on);
                }
                deleted |= world.mission.items.delete_timer == 9;
                camera |= world.camera.scripted();
                empty |= world.roster.active_count() == 0;
                if world.round.as_ref().unwrap().status == RoundStatus::Fighting {
                    break;
                }
            }
            if let Some(p) = &world.partner {
                assert!(!p.lock_gauge.disabled);
                assert_eq!(p.player.actor.inventory.active(), preset);
                assert_eq!(p.player.actor.life, p.player.actor.maximum_life);
                assert_eq!(p.player.actor.can_carry, episode == 27);
            }
            let round = world.round.as_ref().unwrap();
            assert_eq!(
                round.status,
                RoundStatus::Fighting,
                "episode {episode} paused {paused}, control {}",
                world.mission.game.episode_step
            );
            assert_eq!(camera, episode != 27);
            assert!(empty && deleted);
            assert_eq!(world.roster.active_count(), initial);
            assert_eq!(world.roster.layout.placements.as_ptr(), layout);
            assert!(!world.mission.lock_gauge.disabled);
            assert_eq!(world.player.actor.action_flags2 & 0x1000000000, 0);
            assert_eq!(world.player.actor.life, world.player.actor.maximum_life);
            assert_eq!(world.mission.game.mode_timer.tenths, start);
            assert_eq!(world.mission.game.mode_timer.frames, 1);
            assert_eq!(world.player.actor.inventory.active(), preset);
            assert_eq!(world.player.actor.can_carry, episode == 27);
            if episode != 27 {
                assert_eq!(round.score, 0);
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_live_boss_survival_advances_to_the_bonus_encounter() {
    boss_survival(false);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_boss_survival_keeps_health_and_awards_costumes() {
    boss_survival(true);
}

fn boss_survival(coop: bool) {
    use tenchu_assets::kurenai::player::Hero;
    use tenchu_kurenai::{
        audio,
        game::Request,
        input::Port,
        mission::{GameMode, Mission},
        player::Control,
        results::{RoundResult, RoundStatus},
    };
    let assets = disc();
    let mut save = Save::default();
    let mut mission = Mission::new(33, 1);
    mission.mode = GameMode::Survival;
    let mut world = save
        .loadout(Hero::Rin)
        .load_world(&assets, 0, mission, &save)
        .unwrap();
    if coop {
        world.enable_coop(&assets, 0).unwrap();
    }

    let tick = |w: &mut tenchu_kurenai::world::World| {
        let port = Port::default();
        let timer = &mut || 7;
        if coop {
            w.tick_coop([&port; 2], [Control::default(); 2], timer)
                .unwrap();
        } else {
            w.tick(&port, Control::default(), timer).unwrap();
        }
    };
    let mut banks = Vec::new();
    let mut music = Vec::new();
    for group in 0..12 {
        let mut bank_polls = 0;
        for _ in 0..1200 {
            tick(&mut world);
            for &request in &world.mission.game.requests {
                match request {
                    Request::Audio(audio::Event::Stage {
                        episode: 33,
                        offset,
                    }) => banks.push(offset),
                    Request::LoopMusic(id) => music.push(id),
                    _ => (),
                }
            }
            let status = world.round.as_ref().unwrap().status;
            if matches!(status, RoundStatus::ReadingBank(_)) {
                assert_eq!(world.mission.game.episode_step, 22);
                assert_eq!(world.roster.active_count(), 0);
                bank_polls += 1;
            }
            if status == RoundStatus::Fighting {
                break;
            }
        }
        assert_eq!(bank_polls, if matches!(group, 4 | 7 | 11) { 4 } else { 0 });
        let r = world.round.as_ref().unwrap();
        assert_eq!((r.status, r.boss_index), (RoundStatus::Fighting, group));
        if let Some(p) = world.partner.as_mut() {
            assert!(!p.player.actor.can_carry);
            assert!(
                p.player
                    .actor
                    .position
                    .distance(world.player.actor.position)
                    >= 99.
            );
            if group == 0 {
                p.player.actor.life = 71.;
            } else {
                assert_eq!(p.player.actor.life, 71.);
            }
        }
        let count = usize::from(r.tables.groups[group][1]);
        assert_eq!(world.roster.active_count(), count);
        assert_eq!(
            world.mission.game.slots.iter().filter(|c| c.active).count(),
            count
        );
        assert_eq!(
            world.mission.game.mode_timer.tenths,
            (group as u32 + 1) * 1800 - (group as u32 + 1) / 6
        );
        for _ in 0..2 {
            for slot in 0..world.roster.slot_count() {
                if let Some(e) = world.roster.get_mut(slot) {
                    e.unit.actor.life = 0.;
                    e.unit.actor.action_flags |= 0x20;
                }
            }
            tick(&mut world);
        }
    }
    assert_eq!(banks, [1, 2, 0]);
    assert_eq!(music, [22, 24, 25, 22]);
    tick(&mut world);
    let r = world.round.as_ref().unwrap();
    assert_eq!((r.status, r.boss_index), (RoundStatus::Clear, 12));
    assert!(r.record_ready());
    let result = RoundResult::new(r, &world, &mut save).unwrap();
    assert_eq!(result.rank, (!coop).then_some(0));
    assert_eq!(&save.game.characters[1].costumes[2..], &[0, 0]);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_paused_score_toggle_samples_before_world_tasks() {
    use tenchu_assets::kurenai::player::Hero;
    use tenchu_kurenai::{
        input::{Context, DOWN, Pad, Pads, Port, SQUARE, START, UP},
        messages,
        mission::{GameMode, Mission},
        pause::Pause,
        player::Control,
        score::Score,
        world::Phase,
    };
    let assets = disc();
    let inputs = assets.input_tables().unwrap();
    let art = assets.messages(0).unwrap();
    let save = Save::default();
    let mut mission = Mission::new(0, 1);
    mission.mode = GameMode::Direct;
    let mut world = save
        .loadout(Hero::Ayame)
        .load_world(&assets, 0, mission, &save)
        .unwrap();
    world.read_score_display(true);
    assert_eq!(world.score_display, None);
    let mut timer = || 0;
    while world.phase() != Phase::Running {
        world
            .tick(&Port::default(), Control::default(), &mut timer)
            .unwrap();
    }
    world.show_hud = false;
    world.mission.game.paused = true;
    world.mission.score = Score::default();
    world.mission.score.start_detection(10, 0);
    world.mission.stage_ticks = 970;
    let mut pads = Pads::default();
    for enabled in [true, false] {
        for button in [SQUARE, SQUARE, DOWN, DOWN, UP, UP] {
            for buttons in [0, button] {
                pads.read(
                    [
                        Some(Pad::default()),
                        Some(Pad {
                            buttons,
                            ..Default::default()
                        }),
                    ],
                    Some(Context::Paused),
                    &inputs,
                );
                world.read_score_display(pads.show_score);
            }
        }
        assert_eq!(pads.show_score, enabled);
        assert_eq!(pads.ports[0].digital.pressed, START);
        if enabled {
            assert_eq!(world.score_display, Some((148, 970)));
            assert_eq!(world.mission.score.penalty_seconds, 1);
            world.mission.stage_ticks = 3600;
            let row = messages::overlay(&world, &art, &Pause::default(), false);
            assert_eq!(row[0].xy[0], [16., 148.]);
            assert_eq!(row[9].xy[3], [23., 163.]);
            let text: String = row
                .iter()
                .map(|q| {
                    assert_eq!(q.page, 34);
                    let [u, v] = q.uv[0];
                    char::from(32 + (v / 16.) as u8 * 32 + (u / 8.) as u8)
                })
                .collect();
            assert_eq!(text, "SCORE:148TIME 000:16");
        } else {
            assert!(messages::overlay(&world, &art, &Pause::default(), true).is_empty());
        }
    }
    world.mission.in_cutscene = true;
    world.read_score_display(true);
    assert_eq!(world.score_display, None);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_manual_card_prompts_protect_the_campaign() {
    use tenchu_assets::kurenai::menu::Screen;
    use tenchu_kurenai::{
        input::{CIRCLE, CROSS, DOWN, Port, UP},
        menu::{Menu, Tick},
        random::Random,
    };
    let root = std::env::temp_dir().join(format!("tenchu-krn-manual-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let file = root.join(CARD_FILE);
    let storage = Storage::at(file.clone());
    let assets = disc();
    let title = assets.menu_art(Screen::Title).unwrap();
    let options = assets.menu_art(Screen::Options).unwrap();
    let tables = assets.save_tables().unwrap();
    let mut save = Save::default();
    save.settings.show_initial_options = false;
    save.game.characters[0].stock[31] = 6;
    let mut menu = Menu::title(true);
    let mut random = Random::default();
    let mut advance = |save: &mut Save, frames, buttons, available| {
        let mut last = Vec::new();
        for frame in 0..frames {
            let mut port = Port::default();
            port.digital.pressed = buttons;
            port.menu_repeat = buttons;
            let art = match menu.screen() {
                Screen::Title => &title,
                Screen::Options => &options,
                _ => unreachable!(),
            };
            let action = menu
                .tick(&mut Tick {
                    music: tenchu_kurenai::audio::Status::Playing,
                    save,
                    tables: &tables,
                    art,
                    port: &port,
                    random: &mut random,
                    flags: &mut 0,
                    timer: &mut || 0,
                    events: &mut Vec::new(),
                })
                .unwrap();
            assert!(action.is_none());
            storage.service_card(&mut menu, save, available);
            if frame + 1 == frames && menu.screen() == Screen::Options {
                for quad in menu.draw(save, &options) {
                    let id = options.options.card.iter().position(|s| {
                        let q = s.uploaded(options.extra(s.page), s.x, s.y);
                        q.page == quad.page && q.xy == quad.xy && q.uv == quad.uv
                    });
                    if let Some(id) = id {
                        last.push(id);
                    }
                }
                match last.as_slice() {
                    [15] => assert!(menu.guide(save, false).unwrap().controls.is_empty()),
                    [15 | 19 | 37, 27] if buttons == 0 => {
                        let hint = menu.guide(save, false).unwrap();
                        assert_eq!(hint.controls, ["Circle  Yes", "Cross  No"]);
                        if last[0] == 19 {
                            assert!(hint.selection.contains("Overwrite"));
                        }
                    }
                    [8, 27] | [12 | 24, 7, 27] if buttons == 0 => {
                        assert_eq!(
                            menu.guide(save, false).unwrap().controls,
                            ["Circle  Cancel", "Cross  Retry"]
                        );
                    }
                    _ => (),
                }
            }
        }
        last
    };
    // Title → options → memory. Enter the first save confirmation.
    advance(&mut save, 23, 0, true);
    advance(&mut save, 1, UP, true);
    advance(&mut save, 1, CIRCLE, true);
    advance(&mut save, 131, 0, true);
    advance(&mut save, 4, DOWN, true);
    advance(&mut save, 1, CIRCLE, true);
    advance(&mut save, 38, 0, true);
    advance(&mut save, 1, CIRCLE, true);
    assert_eq!(advance(&mut save, 226, 0, true), [15]);
    advance(&mut save, 1, CIRCLE, true);
    assert!(!file.exists());
    assert_eq!(advance(&mut save, 45, 0, true), [15, 27]);
    advance(&mut save, 1, CIRCLE, true);
    assert_eq!(advance(&mut save, 28, 0, true), [5]);
    let stored = fs::read(&file).unwrap();
    assert_eq!(Save::decode(&stored).unwrap(), save);
    advance(&mut save, 1, CIRCLE, true);
    advance(&mut save, 24, 0, true);

    // Reject the overwrite and confirm cancellation.
    save.game.characters[0].stock[31] = 0;
    advance(&mut save, 1, CIRCLE, true);
    assert_eq!(advance(&mut save, 272, 0, true), [19, 27]);
    advance(&mut save, 1, CROSS, true);
    assert_eq!(advance(&mut save, 59, 0, true), [8, 27]);
    advance(&mut save, 1, CIRCLE, true);
    assert_eq!(advance(&mut save, 3, 0, true), [10]);
    advance(&mut save, 1, CIRCLE, true);
    advance(&mut save, 24, 0, true);
    assert_eq!(fs::read(&file).unwrap(), stored);

    advance(&mut save, 1, DOWN, true);
    advance(&mut save, 1, CIRCLE, true);
    assert_eq!(advance(&mut save, 86, 0, true), [37, 27]);
    advance(&mut save, 1, CIRCLE, true);
    assert_eq!(advance(&mut save, 201, 0, true), [6]);
    assert_eq!(save.game.characters[0].stock[31], 6);
    advance(&mut save, 1, CIRCLE, true);
    advance(&mut save, 24, 0, true);

    // A missing active slot gets the continue/retry prompt. Recheck a
    // damaged image, then leave both the running profile and file intact.
    let before = save.clone();
    fs::write(&file, [1, 2, 3]).unwrap();
    advance(&mut save, 1, CIRCLE, false);
    advance(&mut save, 86, 0, false);
    advance(&mut save, 1, CIRCLE, false);
    assert_eq!(advance(&mut save, 227, 0, false), [12, 7, 27]);
    advance(&mut save, 1, CROSS, true);
    assert_eq!(advance(&mut save, 261, 0, true), [24, 7, 27]);
    advance(&mut save, 1, CIRCLE, true);
    assert_eq!(advance(&mut save, 16, 0, true), [9]);
    assert_eq!(save, before);
    assert_eq!(fs::read(&file).unwrap(), [1, 2, 3]);
    fs::remove_dir_all(root).unwrap();
}
