use super::{active_guard, attachments::throw_top, overhead_archer, step};
use crate::kurenai::checkpoint_tests::world_state;
use glam::Vec3;
use tenchu_assets::Result;
use tenchu_kurenai::{
    checkpoint::WorldSnapshot,
    enemy::REINFORCEMENT_LIMIT,
    input::Port,
    mission::{ActorResponse, HitEvent},
    world::{ActorEdit, World},
};

fn replace(w: &mut World, id: usize, placement: usize, point: Vec3) -> Result<usize> {
    assert!(w.roster.get(id - 0x100).is_none());
    let other = w.spawn_actor(placement, point, 90, &mut || 7)?;
    assert_ne!(other, id);
    w.roster.get_mut(other - 0x100).unwrap().state.sleep = true;
    Ok(other)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_top_delayed_strike() -> Result<()> {
    for (victim, remove, clear) in [(0, 30, false), (1, 45, false), (1, 52, true)] {
        let (mut w, id) = throw_top(victim, 1.);
        let at = w.roster.get(id - 0x100).unwrap().unit.actor.position + Vec3::X * 500.;
        let template = active_guard(&w).0;
        let idle = Port::default();
        for t in 0..remove + 3 {
            if clear && t == 47 {
                w.mission.items.delete_timer = 2;
            }
            if t == remove {
                w.edit_actor(id, ActorEdit::Remove)?;
            }
            step(&mut w, &idle);
        }
        assert_eq!(
            w.mission.items.items.iter().any(|i| i.code == 0x2768),
            !clear
        );
        w.restore(world_state(&w)?.decode::<WorldSnapshot>()?)?;
        let fresh = replace(&mut w, id, template, at)?;
        let expiry = 41 - victim + 181;
        for _ in remove + 3..=expiry {
            step(&mut w, &idle);
        }
        let heroes = [&w.player.actor, &w.partner.as_ref().unwrap().player.actor];
        let c = heroes[victim];
        assert_eq!((c.life, c.action, c.damage.source), (0., 0x21, Some(id)));
        assert_eq!(heroes[1 - victim].life, 100.);
        assert!(w.mission.hit_events.iter().any(|event| matches!(
            event, HitEvent::Actor(actor, ActorResponse::HoldDamage(1000.)) if *actor == id
        )));
        let strike = &w.roster.get(fresh - 0x100).unwrap().unit.actor.strike;
        assert_eq!((strike.flags, strike.damage), (0, 0.));

        // Allow the X-ray to finish and KomaAttache to release the victim.
        for _ in 0..58 {
            step(&mut w, &idle);
        }
        assert_eq!(
            w.spawn_actor(template, at + Vec3::X * 200., 0, &mut || 7)?,
            id
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_bowgun_owner_and_capacity() -> Result<()> {
    for victim in [0, 1] {
        let (mut w, id) = overhead_archer(victim);
        let archer = &w.roster.get(id - 0x100).unwrap().unit.actor;
        let point = archer.position + Vec3::X * 570.;
        assert_eq!(archer.life, 100.);
        let active = w.roster.active_count();
        let template = active_guard(&w).0;
        let idle = Port::default();
        for t in 0..56 {
            if t == 49 {
                let c = &mut w.roster.get_mut(id - 0x100).unwrap().unit.actor;
                c.life = 50.;
                if victim == 1 {
                    c.poison_flags = 1;
                }
                w.edit_actor(id, ActorEdit::Remove)?;
            }
            step(&mut w, &idle);
        }
        assert_eq!(w.roster.active_count(), active - 1);
        let fresh = replace(&mut w, id, template, point)?;
        assert_eq!(w.roster.active_count(), active);
        assert_eq!(w.roster.get(fresh - 0x100).unwrap().unit.actor.life, 45.);
        let pending = world_state(&w)?;
        if victim == 0 {
            let limit = usize::from(REINFORCEMENT_LIMIT);
            for _ in w.roster.active_count()..limit - 1 {
                assert_ne!(w.spawn_actor(template, point, 0, &mut || 7)?, id);
            }
            assert_eq!(w.roster.slot_count(), limit);
            assert!(w.spawn_actor(template, point, 0, &mut || 7).is_err());
            // The ordinary mission scheduler still picks the first vacancy.
            assert_eq!(
                w.roster.add(template, &mut w.mission, &mut || 7)?,
                Some(id - 0x100)
            );
            assert_eq!(w.roster.active_count(), limit);
        }
        w.restore(pending.decode::<WorldSnapshot>()?)?;
        let mut hits = Vec::new();
        for t in 56..137 {
            step(&mut w, &idle);
            for event in &w.mission.hit_events {
                if let HitEvent::LifeGauge { actor, life, .. } = event {
                    assert_eq!((*actor, *life), (id, 50.));
                    hits.push(t);
                }
            }
            if matches!(t, 126 | 127 | 136) {
                let color = if victim == 0 {
                    [240, 0, 0, 128]
                } else {
                    [0, 240, 0, 128]
                };
                for quads in [
                    w.display.hud.quads(&w.mission, &w.player),
                    w.partner.as_ref().unwrap().hud_quads(),
                ] {
                    // The half-full 71-unit bar appears one HUD callback
                    // after impact, using the shooter's final poison state.
                    let bar = quads
                        .iter()
                        .any(|q| q.xy[0] == [18., 21.] && q.xy[1][0] == 53. && q.color[0] == color);
                    assert_eq!(bar, t > 126);
                }
            }
        }
        assert_eq!(hits, [126, 130, 131]);
        let heroes = [&w.player.actor, &w.partner.as_ref().unwrap().player.actor];
        assert_eq!(heroes[victim].damage.owner, Some(id));
        assert!(heroes[victim].life < 100.);
        assert_eq!(heroes[1 - victim].life, 100.);
        assert_eq!(
            w.spawn_actor(template, point + Vec3::X * 150., 0, &mut || 7)?,
            id
        );
    }
    Ok(())
}
