use super::{Control, Hero, Pad, Port, Vec3, World, layout_hero, place_hero, step};
use tenchu_assets::Result;
use tenchu_kurenai::{camera::Camera, input::TRIANGLE};

fn item_pair(hero: Hero, codes: [i16; 2]) -> World {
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

fn use_items(w: &mut World, ports: &mut [Port; 2], held: [bool; 2]) -> Result<()> {
    for (p, press) in ports.iter_mut().zip(held) {
        p.update(Pad {
            buttons: if press { TRIANGLE } else { 0 },
            ..Default::default()
        });
    }
    w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)
}

// Rin's plate appears while Ayame is still aiming at the roof.
pub(crate) fn disguise_and_hook(owner: usize) -> Result<World> {
    let mut codes = [0x2710; 2];
    codes[owner] = 0x2730;
    let mut w = item_pair([Hero::Rin, Hero::Ayame][owner], codes);
    let mut ports = Default::default();
    for t in 0..=103 {
        let mut held = [true; 2];
        held[owner] = t == 0;
        use_items(&mut w, &mut ports, held)?;
    }
    let heroes = [&w.player, &w.partner.as_ref().unwrap().player];
    assert_eq!(heroes[1 - owner].reticle, Some(true));
    Ok(w)
}

fn alpha(m: &tenchu_kurenai::mission::Mission, viewer: usize) -> Vec<u8> {
    m.clash_plates_for(viewer).map(|q| q.color[0][3]).collect()
}

#[test]
fn legacy_flash_records() {
    use tenchu_kurenai::mission::Mission;
    // First field of item 10032 under the original shared T-FADE layout.
    let mut m = Mission::new(0, 1);
    m.game.clash_flash = postcard::from_bytes(&[1, 6, 20, 255, 25]).unwrap();
    m.hit_events.push(postcard::from_bytes(&[0, 255]).unwrap());
    for i in [0, 1] {
        assert_eq!(alpha(&m, i), [255]);
    }
    for expected in [255, 255, 230] {
        m.hit_events.clear();
        m.tick_clash_flash(false, false);
        for i in [0, 1] {
            assert_eq!(alpha(&m, i), [expected]);
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_dual_magic() -> Result<()> {
    use crate::kurenai::checkpoint_tests::{compare, world_state};
    use tenchu_kurenai::checkpoint::WorldSnapshot;
    for (lead, rin) in [(Hero::Rin, 0), (Hero::Ayame, 1)] {
        let mut w = item_pair(lead, [0x2730, 0x2731]);
        let mut ports = Default::default();
        for t in 0..=113 {
            use_items(&mut w, &mut ports, [t == 0; 2])?;
            if t == 103 {
                assert_eq!(alpha(&w.mission, rin), [255, 255]);
                assert!(alpha(&w.mission, 1 - rin).is_empty());
            }
        }
        // Ayame finishes the motion ten ticks later. Both tasks coexist.
        assert_eq!(alpha(&w.mission, rin), [55]);
        assert_eq!(alpha(&w.mission, 1 - rin), [255, 255]);
        let resume = world_state(&w)?;
        let replay = |w: &mut World| {
            for t in 114..=116 {
                step(w, &Port::default());
                let expected = match t {
                    114 => vec![30],
                    115 => vec![5],
                    _ => vec![],
                };
                assert_eq!(alpha(&w.mission, rin), expected);
                assert_eq!(
                    alpha(&w.mission, 1 - rin),
                    [if t < 116 { 255 } else { 230 }]
                );
            }
        };
        replay(&mut w);
        let end = world_state(&w)?;
        w.restore(resume.decode::<WorldSnapshot>()?)?;
        replay(&mut w);
        compare(&w, &end, 0, 116)?;
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_fire_scroll_hits_partner() -> Result<()> {
    for owner in [0, 1] {
        let mut codes = [0x2710; 2];
        codes[owner] = 0x2738;
        let mut w = item_pair(Hero::Rin, codes);
        let mut ports = Default::default();
        for t in 0..=if owner == 0 { 79 } else { 64 } {
            let mut held = [t < 60; 2];
            held[owner] = t == 0;
            use_items(&mut w, &mut ports, held)?;
            assert!(alpha(&w.mission, 0).is_empty() && alpha(&w.mission, 1).is_empty());
        }
        let players = [&w.player.actor, &w.partner.as_ref().unwrap().player.actor];
        assert_eq!(players[owner].life, 100.);
        assert!(players[1 - owner].life < 90.);
        assert_eq!(players[1 - owner].action, 0x2c);
    }
    Ok(())
}
