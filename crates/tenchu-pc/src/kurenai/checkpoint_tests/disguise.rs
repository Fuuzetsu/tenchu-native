use super::{
    Assets, GameMode, Hero, Mission, Port, Rack, Result, World, WorldSnapshot, world_state,
};
use tenchu_kurenai::{
    input::{Pad, TRIANGLE},
    player::Control,
};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_checkpoint_partner_disguise() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    for (lead, costume, original) in [(Hero::Rin, 4, 9), (Hero::Ayame, 1, 1)] {
        let load = |choice| -> Result<World> {
            let mut world = World::load(
                &assets,
                lead,
                0,
                Mission::new(0, 1),
                0,
                &Rack::from_save([-1; 100]),
            )?;
            world.enable_coop(&assets, choice)?;
            world.story = None;
            world.mission.game.cutscene_status = 0;
            world.mission.game.cutscene_mode = 0;
            world.mission.game.hidden = false;
            Ok(world)
        };
        let mut port = Port::default();
        let mut step = |world: &mut World, buttons| {
            port.update(Pad {
                buttons,
                ..Default::default()
            });
            world.tick_coop(
                [&Port::default(), &port],
                [Control::default(); 2],
                &mut || 7,
            )
        };
        let mut world = load(costume)?;
        for _ in 0..13 {
            step(&mut world, 0)?;
        }
        world
            .partner
            .as_mut()
            .unwrap()
            .player
            .actor
            .inventory
            .add(0x2730, 1);
        let before = world_state(&world)?;
        step(&mut world, TRIANGLE)?;
        for _ in 0..130 {
            step(&mut world, 0)?;
        }
        let actor = world.partner.as_ref().unwrap();
        assert_ne!(actor.player.actor.status & 0x20, 0);
        let disguised = actor.archive();
        assert_ne!(disguised, original);
        let during = world_state(&world)?;
        let mut fresh = load(costume)?;
        fresh.restore(during.decode()?)?;
        let bytes = during.bytes()?;
        assert!(world_state(&fresh)?.bytes()? == bytes);
        world.restore(before.decode()?)?;
        assert_eq!(world.partner.as_ref().unwrap().archive(), original);
        world.restore(during.decode()?)?;
        assert_eq!(world.partner.as_ref().unwrap().archive(), disguised);
        world.partner.as_mut().unwrap().player.actor.disguise_time = 1;
        for _ in 0..3 {
            step(&mut world, 0)?;
        }
        assert_eq!(world.partner.as_ref().unwrap().archive(), original);

        // Earlier captures put P2's temporary model in the final key field.
        type Key = (u8, GameMode, i16, u8, Hero, [u8; 2], u16, Option<u16>);
        let (mut key, tasks) = postcard::take_from_bytes::<Key>(&bytes).unwrap();
        assert_eq!(key.7, Some(original));
        key.7 = Some(disguised);
        let mut old = postcard::to_allocvec(&key).unwrap();
        old.extend_from_slice(tasks);
        let point = postcard::from_bytes::<WorldSnapshot>(&old).unwrap();
        assert!(point.compatible(&world));
        assert!(!point.compatible(&load(0)?));
        world.restore(point)?;
        assert!(world_state(&world)?.bytes()? == bytes);
    }
    Ok(())
}
