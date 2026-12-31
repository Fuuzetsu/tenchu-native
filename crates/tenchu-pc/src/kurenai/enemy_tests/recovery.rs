use super::*;
use tenchu_kurenai::mission::HitEvent;

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_enemy_recovery_amount() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let stage = assets.stage(0)?;
    for hero in [Hero::Rin, Hero::Ayame] {
        let mut data = Resources::load(&assets, hero)?;
        for (selector, maximum, code, expected) in [
            (2, 150., 0x2711, 150.),
            (5, 120., 0x2711, 120.),
            (15, 105., 0x2711, 36.),
            (15, 35., 0x2711, 35.),
            (2, 150., 0x274f, 31.),
            (2, 150., 0x2750, 51.),
        ] {
            let (mut p, mut m, mut roster) =
                attacking_guard(&assets, &stage, &mut data, selector, 0x61, 500.);
            let e = &mut roster.get_mut(1).unwrap().unit;
            e.actor.think(6);
            e.actor.life = 1.;
            e.actor.maximum_life = maximum;
            e.item.code = code;
            let mut recovered = false;
            for _ in 0..220 {
                m.hit_events.clear();
                roster.tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)?;
                m.tick_items_with_roster(&stage, &data, &mut p, Some(&mut roster), &mut || 0)?;
                let e = &roster.get(1).unwrap().unit;
                if e.actor.life != 1. {
                    assert_eq!(
                        e.actor.life, expected,
                        "{hero:?} selector={selector} code={code:#x}"
                    );
                    assert_eq!(e.actor.previous_life, 1.);
                    assert!(m.hit_events.iter().any(|event| matches!(event,
                        HitEvent::LifeGauge { actor, life, previous: Some(1.), .. }
                            if *actor == e.actor.id && *life == expected
                    )));
                    assert_eq!(p.actor.life, 100.);
                    recovered = true;
                    break;
                }
                m.total_count += 1;
            }
            assert!(recovered, "{hero:?} selector={selector} code={code:#x}");
        }
    }
    Ok(())
}
