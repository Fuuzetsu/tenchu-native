//! Inventory carried past gameDirectGame into item rewards and the JP card.
use super::*;
use tenchu_kurenai::{
    input::{Pad, TRIANGLE},
    world::ActorEdit,
};

fn draw_sword(c: &mut Campaign, owner: usize) -> Result<()> {
    let w = c.world_mut().unwrap();
    let bag = if owner == 0 {
        &mut w.player.actor.inventory
    } else {
        &mut w.partner.as_mut().unwrap().player.actor.inventory
    };
    bag.selected = bag.active().iter().position(|s| s.item == 10081).unwrap() as i8;
    bag.cursor = bag.selected;
    let mut ports = [Port::default(), Port::default()];
    for tick in 0..90 {
        ports[owner].update(Pad {
            buttons: if tick == 0 { TRIANGLE } else { 0 },
            ..Default::default()
        });
        c.tick(&mut ports, &mut || 7)?;
    }
    let w = c.world().unwrap();
    let other = &w.partner.as_ref().unwrap().player.actor;
    let actor = [&w.player.actor, other][owner];
    let inventory = &actor.inventory;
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
        let w = c.world().unwrap();
        let other = &w.partner.as_ref().unwrap().player.actor;
        let actor = [&w.player.actor, other][owner];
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
