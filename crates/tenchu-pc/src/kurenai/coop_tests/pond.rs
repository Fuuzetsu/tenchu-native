use super::{
    Control, Hero, Pad, Port, Vec3, World, party, place_hero,
    traps::{actor, advance},
};
use crate::kurenai::checkpoint_tests::world_state;
use std::f32::consts::FRAC_PI_2;
use tenchu_assets::Result;
use tenchu_kurenai::{
    input::{R1, TRIANGLE},
    mission::HitEvent,
    world::ActorEdit,
};

const BANK: Vec3 = Vec3::new(3800., -1100., -3300.);

fn pond(ep: u8, hero: Hero, owner: usize) -> Result<World> {
    let lead = if owner == 0 { hero } else { hero.other() };
    let mut w = party(ep, false, 0, lead, owner != 0);
    for _ in 0..20 {
        advance(&mut w, owner, &Port::default())?;
    }
    w.mission.game.flags = 0;
    w.mission.enemy_control |= 1;
    Ok(w)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_shots_at_the_pond_edge() -> Result<()> {
    // One more field of downward aim puts the explosives into the bank.
    for (hero, owner, weapon, shot, pitch, water, land) in [
        (Hero::Ayame, 0, 0x274d, 0x274d, 12, 86, Some(72)),
        (Hero::Rin, 1, 0x2746, 0x2747, 3, 82, Some(68)),
        (Hero::Rin, 0, 0x2716, 0x2717, 0, 111, None),
        (Hero::Rin, 0, 0x2715, 0x2715, 0, 66, None),
    ] {
        let mut w = pond(5, hero, owner)?;
        w.edit_actor(owner, ActorEdit::Move(BANK))?;
        place_hero(&mut w, owner, BANK, -FRAC_PI_2);
        let bag = &mut if owner == 0 {
            &mut w.player.actor
        } else {
            &mut w.partner.as_mut().unwrap().player.actor
        }
        .inventory;
        assert!(bag.add(weapon, 1));
        bag.selected = bag.active().iter().position(|s| s.item == weapon).unwrap() as i8;
        bag.last_cursor = bag.selected;
        let ready = world_state(&w)?;
        let bomb = shot == 0x2715;
        let fields = if bomb { 180 } else { 300 };
        for extra in 0..=usize::from(land.is_some()) {
            w.restore(ready.decode()?)?;
            let mut pad = Port::default();
            let mut blast = None;
            let mut terminal = 0.;
            let mut slot = None;
            for t in 0..=water + fields + 2 {
                pad.update(Pad {
                    buttons: if t < 60 { TRIANGLE } else { 0 },
                    left: if (25..25 + pitch + extra).contains(&t) {
                        [127, 0]
                    } else {
                        [127; 2]
                    },
                    ..Default::default()
                });
                advance(&mut w, owner, &pad)?;
                let m = &w.mission;
                if m.hit_events
                    .iter()
                    .any(|e| matches!(e, HitEvent::Blast { .. }))
                {
                    assert!(blast.replace(t).is_none());
                }
                if extra != 0 || t < water {
                    continue;
                }
                let body = m
                    .items
                    .items
                    .iter()
                    .find(|i| i.owner == Some(owner) && i.code == shot);
                if t == water + fields + 2 {
                    assert!(body.is_none());
                    continue;
                }
                let item = body.unwrap();
                assert_eq!(*slot.get_or_insert(item.id), item.id);
                assert!(m.combat.object(slot).is_none());
                let age = t - water;
                if age < fields {
                    assert_eq!(item.frames, (fields - age - 1) as i16);
                    if age == 64 {
                        terminal = item.body.velocity.y;
                        assert!(if bomb {
                            (2.0..2.2).contains(&terminal)
                        } else {
                            (1.0..1.02).contains(&terminal)
                        });
                    } else if age > 64 {
                        assert_eq!(item.body.velocity.y, terminal);
                    }
                } else {
                    assert_ne!(item.body.flags & 8, 0);
                }
            }
            assert_eq!(blast, if extra == 0 { None } else { land });
            assert_eq!(actor(&w, owner).0.actor.inventory.count(weapon), 0);
        }
    }
    Ok(())
}

fn special_choice(w: &mut World, owner: usize, slot: usize, ready: bool) -> Result<()> {
    // Restore the same close combat decision with a guaranteed special roll.
    let before = world_state(w)?;
    let e = w.roster.get_mut(slot).unwrap();
    let c = &mut e.unit.actor;
    c.change_action(1);
    c.step = 1;
    c.life = c.maximum_life * 0.6;
    c.behavior_state = 17;
    c.behavior_step = 40;
    c.flags = (c.flags & !0x30000) | 0x80008000;
    c.target = Some(owner);
    c.target_distance = 400.;
    c.think = 0;
    e.state.behavior_time = 50;
    e.state.buttons = 0;
    e.state.movement_buttons = 0;
    w.mission.enemy_control = 0;
    w.mission.master.precaution = 17;
    w.mission.pending_precaution = 17;
    w.mission.random = Default::default();
    if owner == 0 {
        w.tick(&Port::default(), Control::default(), &mut || 0)?;
    } else {
        w.tick_coop([&Port::default(); 2], [Control::default(); 2], &mut || 0)?;
    }
    let e = w.roster.get(slot).unwrap();
    let (buttons, action) = match e.unit.actor.definition {
        26 => (0x2088, 0x41),
        27 => (0x84, 0x38),
        _ => unreachable!(),
    };
    assert_eq!(e.state.buttons == buttons, ready);
    assert_eq!(e.unit.actor.action == action, ready);
    w.restore(before.decode()?)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_mask_after_diving() -> Result<()> {
    for owner in [0, 1] {
        let mut w = pond(6, Hero::Rin, owner)?;
        w.edit_actor(owner, ActorEdit::Move(Vec3::new(4650., -960., -3300.)))?;
        let mut pad = Port::default();
        for t in 0..130 {
            pad.update(Pad {
                buttons: if t >= 85 { R1 } else { 0 },
                ..Default::default()
            });
            advance(&mut w, owner, &pad)?;
        }
        let swimmer = actor(&w, owner).0;
        assert_eq!(swimmer.actor.action, 0x5b);
        assert!(swimmer.model.bone_position(20).y > -960.);
        let id = w.spawn_actor(2, BANK, -90, &mut || 7)?;
        let slot = id - 0x100;
        let guard = &mut w.roster.get_mut(slot).unwrap().unit;
        assert_eq!(guard.actor.definition, 26);
        guard.actor.rotation.y = -FRAC_PI_2;
        guard.model.set_direction(guard.actor.rotation);
        guard.actor.target = Some(owner);
        guard.actor.behavior_state = 17;
        guard.actor.change_action(0x41);
        guard.actor.update_contact(&mut w.mission.combat, false);
        w.mission.master.precaution = 17;
        w.mission.pending_precaution = 17;
        for t in 0..=405 {
            if t == 190 {
                w.edit_actor(owner, ActorEdit::Move(BANK + Vec3::X * 80.))?;
                pad.update(Pad::default());
            }
            if matches!(t, 285 | 404 | 405) {
                special_choice(&mut w, owner, slot, t == 405)?;
            }
            advance(&mut w, owner, &pad)?;
            let mask = w
                .mission
                .items
                .items
                .iter()
                .find(|i| i.code == 0x2769 && i.owner == Some(id));
            if (103..=402).contains(&t) {
                let shot = mask.unwrap();
                assert_eq!(shot.frames, (402 - t) as i16);
                assert!(shot.hit_target.is_none());
                assert!(w.mission.combat.object(Some(shot.id)).is_none());
            } else if t == 405 {
                assert!(mask.is_none());
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_top_falls_through_trap_floor() -> Result<()> {
    for (owner, hero, water) in [(0, Hero::Rin, 151), (1, Hero::Ayame, 150)] {
        let mut w = pond(9, hero, owner)?;
        let floor = Vec3::new(953., -1200., -3890.);
        w.edit_actor(owner, ActorEdit::Move(floor))?;
        place_hero(&mut w, owner, floor, 0.);
        let id = w.spawn_actor(10, Vec3::new(645., -1199., -3890.), 90, &mut || 7)?;
        let slot = id - 0x100;
        for t in 0..=453 {
            if t == 17 {
                let guard = &mut w.roster.get_mut(slot).unwrap().unit;
                assert_eq!(guard.actor.definition, 27);
                guard.actor.rotation.y = -FRAC_PI_2;
                guard.model.set_direction(guard.actor.rotation);
                guard.actor.target = Some(owner);
                guard.actor.behavior_state = 17;
                guard.actor.change_action(0x38);
                guard.actor.update_contact(&mut w.mission.combat, false);
                w.mission.master.precaution = 17;
                w.mission.pending_precaution = 17;
            }
            if matches!(t, 55 | 160 | 453) {
                // The victim's hold action prevents another throw. A loose
                // top still sinking below the ledge does not.
                assert_eq!(w.roster.get(slot).unwrap().state.special_attack_ready, 2);
                special_choice(&mut w, owner, slot, t != 55)?;
                if t == 160 {
                    w.roster.get_mut(slot).unwrap().state.special_attack_ready = 0;
                    special_choice(&mut w, owner, slot, false)?;
                    w.roster.get_mut(slot).unwrap().state.special_attack_ready = 2;
                }
            }
            advance(&mut w, owner, &Port::default())?;
            let top = w
                .mission
                .items
                .items
                .iter()
                .find(|i| i.code == 0x2768 && i.owner == Some(id));
            let action = actor(&w, owner).0.actor.action;
            match t {
                59 => {
                    let item = top.unwrap();
                    assert_eq!(w.stage.groups[6].flags & 0x10, 0);
                    assert_eq!(action, 0x6a);
                    assert_eq!(item.hit_target, Some(owner));
                    assert_ne!(item.body.flags & 0x1000, 0);
                }
                61 => {
                    assert_ne!(w.stage.groups[6].flags & 0x10, 0);
                    assert_eq!(action, 0x19);
                    assert_eq!(top.unwrap().body.flags & 0x1000, 0);
                }
                _ if t + 1 == water => assert_eq!(top.unwrap().body.position.y, -249.),
                _ if (water..water + 300).contains(&t) => {
                    let item = top.unwrap();
                    assert_eq!(action, 0x1a);
                    assert_eq!(item.frames, (water + 299 - t) as i16);
                    assert!(w.mission.combat.object(Some(item.id)).is_none());
                }
                _ if t >= water + 302 => assert!(top.is_none()),
                _ => (),
            }
        }
    }
    Ok(())
}
