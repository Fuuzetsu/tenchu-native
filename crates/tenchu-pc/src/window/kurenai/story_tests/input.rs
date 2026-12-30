//! SLPS-25384 physical pad edges across the two local inventory pages.
use super::*;
use tenchu_kurenai::input::Pad;

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_item_port_handoff() -> Result<()> {
    let mut c = Campaign::with_disc(assets()?, Storage::volatile(), None, true)?;
    open_story(&mut c, 0, 1)?;
    let mut pads = Pads::default();
    let blank = [Some(Pad::default()); 2];
    for _ in 0..46 {
        c.read(&mut pads, blank);
        c.tick(&mut pads.ports, &mut || 7)?;
    }
    let start = Some(Pad {
        buttons: START,
        ..Default::default()
    });
    let take = Some(Pad {
        buttons: CIRCLE,
        ..Default::default()
    });
    let lead = c.menu_guide(false).unwrap();
    assert!(lead.selection.contains("Ayame"));
    assert!(lead.controls.contains(&"Start  Next bag"));
    assert_eq!(
        lead.objective.as_deref(),
        Some("0 in bag   /   2 in stock   /   Room for 7")
    );
    // Story and the lead's bag remain on port zero.
    c.read(&mut pads, [blank[0], start]);
    c.tick(&mut pads.ports, &mut || 7)?;
    assert!(c.events.is_empty());
    c.read(&mut pads, [start, blank[1]]);
    c.tick(&mut pads.ports, &mut || 7)?;
    assert_eq!(c.events, [menu::Event::AutoSound(22)]);
    for _ in 0..80 {
        c.read(&mut pads, blank);
        c.tick(&mut pads.ports, &mut || 7)?;
    }
    assert_eq!(c.process.page(), Some(Page::Items));

    let partner = c.menu_guide(false).unwrap();
    assert!(partner.selection.contains("Rin"));
    assert!(partner.controls.contains(&"Start  Begin"));
    // The partner takes one item. The lead moves left on the next
    // field while the partner's Circle is still buffered.
    c.read(&mut pads, [blank[0], take]);
    c.tick(&mut pads.ports, &mut || 7)?;
    assert_eq!(c.events, [menu::Event::AutoSound(30)]);
    assert_eq!(
        c.menu_guide(false).unwrap().objective.as_deref(),
        Some("1 in bag   /   1 in stock   /   Room for 6")
    );
    let left = Some(Pad {
        left: [0, 127],
        ..Default::default()
    });
    c.read(&mut pads, [left, blank[1]]);
    c.tick(&mut pads.ports, &mut || 7)?;
    assert_eq!(c.events, [menu::Event::AutoSound(21)]);
    for _ in 0..3 {
        c.read(&mut pads, blank);
        c.tick(&mut pads.ports, &mut || 7)?;
    }
    // Four fields later P2 confirms as the buffered left selects rice.
    c.read(&mut pads, [blank[0], take]);
    c.tick(&mut pads.ports, &mut || 7)?;
    assert_eq!(c.events, [menu::Event::AutoSound(30)]);
    c.read(&mut pads, [start, blank[1]]);
    let packed = c.menu_guide(false).unwrap();
    assert!(packed.selection.contains("Colored rice") && packed.selection.contains("2 packed"));
    let rice = packed.objective.unwrap();
    assert!(
        rice.starts_with("1 in bag") && rice.ends_with("Room for 5"),
        "{rice}"
    );
    assert_ne!(pads.ports[1].digital.buffered & CIRCLE, 0);
    c.tick(&mut pads.ports, &mut || 7)?;
    assert_eq!(c.events, [menu::Event::AutoSound(22)]);
    for _ in 0..90 {
        c.read(&mut pads, blank);
        c.tick(&mut pads.ports, &mut || 7)?;
        if !matches!(c.process, Process::Menu(_)) {
            break;
        }
    }
    wait_for_world(&mut c)?;
    assert!(c.menu_guide(false).is_none());
    let w = c.world().unwrap();
    let other = w.partner.as_ref().unwrap();
    assert_eq!(w.player.actor.inventory.count(10001), 0);
    assert_eq!(other.player.actor.inventory.count(10001), 1);
    assert_eq!(other.player.actor.inventory.count(10008), 1);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_pause_after_primary_disconnect() -> Result<()> {
    let mut c = Campaign::with_disc(assets()?, Storage::volatile(), None, true)?;
    let request = Request::default();
    c.start(request, c.save.loadout(request.hero))?;
    inventory::ready(&mut c)?;
    let mut pads = Pads::default();
    let start = Some(Pad {
        buttons: START,
        ..Default::default()
    });
    let idle = Some(Pad::default());

    // A missed Start edge is not retried when the shift lock clears.
    c.world_mut().unwrap().mission.game.shift_locks = 1;
    c.read(&mut pads, [start, idle]);
    c.tick(&mut pads.ports, &mut || 7)?;
    c.world_mut().unwrap().mission.game.shift_locks = 0;
    c.read(&mut pads, [start, start]);
    c.tick(&mut pads.ports, &mut || 7)?;
    assert!(!c.world().unwrap().mission.game.paused);

    // The primary connection check is level-triggered on every field.
    c.world_mut().unwrap().mission.game.shift_locks = 1;
    c.read(&mut pads, [None, idle]);
    c.tick(&mut pads.ports, &mut || 7)?;
    assert!(!c.world().unwrap().mission.game.paused);
    c.world_mut().unwrap().mission.game.shift_locks = 0;
    c.read(&mut pads, [None, idle]);
    c.tick(&mut pads.ports, &mut || 7)?;
    assert!(c.world().unwrap().mission.game.paused);
    assert!(
        c.menu_guide(false)
            .unwrap()
            .controls
            .contains(&"Reconnect player one")
    );
    c.read(&mut pads, [None, start]);
    c.tick(&mut pads.ports, &mut || 7)?;
    assert!(c.world().unwrap().mission.game.paused);
    // Only a fresh primary press resumes, even if P2 also drops out.
    c.read(&mut pads, [start, None]);
    c.tick(&mut pads.ports, &mut || 7)?;
    assert!(!c.world().unwrap().mission.game.paused);
    c.read(&mut pads, [start, None]);
    c.tick(&mut pads.ports, &mut || 7)?;
    assert!(!c.world().unwrap().mission.game.paused);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_options_recover_card_mapping_and_relaunch_both_players() -> Result<()> {
    use tenchu_kurenai::input::{RIGHT, SQUARE, UP};

    let root = std::env::temp_dir().join(format!("tenchu-krn-remap-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let card = root.join(CARD_FILE);
    let assets = assets()?;
    let open = || Campaign::with_disc(Arc::clone(&assets), Storage::at(card.clone()), None, true);

    // A valid checksum can cover an invalid mapping on an imported card.
    // The menu must still open and cancel without rewriting the profile.
    let mut imported = Save::default();
    imported.settings.show_initial_options = false;
    imported.settings.button_mapping[2] = 1;
    imported.settings.music_volume = 0xff;
    let original = imported.encode();
    fs::write(&card, &original).unwrap();
    let mut c = open()?;
    c.title(true)?;
    let press = |c: &mut Campaign, buttons, fields| -> Result<()> {
        let mut ports = [Port::default(), Port::default()];
        for field in 0..fields {
            ports[0].update(Pad {
                buttons: if field == 0 { buttons } else { 0 },
                ..Default::default()
            });
            c.tick(&mut ports, &mut || 7)?;
        }
        Ok(())
    };
    press(&mut c, 0, 35)?;
    press(&mut c, UP, 2)?;
    press(&mut c, CIRCLE, 122)?;
    assert_eq!(c.process.page(), Some(Page::Options));
    for _ in 0..3 {
        press(&mut c, DOWN, 2)?;
    }
    press(&mut c, CIRCLE, 40)?;
    let Process::Menu(menu) = &c.process else {
        unreachable!()
    };
    assert!(!menu.draw(&c.save, c.art.as_ref().unwrap()).is_empty());
    press(&mut c, CIRCLE, 2)?;
    press(&mut c, RIGHT, 2)?;
    press(&mut c, CROSS, 2)?;
    assert_eq!(c.save.settings, imported.settings);
    assert_eq!(fs::read(&card).unwrap(), original);

    // Assign attack to physical Circle, displacing guard onto Square.
    press(&mut c, CIRCLE, 2)?;
    press(&mut c, RIGHT | CIRCLE, 2)?;
    assert_eq!(c.save.settings.button_mapping, [1, 0, 2, 3, 4, 5, 6, 7]);
    press(&mut c, UP, 2)?;
    press(&mut c, UP, 2)?;
    press(&mut c, RIGHT, 2)?;
    assert!(c.save.settings.toggle_lock);
    press(&mut c, CROSS, 40)?;

    // OptionSound increments a signed byte from -1 to zero.
    for _ in 0..3 {
        press(&mut c, UP, 2)?;
    }
    press(&mut c, CIRCLE, 40)?;
    press(&mut c, RIGHT, 2)?;
    assert_eq!(c.save.settings.music_volume, 0);
    press(&mut c, CROSS, 40)?;

    // Return to memory, save and confirm the overwrite using raw Circle.
    press(&mut c, UP, 2)?;
    press(&mut c, UP, 2)?;
    press(&mut c, CIRCLE, 40)?;
    press(&mut c, CIRCLE, 272)?;
    assert_eq!(fs::read(&card).unwrap(), original);
    press(&mut c, CIRCLE, 30)?;
    let mut loaded = open()?;
    assert_eq!(loaded.save.settings, c.save.settings);

    let request = Request::default();
    loaded.start(request, loaded.save.loadout(request.hero))?;
    inventory::ready(&mut loaded)?;
    loaded.world_mut().unwrap().mission.game.flags = 0;
    let mut pads = Pads::default();
    let circle = Some(Pad {
        buttons: CIRCLE,
        ..Default::default()
    });
    loaded.read(&mut pads, [circle; 2]);
    loaded.tick(&mut pads.ports, &mut || 7)?;
    let w = loaded.world().unwrap();
    let partner = w.partner.as_ref().unwrap();
    for input in [&w.player.input, &partner.player.input] {
        assert_eq!(input.buttons.pressed, SQUARE);
    }
    fs::remove_dir_all(root).unwrap();
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_partner_press_expires_while_disconnected() -> Result<()> {
    let mut c = Campaign::with_disc(assets()?, Storage::volatile(), None, true)?;
    let request = Request::default();
    c.start(request, c.save.loadout(request.hero))?;
    inventory::ready(&mut c)?;
    c.world_mut().unwrap().mission.game.flags = 0;
    let mut pads = Pads::default();
    let button = |buttons| {
        Some(Pad {
            buttons,
            ..Default::default()
        })
    };
    let partner_action = |c: &Campaign| {
        c.world()
            .unwrap()
            .partner
            .as_ref()
            .unwrap()
            .player
            .actor
            .action
    };

    // P1 pauses on the same field as P2's jump, before player_main.
    c.read(&mut pads, [button(START), button(CROSS)]);
    c.tick(&mut pads.ports, &mut || 7)?;
    assert!(c.world().unwrap().mission.game.paused);
    assert_eq!(partner_action(&c), 1);
    assert_eq!(pads.ports[1].analog.buffered, CROSS);

    // Resume with P2 unplugged. More than six PadRead calls elapse
    // before the partner rejoins using Start.
    for i in 0..12 {
        c.read(&mut pads, [button(if i == 1 { START } else { 0 }), None]);
        c.tick(&mut pads.ports, &mut || 7)?;
    }
    assert!(!c.world().unwrap().mission.game.paused);
    assert_eq!(partner_action(&c), 1);
    c.read(&mut pads, [button(0), button(START)]);
    c.tick(&mut pads.ports, &mut || 7)?;
    assert_eq!(partner_action(&c), 1);
    assert_eq!(pads.ports[1].analog.buffered, START);

    c.read(&mut pads, [button(0), button(CROSS)]);
    c.tick(&mut pads.ports, &mut || 7)?;
    assert_eq!(partner_action(&c), 0x13);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_partner_inventory_disconnect() -> Result<()> {
    let mut c = Campaign::with_disc(assets()?, Storage::volatile(), None, true)?;
    let request = Request::default();
    let bags = inventory::armor_bags(&mut c, request.hero);
    c.start(request, bags)?;
    inventory::ready(&mut c)?;
    c.world_mut().unwrap().mission.game.flags = 0;
    let mut pads = Pads::default();
    let idle = Some(Pad::default());
    let left = Some(Pad {
        buttons: LEFT,
        ..Default::default()
    });
    let selected = |c: &Campaign| {
        let w = c.world().unwrap();
        assert!(!w.mission.game.paused);
        [
            w.player.actor.inventory.selected,
            w.partner.as_ref().unwrap().player.actor.inventory.selected,
        ]
    };
    assert_eq!(selected(&c), [0, 0]);
    c.read(&mut pads, [idle, left]);
    c.tick(&mut pads.ports, &mut || 7)?;
    assert_eq!(selected(&c), [0, 1]);

    // P2 loses the pad immediately after a repeat edge. P1 keeps playing.
    c.read(&mut pads, [left, None]);
    c.tick(&mut pads.ports, &mut || 7)?;
    assert_eq!(selected(&c), [1, 1]);
    for _ in 0..20 {
        c.read(&mut pads, [idle, None]);
        c.tick(&mut pads.ports, &mut || 7)?;
        assert_eq!(selected(&c), [1, 1]);
    }
    c.read(&mut pads, [idle, left]);
    c.tick(&mut pads.ports, &mut || 7)?;
    assert_eq!(selected(&c), [1, 2]);
    Ok(())
}

pub(super) fn return_from_gallery_movie(c: &mut Campaign, code: u8) -> Result<()> {
    let mut pads = Pads::default();
    let key = |buttons| {
        Some(Pad {
            buttons,
            ..Default::default()
        })
    };
    let idle = key(0);
    for _ in 0..65 {
        c.read(&mut pads, [key(CIRCLE), key(LEFT)]);
        c.tick(&mut pads.ports, &mut || 7)?;
        if c.playing_movie() {
            break;
        }
    }
    assert_eq!(c.movie.as_ref().unwrap().part, Part::Gallery(code));

    // Early P1 Start remains held past picture 10. A fresh P2 Start
    // cannot skip the movie. No ordinary PadRead runs in this interval.
    for field in 0..25 {
        let second = if field >= 22 { key(START) } else { idle };
        c.read(&mut pads, [key(START), second]);
        c.tick(&mut pads.ports, &mut || 7)?;
        assert!(c.playing_movie());
    }
    c.read(&mut pads, [idle, key(START)]);
    c.tick(&mut pads.ports, &mut || 7)?;
    let [first, second] = &pads.ports;
    assert_eq!(first.digital.held, CIRCLE);
    assert_eq!(second.digital.held, LEFT);

    // main2 resumes both ordinary ports in the very field of the skip.
    c.read(&mut pads, [key(START), key(START)]);
    c.tick(&mut pads.ports, &mut || 7)?;
    assert!(!c.playing_movie());
    for (p, prior) in pads.ports.iter().zip([CIRCLE, LEFT]) {
        assert_eq!(p.digital.pressed, START);
        assert_eq!(p.released, prior);
        assert_eq!(p.menu_repeat, START);
    }
    for _ in 0..15 {
        c.read(&mut pads, [idle; 2]);
        c.tick(&mut pads.ports, &mut || 7)?;
        assert!(c.events.is_empty());
    }
    c.read(&mut pads, [idle; 2]);
    c.tick(&mut pads.ports, &mut || 7)?;
    assert_eq!(
        c.events,
        [
            menu::Event::MaxMusicVolume,
            menu::Event::Music {
                id: 9,
                repeat: true
            }
        ]
    );

    // Cross during the return fade is ignored. P2 cannot confirm on
    // P1's behalf once the movie page accepts input again.
    for field in 0..100 {
        c.read(
            &mut pads,
            [key(CROSS), if field == 95 { key(CROSS) } else { idle }],
        );
        c.tick(&mut pads.ports, &mut || 7)?;
    }
    assert!(matches!(c.process.page(), Some(Page::Gallery(_))));
    c.read(&mut pads, [idle; 2]);
    c.tick(&mut pads.ports, &mut || 7)?;
    c.read(&mut pads, [key(CROSS), idle]);
    c.tick(&mut pads.ports, &mut || 7)?;
    assert_eq!(c.events, [menu::Event::Sound(3, 2)]);
    for _ in 0..40 {
        c.read(&mut pads, [idle; 2]);
        c.tick(&mut pads.ports, &mut || 7)?;
        if c.process.page() == Some(Page::AutoSave) {
            break;
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_gallery_playhouse_handoff() -> Result<()> {
    use tenchu_assets::kurenai::menu::GalleryPage;
    use tenchu_kurenai::{cutscene, input::L2, menu::Event};

    let key = |buttons| {
        Some(Pad {
            buttons,
            ..Default::default()
        })
    };
    let disc = assets()?;
    for (request, run, archive) in [(0, L2, 7), (L2, 0, 8)] {
        let root = std::env::temp_dir().join(format!(
            "tenchu-krn-playhouse-{archive}-{}",
            std::process::id()
        ));
        fs::create_dir(&root).unwrap();
        let mut game = Campaign::with_disc(
            Arc::clone(&disc),
            Storage::at(root.join(CARD_FILE)),
            None,
            true,
        )?;
        game.save.settings.auto_save = true;
        game.save.game.cutscenes[0] = 0;
        game.save.game.characters[1].selected_costume = 2;
        game.save.game.characters[1].stock[35] = 0;
        game.action(Action::Gallery, 0)?;
        game.load_art()?;
        advance(&mut game, 0, 120)?;
        for _ in 0..4 {
            advance(&mut game, DOWN, 1)?;
        }
        advance(&mut game, CIRCLE, 65)?;
        assert_eq!(
            game.process.page(),
            Some(Page::Gallery(GalleryPage::Cutscenes))
        );
        advance(&mut game, CIRCLE, 31)?;
        assert_eq!(game.save.game.cutscenes[0], 1);

        // extraCutScene requests playback after the selector's priority 60 tick.
        let mut pads = Pads::default();
        for held in [request, run] {
            game.read(&mut pads, [key(held), key(L2 | START)]);
            game.tick(&mut pads.ports, &mut || 7)?;
            assert_eq!(game.playing_movie(), held == run);
        }
        let p = game.playhouse.as_ref().unwrap();
        assert_eq!(p.world.display.player_archive, archive);
        let mut release = None;
        for field in 0..140 {
            game.read(&mut pads, [key(START), key(0)]);
            game.tick(&mut pads.ports, &mut || 7)?;
            let Some(p) = game.playhouse.as_ref() else {
                assert_eq!(Some(field - 31), release);
                break;
            };
            if p.world.story.as_ref().unwrap().director.phase == cutscene::Phase::Resume {
                release.get_or_insert(field);
            }
        }
        assert!(!game.playing_movie());
        assert_eq!(
            game.events,
            [Event::Music {
                id: 9,
                repeat: true
            }]
        );

        // Ignore a held Cross during the return fade, then accept a new press.
        for field in 1..=65 {
            let held = if field == 64 { 0 } else { CROSS };
            game.read(&mut pads, [key(held), key(START)]);
            game.tick(&mut pads.ports, &mut || 7)?;
            assert_eq!(game.events.contains(&Event::Sound(3, 2)), field == 65);
        }
        // A viewed page releases the fifteen museum slots before opening save.
        for field in 1..=51 {
            game.read(&mut pads, [key(0), key(0)]);
            game.tick(&mut pads.ports, &mut || 7)?;
            assert_eq!(game.process.page() == Some(Page::AutoSave), field == 51);
        }
        commit_save(&mut game)?;
        assert_eq!(game.save.game.characters[1].selected_costume, 2);
        assert_eq!(game.save.game.cutscenes[0], 1);
        fs::remove_dir_all(root).unwrap();
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_menu_guide_objectives() -> Result<()> {
    let mut c = Campaign::with_disc(assets()?, Storage::volatile(), None, true)?;
    c.save.settings.show_initial_mission_select = false;
    c.save.game.missions[2].available = 0;
    c.process = Process::Menu(Box::new(Menu::missions(Request::default())));
    c.load_art()?;
    let mut ports = [Port::default(), Port::default()];
    for _ in 0..60 {
        c.tick(&mut ports, &mut || 7)?;
    }
    assert!(c.menu_guide(false).unwrap().objective.is_some());
    ports[0].menu_repeat = DOWN;
    c.tick(&mut ports, &mut || 7)?;
    let locked = c.menu_guide(false).unwrap();
    assert!(locked.selection.contains("Locked") && locked.objective.is_none());
    c.tick(&mut ports, &mut || 7)?;
    assert!(
        c.menu_guide(false)
            .unwrap()
            .objective
            .unwrap()
            .contains("attacker")
    );

    for episode in [2, 14, 23] {
        c.launch(Request::quick(episode, 0, None)?, true)?;
        inventory::ready(&mut c)?;
        let Process::Game(run) = &mut c.process else {
            unreachable!()
        };
        let w = &mut run.world;
        w.mission.game.paused = true;
        run.pause.tick(w, &Port::default(), true);
        let expected = match episode {
            2 => Some(w.mission.game.elimination.alive),
            14 => Some(usize::from(w.streaming.markers_left)),
            _ => None,
        };
        let hint = c.menu_guide(false).unwrap();
        if let Some(count) = expected {
            assert!(count > 1);
            assert!(hint.objective.unwrap().contains(&format!("{count} left")));
        } else {
            assert_eq!(hint.objective, None);
        }
    }
    Ok(())
}
