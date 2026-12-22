use super::*;

#[test]
#[ignore = "requires both discs; compatible story body overrides retain source facial archives and atlas placement"]
fn native_story_override_faces_match_source_archives() {
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let gaisen = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let mut library = Library::load(&gaisen).unwrap();
    library.load_tenchu2(&disc).unwrap();
    let edition = tenchu_assets::tenchu2::Edition::detect(&disc).unwrap();
    for name in [
        "rikimaru", "ayame", "tatumaru", "kagami", "toda", "matushin",
    ] {
        let body = library
            .get(&format!("{}{name}", edition.model_prefix()))
            .unwrap_or_else(|| panic!("missing model {name}"));
        let faces = &body.native.as_ref().unwrap().faces;
        assert_eq!(faces.len(), 32, "{name}");
        assert!(faces.iter().all(|p| p.valid()), "{name}");
    }
    assert!(library.get("disc:0").unwrap().native.is_none());
    if edition == tenchu_assets::tenchu2::Edition::Japan {
        let mut compared = BTreeSet::new();
        for event in [21, 22, 113] {
            let resources = Resources::load(&disc, event).unwrap();
            for (&id, source) in &resources.faces {
                let name = &resources.models[&id].name;
                let Some(body) = library.get(&format!("{}{name}", edition.model_prefix())) else {
                    continue;
                };
                let faces = &body.native.as_ref().unwrap().faces;
                assert!(faces.as_ref() == source, "{name}, event {event}");
                compared.insert(name.clone());
            }
        }
        assert!(compared.contains("kagami"));
        assert!(compared.contains("siun"));
    }
}

#[test]
#[ignore = "requires both discs; selected cutscene equipment covers authored held/stowed states, dual swords, independent choices and unarmed overrides"]
fn native_story_equipment_follows_selection_and_authored_state() {
    use tenchu_assets::tenchu2::campaign::{Campaign, Kind};
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let gaisen = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let mut library = Library::load(&gaisen).unwrap();
    library.load_tenchu2(&disc).unwrap();
    let campaign = Campaign::load(&disc).unwrap();
    let bodies = Arc::default();
    let mut covered = [[false; 2]; 3];
    let mut events = BTreeSet::new();
    for row in campaign
        .sequences
        .iter()
        .filter(|row| row.kind == Kind::Event)
    {
        if !events.insert(row.resource) {
            continue;
        }
        let resources = Resources::load(&disc, row.resource).unwrap();
        for (hero, states) in covered.iter_mut().enumerate() {
            for (slot, track) in resources.script.actors.iter().enumerate() {
                let Some(actor) = resources
                    .models
                    .get(&track.model)
                    .filter(|a| tenchu_assets::tenchu2::characters::hero(&a.name) == Some(hero))
                else {
                    continue;
                };
                let held = resources
                    .attachments
                    .iter()
                    .any(|a| a.actor == slot && a.slot >= 3);
                if states[usize::from(held)] {
                    continue;
                }
                states[usize::from(held)] = true;
                eprintln!(
                    "event {} hero {hero} {} held {held}: {:?}",
                    row.resource,
                    actor.name,
                    resources
                        .attachments
                        .iter()
                        .filter(|a| a.actor == slot)
                        .map(|a| (&a.model, a.slot, a.bone))
                        .collect::<Vec<_>>()
                );
                for selected in [
                    "disc:129",
                    "disc:1",
                    "tenchu2-jp:kagami",
                    "tenchu2-jp:yorojyu",
                    "tenchu2-jp:tatu2",
                    "tenchu2-jp:tatumaru",
                ] {
                    let settings = Settings {
                        player_model: "disc:1".into(),
                        weapon_model: selected.into(),
                        ..Default::default()
                    };
                    let source = library.weapon(selected).unwrap().unwrap();
                    let gear = source.selected_equipment(None).unwrap();
                    let mut model = Override::default();
                    assert!(
                        model
                            .sync(&resources, hero, &library, &bodies, &settings)
                            .unwrap()
                    );
                    assert!(model.current(&resources, hero, &settings));
                    assert!(
                        !model
                            .sync(&resources, hero, &library, &bodies, &settings)
                            .unwrap()
                    );
                    model.validate_state(&resources).unwrap();
                    if source.resource == format!("tenchu2/actors/{}", actor.name) {
                        continue;
                    }
                    let attached = &model.equipment[&slot];
                    assert!(attached.iter().all(|a| {
                        gear.attachments.iter().any(|g| {
                            g.model.id == a.model.id
                                && tenchu_assets::tenchu2::BONES[g.part] == a.bone
                                && g.position == a.position
                        })
                    }));
                    let mut visible_slots = [0, 1, 2, 3, 4];
                    if held {
                        gear.draw.swap(&mut visible_slots);
                    }
                    let visible = gear
                        .attachments
                        .iter()
                        .filter(|a| [visible_slots[0], visible_slots[1], 4].contains(&a.slot))
                        .count();
                    assert_eq!(attached.len(), visible, "{selected}, held {held}");
                    if selected == "disc:1" {
                        assert_eq!(attached.len(), 2);
                        let source = if held {
                            "weapons/0004"
                        } else {
                            "weapons/0004/grip"
                        };
                        assert!(attached.iter().all(|a| a.model.source_id == source));
                    }
                    let restored: Override =
                        postcard::from_bytes(&postcard::to_allocvec(&model).unwrap()).unwrap();
                    assert!(restored.same_body(&model).unwrap());
                    model
                        .sync(&resources, hero, &library, &bodies, &Settings::default())
                        .unwrap();
                    assert!(model.equipment.is_empty());
                }
            }
        }
        if covered.iter().all(|states| states[0]) && covered[..2].iter().all(|states| states[1]) {
            break;
        }
    }
    assert!(
        covered.iter().all(|states| states[0]),
        "missing sheathed cases: {covered:?}"
    );
    assert!(covered.iter().any(|states| states[1]), "missing drawn case");
}

