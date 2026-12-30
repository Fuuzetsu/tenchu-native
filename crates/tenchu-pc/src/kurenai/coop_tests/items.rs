use super::{Control, Hero, Pad, Port, Vec3, World, layout_hero, place_hero, step};
use tenchu_assets::Result;
use tenchu_kurenai::{camera::Camera, input::TRIANGLE};

pub(super) fn item_pair(hero: Hero, codes: [i16; 2]) -> World {
    let mut w = layout_hero(0, false, 0, hero);
    for _ in 0..12 {
        step(&mut w, &Port::default());
    }
    w.mission.game.flags = 0;
    w.mission.enemy_control = 1;
    for (i, code) in codes.into_iter().enumerate() {
        let position = Vec3::new(3487.5, -1300., -1487.5 + 200. * i as f32);
        place_hero(&mut w, i, position, -std::f32::consts::FRAC_PI_2);
        let (p, camera, data) = if i == 0 {
            (&mut w.player, &mut w.camera, &w.data)
        } else {
            let p = w.partner.as_mut().unwrap();
            (&mut p.player, &mut p.camera, &p.data)
        };
        *camera = Camera::new(p, &data.camera);
        let bag = &mut p.actor.inventory;
        if bag.count(code) == 0 {
            assert!(bag.add(code, 1));
        }
        bag.selected = bag.active().iter().position(|s| s.item == code).unwrap() as i8;
    }
    w
}

pub(super) fn use_items(w: &mut World, ports: &mut [Port; 2], held: [bool; 2]) -> Result<()> {
    for (p, press) in ports.iter_mut().zip(held) {
        p.update(Pad {
            buttons: if press { TRIANGLE } else { 0 },
            ..Default::default()
        });
    }
    w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_item_pressure() -> Result<()> {
    use tenchu_kurenai::practice::{Counts, SUPPLIES};

    for (owner, code, release) in [
        (0, 0x2710, 1358),
        (1, 0x2710, 1358),
        (0, 0x2710, 1325),
        (0, 0x2748, 1358),
        (1, 0x2713, 1358),
        (0, 0x272f, 1358),
    ] {
        let mut codes = [0x2714; 2];
        codes[owner] = code;
        let mut w = item_pair(Hero::Rin, codes);
        w.mission.practice.god_mode = true;
        let mut counts = Counts::default();
        counts[SUPPLIES.iter().position(|&n| n == 4).unwrap()] = Some(25);
        let (hero, bag) = if owner == 0 {
            (
                Hero::Ayame,
                &mut w.partner.as_mut().unwrap().player.actor.inventory,
            )
        } else {
            (Hero::Rin, &mut w.player.actor.inventory)
        };
        bag.edit_supplies(hero, &counts)?;
        let mut ports = Default::default();
        let mut slot = None;
        let mut max_tasks = 0;
        let end = match code {
            0x2713 | 0x272f => 1371,
            0x2748 => 1374,
            _ => 1420,
        };
        for t in 0..=end {
            let mut held = [t % 8 == 0; 2];
            held[owner] = t < release;
            use_items(&mut w, &mut ports, held)?;
            let items = &w.mission.items;
            max_tasks = max_tasks.max(items.items.len());
            let p = [&w.player, &w.partner.as_ref().unwrap().player][owner];
            if t == 100 {
                slot = Some(p.item.held.unwrap());
            }
            if let Some(id) = slot {
                let item = items.item(id).unwrap();
                assert_eq!((item.code, item.owner), (code, Some(owner)));
                assert_eq!(item.body.flags & 8, 0);
                if t == 1357 && code == 0x272f {
                    assert!(
                        items.items.iter().any(|fan| {
                            fan.code == 0x272e && fan.owner == Some(id) && fan.visible
                        })
                    );
                }
                if t == end {
                    if code == 0x2710 {
                        assert_eq!(p.actor.action, 0x64);
                        assert!(item.rope.as_ref().unwrap().segments > 1);
                    } else {
                        assert_eq!(item.body.flags & 0x1000, 0);
                    }
                }
            }
        }
        assert!(max_tasks >= 125);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_spread_slot_reuse() -> Result<()> {
    for owner in 0..2 {
        let mut codes = [0x2710; 2];
        codes[owner] = 0x2742;
        let mut w = item_pair(Hero::Rin, codes);
        // Repeating a lesson can leave six ticks of item cleanup.
        // The third projectile's slot is then reused for a grapple.
        w.mission.items.delete_timer = 6;
        let mut ports = Default::default();
        let mut reused = None;
        for t in 0..=70 {
            let mut held = [t >= 5; 2];
            held[owner] = t == 0;
            use_items(&mut w, &mut ports, held)?;
            let items = &w.mission.items;
            if t == 2 {
                let shot = items.items.iter().rev().find(|i| i.code == 0x2742).unwrap();
                assert_eq!(shot.owner, Some(owner));
                reused = Some(shot.id);
            }
            if t >= 6 {
                let hook = items.item(reused.unwrap()).unwrap();
                assert_eq!((hook.code, hook.owner), (0x2710, Some(1 - owner)));
                assert_eq!(hook.body.flags & 0x1008, 0x1000, "owner {owner}, field {t}");
            }
            if t == 26 {
                let fired = items
                    .items
                    .iter()
                    .filter(|i| {
                        i.code == 0x2742 && i.owner == Some(owner) && i.body.flags & 0x1000 == 0
                    })
                    .count();
                assert_eq!(fired, 3);
            }
        }
    }
    Ok(())
}
