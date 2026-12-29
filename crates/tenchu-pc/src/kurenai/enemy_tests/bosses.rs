use super::*;

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_boss_attacks() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Rin).unwrap();
    type Case = (u8, i32, i32, &'static [(i32, i32)]);
    let cases: &[Case] = &[
        (4, 0x40, 0, &[(1, 85), (60, 0)]),
        (5, 0x36, 0, &[(1, 90), (12, 91), (103, 92), (142, 0)]),
        (5, 0x39, 0, &[(1, 93), (102, 0)]),
        (6, 0x1e, 0, &[(1, 160), (88, 0)]),
        (6, 0x36, 0, &[(1, 90), (18, 91), (77, 92), (100, 0)]),
        (6, 0x37, 0, &[(1, 89), (144, 0)]),
        (6, 0x38, 0, &[(1, 105), (89, 0)]),
        (6, 0x39, 0, &[(1, 93), (144, 0)]),
        (7, 0x34, 0, &[(1, 94), (80, 0)]),
        (8, 0x35, 0, &[(1, 93), (80, 0)]),
        (8, 0x36, 0, &[(1, 89), (69, 0)]),
        (9, 0x33, 0, &[(1, 84), (184, 85), (265, 86), (389, 0)]),
        (9, 0x33, 185, &[(1, 84), (184, 85), (186, 87), (274, 0)]),
        (9, 0x35, 0, &[(1, 88), (104, 89), (135, 90), (236, 0)]),
        (10, 0x35, 0, &[(1, 93), (105, 0)]),
        (10, 0x35, 10, &[(1, 93), (45, 89), (243, 0)]),
        (10, 0x36, 0, &[(1, 90), (14, 91), (103, 92), (220, 0)]),
        (12, 0x35, 0, &[(1, 93), (98, 86), (169, 0)]),
        (12, 0x36, 0, &[(1, 87), (402, 0)]),
        (12, 0x37, 0, &[(1, 92), (159, 0)]),
        (12, 0x38, 0, &[(1, 85), (190, 0)]),
    ];
    for &(id, action, contact, expected) in cases {
        let (mut p, mut m, mut roster) =
            attacking_guard(&assets, &stage, &mut data, id, action, 250.);
        let mut trace = vec![];
        m.enemy_control = 1;
        for tick in 1..=480 {
            let a = &mut roster.get_mut(1).unwrap().unit;
            if tick == contact {
                p.actor.action_flags = 0x400;
                p.actor.update_contact(&mut m.combat, true);
                a.actor.strike.hit_object = Some(p.actor.id);
                a.actor.update_contact(&mut m.combat, false);
            }
            roster
                .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                .unwrap();
            let c = &roster.get(1).unwrap().unit.actor;
            if trace.last().is_none_or(|&(_, motion)| motion != c.motion) {
                trace.push((tick, c.motion));
            }
            if c.action != action {
                break;
            }
        }
        let c = &roster.get(1).unwrap().unit.actor;
        assert_eq!(c.action, 1);
        assert_eq!(trace, expected, "boss {id} action {action:#x}");
    }
}
