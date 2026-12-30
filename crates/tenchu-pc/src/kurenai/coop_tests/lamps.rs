use super::{Port, World, load, step, traps::actor};
use crate::kurenai::checkpoint_tests::{compare, world_state};
use tenchu_assets::{Result, kurenai::scenery::Light};
use tenchu_kurenai::world::ActorEdit;

const CANDLE: [f32; 3] = [3540., -1662., -3050.];
const TORCH: [f32; 3] = [2905., -1453., -7630.];

pub(crate) fn enter(ep: u8, moved: usize) -> Result<World> {
    let point = match ep {
        7 => [6797., -1659., -12923.],
        9 => CANDLE,
        11 => TORCH,
        16 => [3156., -983., -2186.],
        _ => unreachable!(),
    };
    let mut w = load(ep, false);
    for _ in 0..6 {
        step(&mut w, &Port::default());
    }
    w.mission.game.flags = 0;
    w.mission.game.requests.clear();
    w.mission.hit_events.clear();
    w.edit_actor(moved, ActorEdit::Move(point.into()))?;
    Ok(w)
}

fn bank(w: &World) -> &[Light] {
    w.partner.as_ref().unwrap().room_lights().unwrap()
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_room_lamps() -> Result<()> {
    for moved in 0..2 {
        let mut w = enter(9, moved)?;
        let idle = Port::default();
        let prior = actor(&w, moved).0.model.nearest_lights;
        step(&mut w, &idle);
        let model = &actor(&w, moved).0.model;
        assert_eq!(model.weapon_lights, prior);
        let ids = model.nearest_lights;
        assert_eq!(w.light_slot(ids[0]).unwrap().position, CANDLE);
        assert_eq!(
            w.light_slot(ids[1]).unwrap().position,
            [3750., -1657., -3167.]
        );
        step(&mut w, &idle);
        assert_eq!(actor(&w, moved).0.model.weapon_lights, ids);
        if moved == 1 {
            // The same candle illuminates the guard in the partner's room.
            assert_eq!(
                w.roster.get(6).unwrap().unit.model.nearest_lights,
                [ids[0], 0]
            );
            assert!(!w.display.lights.iter().any(|l| l.position == CANDLE));
        }

        // Together the EP16 rooms exceed the 102-candidate limit.
        let mut w = enter(16, moved)?;
        step(&mut w, &idle);
        let banks = [&w.display.lights[..], bank(&w)];
        assert_eq!(banks[moved].len(), 59);
        assert_eq!(banks[1 - moved].len(), 48);
        for (hero, point) in [
            (moved, [3156., -983., -2186.]),
            (1 - moved, [20741., -2293., -8272.]),
        ] {
            let id = actor(&w, hero).0.model.nearest_lights[0];
            assert_eq!(w.light_slot(id).unwrap().position, point);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_lamp_flicker() -> Result<()> {
    let idle = Port::default();
    let mut w = enter(7, 1)?;
    for _ in 0..18 {
        step(&mut w, &idle);
        let shared = bank(&w)
            .iter()
            .filter(|l| l.flags == 0x200)
            .filter_map(|lamp| {
                w.display
                    .lights
                    .iter()
                    .find(|l| l.same_source(lamp))
                    .map(|l| (lamp, l))
            })
            .inspect(|(lamp, first)| assert_eq!(lamp.color, first.color))
            .count();
        assert_eq!(shared, 4);
    }

    // A burning actor has a live effect light as well as the torch itself.
    let mut w = enter(11, 1)?;
    for _ in 0..28 {
        step(&mut w, &idle);
    }
    let p = &actor(&w, 1).0.model;
    let [effect, torch] = p.nearest_lights;
    assert_eq!(effect, 111);
    assert_eq!(w.light_slot(torch).unwrap().position, TORCH);
    let frozen = bank(&w).to_owned();
    w.mission.game.paused = true;
    for _ in 0..3 {
        step(&mut w, &idle);
        assert_eq!(bank(&w), frozen);
        assert_eq!(actor(&w, 1).0.model.nearest_lights, [torch, 0]);
        assert!(w.light_slot(effect).is_none());
    }
    let pause = world_state(&w)?;
    let resume = |w: &mut World| {
        w.mission.game.paused = false;
        for _ in 0..18 {
            step(w, &idle);
        }
    };
    resume(&mut w);
    assert_ne!(bank(&w), frozen);
    let end = world_state(&w)?;
    w.mission.game.cutscene_status = 1;
    step(&mut w, &idle);
    assert!(w.partner.as_ref().unwrap().room_lights().is_none());
    assert!(w.light_slot(torch).is_none());
    w.restore(pause.decode()?)?;
    assert_eq!(bank(&w), frozen);
    resume(&mut w);
    compare(&w, &end, 11, 46)?;
    let home = w.player.actor.position;
    w.edit_actor(1, ActorEdit::Move(home))?;
    step(&mut w, &idle);
    assert!(w.partner.as_ref().unwrap().room_lights().is_none());
    Ok(())
}
