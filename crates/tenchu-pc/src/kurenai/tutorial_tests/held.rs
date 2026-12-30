use super::{
    Assets, CIRCLE, COMMON, DOWN, GameMode, Hero, Mission, Port, Progress, Rack, START, World, step,
};
use crate::kurenai::checkpoint_tests::{compare, world_state};
use tenchu_assets::Result;
use tenchu_kurenai::{
    checkpoint::WorldSnapshot,
    input::{Pad, R1, RIGHT, TRIANGLE},
    player::Control,
};

fn page(w: &World, id: usize) -> bool {
    w.tutorial
        .as_ref()
        .unwrap()
        .quads()
        .iter()
        .any(|q| q.page == id)
}

fn start_lesson(w: &mut World, prompt: usize) {
    step(w, CIRCLE);
    for _ in 0..64 {
        step(w, 0);
    }
    step(w, START);
    for _ in 0..300 {
        step(w, 0);
        if page(w, prompt) {
            return;
        }
    }
    panic!("Missing projectile lesson prompt");
}

pub(super) fn hit_target(w: &mut World, target: [f32; 3]) -> Result<()> {
    // Throw at close range so both heroes hit the STG50 cylinder
    // before hitting the backstop. Wait out the prior lesson's purge.
    let owner = usize::from(w.partner.is_some());
    for _ in 0..12 {
        step(w, 0);
    }
    crate::kurenai::coop_tests::place_hero(
        w,
        owner,
        glam::Vec3::from(target) + glam::Vec3::new(110., 90., 0.),
        std::f32::consts::FRAC_PI_2,
    );
    let mut pads = [Port::default(), Port::default()];
    for t in 0..=38 {
        pads[owner].update(Pad {
            buttons: match t {
                0 => RIGHT,
                1..=24 => TRIANGLE,
                _ => 0,
            },
            ..Default::default()
        });
        if w.partner.is_some() {
            w.tick_coop([&pads[0], &pads[1]], [Control::default(); 2], &mut || 7)?;
        } else {
            w.tick(&pads[0], Control::default(), &mut || 7)?;
        }
    }
    let shot = &w.mission.items.items[0];
    assert_eq!((shot.code, shot.owner), (10003, Some(owner)));
    assert_eq!(shot.body.flags & 0x80000, 0);
    step(w, 0);
    assert_ne!(w.mission.items.items[0].body.flags & 0x80000, 0);
    Ok(())
}

fn input(
    w: &mut World,
    pads: &mut [Port; 2],
    user: usize,
    tick: usize,
    cancel: bool,
) -> Result<()> {
    let buttons = match tick {
        0 => RIGHT,
        38 if cancel => R1 | TRIANGLE,
        1..=42 | 131..=172 => TRIANGLE,
        _ => 0,
    };
    pads[user].update(Pad {
        buttons,
        ..Default::default()
    });
    if w.partner.is_some() {
        pads[1 - user].update(Pad {
            buttons: if (18..90).contains(&tick) {
                TRIANGLE
            } else {
                0
            },
            ..Default::default()
        });
        w.tick_coop([&pads[0], &pads[1]], [Control::default(); 2], &mut || 7)
    } else {
        w.tick(&pads[0], Control::default(), &mut || 7)
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_tutorial_early_throw() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let lesson = assets.tutorial()?.lessons[2];
    let prompt = lesson.first + lesson.pages;
    for (user, coop) in [(0, false), (0, true), (1, true)] {
        let mut mission = Mission::new(32, 1);
        mission.mode = GameMode::Tutorial;
        let mut w = World::load(
            &assets,
            Hero::Rin,
            0,
            mission,
            0,
            &Rack::from_save([-1; 100]),
        )?;
        if coop {
            w.enable_coop(&assets, 0)?;
        }
        w.tutorial.as_mut().unwrap().configure(&Progress::default());
        for _ in 0..48 {
            step(&mut w, 0);
        }
        step(&mut w, DOWN);
        step(&mut w, DOWN);
        start_lesson(&mut w, prompt);

        // Re-enter the same resident area. Cleanup of the old item tasks
        // still runs after player control returns in the new lesson.
        step(&mut w, START);
        for _ in 0..300 {
            step(&mut w, 0);
            if !w.show_hud && page(&w, COMMON + 2) {
                break;
            }
        }
        start_lesson(&mut w, prompt);
        assert_eq!(w.mission.items.delete_timer, 6);
        let mut pads = Default::default();
        for t in 0..=3 {
            input(&mut w, &mut pads, user, t, false)?;
        }
        let hero = |world: &World| {
            let p = if user == 0 {
                &world.player
            } else {
                &world.partner.as_ref().unwrap().player
            };
            (p.item.held, p.actor.inventory.count(0x2713))
        };
        let (slot, ammo) = hero(&w);
        let slot = slot.unwrap();
        assert_eq!(ammo, 14);
        assert!(w.mission.items.item(slot).is_none());
        let resume = world_state(&w)?;
        let replay = |w: &mut World, cancel: bool| -> Result<()> {
            let mut pads = pads.clone();
            for t in 4..=186 {
                input(w, &mut pads, user, t, cancel)?;
                if (20..=69).contains(&t) {
                    assert!(w.mission.items.items.iter().all(|i| i.code != 0x2713));
                    if coop {
                        let hook = w.mission.items.item(slot).unwrap();
                        assert_eq!((hook.code, hook.owner), (0x2710, Some(1 - user)));
                        assert_eq!(hook.body.flags & 0x1008, 0x1000);
                    }
                }
                if t == 114 {
                    assert_eq!(hero(w), (None, 14 + u8::from(cancel)));
                    assert!(w.mission.items.item(slot).is_none());
                }
            }
            let shot = w.mission.items.item(slot).unwrap();
            assert_eq!((shot.code, shot.owner), (0x2713, Some(user)));
            assert_eq!(shot.body.flags & 0x1000, 0);
            assert_eq!(hero(w), (None, 13 + u8::from(cancel)));
            Ok(())
        };
        replay(&mut w, false)?;
        let end = world_state(&w)?;
        w.restore(resume.decode::<WorldSnapshot>()?)?;
        replay(&mut w, false)?;
        compare(&w, &end, 32, 186)?;
        if coop {
            w.restore(resume.decode::<WorldSnapshot>()?)?;
            replay(&mut w, true)?;
        }
    }
    Ok(())
}
