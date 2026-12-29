use super::*;

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_held_ammunition_retirement() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    for (selector, action, created, code, visible) in [
        (37, 0x34, 0, 0x2770, false),
        (36, 0x61, 0, 0x276b, true),
        (7, 0x38, 0, 0x276d, false),
        (4, 0x35, 62, 0x2771, false),
    ] {
        for retire in [false, true] {
            let (mut p, mut m, mut roster) =
                attacking_guard(&assets, &stage, &mut data, selector, action, 500.);
            if action == 0x61 {
                roster.get_mut(1).unwrap().unit.item.code = code;
            }
            p.tick(
                &data,
                &stage,
                &Default::default(),
                Default::default(),
                &mut m,
                &mut || 0,
            )
            .unwrap();
            for _ in 0..=created {
                roster
                    .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                    .unwrap();
                m.tick_items_with_roster(&stage, &data, &mut p, Some(&mut roster), &mut || 0)
                    .unwrap();
            }
            let id = roster.get(1).unwrap().unit.item.held.unwrap();
            assert_eq!(m.items.item(id).unwrap().code, code);
            // BS02 has already released its first shot and reloaded the second.
            let airborne = m
                .items
                .items
                .iter()
                .find(|i| i.id != id && i.code == code)
                .map(|i| (i.id, i.body.position.z, i.body.velocity.z));
            assert_eq!(airborne.is_some(), selector == 4);
            if retire {
                assert!(roster.kill_enemy(1));
            } else {
                roster.get_mut(1).unwrap().state.sleep = true;
            }
            for field in 1..=4 {
                if roster.get(1).is_some() {
                    roster
                        .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                        .unwrap();
                }
                m.tick_items_with_roster(&stage, &data, &mut p, Some(&mut roster), &mut || 0)
                    .unwrap();
                if let Some((shot, start, speed)) = airborne {
                    let bullet = m.items.item(shot).unwrap();
                    assert_eq!(bullet.owner, Some(0x101));
                    assert!(speed < -20.);
                    assert!((bullet.body.position.z - start - speed * field as f32).abs() < 0.003);
                }
                assert_eq!(roster.get(1).is_none(), retire && field >= 3);
                let held = m.items.item(id);
                if retire && field == 4 {
                    assert!(held.is_none());
                    continue;
                }
                // NinguShake sets up the hand, requests deletion on the next field,
                // then NinguKill removes collision before returning the pool slot.
                let held = held.unwrap();
                assert_eq!(
                    held.visible,
                    visible && (!retire || field < 3),
                    "code={code:#x} field={field} retire={retire}"
                );
                let flags = held.body.flags;
                assert_ne!(flags & 0x1000, 0);
                assert_eq!(flags & 0x8000 == 0, visible);
                assert_eq!(flags & 8 != 0, retire && field >= 2);
                assert_eq!(flags & 0x200000 != 0, retire && field == 3);
            }
        }
    }
}
