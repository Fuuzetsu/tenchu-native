//! Foot references used after motion execution and before resolving movement.
use super::{
    Control, Hero, Pad, Port,
    rounds::arena_with_hero,
    step,
    traps::{actor, advance, setup},
};
use tenchu_assets::Result;
use tenchu_kurenai::{input::TRIANGLE, player::Player};

fn heights(p: &Player) -> (f32, f32) {
    let height = |joint| p.model.bone_position(joint).y - p.actor.stage_position.y;
    (height(0), height(2).max(height(3)))
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_sole_after_henge() -> Result<()> {
    // Deterministic frame counters select both compatible and incompatible
    // disguises. The same motion should keep the hero's foot height even
    // when the selected body would otherwise be sunk or floating.
    for (ep, coop, expected) in [
        (9, false, [(29, 0., -1.339), (0, 0., 0.)]),
        (10, false, [(32, -10.386, -3.036), (0, 0., 0.)]),
        (9, true, [(32, -10.386, -3.036), (28, -8.791, -0.759)]),
        (16, true, [(40, 13.307, -0.759), (29, 0., -1.339)]),
    ] {
        let mut w = setup(ep, coop)?;
        w.mission.enemy_control = 1;
        for p in std::iter::once(&mut w.player).chain(w.partner.iter_mut().map(|p| &mut p.player)) {
            let bag = &mut p.actor.inventory;
            if bag.count(0x2730) == 0 {
                assert!(bag.add(0x2730, 1));
            }
            bag.selected = bag.active().iter().position(|i| i.item == 0x2730).unwrap() as i8;
        }
        let mut port = Port::default();
        for t in 0..=190 {
            port.update(Pad {
                buttons: if t == 0 { TRIANGLE } else { 0 },
                ..Pad::default()
            });
            if coop {
                w.tick_coop([&port; 2], [Control::default(); 2], &mut || 7)?;
            } else {
                advance(&mut w, 0, &port)?;
            }
        }
        for (i, (slot, root, sole)) in expected.into_iter().take(1 + usize::from(coop)).enumerate()
        {
            let p = actor(&w, i).0;
            assert_eq!((p.actor.model_resource, p.actor.motion), (slot, 0));
            let (y, foot) = heights(p);
            assert!((y - root).abs() < 0.002, "episode {ep} port {i} root {y}");
            assert!(
                (foot - sole).abs() < 0.002,
                "episode {ep} port {i} sole {foot}"
            );
        }
        w.player.actor.disguise_time = 0;
        for _ in 0..2 {
            advance(&mut w, 0, &Port::default())?;
        }
        assert_eq!(w.player.actor.model_resource, w.data.definition.model);
        assert_eq!(heights(&w.player).0, 0.);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_sole_guard_references() -> Result<()> {
    // The two active guards in episode 12 use the same movement. Slot 32
    // needs the motion-only 26 fallback, but 33 is compatible with 5.
    for (ep, slot, skin, reference, expected) in [
        (9, 1, 28, 26, 0.),
        (12, 1, 32, 26, 1.28485),
        (12, 2, 33, 5, 0.),
        // 23 has geometry in episode 3. In episode 7 it is motion-only,
        // and the rounded default pose differs in the last few bits.
        (3, 6, 30, 23, 0.),
        (7, 2, 31, 23, -0.00048828125),
    ] {
        let mut w = setup(ep, true)?;
        for _ in 0..22 {
            step(&mut w, &Port::default());
        }
        let p = &w.roster.get(slot).unwrap().unit;
        assert_eq!(
            (p.actor.model_resource, p.selected_motion.sole),
            (skin, reference)
        );
        let delta = heights(p).0;
        assert!(
            (delta - expected).abs() < 0.0001,
            "episode {ep} guard {slot} root {delta}"
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_sole_survival_exception() {
    for ep in [33, 39] {
        let mut w = arena_with_hero(ep, Hero::Ayame);
        w.player.actor.change_action(0x26);
        w.partner.as_mut().unwrap().player.actor.change_action(0x26);
        step(&mut w, &Port::default());
        let mut feet = [0.; 2];
        for (i, foot) in feet.iter_mut().enumerate() {
            let p = actor(&w, i).0;
            assert_eq!((p.actor.motion, p.selected_motion.sole), (32, 23));
            let (root, height) = heights(p);
            assert_eq!(root == 0., ep != 33);
            *foot = height;
        }
        // Boss Survival matches both heroes to EM00. Other arenas keep
        // each actor's own skeleton despite sharing the reaction clip.
        assert_eq!((feet[0] - feet[1]).abs() < 0.001, ep == 33);
    }
}
