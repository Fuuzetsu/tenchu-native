//! Lethal player-owned items in the original and shared Story hit lists.
use super::{Control, Hero, Pad, Port, Vec3, World, party, place_hero, step};
use crate::kurenai::checkpoint_tests::world_state;
use tenchu_assets::Result;
use tenchu_kurenai::{
    character::Character, checkpoint::WorldSnapshot, input::TRIANGLE, world::ActorEdit,
};

const GUARD: usize = 0x101;

fn actor(w: &mut World, id: usize) -> &mut Character {
    match id {
        0 => &mut w.player.actor,
        1 => &mut w.partner.as_mut().unwrap().player.actor,
        GUARD => &mut w.roster.get_mut(1).unwrap().unit.actor,
        _ => unreachable!(),
    }
}

fn owner_tick(w: &mut World, owner: usize, port: &Port) -> Result<()> {
    if owner == 0 {
        w.tick(port, Control::default(), &mut || 7)?;
    } else {
        step(w, port);
    }
    Ok(())
}

fn equip(w: &mut World, owner: usize, code: i16) {
    let inv = &mut actor(w, owner).inventory;
    assert!(inv.add(code, 1));
    inv.selected = inv.active().iter().position(|s| s.item == code).unwrap() as i8;
    inv.cursor = inv.selected;
}

