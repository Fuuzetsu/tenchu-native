//! Inventory carried past gameDirectGame into item rewards and the JP card.
use super::*;
use tenchu_kurenai::{
    input::{Pad, TRIANGLE},
    world::ActorEdit,
};

fn owner_actor(w: &World, owner: usize) -> &tenchu_kurenai::character::Character {
    if owner == 0 {
        &w.player.actor
    } else {
        &w.partner.as_ref().unwrap().player.actor
    }
}

fn use_supply(c: &mut Campaign, owner: usize, code: i16) -> Result<()> {
    let w = c.world_mut().unwrap();
    let bag = if owner == 0 {
        &mut w.player.actor.inventory
    } else {
        &mut w.partner.as_mut().unwrap().player.actor.inventory
    };
    bag.selected = bag.active().iter().position(|s| s.item == code).unwrap() as i8;
    bag.cursor = bag.selected;
    let mut ports = [Port::default(), Port::default()];
    for tick in 0..180 {
        ports[owner].update(Pad {
            buttons: if tick == 0 { TRIANGLE } else { 0 },
            ..Default::default()
        });
        c.tick(&mut ports, &mut || 7)?;
        if tick > 0 && owner_actor(c.world().unwrap(), owner).action == 1 {
            return Ok(());
        }
    }
    panic!("Item {code} never returned to neutral");
}

fn draw_sword(c: &mut Campaign, owner: usize) -> Result<()> {
    use_supply(c, owner, 10081)?;
    let inventory = &owner_actor(c.world().unwrap(), owner).inventory;
    assert_eq!(inventory.equipped, 10081);
    assert_eq!(inventory.count(10083), 1);
    Ok(())
}

