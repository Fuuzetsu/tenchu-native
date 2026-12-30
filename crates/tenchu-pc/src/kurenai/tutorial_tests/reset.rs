use super::*;
use crate::kurenai::coop_tests::place_hero;
use glam::Vec3;
use tenchu_assets::Result;
use tenchu_kurenai::{
    input::{Pad, SQUARE},
    player::Control,
};

fn approach(w: &mut World, owner: usize) {
    // Isolate the contact at the reset boundary, independently of travel
    // time from the lesson warp. Use one of the native STG50 guards.
    let guard = &w.roster.get(2).unwrap().unit;
    let yaw = guard.model.angles.y;
    let (x, z) = yaw.sin_cos();
    let start = guard.actor.position + Vec3::new(x, 0., z) * 80.;
    place_hero(w, owner, start, yaw);
    w.mission.master.precaution = 1;
    w.mission.pending_precaution = 1;
}

fn replace(w: &mut World) {
    let mut retired = false;
    for _ in 0..64 {
        step(w, 0);
        retired |= w.roster.active_count() == 0;
        if w.mission.game.flags & 9 == 0 {
            break;
        }
    }
    assert!(retired);
    assert_eq!(w.mission.game.flags & 9, 0);
    assert_eq!(w.roster.active_count(), 6);
    assert!(w.tutorial.as_ref().unwrap().playing());
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_tutorial_guard_reset() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    for lead in [Hero::Rin, Hero::Ayame] {
        for (coop, owner) in [(false, 0), (true, 0), (true, 1)] {
            let mut mission = Mission::new(32, 1);
            mission.mode = GameMode::Tutorial;
            let mut w = World::load(&assets, lead, 0, mission, 0, &Rack::from_save([-1; 100]))?;
            if coop {
                w.enable_coop(&assets, 0)?;
            }
            for _ in 0..48 {
                step(&mut w, 0);
            }
            for _ in 0..3 {
                step(&mut w, DOWN);
            }
            step(&mut w, CIRCLE);
            for _ in 0..64 {
                step(&mut w, 0);
            }
            step(&mut w, START);
            for _ in 0..20 {
                step(&mut w, 0);
            }
            // Accept Select on the last setup field before TutorialGame
            // resumes. A stealth attack cannot claim a retiring guard.
            assert!(!w.tutorial.as_ref().unwrap().playing());
            step(&mut w, SELECT);
            step(&mut w, 0);
            assert!(w.tutorial.as_ref().unwrap().playing());
            approach(&mut w, owner);
            let strike = |w: &mut World, buttons| {
                let mut pads = [Port::default(), Port::default()];
                pads[owner].update(Pad {
                    buttons: SQUARE,
                    ..Default::default()
                });
                pads[0].digital.pressed |= buttons;
                if coop {
                    w.tick_coop([&pads[0], &pads[1]], [Control::default(); 2], &mut || 7)
                } else {
                    w.tick(&pads[0], Control::default(), &mut || 7)
                }
            };
            strike(&mut w, 0)?;
            replace(&mut w);

            // The same attack succeeds on the replacement. Both Start
            // and Select must respect its shift lock, including on P2.
            approach(&mut w, owner);
            strike(&mut w, START | SELECT)?;
            assert_eq!(w.roster.get(2).unwrap().unit.actor.action, 0x4e);
            assert_eq!(w.mission.game.flags & 9, 0);
            for _ in 0..480 {
                step(&mut w, 0);
            }
            step(&mut w, SELECT);
            step(&mut w, START);
            replace(&mut w);
            step(&mut w, START);
            for _ in 0..64 {
                step(&mut w, 0);
            }
            assert!(!w.show_hud);
            assert_eq!(w.roster.active_count(), 0);
            let mut progress = Progress::default();
            assert!(w.tutorial.as_ref().unwrap().apply(&mut progress));
            assert_eq!(progress.tutorial, [0, 0, 0, 1, 0, 0, 0, 0]);
        }
    }
    Ok(())
}
