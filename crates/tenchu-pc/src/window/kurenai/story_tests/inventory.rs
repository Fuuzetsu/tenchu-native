//! Co-op fixtures at the Story task boundaries. Both bags come from
//! the JP selection tables, and both have armor over a gallery outfit.
use super::*;

fn armor_bags(c: &mut Campaign, lead: Hero) -> Loadout {
    for (id, outfit) in [1, 3].into_iter().enumerate() {
        let profile = &mut c.save.game.characters[id];
        profile.costumes[outfit] = 1;
        profile.selected_costume = outfit as i32;
        for item in [34 + id, 41, 51, 80 + id] {
            profile.stock[item] = 2;
        }
    }
    let pack = |hero: Hero| {
        let mut bag = c.save.loadout(hero);
        for item in [
            10034 + hero as i16,
            10041,
            10051,
            10080 + hero as i16,
            10008,
            10008,
        ] {
            bag.take(&c.tables.item_menu, item).unwrap();
        }
        bag
    };
    let mut bag = pack(lead);
    bag.add_partner(&pack(lead.other()));
    bag
}

fn ready(c: &mut Campaign) -> Result<()> {
    // Isolate the active mission from its opening scene.
    let w = c.world_mut().unwrap();
    w.story = None;
    w.mission.game.cutscene_status = 0;
    w.mission.game.cutscene_mode = 0;
    w.mission.game.hidden = false;
    let mut ports = [Port::default(), Port::default()];
    for _ in 0..16 {
        c.tick(&mut ports, &mut || 7)?;
    }
    Ok(())
}

fn check_armor(w: &World) {
    let other = w.partner.as_ref().unwrap();
    assert!(other.visible);
    assert_eq!(w.mission.costumes, [1, 3]);
    assert!(!w.mission.score.no_items);
    for (actor, selection) in [
        (&w.player.actor, &w.mission.selection),
        (&other.player.actor, &other.selection),
    ] {
        assert_eq!(selection.current_costume, 2);
        assert_eq!(actor.status & 0x41, 0x41);
        assert_eq!(actor.inventory.count(10034 + actor.definition as i16), 0);
        assert_eq!(actor.inventory.count(10080 + actor.definition as i16), 1);
        assert_eq!(actor.inventory.count(10008), 2);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_story_coop_pause_during_death() -> Result<()> {
    let assets = assets()?;
    for episode in [0, 11] {
        let mut c = Campaign::with_disc(Arc::clone(&assets), Storage::volatile(), None, true)?;
        let hero = hero(episode)?;
        let bags = armor_bags(&mut c, hero);
        let request = Request {
            episode,
            hero,
            difficulty: 0,
            ..Default::default()
        };
        c.start(request, bags)?;
        ready(&mut c)?;
        check_armor(c.world().unwrap());

        let mut ports = [Port::default(), Port::default()];
        let other = &mut c
            .world_mut()
            .unwrap()
            .partner
            .as_mut()
            .unwrap()
            .player
            .actor;
        assert!(other.inventory.add(10036, 1));
        other.life = 0.;
        other.change_action(0x20);
        ports[0].digital.pressed = START;
        c.tick(&mut ports, &mut || 7)?;
        assert!(!c.world().unwrap().mission.game.paused);
        ports[0].digital.pressed = 0;
        for _ in 0..500 {
            c.tick(&mut ports, &mut || 7)?;
            if c.world()
                .unwrap()
                .partner
                .as_ref()
                .unwrap()
                .player
                .actor
                .action
                == 0x65
            {
                break;
            }
        }
        let other = &c.world().unwrap().partner.as_ref().unwrap().player.actor;
        assert_eq!(other.action, 0x65);
        assert_eq!(other.inventory.count(10036), 0);
        ports[0].digital.pressed = START;
        c.tick(&mut ports, &mut || 7)?;
        assert!(!c.world().unwrap().mission.game.paused);
        ports[0].digital.pressed = 0;
        for _ in 0..500 {
            c.tick(&mut ports, &mut || 7)?;
            if c.world()
                .unwrap()
                .partner
                .as_ref()
                .unwrap()
                .player
                .actor
                .action
                == 1
            {
                break;
            }
        }
        check_armor(c.world().unwrap());
        let w = c.world_mut().unwrap();
        for actor in [
            &mut w.player.actor,
            &mut w.partner.as_mut().unwrap().player.actor,
        ] {
            assert_eq!(actor.life, actor.maximum_life);
            actor.life = 0.;
            actor.change_action(0x20);
        }
        for _ in 0..500 {
            c.tick(&mut ports, &mut || 7)?;
            if c.world().unwrap().mission.game.prompt_alpha >= 128. {
                break;
            }
        }
        assert_eq!(c.world().unwrap().mission.game.screen, Screen::Continue);
        ports[0].digital.pressed = CIRCLE;
        c.tick(&mut ports, &mut || 7)?;
        ports[0].digital.pressed = 0;
        for _ in 0..125 {
            c.tick(&mut ports, &mut || 7)?;
        }
        let w = c.world().unwrap();
        assert!(w.gameplay());
        assert_eq!(w.mission.score.continues, 1);
        check_armor(w);
        assert!(c.storage.load()?.is_none());
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_story_coop_pause_restart_and_item_select() -> Result<()> {
    let assets = assets()?;
    for episode in [0, 11] {
        let mut c = Campaign::with_disc(Arc::clone(&assets), Storage::volatile(), None, true)?;
        let hero = hero(episode)?;
        let bags = armor_bags(&mut c, hero);
        let request = Request {
            episode,
            hero,
            ..Default::default()
        };
        c.start(request, bags)?;
        let mut ports = [Port::default(), Port::default()];
        let profile = c.save.game.characters.clone();
        for line in [1, 2] {
            ready(&mut c)?;
            let w = c.world_mut().unwrap();
            for actor in [
                &mut w.player.actor,
                &mut w.partner.as_mut().unwrap().player.actor,
            ] {
                assert!(actor.inventory.scatter(10008));
                assert!(actor.inventory.add(10003, 3));
            }
            ports[0].digital.pressed = START;
            c.tick(&mut ports, &mut || 7)?;
            assert!(c.world().unwrap().mission.game.paused);
            ports[0].digital.pressed = 0;
            ports[0].menu_repeat = DOWN;
            for _ in 0..line {
                c.tick(&mut ports, &mut || 7)?;
            }
            ports[0].menu_repeat = 0;
            ports[0].digital.pressed = CIRCLE;
            c.tick(&mut ports, &mut || 7)?;
            c.tick(&mut ports, &mut || 7)?;
            ports[0].digital.pressed = 0;
            for _ in 0..100 {
                c.tick(&mut ports, &mut || 7)?;
                if !matches!(c.process, Process::Game(_)) {
                    break;
                }
            }
            assert_eq!(c.save.game.characters, profile);
            if line == 1 {
                assert!(matches!(c.process, Process::Loading(_)));
                wait_for_world(&mut c)?;
                let w = c.world().unwrap();
                check_armor(w);
                assert_eq!(w.player.actor.inventory.count(10003), 0);
                assert_eq!(
                    w.partner
                        .as_ref()
                        .unwrap()
                        .player
                        .actor
                        .inventory
                        .count(10003),
                    0
                );
            } else {
                assert_eq!(c.process.page(), Some(Page::Items));
            }
        }
        assert!(c.storage.load()?.is_none());
    }
    Ok(())
}
