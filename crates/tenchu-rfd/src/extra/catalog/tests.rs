use super::*;
use tenchu_assets::tenchu2::campaign::{Kind, Reward, Sequence};

fn campaign() -> Campaign {
    let row = |kind, next, failure| Sequence {
        kind,
        resource: 0,
        next,
        failure,
    };
    let mut starts = [[None; 11]; 3];
    starts[0][0] = Some(0);
    starts[0][1] = Some(5);
    Campaign {
        starts,
        sequences: vec![
            row(Kind::Event, Some(1), Some(4)),
            row(Kind::Results, Some(2), None),
            row(Kind::Movie, Some(3), None),
            row(Kind::Movie, Some(5), None),
            row(Kind::Event, Some(0), None),
            row(Kind::Event, None, None),
        ],
        rewards: [Reward {
            grand_masters: 0,
            item: 0,
        }; 7],
    }
}

#[test]
fn extra_catalog_keeps_endings_failure_branches_and_mission_boundaries() {
    let catalog = missions(&campaign()).unwrap();
    assert_eq!(catalog.len(), 2);
    assert_eq!(catalog[0].sequences, [0, 1, 2, 3, 4]);
    assert_eq!(catalog[1].sequences, [5]);
    assert_eq!(catalog[0].start, 0);
    assert_eq!((catalog[1].hero, catalog[1].slot), (0, 1));
}

#[test]
fn extra_catalog_rejects_missing_links_and_starts() {
    let mut source = campaign();
    source.sequences[4].next = Some(999);
    assert!(missions(&source).is_err());
    source.sequences[4].next = None;
    source.starts[2][6] = Some(999);
    assert!(missions(&source).is_err());
}

fn disc(variable: &str) -> Result<Disc<crate::tests::Source>> {
    let path = std::path::PathBuf::from(
        std::env::var_os(variable).ok_or_else(|| format!("Set {variable}"))?,
    );
    if path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("cue"))
    {
        let cue = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
        let track = tenchu_assets::cue::data_track(&cue)?;
        Disc::open(
            crate::tests::Source::open(path.parent().unwrap().join(track.file))?,
            track.format,
            track.start_sector,
        )
    } else {
        Disc::detect(crate::tests::Source::open(path)?)
    }
}

#[test]
#[ignore = "requires TENCHU_DISC; authored layouts and all four subtitle languages"]
fn extra_catalog_gaisen_reads_all_stages_layouts_and_hero_scenes() -> Result<()> {
    let game = GameAssets::open(disc("TENCHU_DISC")?)?;
    let catalog = gaisen(&game)?;
    assert_eq!(
        catalog
            .iter()
            .map(|entry| entry.stage.id)
            .collect::<BTreeSet<_>>(),
        (0..11).collect()
    );
    let mut scenes = 0;
    for entry in &catalog {
        for (i, layout) in entry.layouts.iter().enumerate() {
            assert_eq!(layout.index, i);
            assert_eq!(layout.data.len(), 7000);
        }
        assert!(entry.scenes.iter().all(|scenes| !scenes.is_empty()));
        let counts = entry.scenes.each_ref().map(Vec::len);
        scenes += counts.iter().sum::<usize>();
        eprintln!(
            "T1 stage {}: {} · layouts 1–3 · scenes {counts:?}",
            entry.stage.id, entry.stage.name
        );
    }
    assert!(Layout::load(&game, &catalog[0].stage, 0).is_err());
    assert!(Layout::load(&game, &catalog[0].stage, 4).is_err());
    use tenchu_assets::frontend::{Movie, movie_commands};
    for movie in [
        Movie::Opening,
        Movie::Training,
        Movie::Rikimaru,
        Movie::Ayame,
        Movie::Credits,
    ] {
        assert!(!game.disc.find(movie.path())?.directory);
        for language in [
            Language::English,
            Language::French,
            Language::Italian,
            Language::Japanese,
        ] {
            if let Some(path) = movie.subtitles(language) {
                movie_commands(&game.asset(&path)?)?;
            }
            if let Some(path) = movie.voices(language) {
                game.archive.get(&path)?;
            }
        }
    }
    eprintln!("T1: 11 stages, 33 layouts, 22 hero routes, {scenes} scene sequences");
    eprintln!(
        "T1: five source films; file entries, four-language captions and voice-bank entries checked (no decoding)"
    );
    Ok(())
}

#[test]
#[ignore = "requires TENCHU2_DISC (Japan); complete source inventory, not RFD gameplay"]
fn extra_catalog_tenchu2_reads_all_routes_layouts_and_scenes() -> Result<()> {
    let disc = disc("TENCHU2_DISC")?;
    let catalog = Tenchu2::load(&disc)?;
    let counts: [usize; 3] = std::array::from_fn(|hero| {
        catalog
            .missions
            .iter()
            .filter(|mission| mission.hero == hero)
            .count()
    });
    assert_eq!(counts, [11, 11, 7]);
    let sequences: BTreeSet<_> = catalog
        .missions
        .iter()
        .flat_map(|mission| mission.sequences.iter().copied())
        .collect();
    // campaign_data.c documents the orphan E88 row and the final zero record.
    assert_eq!(catalog.unassigned_sequences, [152, 258]);
    assert_eq!(sequences, (0..258).filter(|&id| id != 152).collect());
    for (hero, slot, tail) in [(0, 10, 253), (1, 10, 253), (2, 6, 254)] {
        let mission = catalog
            .missions
            .iter()
            .find(|mission| mission.hero == hero && mission.slot == slot)
            .unwrap();
        assert!(mission.sequences.contains(&tail));
    }
    let mut events = BTreeSet::new();
    let mut movies = BTreeSet::new();
    let mut introductions = BTreeSet::new();
    let mut layouts = BTreeSet::new();
    for id in sequences {
        let row = catalog.campaign.sequences[id];
        match row.kind {
            Kind::Event => {
                events.insert(row.resource);
            }
            Kind::Movie => {
                movies.insert(row.resource);
            }
            Kind::Introduction => {
                introductions.insert(row.resource);
            }
            Kind::Gameplay(_) => {
                layouts.insert(id);
            }
            Kind::Results => {}
        }
    }
    assert_eq!(
        layouts,
        catalog
            .layouts
            .iter()
            .map(|layout| layout.sequence)
            .collect()
    );
    let mut actors = 0;
    let mut ticks = 0;
    for &id in &events {
        let resources = tenchu2::story::Resources::load(&disc, id)?;
        assert!(
            catalog.maps.contains(&resources.area),
            "Scene {id} has missing resource map {}",
            resources.area
        );
        let script = resources.script;
        if let Some(map) = script.area {
            assert!(
                catalog.maps.contains(&map),
                "Scene {id} has missing map {map}"
            );
        }
        actors += script.actors.len();
        ticks += script.duration;
    }
    for &id in &movies {
        tenchu2::frontend::Movie::load(&disc, id)?;
    }
    for &id in &introductions {
        tenchu2::frontend::Introduction::load(&disc, id)?;
    }
    for mission in &catalog.missions {
        eprintln!(
            "T2 hero {} mission {}: start {} · sequences {:?}",
            mission.hero, mission.slot, mission.start, mission.sequences
        );
    }
    eprintln!(
        "T2: {} maps, {} layouts, {} missions, {} events, {} movie resources, {} introductions, {actors} scene actors, {ticks} scene ticks",
        catalog.maps.len(),
        catalog.layouts.len(),
        catalog.missions.len(),
        events.len(),
        movies.len(),
        introductions.len()
    );
    Ok(())
}
