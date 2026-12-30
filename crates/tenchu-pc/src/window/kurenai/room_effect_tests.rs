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

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_stage_effects() -> Result<()> {
    use tenchu_kurenai::particles::render::Room;
    for (name, ep, p, q, angle, _) in super::screen_tests::ROOM_PAIRS {
        for index in 0..2 {
            let mut points = [p, q].map(Vec3::from);
            points.swap(0, index);
            let mut w = standing_pair(ep, points, angle)?;
            for paused in [false, true] {
                w.mission.game.paused = paused;
                let frames = |camera: usize, preview| {
                    Room {
                        camera,
                        preview,
                        ..Default::default()
                    }
                    .stage_frames(&w)
                    .map(|(k, p, _)| (k, p))
                    .collect::<Vec<_>>()
                };
                let local = frames(index, false);
                let remote = frames(1 - index, false);
                let all = frames(index, true);
                assert_eq!(all, frames(1 - index, true));
                assert!(all.iter().all(|f| local.contains(f) || remote.contains(f)));
                let count = |kind| {
                    [&local, &remote, &all].map(|v| v.iter().filter(|f| f.0 == kind).count())
                };
                match name {
                    "castle" => {
                        assert_eq!(count(9), [24, 0, 24]);
                        assert_eq!(count(198), [6, 0, 6]);
                        assert_eq!(count(214), [0, 3, 3]);
                    }
                    "passage" => assert_eq!(count(198), [0, 6, 6]),
                    "alley" => {
                        // 94 Andon candidates share 64 tasks. The lead
                        // search fills its part of the bank first.
                        assert_eq!(count(214), [[61, 3, 64], [31, 33, 64]][index]);
                        assert_eq!(count(9), [0, 19, 19]);
                    }
                    "yard" => {
                        assert_eq!(count(198), [5, 5, 10]);
                        assert_eq!(count(53), [15, 45, 60]);
                        assert_eq!(count(192), [0, 2, 2]);
                    }
                    "seam" => {
                        // Three of the twelve torches belong to both areas.
                        assert_eq!(count(1), [6, 9, 12]);
                        assert_eq!(count(302), [10; 3]);
                    }
                    "door" => {
                        assert_eq!(local, all);
                        assert_eq!(remote, all);
                    }
                    _ => unreachable!(),
                }
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_coop_stage_effects_mist() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut g = graphics()?;
    let target = g.gpu.capture_target([1280, 480]);
    for index in 0..2 {
        let mut w = yard(index)?;
        let state = checkpoint(&w)?;
        let scene = draw(
            &mut g,
            &assets,
            &w,
            &target,
            &format!("partner-yard-{index}"),
        )?;
        w.restore(state.decode()?)?;
        assert!(scene == draw(&mut g, &assets, &w, &target, "")?);
        check_views(&mut g, &assets, &w, &Default::default(), &scene)?;
        // Suppress only the seven layers from the remote type 15 group.
        for kind in [191, 192, 211, 212, 213] {
            w.data.effects[kind].primitive = u8::MAX;
        }
        let stripped = draw(&mut g, &assets, &w, &target, "")?;
        let diff = changed(&scene, &stripped);
        assert_eq!(diff[index], 0, "{index} {diff:?}");
        assert!(diff[1 - index] > 0, "{index} {diff:?}");
    }
    Ok(())
}

fn yard(index: usize) -> Result<World> {
    let (_, ep, p, q, angle, _) = super::screen_tests::ROOM_PAIRS
        .iter()
        .find(|f| f.0 == "yard")
        .copied()
        .unwrap();
    let mut points = [p, q].map(Vec3::from);
    points.swap(0, index);
    standing_pair(ep, points, angle)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_coop_stage_effects_feet() -> Result<()> {
    use tenchu_kurenai::particles::render::splashes;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut g = graphics()?;
    let target = g.gpu.capture_target([1280, 480]);
    for index in 0..2 {
        let mut w = yard(index)?;
        let mut port = Port::default();
        for _ in 0..30 {
            port.update(Pad {
                left: [128, 0],
                ..Default::default()
            });
            tick(&mut w, 1 - index, &port)?;
            if splashes(&w).any(|(_, age, k)| age == 7 && k == 38) {
                break;
            }
        }
        let (at, age, kind) = splashes(&w).next().unwrap();
        assert_eq!((at.y, age, kind), (-155., 7, 38));
        let scene = draw(&mut g, &assets, &w, &target, &format!("room-feet-{index}"))?;
        check_views(&mut g, &assets, &w, &Default::default(), &scene)?;
        g.options.effects.splashes = true;
        let modern = draw(
            &mut g,
            &assets,
            &w,
            &target,
            &format!("room-feet-{index}-spray"),
        )?;
        g.options.effects.splashes = false;
        w.mission
            .particles
            .tasks
            .retain(|t| !matches!(t,Task::Animation(a) if matches!(a.kind,38|41)));
        let stripped = draw(&mut g, &assets, &w, &target, "")?;
        for diff in [changed(&scene, &stripped), changed(&scene, &modern)] {
            assert_eq!(diff[index], 0, "{index} {diff:?}");
            assert!(diff[1 - index] > 0, "{index} {diff:?}");
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_coop_stage_effects_lamp() -> Result<()> {
    use tenchu_kurenai::particles::render::Room;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut g = graphics()?;
    let target = g.gpu.capture_target([1280, 480]);
    for (ep, p, lamp, layers) in [
        (
            7,
            [[4460., -1300., -10010.], [4275., -1300., -9825.]],
            [4200., -1407., -9901.],
            1,
        ),
        (
            11,
            [[2980., -1300., -7605.], [3350., -1300., -7605.]],
            [3397., -1461., -7500.],
            1,
        ),
        (
            15,
            [[7605., -1899., -15005.], [7605., -1900., -14635.]],
            [7559., -2054., -14712.],
            2,
        ),
    ] {
        let mut points = p.map(Vec3::from);
        for index in 0..2 {
            points.swap(0, index);
            let w = standing_pair(ep, points, 0.27)?;
            let count = |camera| {
                Room {
                    camera,
                    ..Default::default()
                }
                .stage_frames(&w)
                .filter(|f| f.1 == Vec3::from(lamp))
                .count()
            };
            assert_eq!(count(index), 0);
            assert_eq!(count(1 - index), layers);
            let scene = draw(
                &mut g,
                &assets,
                &w,
                &target,
                &format!("room-flame-ep{ep}-{index}"),
            )?;
            check_views(&mut g, &assets, &w, &Default::default(), &scene)?;
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_partner_gate_fade() -> Result<()> {
    use super::Hero;
    use tenchu_kurenai::{input::START, mission::Mission, save::Save, world::ActorEdit};

    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let save = Save::default();
    let mut w = save.loadout(Hero::for_episode(7).unwrap()).load_world(
        &assets,
        0,
        Mission::new(7, 1),
        &save,
    )?;
    w.enable_coop(&assets, 0)?;
    let mut pad = Port::default();
    for field in 0..63 {
        pad.update(Pad {
            buttons: if field % 4 == 1 { START } else { 0 },
            ..Pad::default()
        });
        tick(&mut w, 0, &pad)?;
    }
    // STG03 gate 81 installs the eastern bank for the two arrivals.
    w.player.actor.rotation.y = -std::f32::consts::FRAC_PI_2;
    w.player.model.set_direction(w.player.actor.rotation);
    w.edit_actor(0, ActorEdit::Move(Vec3::new(4310., -1300., -9770.)))?;
    for _ in 0..60 {
        tick(&mut w, 0, &Port::default())?;
        if w.mission.game.stage_read_status == 0x4000 {
            break;
        }
    }
    assert_eq!(w.mission.game.stage_read_status, 0x4000);
    assert_eq!(
        w.player.actor.position,
        Vec3::from(w.streaming.plan.routes[1].warp.position)
    );
    let mut g = graphics()?;
    let target = g.gpu.capture_target([1280, 480]);
    for first in [true, false] {
        assert!(w.mission.game.fade.alpha < 128.);
        assert_eq!(w.mission.game.fade.models_hidden(), first);
        let name = if first { "gate-first" } else { "gate-next" };
        let image = draw(&mut g, &assets, &w, &target, name)?;
        check_views(&mut g, &assets, &w, &Default::default(), &image)?;
        let super::Scene::Stage(stage) = &g.scene else {
            unreachable!()
        };
        let casters = super::lights::caster_rooms(&g.options, &w, &stage.scene);
        assert_eq!(casters.is_empty(), first);
        let active = std::mem::take(&mut w.streaming.resident);
        let empty = draw(&mut g, &assets, &w, &target, "")?;
        w.streaming.resident = active;
        let delta = changed(&image, &empty);
        if first {
            assert_eq!(delta, [0, 0]);
        } else {
            assert!(delta.into_iter().all(|n| n > 100_000), "{delta:?}");
        }
        tick(&mut w, 0, &Port::default())?;
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_coop_stage_cloth() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut g = graphics()?;
    let target = g.gpu.capture_target([1280, 480]);
    for index in 0..2 {
        // Isolate the two masks on opposite sides of the STG03 wall.
        // The first placement exposes the back of the gate in the camera.
        let mut points = [
            Vec3::new(7413., -970., -9680.),
            Vec3::new(6713., -1500., -12130.),
        ];
        points.swap(0, index);
        let mut w = standing_pair(7, points, 0.)?;
        w.mission.enemy_control = 1;
        let mut pad = Port::default();
        for _ in 0..24 {
            pad.update(Pad {
                right: [127, 255],
                ..Default::default()
            });
            tick(&mut w, index, &pad)?;
        }
        let state = checkpoint(&w)?;
        let split = draw(&mut g, &assets, &w, &target, &format!("panels-{index}"))?;
        check_views(&mut g, &assets, &w, &Default::default(), &split)?;
        assert!(state.bytes()? == checkpoint(&w)?.bytes()?);
        // Remove just SSP panel group 1. It hangs in the far courtyard
        // seen in the local view and has no supports in the opposite room.
        let mask = std::mem::take(&mut w.display.environment.cloth[1].visibility);
        assert_eq!(mask, 8);
        let empty = draw(&mut g, &assets, &w, &target, "")?;
        let delta = changed(&split, &empty);
        w.display.environment.cloth[1].visibility = mask;
        w.restore(state.decode()?)?;
        assert!(split == draw(&mut g, &assets, &w, &target, "")?);
        assert_eq!(delta[index], 0, "{delta:?}");
        assert!(delta[1 - index] > 100, "{delta:?}");
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_cloth_across_passage() -> Result<()> {
    use tenchu_kurenai::{input::R1, particles::render::Room};

    let gate = Vec3::new(7720., -1899., -15150.);
    let tunnel = Vec3::new(9950., -1400., -15260.);
    let delta = tunnel - gate;
    let angle = std::f32::consts::PI - delta.x.atan2(delta.z);
    for rider in 0..2 {
        let mut points = [tunnel, gate];
        points.swap(0, rider);
        let mut w = standing_pair(15, points, angle)?;
        let counts = |w: &World, camera, preview| {
            let room = Room {
                camera,
                preview,
                ..Default::default()
            };
            let mut triangles = [0; 5];
            w.objects.cloth.draw_in(
                &w.display.environment.cloth,
                room.stage_areas(w),
                |i, _, _| triangles[i] += 1,
            );
            triangles
        };
        assert_eq!(counts(&w, rider, true), [0; 5]);
        let mut pad = Port::default();
        for _ in 0..36 {
            pad.update(Pad {
                buttons: R1,
                left: [127, 1],
                ..Default::default()
            });
            tick(&mut w, rider, &pad)?;
        }
        let exit = Vec3::from(w.streaming.plan.routes[1].warp.position);
        assert_eq!(owner(&mut w, rider).actor.position, exit);
        // STG07's two active groups have 3 and 7 pairs of strips.
        // Stay on the far side while the gate camera remains outside.
        for paused in [false, true] {
            w.mission.game.paused = paused;
            tick(&mut w, rider, &pad)?;
            assert_eq!(counts(&w, rider, false), [42, 98, 0, 0, 0]);
            assert_eq!(counts(&w, 1 - rider, false), [0; 5]);
            assert_eq!(counts(&w, 1 - rider, true), [42, 98, 0, 0, 0]);
        }
    }
    Ok(())
}