fn lethal_item(w: &mut World, owner: usize, victim: usize, code: i16) -> Result<()> {
    let start = w.player.actor.stage_position;
    place_hero(w, owner, start, 0.);
    if victim == GUARD {
        place_hero(w, 1 - owner, start + Vec3::X * 250., 0.);
        w.edit_actor(GUARD, ActorEdit::Move(start - Vec3::Z * 200.))?;
        // Hold the guard on alert so the shot scores as an open combat kill.
        w.mission.master.precaution = 17;
        w.mission.master.frames = 600;
        w.mission.pending_precaution = 17;
    } else if w.partner.is_some() {
        let distance = if code == 10018 { 360. } else { 200. };
        place_hero(w, 1 - owner, start - Vec3::Z * distance, 0.);
    }
    equip(w, owner, code);
    actor(w, victim).life = 1.;
    let mut port = Port::default();
    for field in 0..130 {
        if field == 90 && code == 10018 {
            let mine = w
                .mission
                .items
                .items
                .iter()
                .find(|i| i.code == code && i.owner == Some(owner))
                .unwrap();
            place_hero(w, victim, mine.body.position, 0.);
        }
        port.update(Pad {
            buttons: if field == 10 { TRIANGLE } else { 0 },
            ..Default::default()
        });
        owner_tick(w, owner, &port)?;
        if actor(w, victim).life == 0. {
            break;
        }
    }
    let target = actor(w, victim);
    assert_eq!(target.life, 0., "item {code} from {owner} to {victim}");
    assert_eq!(
        (target.damage.owner, target.damage.last_category),
        (Some(owner), code)
    );
    let score = &w.mission.score;
    let result = score.result();
    if victim == GUARD {
        assert_eq!((score.combat_kills, score.enemy_accidents), (1, 0));
        assert_eq!(w.mission.evaluation.combat_kills, 1);
        assert_eq!(result.combat_points, 5);
    } else {
        assert_eq!((score.combat_kills, score.enemy_accidents), (0, 1));
        assert_eq!(w.mission.evaluation.combat_kills, 0);
        assert_eq!(result.combat_points, 0);
        assert_eq!(result.no_kill_or_detection_bonus, 100);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_item_kill_credit() -> Result<()> {
    for coop in [false, true] {
        let mut w = party(0, false, 0, Hero::Ayame, coop);
        for _ in 0..12 {
            w.tick(&Port::default(), Control::default(), &mut || 7)?;
        }
        w.mission.game.flags = 0;
        let initial = world_state(&w)?;
        for owner in 0..=usize::from(coop) {
            let mut check = |victim, code| {
                w.restore(initial.decode::<WorldSnapshot>()?)?;
                lethal_item(&mut w, owner, victim, code)
            };
            for code in [10005, 10018] {
                check(owner, code)?;
            }
            if coop {
                for code in [10003, 10005, 10018, 10040] {
                    check(1 - owner, code)?;
                }
                check(GUARD, 10003)?;
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_poison_credit_during_substitution() -> Result<()> {
    for (coop, owner) in [(false, 0), (true, 0), (true, 1)] {
        let mut w = party(0, false, 0, Hero::Ayame, coop);
        let mut port = Port::default();
        for _ in 0..12 {
            owner_tick(&mut w, owner, &port)?;
        }
        w.mission.game.flags = 0;
        w.mission.enemy_control = 1;
        let start = w.player.actor.stage_position;
        place_hero(&mut w, owner, start, 0.);
        if coop {
            place_hero(&mut w, 1 - owner, start + Vec3::X * 250., 0.);
        }
        w.edit_actor(GUARD, ActorEdit::Move(start - Vec3::Z * 200.))?;
        w.mission.master.precaution = 17;
        w.mission.master.frames = 600;
        w.mission.pending_precaution = 17;
        actor(&mut w, GUARD).life = 5.05;
        equip(&mut w, owner, 0x2716);
        assert!(actor(&mut w, owner).inventory.add(10036, 1));

        // The dart and the first poison reaction leave the guard alive.
        for field in 0..130 {
            if field < 90 {
                actor(&mut w, GUARD).flags |= 0x8000;
            }
            port.update(Pad {
                buttons: if field == 10 { TRIANGLE } else { 0 },
                ..Default::default()
            });
            owner_tick(&mut w, owner, &port)?;
        }
        assert_eq!(actor(&mut w, GUARD).poison_owner, Some(owner));
        assert_eq!(w.mission.score.enemy_hits, 2);
        let initial = world_state(&w)?;
        for substitute in [false, true] {
            if substitute {
                w.restore(initial.decode::<WorldSnapshot>()?)?;
                let c = actor(&mut w, owner);
                c.life = 0.;
                c.change_action(0x20);
            }
            for _ in 130..=344 + owner {
                owner_tick(&mut w, owner, &port)?;
            }
            let guard = actor(&mut w, GUARD);
            assert_eq!(
                (guard.action, guard.life, guard.damage.owner),
                (0x26, 0., Some(owner))
            );
            assert_eq!(w.mission.combat.players[owner].is_none(), substitute);
            // Substitution's flash is itself one zero-damage hit.
            let score = &w.mission.score;
            assert_eq!(score.enemy_hits, if substitute { 4 } else { 3 });
            assert_eq!((score.combat_kills, score.enemy_accidents), (1, 0));
            assert_eq!(w.mission.evaluation.combat_kills, 1);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_semimaru_credit_during_substitution() -> Result<()> {
    let mut w = party(0, false, 0, Hero::Ayame, false);
    let mut port = Port::default();
    for _ in 0..12 {
        owner_tick(&mut w, 0, &port)?;
    }
    let (slot, _, _) = super::active_guard(&w);
    let hero = &mut w.player.actor;
    assert!(hero.inventory.add(0x274b, 1));
    assert!(hero.inventory.add(10036, 1));
    let point = hero.position - Vec3::Z * 400.;
    let id = w.spawn_actor(slot, point, 0, &mut || 7)?;
    w.roster.get_mut(id - 0x100).unwrap().unit.actor.life = 1.;
    for field in 0..=178 {
        if field == 61 {
            w.player.actor.life = 0.;
            w.player.actor.change_action(0x20);
        }
        port.update(Pad {
            buttons: if field == 0 { TRIANGLE } else { 0 },
            ..Default::default()
        });
        owner_tick(&mut w, 0, &port)?;
    }
    let guard = &w.roster.get(id - 0x100).unwrap().unit.actor;
    assert_eq!(guard.life, 0.);
    assert_eq!(guard.damage.owner, w.mission.enemies.semimaru);
    assert!(w.mission.combat.players[0].is_none());
    let score = &w.mission.score;
    assert_eq!(
        (score.enemy_hits, score.stealth_kills, score.enemy_accidents),
        (1, 1, 0)
    );
    assert_eq!(w.mission.evaluation.stealth_kills, 1);
    Ok(())
}
