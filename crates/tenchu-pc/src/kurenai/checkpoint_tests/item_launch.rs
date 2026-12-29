use super::{
    Assets, Hero, Mission, Port, Rack, Result, World, WorldSnapshot, compare, world_state,
};
use glam::Vec3;
use tenchu_kurenai::player::{Control, Player, View};

fn crawl_release(player: &mut Player, code: i16) {
    player.actor.change_action(0x61);
    player.actor.action_flags |= 0x40000;
    player.actor.step = 3;
    player.camera_action = 0x22;
    player.item.code = code;
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_checkpoint_crawl_aim() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    for (hero, code) in [(Hero::Rin, 0x2713), (Hero::Ayame, 0x2716)] {
        let mut w = World::load(
            &assets,
            hero,
            0,
            Mission::new(0, 1),
            0,
            &Rack::from_save([-1; 100]),
        )?;
        w.story = None;
        w.mission.game.cutscene_status = 0;
        w.mission.game.cutscene_mode = 0;
        w.mission.game.hidden = false;
        for _ in 0..12 {
            w.tick(&Port::default(), Control::default(), &mut || 0)?;
        }
        crawl_release(&mut w.player, code);
        let eye = w.player.actor.position - Vec3::Y * 120.;
        let aim = |w: &mut World, target| {
            let view = View {
                eye,
                target,
                ..Default::default()
            };
            w.player.tick(
                &w.data,
                &w.stage,
                &Port::default(),
                Control {
                    view,
                    ..Default::default()
                },
                &mut w.mission,
                &mut || 0,
            )
        };
        let items = |w: &mut World| {
            w.mission
                .tick_items(&w.stage, &w.data, &mut w.player, &mut || 0)
        };
        for _ in 0..12 {
            aim(&mut w, eye - Vec3::Z * 20.)?;
            items(&mut w);
        }
        let id = w.player.item.held.unwrap();
        let pending = w.mission.items.item(id).unwrap();
        assert_eq!(pending.mode, 3);
        assert_eq!(pending.body.position, eye);
        assert!(pending.aim_point.is_none());

        // The player has turned the sight before the first movement callback.
        aim(&mut w, eye - Vec3::X * 20.)?;
        let state = world_state(&w)?;
        items(&mut w);
        let shot = w.mission.items.item(id).unwrap();
        let target = shot.aim_point.unwrap();
        assert!(target.x < eye.x - 20.);
        assert!(shot.body.velocity.x < -23.);
        let end = world_state(&w)?;

        // Resume between the actor and item callbacks, before another camera sample.
        w.restore(state.decode::<WorldSnapshot>()?)?;
        items(&mut w);
        compare(&w, &end, 0, 13)?;
        w.restore(state.decode::<WorldSnapshot>()?)?;
        w.player.camera_action = 0;
        items(&mut w);
        assert!(w.mission.items.item(id).unwrap().aim_point.is_none());
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_checkpoint_partner_aim() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut w = World::load(
        &assets,
        Hero::Rin,
        0,
        Mission::new(0, 1),
        0,
        &Rack::from_save([-1; 100]),
    )?;
    w.enable_coop(&assets, 0)?;
    w.story = None;
    w.mission.game.cutscene_status = 0;
    w.mission.game.cutscene_mode = 0;
    w.mission.game.hidden = false;
    let tick = |w: &mut World| {
        w.tick_coop(
            [&Port::default(), &Port::default()],
            [Control::default(); 2],
            &mut || 0,
        )
    };
    for _ in 0..12 {
        tick(&mut w)?;
    }
    crawl_release(&mut w.player, 0x2713);
    crawl_release(&mut w.partner.as_mut().unwrap().player, 0x2716);
    for _ in 0..12 {
        tick(&mut w)?;
    }
    let p = w.partner.as_ref().unwrap();
    let ids = [w.player.item.held.unwrap(), p.player.item.held.unwrap()];
    let views = [w.camera.view(), p.camera.view()];
    assert_ne!(views[0].eye, views[1].eye);
    let state = world_state(&w)?;
    tick(&mut w)?;
    for (id, view) in ids.into_iter().zip(views) {
        let target = w.mission.items.item(id).unwrap().aim_point.unwrap();
        let sight = (view.target - view.eye).normalize();
        assert!((target - view.eye).normalize().dot(sight) > 0.999);
    }
    let end = world_state(&w)?;
    w.restore(state.decode::<WorldSnapshot>()?)?;
    tick(&mut w)?;
    compare(&w, &end, 0, 25)?;
    Ok(())
}
