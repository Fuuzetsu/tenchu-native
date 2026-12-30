//! Reservations made by CmnJob_ItemGetCheck last through motion 0x74.
//! DropWeapon_Run and the ten-field item purge can release a slot earlier.
use super::{
    Assets, Hero, Mission, Port, Rack, Vec3, World, active_guard, items::use_items, layout_hero,
    step,
};
use crate::kurenai::checkpoint_tests::world_state;
use tenchu_assets::Result;
use tenchu_kurenai::{checkpoint::WorldSnapshot, save::Save, world::ActorEdit};

fn reserve_weapon(
    ep: u8,
    placement: usize,
    code: i16,
    takers: &[usize],
) -> Result<(World, usize, usize)> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let save = Save::default();
    let hero = Hero::for_episode(ep).unwrap();
    let mut bag = save.loadout(hero);
    bag.add_partner(&save.loadout(hero.other()));
    let mut w = bag.load_world(&assets, 0, Mission::new(i16::from(ep), 1), &save)?;
    w.story = None;
    w.mission.game.cutscene_status = 0;
    w.mission.game.cutscene_mode = 0;
    w.mission.game.hidden = false;
    bag.enable_partner(&assets, &mut w, &save)?;
    for _ in 0..16 {
        step(&mut w, &Port::default());
    }
    let pos = w.player.actor.position + Vec3::new(200., 0., -60.);
    let id = w.spawn_actor(placement, pos, 0, &mut || 7)?;
    w.edit_actor(id, ActorEdit::Defeat)?;
    for _ in 0..280 {
        step(&mut w, &Port::default());
        if w.roster.get(id - 0x100).unwrap().unit.actor.action_flags2 & 0x40000000 != 0 {
            break;
        }
    }
    let pos = w.roster.get(id - 0x100).unwrap().unit.actor.stage_position;
    let slot = w
        .mission
        .items
        .items
        .iter()
        .find(|i| i.code == code && i.owner == Some(id))
        .unwrap()
        .id;
    for &i in takers {
        let z = if i == 0 { 15. } else { -15. };
        w.edit_actor(i, ActorEdit::Move(pos + Vec3::Z * z))?;
    }
    for _ in 0..8 {
        step(&mut w, &Port::default());
        let item = w.mission.items.item(slot).unwrap();
        if item.body.flags & 0x20 != 0 {
            assert_eq!(item.owner, Some(takers[0]));
            assert_eq!(w.player.actor.action == 0x62, takers[0] == 0);
            assert_eq!(
                w.partner.as_ref().unwrap().player.actor.action == 0x62,
                takers[0] == 1
            );
            return Ok((w, id, slot));
        }
    }
    panic!("Weapon {code} remained on the ground");
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_weapon_pickup() -> Result<()> {
    for (ep, placement, code, count) in [(3, 2, 10085, 3), (3, 3, 10086, 1), (13, 2, 10087, 1)] {
        // Simultaneous contact goes to the first scheduled actor. In the
        // second case P2 alone reserves the weapon and the corpse disappears.
        for takers in [&[0, 1][..], &[1][..]] {
            let (mut w, id, slot) = reserve_weapon(ep, placement, code, takers)?;
            for field in 1..=36 {
                if takers.len() == 1 {
                    if field == 4 {
                        w.edit_actor(id, ActorEdit::Remove)?;
                    }
                    if field == 12 {
                        assert!(w.mission.items.item(slot).is_none());
                        let saved = world_state(&w)?;
                        w.restore(saved.decode::<WorldSnapshot>()?)?;
                    }
                }
                step(&mut w, &Port::default());
            }
            assert!(w.mission.score.no_items);
            assert!(w.mission.items.item(slot).is_none());
            let p = w.partner.as_mut().unwrap();
            for (i, (bag, selection)) in [
                (&mut w.player.actor.inventory, &mut w.mission.selection),
                (&mut p.player.actor.inventory, &mut p.selection),
            ]
            .into_iter()
            .enumerate()
            {
                let picked = takers[0] == i;
                assert_eq!(
                    selection.acquired.iter().any(|icon| icon.item == code),
                    picked
                );
                let mut rack = Rack::from_save([-1; 100]);
                rack.store_remaining(bag, &mut selection.acquired)?;
                assert_eq!(rack.get(code), Some(if picked { count } else { -1 }));
            }
        }
    }
    Ok(())
}

fn shuriken(w: &mut World, owner: usize) {
    let bag = if owner == 0 {
        &mut w.player.actor.inventory
    } else {
        &mut w.partner.as_mut().unwrap().player.actor.inventory
    };
    assert!(bag.add(10003, 1));
    bag.selected = bag.active().iter().position(|s| s.item == 10003).unwrap() as i8;
    bag.cursor = bag.selected;
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_weapon_pickup_recycled() -> Result<()> {
    for (ep, placement, code, owner) in [(3, 2, 10085, 0), (13, 2, 10087, 1)] {
        let (mut w, id, slot) = reserve_weapon(ep, placement, code, &[owner])?;
        w.mission.game.flags = 0;
        shuriken(&mut w, 1 - owner);
        let mut ports = Default::default();
        for field in 1..=70 {
            if field == 4 {
                w.edit_actor(id, ActorEdit::Remove)?;
            }
            let mut buttons = [false; 2];
            buttons[1 - owner] = field >= 10;
            use_items(&mut w, &mut ports, buttons)?;
            if field >= 20 {
                let replacement = w.mission.items.item(slot).unwrap();
                assert_eq!(
                    (replacement.code, replacement.owner),
                    (10003, Some(1 - owner))
                );
                assert_eq!(replacement.body.flags & 8, 0);
            }
        }
        let taker = [&w.player, &w.partner.as_ref().unwrap().player][owner];
        assert_ne!(taker.actor.action, 0x62);
        assert_eq!(taker.actor.inventory.count(10003), 0);
        assert_eq!(taker.actor.inventory.count(code), 0);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_pickup_rice_recycled() -> Result<()> {
    let mut w = layout_hero(0, false, 0, Hero::Ayame);
    for _ in 0..12 {
        step(&mut w, &Port::default());
    }
    w.mission.game.flags = 0;
    w.mission.enemy_control = 1;
    let pos = w.player.actor.position + Vec3::X * 190.;
    let slot = w.spawn_actor(active_guard(&w).0, pos, 0, &mut || 7)? - 0x100;
    assert!(w.player.actor.inventory.add(0x2719, 1));
    shuriken(&mut w, 1);
    let mut ports = Default::default();
    for t in 0..122 {
        use_items(&mut w, &mut ports, [t == 0, false])?;
    }
    let g = &mut w.roster.get_mut(slot).unwrap().unit.actor;
    g.flags &= !0x8000;
    g.behavior_state = 1;
    let rice = w
        .mission
        .items
        .items
        .iter_mut()
        .find(|i| i.code == 0x2719)
        .unwrap();
    rice.body.position = g.position;
    let id = rice.id;
    for t in 122..300 {
        if t == 132 {
            assert_eq!(w.roster.get(slot).unwrap().unit.actor.action, 0x63);
            w.mission.items.delete_timer = 10;
        }
        use_items(&mut w, &mut ports, [false, t >= 146])?;
        if t == 150 || t == 180 || t == 290 {
            // enemyEat still runs the poison callback but neither DangoShake
            // at frame 50 nor CmnJob_ItemKill at 160 can take P2's new shot.
            let shot = w.mission.items.item(id).unwrap();
            assert_eq!((shot.code, shot.owner), (10003, Some(1)));
        }
    }
    assert!(w.roster.get(slot).unwrap().state.ignore_rice);
    Ok(())
}