#[test]
#[ignore = "requires Gaisen and Japanese Tenchu 2 discs; scripted draw, stow, dual blades and detached prop"]
fn story_weapon_tracks_follow_the_active_hero() {
    use crate::tenchu2::native::story::Story;
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let gaisen = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let mut library = Library::load(&gaisen).unwrap();
    library.load_tenchu2(&disc).unwrap();
    let bodies = Arc::default();
    let settings = Settings {
        weapon_model: "disc:1".into(),
        ..Default::default()
    };
    for (hero, sequence, event, player, frames) in [
        (
            0,
            65,
            39,
            8,
            &[(625, false, &[6][..]), (626, true, &[5][..])][..],
        ),
        (
            1,
            151,
            87,
            16,
            &[
                (509, false, &[17]),
                (510, true, &[12]),
                (511, true, &[12, 13]),
            ],
        ),
        (
            2,
            230,
            129,
            14,
            &[
                (1617, true, &[4]),
                (1618, true, &[1, 4]),
                (1619, false, &[1]),
            ],
        ),
        (
            1,
            252,
            84,
            3,
            &[(320, false, &[4, 5]), (323, true, &[5, 6, 7])],
        ),
        (2, 246, 141, 4, &[(1502, true, &[0])]),
        (0, 23, 11, 6, &[(1000, true, &[5])]),
        // The extra sword in this scene is a detached prop.
        (0, 10, 4, 2, &[(360, true, &[])]),
    ] {
        let mut story = Story::load(&disc, sequence, event, 17).unwrap();
        story
            .models
            .sync(&story.resources, hero, &library, &bodies, &settings)
            .unwrap();
        story.models.validate_state(&story.resources).unwrap();
        story.models =
            postcard::from_bytes(&postcard::to_allocvec(&story.models).unwrap()).unwrap();
        if event == 39 {
            // A pre-fix save has only the character's equipment.
            story.models.equipment.remove(&5).unwrap();
            story.models.validate_state(&story.resources).unwrap();
            assert!(!story.models.current(&story.resources, hero, &settings));
            assert!(
                story
                    .models
                    .sync(&story.resources, hero, &library, &bodies, &settings)
                    .unwrap()
            );
        }
        for &(tick, drawn, hidden) in frames {
            while story.state.frame < tick {
                story.step(true).unwrap();
            }
            let frame = story.models.weapon_frame(&story).unwrap();
            assert_eq!(
                frame.hidden,
                hidden.iter().copied().collect(),
                "event {event} frame {tick}"
            );
            assert_eq!(frame.equipment.len(), 1);
            let gear = &story.models.equipment[&frame.equipment[&player]];
            let source = if drawn {
                "weapons/0004"
            } else {
                "weapons/0004/grip"
            };
            assert_eq!(gear.len(), 2);
            assert!(
                gear.iter().all(|a| a.model.source_id == source),
                "event {event} frame {tick}"
            );
        }
        story
            .models
            .sync(
                &story.resources,
                hero,
                &library,
                &bodies,
                &Settings::default(),
            )
            .unwrap();
        let reset = story.models.weapon_frame(&story).unwrap();
        assert!(reset.hidden.is_empty() && reset.equipment.is_empty() && reset.released.is_empty());
    }
}

