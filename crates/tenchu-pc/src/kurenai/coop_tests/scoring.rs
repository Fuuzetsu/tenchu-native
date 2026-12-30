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
    let inv = &mut actor(w, owner).inventory;
    assert!(inv.add(code, 1));
    inv.selected = inv.active().iter().position(|s| s.item == code).unwrap() as i8;
    inv.cursor = inv.selected;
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
        if owner == 0 {
            w.tick(&port, Control::default(), &mut || 7)?;
        } else {
            step(w, &port);
        }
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
