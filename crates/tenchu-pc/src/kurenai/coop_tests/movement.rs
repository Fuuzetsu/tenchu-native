use super::{Control, Hero, Port, World, arena_players, face_opponent};
use tenchu_assets::Result;

fn super_jump(mut w: World, slot: usize, timer: u16, previous: i32, forward: bool) -> Result<()> {
    let target = usize::from(w.partner.is_some());
    let tick = |w: &mut World| w.tick(&Port::default(), Control::default(), &mut || timer);
    let mut last = -1;
    for _ in 0..330 {
        tick(&mut w)?;
        let c = &w.roster.get(slot).unwrap().unit.actor;
        if c.action == 0x16 && c.step == 2 {
            break;
        }
        if !matches!(c.action, 1 | 0x16) {
            last = c.action;
        }
    }
    let c = &w.roster.get(slot).unwrap().unit.actor;
    assert_eq!(
        (last, c.action, c.step, c.motion),
        (previous, 0x16, 2, 0x4c)
    );
    assert_eq!(c.target, Some(target));
    assert_eq!(c.command_speed, if forward { 20. - 3.6 } else { 0. });
    let start = c.position;
    for frame in 1..=50 {
        tick(&mut w)?;
        let c = &w.roster.get(slot).unwrap().unit.actor;
        if frame == 12 {
            let travel = (c.position - start).with_y(0.).length();
            let expected = if forward { 209.27 } else { 41.90 };
            assert!((travel - expected).abs() < 0.1, "{travel}");
        }
        if c.step == 4 {
            assert_eq!((c.action, c.motion), (0x16, 0x4d));
            assert_eq!(c.action_flags2 & 0x10 != 0, forward);
            return Ok(());
        }
    }
    panic!("Slot {slot} did not land");
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_boss_super_jump() -> Result<()> {
    // BS09 runs then backsteps. BS08 switches strafe direction. The third
    // fighter in episode 27 comes straight out of a run.
    for (episode, slot, timer, action) in [(24, 0, 38, 0xc), (25, 0, 17, 2), (27, 2, 6, 3)] {
        super_jump(
            arena_players(episode, Hero::Ayame, false),
            slot,
            timer,
            action,
            true,
        )?;
    }
    // In range already, BS08 can jump at Rin before taking a single step.
    let mut standing = arena_players(25, Hero::Rin, false);
    face_opponent(&mut standing, 0, 0, 370.);
    super_jump(standing, 0, 10, 5, false)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_boss_super_jump() -> Result<()> {
    let mut running = arena_players(25, Hero::Rin, true);
    face_opponent(&mut running, 1, 0, 470.);
    super_jump(running, 0, 3, 3, true)?;
    // At the authored positions BS08 first chases Rin, turns towards
    // Ayame and misses the quick draw. The miss clears the running start.
    super_jump(arena_players(25, Hero::Rin, true), 0, 53, 0x35, false)
}
