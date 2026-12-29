use super::{Assets, Control, Hero, Hit, HitEvent, Mission, Port, Vec3};
use tenchu_assets::Result;
use tenchu_kurenai::{items::Rack, mission::GameMode, world::World};

fn objects(w: &mut World) {
    w.objects.tick(
        &mut w.stage,
        &mut w.streaming,
        &mut w.player,
        &w.roster,
        &mut w.mission,
        &mut || 0,
    );
}

fn items(w: &mut World) {
    w.mission
        .tick_items(&w.stage, &w.data, &mut w.player, &mut || 0);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_arrows_breakable_contact() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    for (code, launch) in [(0x274d, 27), (0x2765, 65)] {
        let mut m = Mission::new(0, 1);
        m.mode = GameMode::Direct;
        let mut w = World::load(&assets, Hero::Rin, 0, m, 0, &Rack::from_save([-1; 100]))?;
        w.mission.register_player(&mut w.player.actor);
        w.player.actor.change_action(0x61);
        w.player.item.code = code;
        for _ in 0..=launch + 1 {
            w.player.tick(
                &w.data,
                &w.stage,
                &Port::default(),
                Control::default(),
                &mut w.mission,
                &mut || 0,
            )?;
            items(&mut w);
        }

        // Place the first registered sphere on the breakable at this map origin.
        let position = Vec3::new(5765., -1800., -11110.);
        w.player.actor.position = position;
        w.player.actor.stage_position = position;
        w.player.model.set_position(position);
        objects(&mut w);
        let object = w
            .mission
            .combat
            .breakables
            .iter()
            .find(|o| o.position == position)
            .unwrap()
            .id;
        let arrow = w
            .mission
            .combat
            .targets
            .iter_mut()
            .find(|o| o.category == code)
            .unwrap();
        let id = arrow.id;
        let point = position - Vec3::Y * 50.;
        arrow.position = point;
        let Hit::Sphere { center, .. } = &mut arrow.strike.hits[0] else {
            panic!("No arrow hit sphere")
        };
        *center = point;
        w.mission.items.item_mut(id).unwrap().body.position = point;
        w.mission.combat.contacts(0);
        objects(&mut w);
        let combat = &w.mission.combat;
        assert!(combat.object(Some(object)).is_none());
        assert_eq!(
            combat.object(Some(id)).unwrap().strike.hit_object,
            Some(object)
        );

        // Priority 7000 has removed the collider before the 10000 arrow callback.
        items(&mut w);
        assert_eq!(w.mission.items.item(id).unwrap().body.position, point);
        if code == 0x274d {
            items(&mut w);
            assert!(
                w.mission
                    .hit_events
                    .iter()
                    .any(|e| matches!(e, HitEvent::Blast {position, ..} if *position == point))
            );
        } else {
            assert!(w.mission.combat.object(Some(id)).is_none());
        }
    }
    Ok(())
}