fn take_pickup(c: &mut Campaign, owner: usize, item: i16) -> Result<()> {
    let w = c.world_mut().unwrap();
    let pickup = w
        .mission
        .items
        .items
        .iter()
        .find(|i| i.stored_code == item || i.code == item)
        .unwrap();
    let position = pickup.body.position;
    w.edit_actor(owner, ActorEdit::Move(position))?;
    let mut ports = [Port::default(), Port::default()];
    // A nearby guard can interrupt the first attempt at the wrapped item.
    for _ in 0..180 {
        c.tick(&mut ports, &mut || 7)?;
        let actor = owner_actor(c.world().unwrap(), owner);
        if actor.action == 1 && actor.inventory.count(item) != 0 {
            break;
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_story_coop_route_racks_and_reload() -> Result<()> {
    let assets = assets()?;
    let root = std::env::temp_dir().join(format!("tenchu-krn-racks-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    for (episode, expected_count, next) in [(7, 5, 10), (8, 1, 10), (8, 0, 9)] {
        let card = root.join(format!("{episode}-{next}")).join(CARD_FILE);
        let open =
            || Campaign::with_disc(Arc::clone(&assets), Storage::at(card.clone()), None, true);
        let mut c = open()?;
        let request = Request {
            hero: Hero::Rin,
            episode,
            ..Default::default()
        };
        let bags = inventory::armor_bags(&mut c, request.hero);
        c.start(request, bags)?;
        inventory::ready(&mut c)?;
        let w = c.world_mut().unwrap();
        w.mission.game.flags = 0;
        w.mission.enemy_control = 1;
        let other = &mut w.partner.as_mut().unwrap().player.actor;
        assert!(other.inventory.scatter(10008));
        draw_sword(&mut c, 1)?;
        if expected_count > 0 {
            take_pickup(&mut c, 1, 10110)?;
        }
        let w = c.world_mut().unwrap();
        assert_eq!(w.player.actor.inventory.count(10110), 0);
        let other = &w.partner.as_ref().unwrap().player.actor;
        assert_eq!(other.inventory.count(10110), expected_count);
        w.mission.game.end = Some(Exit::Results);
        record(&mut c, next)?;
        let mut reload = open()?;
        assert_eq!(reload.save, c.save);
        let profiles = &reload.save.game.characters;
        assert_eq!(profiles.each_ref().map(|p| p.selected_costume), [1, 3]);
        assert_eq!(profiles[0].stock[34], 1);
        let mut expected = Save::default().game.characters[1].stock;
        // The original blade remains in the carried list, and the equipped
        // one is stored separately. Armor, whistle and 10051 stay spent.
        for (slot, count) in [(8, 5), (35, 1), (41, 1), (51, 1), (81, 2), (83, 1)] {
            expected[slot] = count;
        }
        assert_eq!(profiles[1].stock, expected);
        assert_eq!(reload.save.game.missions[next as usize].available, 0);
        let request = Request {
            hero: Hero::Ayame,
            episode: next,
            ..request
        };
        let mut bag = reload.save.loadout(request.hero);
        bag.add_partner(&reload.save.loadout(request.hero.other()));
        reload.start(request, bag)?;
        let w = reload.world().unwrap();
        let other = w.partner.as_ref().unwrap();
        assert_eq!(w.mission.selection.current_costume, 4);
        assert_eq!(other.selection.current_costume, 1);
        assert_eq!((w.player.actor.status | other.player.actor.status) & 1, 0);
    }
    fs::remove_dir_all(root).unwrap();
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_story_coop_unique_weapon_stock() -> Result<()> {
    let assets = assets()?;
    let root = std::env::temp_dir().join(format!("tenchu-krn-unique-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    for (episode, item) in [(10, 10081), (11, 10080)] {
        let hero = hero(episode)?;
        let request = Request {
            episode,
            hero,
            ..Default::default()
        };
        let card = root.join(episode.to_string()).join(CARD_FILE);
        let open =
            || Campaign::with_disc(Arc::clone(&assets), Storage::at(card.clone()), None, true);
        let mut c = open()?;
        let load = |c: &mut Campaign, claws: bool| -> Result<()> {
            let mut bag = c.save.loadout(hero);
            let mut partner = c.save.loadout(hero.other());
            if claws {
                partner.take(&c.tables.item_menu, 10062).unwrap();
            }
            bag.add_partner(&partner);
            c.start(request, bag)?;
            inventory::ready(c)?;
            let w = c.world_mut().unwrap();
            w.mission.game.flags = 0;
            w.mission.enemy_control = 1;
            Ok(())
        };
        let index = (item - 10000) as usize;
        assert_eq!(c.save.game.characters[hero as usize].stock[index], -1);
        if hero == Hero::Rin {
            c.save.game.characters[Hero::Ayame as usize].stock[62] = 2;
        }
        load(&mut c, hero == Hero::Rin)?;
        let home = c
            .world()
            .unwrap()
            .partner
            .as_ref()
            .unwrap()
            .player
            .actor
            .position;
        // The other hero cannot reserve the package. Leave it for the lead.
        take_pickup(&mut c, 1, item)?;
        let w = c.world_mut().unwrap();
        assert_eq!(
            w.partner
                .as_ref()
                .unwrap()
                .player
                .actor
                .inventory
                .count(item),
            0
        );
        w.edit_actor(1, ActorEdit::Move(home))?;
        take_pickup(&mut c, 0, item)?;
        let lead = &c.world().unwrap().player.actor;
        assert_eq!(lead.inventory.count(item), 1);
        if item == 10081 {
            draw_sword(&mut c, 0)?;
        } else {
            assert_ne!(lead.status & 0x100, 0);
        }
        c.world_mut().unwrap().mission.game.end = Some(Exit::Results);
        record(&mut c, episode + 1)?;
        let mut reload = open()?;
        let profiles = &reload.save.game.characters;
        assert_eq!(profiles[hero as usize].stock[index], 1);
        assert_eq!(profiles[hero.other() as usize].stock[index], -1);
        if item == 10081 {
            assert_eq!(profiles[hero as usize].stock[83], 1);
        } else {
            assert_eq!(profiles[Hero::Ayame as usize].stock[62], 1);
        }
        // ItemCode_Henkan suppresses previously acquired unique items
        // even for a rack at zero and an empty carry selection.
        for n in [1, 0] {
            reload.save.game.characters[hero as usize].stock[index] = n;
            load(&mut reload, false)?;
            let w = reload.world().unwrap();
            assert!(w.mission.items.items.iter().all(|i| i.stored_code != item));
        }
    }
    fs::remove_dir_all(root).unwrap();
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_story_coop_default_bag_through_temporary_results() -> Result<()> {
    let assets = assets()?;
    for replay in [false, true] {
        // CLI Story and an F6 launch with the opposite lead both start
        // a real second player without a second supply selection.
        let quick = (!replay).then_some((10, 0));
        let mut c = Campaign::with_disc(Arc::clone(&assets), Storage::volatile(), quick, true)?;
        let request = Request::quick(10, 0, replay.then_some(Hero::Rin))?;
        let partner = request.hero.other() as usize;
        if replay {
            c.save.game.characters[partner].stock[1] = 7;
            c.launch(request, true)?;
        }
        let saved = c.save.clone();
        inventory::ready(&mut c)?;
        let w = c.world_mut().unwrap();
        w.mission.game.flags = 0;
        w.mission.enemy_control = 1;
        take_pickup(&mut c, 1, 10001)?;
        let count = owner_actor(c.world().unwrap(), 1).inventory.count(10001);
        assert!(count > 0);
        if !replay {
            take_pickup(&mut c, 0, 10081)?;
            assert_eq!(owner_actor(c.world().unwrap(), 0).inventory.count(10081), 1);
        }
        c.world_mut().unwrap().mission.game.end = Some(Exit::Results);
        for _ in 0..144 {
            advance(&mut c, 0, 1)?;
            if !matches!(c.process, Process::Game(_)) {
                break;
            }
        }
        assert!(matches!(c.process, Process::Results(..)));
        assert!(select_result(&mut c, if replay { START } else { CIRCLE })?);
        let expected = saved.game.characters[partner].stock[1] + count as i8;
        assert_eq!(c.save.game.characters[partner].stock[1], expected);
        if !replay {
            assert_eq!(c.save.game.characters[Hero::Ayame as usize].stock[81], 1);
            first_picture(&mut c, Part::Preview(11), 7)?;
            skip_movie(&mut c, Part::Preview(11))?;
            first_picture(&mut c, Part::Narration(11), 30)?;
            skip_movie(&mut c, Part::Narration(11))?;
        }
        let Process::Menu(menu) = &c.process else {
            panic!("Expected item select");
        };
        assert_eq!(menu.screen(), Page::Items);
        assert_eq!(menu.request.hero, Hero::Rin);
        assert_eq!(menu.request.episode, if replay { 10 } else { 11 });
        c.main_menu()?;
        assert_eq!(c.save, saved);
        assert!(c.storage.load()?.is_none());
    }
    Ok(())
}

fn take_starting_supplies(c: &mut Campaign) -> Result<()> {
    assert_eq!(c.process.page(), Some(Page::Items));
    advance(c, 0, 51)?;
    advance(c, CIRCLE, 2)?;
    advance(c, CIRCLE, 2)?;
    advance(c, START, 80)?;
    wait_for_world(c)?;
    inventory::ready(c)?;
    let w = c.world_mut().unwrap();
    w.mission.game.flags = 0;
    w.mission.enemy_control = 1;
    assert_eq!(w.player.actor.inventory.count(10001), 2);
    w.player.actor.life = 30.;
    w.mission.player_life.current = 30.;
    use_supply(c, 0, 10001)?;
    let player = &c.world().unwrap().player.actor;
    assert_eq!(player.inventory.count(10001), 1);
    assert_eq!(player.life, player.maximum_life);
    Ok(())
}

fn defeat(c: &mut Campaign, decision: u16) -> Result<()> {
    let lead = &mut c.world_mut().unwrap().player.actor;
    lead.life = 0.;
    lead.change_action(0x20);
    for _ in 0..800 {
        let Some(w) = c.world() else {
            return Ok(());
        };
        let game = &w.mission.game;
        if w.player.actor.life > 0. && w.gameplay() {
            return Ok(());
        }
        let press = match game.step {
            2 if game.prompt_alpha == 128. => decision,
            106 => decision,
            _ => 0,
        };
        advance(c, press, 1)?;
    }
    panic!("No Story exit or revival");
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_story_death_then_inventory_or_award() -> Result<()> {
    let assets = assets()?;
    let tables = assets.save_tables()?.results;
    let root = std::env::temp_dir().join(format!("tenchu-krn-loss-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    for (episode, item, difficulty) in [(10, 10081, 0), (11, 10080, 2)] {
        let hero = hero(episode)?;
        let id = hero as usize;
        let ix = (item - 10000) as usize;
        let path = root.join(episode.to_string()).join(CARD_FILE);
        let open =
            || Campaign::with_disc(Arc::clone(&assets), Storage::at(path.clone()), None, false);
        let mut save = Save::default();
        save.settings.show_initial_options = false;
        save.settings.show_initial_mission_select = false;
        for m in &mut save.game.missions[..episode as usize] {
            m.available = 1;
        }
        save.game.missions[episode as usize].available = 0;
        let data = &tables.heroes[id];
        let profile = &mut save.game.characters[id];
        // One regular scroll crosses the first threshold.
        profile.points = i32::from(data.thresholds[0]) - 1;
        assert!(tables.scroll_points[0] > 0 && profile.points >= 0);
        Storage::at(path.clone()).write(&mut save)?;
        let mut c = open()?;
        open_story(&mut c, episode, difficulty)?;
        take_starting_supplies(&mut c)?;
        take_pickup(&mut c, 0, item)?;
        assert_eq!(c.world().unwrap().player.actor.inventory.count(item), 1);
        if hero == Hero::Ayame {
            draw_sword(&mut c, 0)?;
        }
        c.world_mut().unwrap().mission.score.scroll(0);
        if difficulty == 0 {
            // A loose medicine pickup is 39.9 units from the EP10 sword.
            let bag = c.world().unwrap().player.actor.inventory.active().to_vec();
            defeat(&mut c, CIRCLE)?;
            let w = c.world_mut().unwrap();
            assert_eq!(w.mission.score.continues, 1);
            assert_eq!(w.player.actor.inventory.active(), bag);
            assert_eq!(w.player.actor.inventory.equipped, item);
            assert_eq!(w.mission.score.scrolls[0], 1);
            assert_eq!(w.player.actor.abilities, 0);
            w.mission.game.end = Some(Exit::Results);
            for _ in 0..100 {
                if c.world().is_none() {
                    break;
                }
                advance(&mut c, 0, 1)?;
            }
            let Process::Results(r, _) = &c.process else {
                unreachable!()
            };
            assert_eq!((r.score.continues, r.score.continue_penalty), (1, -200));
            let score = r.score.total;
            let rank = r.score.rank();
            select_result(&mut c, START)?;
            commit_save(&mut c)?;
            let saved = open()?;
            let record = &saved.save.game.missions[episode as usize];
            assert_eq!(record.score[id][0][0], i32::from(score));
            assert_eq!(record.rank[id][0][0], rank as i8);
            let earned = &saved.save.game.characters[id];
            assert_eq!(earned.stock[ix], 1);
            assert_eq!(earned.stock[83], 1);
            assert_eq!(
                earned.points,
                save.game.characters[id].points + i32::from(tables.scroll_points[0])
            );
            assert_eq!(earned.unlocks, 1 << data.ability[0]);
            advance(&mut c, 0, 51)?;
            advance(&mut c, START, 80)?;
            wait_for_world(&mut c)?;
            inventory::ready(&mut c)?;
            let w = c.world().unwrap();
            assert_eq!(
                w.player.actor.abilities,
                tenchu_kurenai::player::unlocked_abilities(hero, earned.unlocks)
            );
            assert!(w.mission.items.items.iter().all(|i| i.stored_code != item));
        } else {
            defeat(&mut c, START)?;
            assert_eq!(c.storage.load()?.unwrap(), save);
            take_starting_supplies(&mut c)?;
            let w = c.world_mut().unwrap();
            assert_eq!(w.player.actor.inventory.count(item), 0);
            assert_eq!(w.mission.score.scrolls, [0; 5]);
            assert_eq!(w.player.actor.abilities, 0);
            take_pickup(&mut c, 0, item)?;
            let w = c.world_mut().unwrap();
            assert_eq!(w.player.actor.inventory.count(item), 1);
            w.mission.score.scroll(0);
            defeat(&mut c, CROSS)?;
            commit_save(&mut c)?;
            let reloaded = open()?;
            assert_eq!(reloaded.save.game.characters[id], save.game.characters[id]);
            assert_eq!(reloaded.save.game.missions, save.game.missions);
            assert_eq!(
                reloaded.save.game.movies[usize::from(mission_number(episode))],
                0
            );
            skip_movie(&mut c, Part::Title)?;
            assert!(c.at_title());
        }
    }
    fs::remove_dir_all(root).unwrap();
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_story_initial_options_and_manual_resume() -> Result<()> {
    use crate::campaign_saves::{Catalog, Game, Manager};
    use tenchu_kurenai::input::{RIGHT, UP};

    let enter_ep0 = |c: &mut Campaign| -> Result<()> {
        advance(c, CIRCLE, 1)?;
        for _ in 0..70 {
            if c.playing_movie() {
                break;
            }
            advance(c, 0, 1)?;
        }
        skip_movie(c, Part::Narration(0))?;
        take_starting_supplies(c)
    };
    let root = std::env::temp_dir().join(format!("tenchu-krn-resume-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let primary = root.join(CARD_FILE);
    let mut catalog = Catalog::load(primary.clone())?;
    let fresh = catalog.create("Fresh", None)?;
    let mut manager = Manager::default();
    let disc = assets()?;
    let start_story = |card_fields| -> Result<Campaign> {
        let mut c =
            Campaign::with_disc(Arc::clone(&disc), Storage::at(primary.clone()), None, false)?;
        c.intro();
        advance(&mut c, 0, card_fields)?;
        first_picture(&mut c, Part::Company, 35)?;
        skip_movie(&mut c, Part::Company)?;
        first_picture(&mut c, Part::Title, 21)?;
        skip_movie(&mut c, Part::Title)?;
        assert!(c.at_title());
        // A fresh Start during sceneFileRead must not open the title menu.
        advance(&mut c, START, 20)?;
        assert!(c.events.is_empty());
        advance(&mut c, 0, 1)?;
        assert_eq!(
            c.events,
            [menu::Event::Music {
                id: 0,
                repeat: false
            }]
        );
        advance(&mut c, 0, 29)?;
        advance(&mut c, START, 16)?;
        advance(&mut c, START, 2)?;
        advance(&mut c, CIRCLE, 1)?;
        for _ in 0..60 {
            if c.events.contains(&menu::Event::StopMusic) {
                break;
            }
            advance(&mut c, 0, 1)?;
        }
        assert!(c.events.contains(&menu::Event::StopMusic));
        advance(&mut c, START, 1)?;
        assert!(c.at_title() && c.events.is_empty());
        advance(&mut c, R1, 1)?;
        assert!(!c.at_title() && c.events.is_empty());
        Ok(c)
    };
    let mut c = start_story(209)?;
    assert_eq!(c.process.page(), Some(Page::Options));
    advance(&mut c, START, 1)?;
    assert_eq!(c.events, [menu::Event::SetSoundOption]);
    advance(&mut c, 0, 16)?;
    assert!(c.save.settings.show_initial_options);
    advance(&mut c, 0, 1)?;
    assert!(!c.save.settings.show_initial_options);
    assert_eq!(
        c.events,
        [menu::Event::Music {
            id: 7,
            repeat: true
        }]
    );
    // On first entry the memory row is an auto-save toggle. Declining
    // auto-save still allows an explicit save at the end of setup.
    advance(&mut c, 0, 90)?;
    for key in [UP, UP, RIGHT] {
        advance(&mut c, key, 1)?;
    }
    assert!(!c.save.settings.auto_save);
    advance(&mut c, START, 14)?;
    advance(&mut c, CIRCLE, 19)?;
    advance(&mut c, CIRCLE, 255)?;
    advance(&mut c, CIRCLE, 30)?;
    advance(&mut c, CIRCLE, 5)?;
    let setup = c.storage.load()?.unwrap();
    assert!(!setup.settings.auto_save && !setup.settings.show_initial_options);
    assert!(setup.settings.show_initial_mission_select);
    advance(&mut c, CROSS, 3)?;
    assert_eq!(c.process.page(), Some(Page::Options));
    advance(&mut c, R1, 1)?;
    assert_eq!(c.process.page(), Some(Page::Missions));
    // Quit before the scene read consumes the difficulty prompt.
    drop(c);
    let mut c = start_story(405)?;
    assert_eq!(c.save, setup);
    assert_eq!(c.process.page(), Some(Page::Missions));
    advance(&mut c, L1, 39)?;
    assert!(c.save.settings.show_initial_mission_select);
    advance(&mut c, 0, 1)?;
    assert!(!c.save.settings.show_initial_mission_select);
    let Process::Menu(menu) = &c.process else {
        unreachable!()
    };
    assert_eq!(menu.request.difficulty, 1);
    advance(&mut c, 0, 18)?;
    advance(&mut c, CIRCLE, 45)?;
    enter_ep0(&mut c)?;
    // Isolate the EP0 clear and scroll totals, then use the actual
    // result, title, options, card and item tasks.
    set_branch(c.world_mut().unwrap(), 1)?;
    for _ in 0..120 {
        if c.world().is_none() {
            break;
        }
        advance(&mut c, 0, 1)?;
    }
    assert!(select_result(&mut c, TRIANGLE)?);
    assert_eq!(c.process.page(), Some(Page::Missions));
    assert_eq!(c.storage.load()?.unwrap(), setup);
    let ayame = &c.save.game.characters[1];
    assert_eq!(
        (ayame.points, ayame.unlocks, ayame.stock[31]),
        (30, 0x140, 1)
    );
    let refill = c.tables.results.heroes[1]
        .normal
        .iter()
        .flatten()
        .find(|r| r.item == 10001)
        .unwrap();
    assert_eq!(i16::from(ayame.stock[1]), 1 + refill.count);
    assert_eq!(c.save.game.characters[0], setup.game.characters[0]);

    advance(&mut c, 0, 68)?;
    advance(&mut c, CROSS, 55)?;
    open_title(&mut c, 5)?;
    advance(&mut c, 0, 108)?;
    for _ in 0..4 {
        advance(&mut c, DOWN, 1)?;
    }
    advance(&mut c, CIRCLE, 40)?;
    advance(&mut c, CIRCLE, 272)?;
    advance(&mut c, CIRCLE, 30)?;
    advance(&mut c, CIRCLE, 25)?;
    let saved = c.storage.load()?.unwrap();
    assert_eq!(saved, c.save);
    assert!(!saved.settings.show_initial_mission_select);

    manager.open_at(Game::Kurenai, primary.clone())?;
    c.switch(&mut manager, fresh)?;
    assert_eq!(c.save, Save::default());
    manager.open_at(Game::Kurenai, primary.clone())?;
    c.switch(&mut manager, 0)?;
    assert_eq!(c.save, saved);
    open_title(&mut c, 0)?;
    advance(&mut c, 0, 68)?;
    enter_ep0(&mut c)?;
    let w = c.world().unwrap();
    assert_eq!(
        w.player.actor.abilities,
        tenchu_kurenai::player::unlocked_abilities(Hero::Ayame, 0x140)
    );
    c.pause_action(pause::Action::Title)?;
    assert_eq!(c.save.game.characters, saved.game.characters);
    open_story(&mut c, 1, 1)?;
    take_starting_supplies(&mut c)?;
    let w = c.world().unwrap();
    assert_eq!(w.data.definition.hero, Hero::Rin);
    assert_eq!(w.player.actor.abilities, 0);
    assert_eq!(c.save.game.characters[0], setup.game.characters[0]);
    assert_eq!(c.storage.load()?.unwrap(), saved);
    fs::remove_dir_all(root).unwrap();
    Ok(())
}
