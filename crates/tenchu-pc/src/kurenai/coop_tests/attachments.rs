use super::{Hit, Pad, Port, Vec3, World, active_guard, load, position_for_carry, step};
use tenchu_kurenai::{
    input::{CIRCLE, R1},
    world::ActorEdit,
};

fn attached(code: i16) -> (World, usize, usize) {
    let mut w = load(0, false);
    for _ in 0..12 {
        step(&mut w, &Port::default());
    }
    w.player.actor.change_action(0x61);
    w.player.item.code = code;
    let projectile = if code == 0x271a { 0x271b } else { code };
    let mut shot = None;
    for _ in 0..100 {
        step(&mut w, &Port::default());
        if let Some(o) = w.mission.combat.targets.iter().find(|o| {
            o.category == projectile
                && o.owner == Some(w.player.actor.id)
                && (o.body != Hit::None || o.strike.hits[0] != Hit::None)
        }) {
            shot = Some(o.id);
            break;
        }
    }
    let shot = shot.unwrap();
    let pos = w.player.actor.position + Vec3::new(200., 0., -60.);
    let id = w
        .spawn_actor(active_guard(&w).0, pos, 0, &mut || 7)
        .unwrap();

    // Hand the projectile the contact left by the hit task, before its callback.
    let m = &mut w.mission;
    let point = m.combat.poses[&id].bones[9].w_axis.truncate();
    let object = m.combat.object_mut(Some(shot)).unwrap();
    if code == 0x2765 {
        object.strike.hit_object = Some(id);
    } else {
        object.last_hit = Some(id);
        object.hit_confirmed = 0;
    }
    m.items.item_mut(shot).unwrap().body.position = point;
    m.tick_items_with_roster(
        &w.stage,
        &w.data,
        &mut w.player,
        Some(&mut w.roster),
        &mut || 7,
    )
    .unwrap();
    let item = m.items.item(shot).unwrap();
    assert_eq!(item.hit_target, Some(id));
    (w, id, shot)
}

fn verify(w: &World, id: usize, shot: usize) {
    let item = w.mission.items.item(shot).unwrap();
    assert_eq!(item.body.flags & 8, 0);
    assert_eq!(item.hit_target, Some(id));
    let point = w.mission.combat.poses[&id].bones[item.attached_bone]
        .w_axis
        .truncate();
    assert!(
        item.body.position.distance(point) < 0.001,
        "{:?} != {:?}",
        item.body.position,
        point
    );
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_attached_projectiles() {
    for code in [0x2765, 0x271a, 0x272f] {
        let (mut w, id, shot) = attached(code);
        let slot = id - 0x100;
        let neutral = Port::default();
        step(&mut w, &neutral);
        verify(&w, id, shot);

        // An inactive enemy leaves collision but keeps the same task and model.
        w.roster.get_mut(slot).unwrap().state.sleep = true;
        for _ in 0..4 {
            step(&mut w, &neutral);
            assert!(w.mission.combat.object(Some(id)).is_none());
            assert_eq!(w.mission.items.item(shot).unwrap().body.flags & 8, 0);
        }
        w.roster.get_mut(slot).unwrap().state.sleep = false;
        step(&mut w, &neutral);
        verify(&w, id, shot);

        w.edit_actor(id, ActorEdit::Defeat).unwrap();
        for _ in 0..360 {
            step(&mut w, &neutral);
            if w.roster.get(slot).unwrap().unit.actor.action_flags2 & 0x40000000 != 0 {
                break;
            }
        }
        assert!(w.mission.combat.object(Some(id)).is_none());
        assert!(w.mission.combat.corpses.ids().any(|i| i == id));
        verify(&w, id, shot);

        position_for_carry(&mut w, slot, 1);
        let mut partner = Port::default();
        for t in 0..196 {
            partner.update(Pad {
                buttons: if t < 87 { R1 | CIRCLE } else { R1 },
                ..Default::default()
            });
            step(&mut w, &partner);
            if t == 66 {
                assert_eq!(
                    w.roster.get(slot).unwrap().unit.actor.offset_partner,
                    Some(1)
                );
            }
            verify(&w, id, shot);
        }
        assert!(w.mission.combat.corpses.ids().any(|i| i == id));
        w.edit_actor(id, ActorEdit::Remove).unwrap();
        step(&mut w, &neutral);
        assert_ne!(w.mission.items.item(shot).unwrap().body.flags & 8, 0);
        for _ in 0..2 {
            step(&mut w, &neutral);
        }
        assert!(w.mission.items.item(shot).is_none());
    }
}