#[test]
#[ignore = "requires Gaisen and Japanese Tenchu 2 discs; thrown weapons, paired drops and pickup"]
fn story_weapon_tracks_keep_the_selected_drop() {
    use crate::tenchu2::native::story::Story;
    let disc =
        crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
    let gaisen = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let mut library = Library::load(&gaisen).unwrap();
    library.load_tenchu2(&disc).unwrap();
    let bodies = Arc::default();
    let dual = Settings {
        weapon_model: "disc:1".into(),
        ..Default::default()
    };
    for (hero, sequence, event, player, frames) in [
        // The sword stays on the floor after the last key of its motion.
        (0, 23, 11, 6, &[(1001, 2), (1350, 2)][..]),
        (0, 67, 41, 7, &[(2005, 2)]),
        (1, 115, 62, 0, &[(129, 2)]),
        (2, 246, 141, 4, &[(1539, 0), (1555, 2)]),
        (2, 247, 142, 0, &[(85, 4), (103, 3)]),
    ] {
        let mut story = Story::load(&disc, sequence, event, 17).unwrap();
        story
            .models
            .sync(&story.resources, hero, &library, &bodies, &dual)
            .unwrap();
        if event == 62 {
            // A checkpoint from before floor models used the selected set.
            story.models.equipment.remove(&2).unwrap();
            story.models.validate_state(&story.resources).unwrap();
            assert!(!story.models.current(&story.resources, hero, &dual));
            story
                .models
                .sync(&story.resources, hero, &library, &bodies, &dual)
                .unwrap();
        }
        story.models.validate_state(&story.resources).unwrap();
        for &(tick, drop) in frames {
            while story.state.frame < tick {
                story.step(true).unwrap();
            }
            let frame = story.models.weapon_frame(&story).unwrap();
            let (set, part) = frame.released[&drop];
            assert_eq!(
                story.models.equipment[&set][part].model.source_id,
                "weapons/0004"
            );
            let worn = &story.models.equipment[&frame.equipment[&player]];
            assert!(
                !worn.iter().any(|a| frame.wears(player, a.bone)),
                "event {event} frame {tick}"
            );
            if event == 41 {
                assert!(frame.wears(6, 5));
                assert!(!frame.released.contains_key(&4));
            }
            if event == 141 {
                assert!(!frame.released.contains_key(&3));
            }
            if event == 62 {
                assert_ne!(frame.released[&2], frame.released[&3]);
                for (weapon, count) in [("tenchu2-jp:kagami", 1), ("tenchu2-jp:tatumaru", 0)] {
                    let settings = Settings {
                        weapon_model: weapon.into(),
                        ..Default::default()
                    };
                    story
                        .models
                        .sync(&story.resources, hero, &library, &bodies, &settings)
                        .unwrap();
                    let frame = story.models.weapon_frame(&story).unwrap();
                    assert_eq!(frame.released.len(), count, "{weapon}");
                    assert_eq!(frame.hidden.len(), 2 - count);
                }
            }
        }
    }
}
