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

fn lethal_slash(owner: usize, coop: bool) -> Result<(World, usize, usize)> {
    use super::{Vec3, active_guard, party, place_hero, traps::advance};
    let mut w = party(0, false, 0, Hero::Rin, coop);
    for _ in 0..14 {
        advance(&mut w, 0, &Port::default())?;
    }
    w.mission.game.flags = 0;
    w.mission.enemy_control = 1;
    let template = active_guard(&w).0;
    let at = w.player.actor.position;
    let id = w.spawn_actor(template, at - Vec3::Z * 120., 180, &mut || 7)?;
    place_hero(&mut w, owner, at, 0.);
    if coop {
        place_hero(
            &mut w,
            1 - owner,
            at + Vec3::X * 220.,
            std::f32::consts::FRAC_PI_2,
        );
    }
    let c = &mut w.roster.get_mut(id - 0x100).unwrap().unit.actor;
    c.flags = (c.flags | 0x80008000) & !0x30000;
    c.target = Some(owner);
    c.target_distance = 120.;
    c.behavior_state = 17;
    c.behavior_step = 1;
    c.think(0);
    c.guard.enabled = false;
    c.life = 1.;
    c.change_action(0x33);
    if !coop {
        // Let the next poison pulse finish this guard after the slash.
        c.poison_owner = Some(owner);
        c.poison_flags = 1;
        c.poison_duration = 600;
        c.poison_interval = 20;
    }
    c.update_contact(&mut w.mission.combat, false);
    let v = actor(&mut w, owner);
    v.life = 1.;
    v.guard.enabled = false;
    assert!(v.inventory.add(10036, 1));
    Ok((w, id, template))
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_substitution_after_killer_dies() -> Result<()> {
    use super::{Vec3, place_hero, traps::advance};
    use tenchu_kurenai::{
        input::{CIRCLE, R1},
        world::ActorEdit,
    };

    for (coop, owner, replace) in [
        (false, 0, false),
        (true, 0, false),
        (true, 1, false),
        (true, 0, true),
        (true, 1, true),
    ] {
        let (mut w, id, template) = lethal_slash(owner, coop)?;
        let slot = id - 0x100;
        let start = w.player.actor.position;
        let mut pad = Port::default();
        let mut carry = false;
        let mut origin = Vec3::ZERO;
        for t in 0..=490 {
            if coop && t == 3 {
                let point = w.roster.get(slot).unwrap().unit.actor.position;
                place_hero(
                    &mut w,
                    1 - owner,
                    point + Vec3::X * 100.,
                    std::f32::consts::FRAC_PI_2,
                );
            }
            if replace {
                if t == 230 {
                    w.edit_actor(id, ActorEdit::Remove)?;
                }
                if t == 234 {
                    assert_eq!(
                        w.spawn_actor(template, start + Vec3::X * 600., 30, &mut || 7)?,
                        id
                    );
                }
            } else if coop && !carry {
                let body = &w.roster.get(slot).unwrap().unit.actor;
                if body.action_flags2 & 0x40000000 != 0 {
                    let pos = body.position;
                    place_hero(&mut w, 1 - owner, pos + Vec3::Z * 16., 0.);
                    actor(&mut w, 1 - owner).change_action(8);
                    carry = true;
                }
            }
            pad.update(Pad {
                buttons: if coop && t == 3 {
                    SQUARE
                } else if carry && t < 360 {
                    R1 | CIRCLE
                } else {
                    0
                },
                left: if carry && t < 315 {
                    [127, 255]
                } else {
                    [127; 2]
                },
                ..Default::default()
            });
            advance(&mut w, if coop { 1 - owner } else { 0 }, &pad)?;
            match t {
                13 => {
                    let v = actor(&mut w, owner);
                    assert_eq!(
                        (v.action, v.life, v.damage.last_source),
                        (0x20, 0., Some(id))
                    );
                }
                256 => {
                    origin = w.roster.get(slot).unwrap().unit.actor.position;
                    assert_eq!(w.mission.combat.object(Some(id)).is_some(), replace);
                    assert_eq!(
                        actor(&mut w, owner).damage.last_source,
                        (!replace).then_some(id)
                    );
                }
                285 if coop && !replace => {
                    assert!(carry);
                    assert_eq!(w.roster.get(slot).unwrap().unit.actor.action, 0x41);
                }
                457 => {
                    let v = actor(&mut w, owner);
                    assert_eq!((v.action, v.step), (0x65, if replace { 4 } else { 3 }));
                }
                465 if !replace => {
                    let v = actor(&mut w, owner);
                    assert_eq!((v.action, v.step, v.life), (0x65, 7, 100.));
                    // Rin returns relative to the pose captured before the
                    // partner moved the body, including its original facing.
                    if owner == 0 {
                        assert!((v.position.x - origin.x + 200.).abs() < 1.);
                        if carry {
                            assert!(
                                w.roster
                                    .get(slot)
                                    .unwrap()
                                    .unit
                                    .actor
                                    .position
                                    .distance(origin)
                                    > 40.
                            );
                        }
                    }
                }
                _ => (),
            }
        }
        let v = actor(&mut w, owner);
        assert_eq!((v.action, v.life, v.inventory.count(10036)), (1, 100., 0));
    }
    Ok(())
}
