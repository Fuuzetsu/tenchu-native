use super::*;
use crate::extra::{catalog, tests::disc};
use std::collections::BTreeSet;
use tenchu_assets::tenchu2::{campaign::Kind, level::objects::Variant};

#[test]
#[ignore = "requires TENCHU_DISC; source map definitions, not RFD gameplay"]
fn extra_source_gaisen_loads_terrain_and_fixed_placements_for_every_stage() -> Result<()> {
    let game = GameAssets::open(disc("TENCHU_DISC")?)?;
    let mut totals = [0; 4];
    for entry in catalog::gaisen(&game)? {
        let map = GaisenMap::load(&game, entry.stage.id)?;
        assert_eq!(map.stage, entry.stage);
        assert!(!map.terrain.rows.is_empty());
        assert_eq!(map.balma_terrain.is_some(), map.stage.id == 4);
        if let Some(boss) = &map.balma_terrain {
            assert_ne!(boss, &map.terrain);
        }
        let construction = &map.construction;
        let objects = tenchu_assets::model::archive(
            &game.asset(&format!("STAGE/{}/OBJECTS.MAD", map.stage.directory))?,
        )?;
        construction.validate_models(objects.len())?;
        let mut originals = BTreeSet::new();
        for placement in &construction.placements {
            if placement.cloned {
                assert!(originals.contains(&placement.part));
            } else {
                originals.insert(placement.part);
            }
        }
        let counts = [
            map.terrain.rows.len(),
            construction.placements.len(),
            construction.actors.len(),
            construction.pickups.len(),
        ];
        for (total, count) in totals.iter_mut().zip(counts) {
            *total += count;
        }
        eprintln!(
            "T1 map {} {}: terrain/props/fixed actors/fixed pickups {counts:?}, boss terrain {}",
            map.stage.id,
            map.stage.name,
            map.balma_terrain.is_some()
        );
    }
    assert!(GaisenMap::load(&game, 11).is_err());
    eprintln!("T1 structure totals: {totals:?}");
    Ok(())
}

#[test]
#[ignore = "requires TENCHU2_DISC (Japan); source map definitions, not RFD gameplay"]
fn extra_source_tenchu2_keeps_gameplay_and_scene_specific_terrain_and_objects() -> Result<()> {
    let disc = disc("TENCHU2_DISC")?;
    let catalog = catalog::Tenchu2::load(&disc)?;
    let mut variants = [0; 4];
    let mut alternate_collision = Vec::new();
    let mut placements = 0;
    for layout in &catalog.layouts {
        let map = tenchu2_gameplay(&disc, layout)?;
        assert!(!map.collision.cells.is_empty());
        assert!(map.grid.cells.iter().any(Option::is_some));
        variants[variant(map.objects.variant)] += 1;
        placements += map.objects.statics.len() + map.objects.dynamic.len();
        let base = Structure::load(&disc, layout.map, None, false)?;
        if base.collision != map.collision {
            alternate_collision.push(layout.sequence);
        }
        if let Some((_, nodes)) = [(179, 166), (216, 340), (245, 159)]
            .into_iter()
            .find(|&(sequence, _)| sequence == layout.sequence)
        {
            assert_eq!(
                map.collision
                    .cells
                    .iter()
                    .map(|c| c.nodes.len())
                    .sum::<usize>(),
                nodes
            );
        }
        eprintln!(
            "T2 sequence {} map {}: {:?}, {} static / {} dynamic / {} triggers",
            layout.sequence,
            layout.map,
            map.objects.variant,
            map.objects.statics.len(),
            map.objects.dynamic.len(),
            map.objects.triggers.len()
        );
    }
    assert_eq!(alternate_collision, [179, 216, 245]);
    let mut scenes = 0;
    let mut events = BTreeSet::new();
    let reached: BTreeSet<_> = catalog
        .missions
        .iter()
        .flat_map(|m| m.sequences.iter().copied())
        .collect();
    for id in reached {
        let row = &catalog.campaign.sequences[id];
        if row.kind != Kind::Event {
            continue;
        }
        let scene = tenchu2_scene(&disc, id, row.resource)?;
        assert!(!scene.structure.collision.cells.is_empty());
        assert!(catalog.maps.contains(&scene.map));
        events.insert(row.resource);
        scenes += 1;
    }
    assert_eq!(scenes, 146);
    assert_eq!(events.len(), 141);
    assert!(Structure::load(&disc, 24, None, false).is_err());
    eprintln!(
        "T2 source structures: {} gameplay layouts, {scenes} scenes, {placements} placed objects; variants {variants:?}",
        catalog.layouts.len()
    );
    Ok(())
}

fn variant(variant: Variant) -> usize {
    match variant {
        Variant::Base => 0,
        Variant::Second => 1,
        Variant::Event => 2,
        Variant::SecondEvent => 3,
    }
}
