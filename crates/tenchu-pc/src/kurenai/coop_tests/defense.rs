use super::{Control, Hero, Pad, Port, SQUARE, arena_players, face_opponent};
use tenchu_assets::Result;
use tenchu_kurenai::input::R2;

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_boss_guard_boundaries() -> Result<()> {
    // Ayame's first attack reaches the boss on two consecutive fields.
    // BS00 counters without recording the attack ID. If the second field
    // lands outside the window, it still damages him during her recoil.
    // BS04's frontal guard records the ID before his counter window opens.
    for (hero, lead) in [(0, Hero::Ayame), (1, Hero::Rin)] {
        for (episode, start, counter, wound) in [
            (31, 3, false, Some(14)),
            (31, 4, true, Some(15)),
            (31, 5, true, None),
            (28, -38, false, None),
            (28, -39, true, None),
        ] {
            let mut w = arena_players(episode, lead, hero == 1);
            let (action, distance) = if episode == 31 {
                (0x33, 115.)
            } else {
                (0x37, 55.)
            };
            face_opponent(&mut w, hero, 0, distance);
            let hp = w.roster.get(0).unwrap().unit.actor.life;
            let mut pads = [Port::default(), Port::default()];
            let mut strike = None;
            for t in start.min(0)..=15 {
                if t == start {
                    let c = &mut w.roster.get_mut(0).unwrap().unit.actor;
                    c.flags |= 0x80008000;
                    c.target = Some(hero);
                    c.behavior_state = 17;
                    c.change_action(action);
                    c.update_contact(&mut w.mission.combat, false);
                }
                pads[hero].update(Pad {
                    buttons: R2 | if t == 0 { SQUARE } else { 0 },
                    ..Default::default()
                });
                if hero == 0 {
                    w.tick(&pads[0], Control::default(), &mut || 7)?;
                } else {
                    w.tick_coop([&pads[0], &pads[1]], [Control::default(); 2], &mut || 7)?;
                }
                if t < 14 {
                    continue;
                }
                let a = &w.partner.as_ref().map_or(&w.player, |p| &p.player).actor;
                let b = &w.roster.get(0).unwrap().unit.actor;
                assert_eq!(a.strike.hit_object, Some(b.id));
                assert_eq!(a.strike.id, *strike.get_or_insert(a.strike.id));
                assert_eq!(a.action, if counter { 0x1f } else { 0x33 });
                if let Some(tick) = wound.filter(|&tick| t >= tick) {
                    assert!(b.life < hp);
                    assert_eq!((b.action, b.damage.owner), (0x24, Some(a.id)));
                    assert_eq!(b.damage.invulnerable, 4 - (t - tick));
                } else {
                    assert_eq!((b.action, b.life), (action, hp));
                }
                if let Some(partner) = &w.partner {
                    assert_eq!(partner.player.actor.id, hero);
                    assert!(w.player.actor.damage.owner.is_none());
                }
            }
        }
    }
    Ok(())
}
