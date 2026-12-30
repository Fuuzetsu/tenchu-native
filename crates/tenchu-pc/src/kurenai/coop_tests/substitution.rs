//! CmnJob_ItemUseUtusemi keeps its actor callback and item pointer until
//! the end of the return search. A second player can outlive both.
use super::{Control, Hero, Pad, Port, World, layout_hero, rounds::arena_with_hero, step};
use tenchu_assets::Result;
use tenchu_kurenai::{
    character::Character,
    input::{SQUARE, START},
    practice::{Counts, SUPPLIES},
    results::{RoundChoice, RoundStatus},
};

fn actor(w: &mut World, slot: usize) -> &mut Character {
    if slot == 0 {
        &mut w.player.actor
    } else {
        &mut w.partner.as_mut().unwrap().player.actor
    }
}

fn substitute(lead: Hero, owner: usize) -> World {
    let mut w = layout_hero(0, false, 0, lead);
    for _ in 0..12 {
        step(&mut w, &Port::default());
    }
    // Make the dummy the oldest candidate for GetItemTask.
    w.mission.items = Default::default();
    let c = actor(&mut w, owner);
    assert!(c.inventory.add(10036, 1));
    c.life = 0.;
    c.change_action(0x20);
    for _ in 0..198 {
        step(&mut w, &Port::default());
    }
    assert_eq!(actor(&mut w, owner).action, 0x65);
    w
}

fn pressure(w: &mut World, other: usize, n: usize) -> Result<()> {
    while w.mission.items.items.len() < n {
        w.mission.items.snorkel(other)?;
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_substitution_pool() -> Result<()> {
    for lead in [Hero::Rin, Hero::Ayame] {
        for owner in [0, 1] {
            let mut w = substitute(lead, owner);
            for _ in 198..201 {
                step(&mut w, &Port::default());
            }
            let d = &w.mission.items.items[0];
            assert_eq!(
                (d.owner, d.code, d.body.radius),
                (Some(owner), 0x2735, 200.)
            );
            let id = d.id;
            pressure(&mut w, 1 - owner, 125)?;
            for t in 201..408 {
                let c = actor(&mut w, owner);
                assert_eq!(c.life, 0.);
                assert_eq!(c.action_flags & 0x100 != 0, t >= 217);
                step(&mut w, &Port::default());
            }
            let c = actor(&mut w, owner);
            assert_eq!((c.life, c.action, c.step), (100., 0x65, 7));
            assert_ne!(w.mission.items.item(id).unwrap().body.flags & 0x4000, 0);
            pressure(&mut w, 1 - owner, 125)?;
            assert_ne!(w.mission.items.item(id).unwrap().body.flags & 8, 0);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_substitution_cleanup() -> Result<()> {
    // Before and after the disappearance event, plus a fully occupied pool.
    for (owner, release) in [(0, 201), (1, 217), (0, 198)] {
        let mut w = substitute(Hero::Ayame, owner);
        for _ in 198..release {
            step(&mut w, &Port::default());
        }
        let recycled = if release == 198 {
            pressure(&mut w, 1 - owner, 128)?;
            None
        } else {
            let id = w.mission.items.items[0].id;
            w.mission.items.delete_timer = 10;
            for _ in 0..10 {
                step(&mut w, &Port::default());
            }
            assert!(w.mission.items.item(id).is_none());
            assert_eq!(w.mission.items.dummy(1 - owner)?, id);
            Some(id)
        };
        for _ in 0..210 {
            step(&mut w, &Port::default());
        }
        let c = actor(&mut w, owner);
        assert_eq!((c.life, c.inventory.count(10036)), (100., 0));
        if let Some(id) = recycled {
            let dummy = w.mission.items.item(id).unwrap();
            assert_eq!(dummy.owner, Some(1 - owner));
            assert_eq!(dummy.body.flags & 0x4000, 0);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_substitution_retry() -> Result<()> {
    for lead in [Hero::Rin, Hero::Ayame] {
        for owner in [0, 1] {
            let mut w = arena_with_hero(34, lead);
            let c = actor(&mut w, owner);
            let mut counts = Counts::default();
            counts[SUPPLIES.binary_search(&36).unwrap()] = Some(1);
            c.inventory
                .edit_supplies([Hero::Rin, Hero::Ayame][lead as usize ^ owner], &counts)?;
            c.life = 0.;
            c.change_action(0x20);
            let mut ports = [Port::default(), Port::default()];
            for t in 0..787 {
                if t == 342 {
                    assert_eq!(
                        w.round.as_ref().unwrap().loss_choice(&w.mission),
                        Some(RoundChoice::Retry)
                    );
                    let c = actor(&mut w, owner);
                    assert_eq!((c.life, c.action, c.step), (0., 0x65, 2));
                    w.restart_round(false)?;
                }
                if t == 781 {
                    assert_eq!(w.round.as_ref().unwrap().status, RoundStatus::Waiting);
                }
                if t == 782 {
                    assert_eq!(w.round.as_ref().unwrap().status, RoundStatus::Fighting);
                }
                // P1 accepts the loss prompt. The revived hero attacks in
                // the new round after the task switches back to player_main.
                for (i, port) in ports.iter_mut().enumerate() {
                    port.update(Pad {
                        buttons: match t {
                            220 if i == 0 => START,
                            782 if i == owner => SQUARE,
                            _ => 0,
                        },
                        ..Default::default()
                    });
                }
                w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)?;
            }
            let c = actor(&mut w, owner);
            assert_eq!((c.life, c.action), (100., 0x33));
            assert!(w.mission.items.items.iter().all(|i| i.code != 0x2735));
        }
    }
    Ok(())
}
