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

fn mask_choice(w: &mut World, owner: usize, slot: usize, ready: bool) -> Result<()> {
    // Restore the same close combat decision with a guaranteed special
    // roll. A mask still in the pool suppresses the request.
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
    assert_eq!(e.state.buttons == 0x2088, ready);
    assert_eq!(e.unit.actor.action == 0x41, ready);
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
                mask_choice(&mut w, owner, slot, t == 405)?;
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
