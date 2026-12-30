//! Actor effects in the same Japanese rooms as the body visibility checks.
use super::{
    Assets, Result, World,
    screen_tests::{changed, check_views, draw, graphics},
    weather_tests::checkpoint,
};
use crate::kurenai::coop_tests::areas::standing_pair;
use glam::Vec3;
use tenchu_kurenai::{
    combat::weapon::Weapons,
    input::{Pad, Port, SQUARE, TRIANGLE},
    particles::Task,
    player::Control,
};

fn owner(w: &mut World, i: usize) -> &mut tenchu_kurenai::player::Player {
    if i == 0 {
        &mut w.player
    } else {
        &mut w.partner.as_mut().unwrap().player
    }
}

fn power(w: &mut World, i: usize) -> Result<()> {
    let inv = &mut owner(w, i).actor.inventory;
    assert!(inv.add(0x2712, 1));
    inv.selected = inv.active().iter().position(|s| s.item == 0x2712).unwrap() as i8;
    inv.cursor = inv.selected;
    w.mission.enemy_control = 1;
    let mut pad = Port::default();
    for field in 0..220 {
        pad.update(Pad {
            buttons: if field == 10 { TRIANGLE } else { 0 },
            ..Pad::default()
        });
        tick(w, i, &pad)?;
    }
    assert_eq!(
        w.mission.particles.tasks.iter().filter(|t| aura(t)).count(),
        10
    );
    Ok(())
}

fn tick(w: &mut World, i: usize, pad: &Port) -> Result<()> {
    let idle = Port::default();
    let mut pads = [&idle; 2];
    pads[i] = pad;
    w.tick_coop(pads, [Control::default(); 2], &mut || 7)
}

fn aura(task: &Task) -> bool {
    matches!(task, Task::Animation(a) if matches!(a.kind, 34 | 35))
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_room_effects() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut g = graphics()?;
    let target = g.gpu.capture_target([1280, 480]);
    for (name, ep, p, q, angle, open) in super::screen_tests::ROOM_PAIRS {
        for index in 0..2 {
            let mut points = [p, q].map(Vec3::from);
            points.swap(0, index);
            let mut w = standing_pair(ep, points, angle)?;
            let i = 1 - index;
            power(&mut w, i)?;
            let hero = if i == 0 {
                w.data.definition.hero
            } else {
                w.partner.as_ref().unwrap().data.definition.hero
            };
            for swing in [false, true] {
                if swing {
                    // Ayame's standing attack emits a layered sword ribbon.
                    if hero != super::Hero::Ayame {
                        continue;
                    }
                    let mut pad = Port::default();
                    for field in 0..=20 {
                        pad.update(Pad {
                            buttons: if field == 0 { SQUARE } else { 0 },
                            ..Pad::default()
                        });
                        tick(&mut w, i, &pad)?;
                    }
                }
                let state = checkpoint(&w)?;
                let action = if swing { "blade" } else { "aura" };
                let shot = format!("room-{name}-{action}-{index}");
                let scene = draw(&mut g, &assets, &w, &target, &shot)?;
                if swing {
                    owner(&mut w, i).weapons = Weapons::new(0)?;
                } else {
                    w.mission.particles.tasks.retain(|t| !aura(t));
                }
                let stripped = draw(&mut g, &assets, &w, &target, "")?;
                let diff = changed(&scene, &stripped);
                if open {
                    assert!(diff[index] > 0, "{shot} {diff:?}");
                } else {
                    assert_eq!(diff[index], 0, "{shot} {diff:?}");
                    assert!(diff[i] > 0, "{shot} {diff:?}");
                }
                w.restore(state.decode()?)?;
                check_views(&mut g, &assets, &w, &Default::default(), &scene)?;
                assert!(scene == draw(&mut g, &assets, &w, &target, "")?);
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_guard_room_lock_views() -> Result<()> {
    use crate::kurenai::coop_tests::areas::split_guard_room;
    use tenchu_kurenai::input::R2;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut g = graphics()?;
    let target = g.gpu.capture_target([1280, 480]);
    for moved in 0..2 {
        let mut w = split_guard_room(moved)?;
        w.mission.game.hidden = false;
        w.mission.game.fade.alpha = 0.;
        w.mission.master.precaution = 17;
        w.mission.pending_precaution = 17;
        let mut port = Port::default();
        for _ in 0..50 {
            port.update(Pad {
                buttons: R2,
                ..Default::default()
            });
            w.tick_coop([&port; 2], Default::default(), &mut || 7)?;
        }
        let scene = draw(&mut g, &assets, &w, &target, &format!("room-lock-{moved}"))?;
        check_views(&mut g, &assets, &w, &Default::default(), &scene)?;
        for gauge in [
            &mut w.mission.lock_gauge,
            &mut w.partner.as_mut().unwrap().lock_gauge,
        ] {
            gauge.alpha = 0;
        }
        let hidden = draw(&mut g, &assets, &w, &target, "")?;
        let diff = changed(&scene, &hidden);
        assert_eq!(diff[moved], 0, "{moved} {diff:?}");
        assert!(diff[1 - moved] > 300, "{moved} {diff:?}");
    }
    Ok(())
}
