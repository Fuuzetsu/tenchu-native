#[path = "cameras/movement.rs"]
mod movement;

use super::{Control, Hero, Pad, Port, Vec3, World, place_hero, rounds::arena_with_hero, step};
use crate::kurenai::checkpoint_tests::{compare, world_state};
use tenchu_assets::Result;
use tenchu_kurenai::{
    checkpoint::WorldSnapshot,
    input::{CIRCLE, L2, R2, R3},
    math::wrap,
    mission::HitEvent,
    save::Save,
};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_lock_camera_and_run_direction() -> Result<()> {
    for hero in [Hero::Rin, Hero::Ayame] {
        for (coop, lead_lock) in [(false, true), (false, false), (true, true), (true, false)] {
            let mut w = super::party(0, false, 0, hero, coop);
            let mut pads: [Port; 2] = Default::default();
            let mut save = Save::default();
            if coop {
                assert!(save.settings.remap(7, 5));
                save.settings.toggle_lock = true;
            }
            let control = Control {
                pad: save.settings.controls(),
                ..Default::default()
            };
            for field in 0..=40 {
                let turning = (12..26).contains(&field);
                for (i, pad) in pads.iter_mut().enumerate() {
                    let locked = lead_lock ^ (i != 0);
                    // Co-op swaps the physical triggers and taps lock twice.
                    let buttons = match (coop, locked) {
                        (true, true) if matches!(field, 12 | 26) => L2,
                        (false, false) if turning => L2,
                        (false, true) | (true, false) if turning => R2,
                        _ => 0,
                    };
                    pad.update(Pad {
                        buttons,
                        right: [if turning { 255 } else { 127 }, 127],
                        left: [127, if field >= 26 { 0 } else { 127 }],
                    });
                }
                if coop {
                    w.tick_coop([&pads[0], &pads[1]], [control; 2], &mut || 7)?;
                } else {
                    w.tick(&pads[0], control, &mut || 7)?;
                }
                if field == 25 {
                    let views = std::iter::once((&w.player, &w.camera))
                        .chain(w.partner.iter().map(|p| (&p.player, &p.camera)));
                    for (i, (p, camera)) in views.enumerate() {
                        if lead_lock ^ (i != 0) {
                            assert_eq!(p.input.buttons.held, R2);
                            assert_eq!(camera.yaw, p.model.rotation.y);
                        } else {
                            assert_eq!(p.input.buttons.held, L2);
                            assert!((camera.yaw - p.model.rotation.y - 0.4975).abs() < 0.001);
                        }
                    }
                }
            }
            // The following run reads the former eye-to-target direction.
            let actor = &w.player.actor;
            assert_eq!((actor.action, actor.motion), (3, 1));
            let z = if lead_lock { -7722.4 } else { -7712.8 };
            assert!((actor.position.z - z).abs() < 0.1);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_indoor_camera_views() -> Result<()> {
    let pad = Port::default();
    for hero in [Hero::Rin, Hero::Ayame] {
        let mut w = super::layout_hero(0, false, 0, hero);
        let modes = |w: &World| [w.camera.indoor, w.partner.as_ref().unwrap().camera.indoor];
        for _ in 0..12 {
            step(&mut w, &pad);
        }
        assert_eq!(modes(&w), [true; 2]);
        // A map callback still runs with the camera paused.
        w.mission.game.paused = true;
        for i in 0..2 {
            let eye = w.camera.view().eye;
            place_hero(&mut w, i, Vec3::new(3101., -1508., -7698.), 0.);
            place_hero(&mut w, i ^ 1, Vec3::new(2730., -1508., -7698.), 0.);
            step(&mut w, &pad);
            assert_eq!(modes(&w), [i != 0, i == 0]);
            assert_eq!(w.camera.view().eye, eye);
        }
        w.mission.game.paused = false;
        let saved = world_state(&w)?;
        for _ in 0..24 {
            step(&mut w, &pad);
        }
        let expected = world_state(&w)?;
        w.restore(saved.decode::<WorldSnapshot>()?)?;
        assert_eq!(modes(&w), [true, false]);
        for _ in 0..24 {
            step(&mut w, &pad);
        }
        compare(&w, &expected, 0, 24)?;
    }
    Ok(())
}

fn simultaneous_throws(lead: Hero) -> World {
    let mut w = arena_with_hero(34, lead);
    let mut angles = [0.; 2];
    for (i, yaw) in angles.iter_mut().enumerate() {
        let guard = &w.roster.get(i).unwrap().unit;
        *yaw = wrap(guard.model.angles.y + std::f32::consts::PI);
        let (x, z) = yaw.sin_cos();
        let pos = guard.actor.position + Vec3::new(x, 0., z) * 60.;
        place_hero(&mut w, i, pos, *yaw);
    }
    for _ in 0..56 {
        step(&mut w, &Port::default());
    }
    let mut ports: [Port; 2] = Default::default();
    for (i, camera) in [&w.camera, &w.partner.as_ref().unwrap().camera]
        .into_iter()
        .enumerate()
    {
        let (x, y) = (camera.view().yaw - angles[i]).sin_cos();
        ports[i].update(Pad {
            buttons: CIRCLE,
            left: [(127. + 127. * x) as u8, (127. + 127. * y) as u8],
            ..Default::default()
        });
    }
    w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)
        .unwrap();
    for _ in 57..=58 {
        step(&mut w, &Port::default());
    }
    let p = w.partner.as_ref().unwrap();
    assert_eq!(w.player.actor.offset_partner, Some(0x100));
    assert_eq!(p.player.actor.offset_partner, Some(0x101));
    assert!(w.camera.scripted() && p.camera.scripted());
    w
}

pub(crate) fn throw_handoff(lead: Hero) -> World {
    let mut w = simultaneous_throws(lead);
    for _ in 59..=144 {
        step(&mut w, &Port::default());
    }
    w
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_tech_camera_handoff() -> Result<()> {
    for (lead, ayame) in [(Hero::Ayame, 0), (Hero::Rin, 1)] {
        let mut w = throw_handoff(lead);
        // Ayame releases her camera while Rin is still throwing the other guard.
        let handoff = world_state(&w)?;
        let finish = |w: &mut World| {
            let fade = &w.mission.game.fade;
            assert_eq!(fade.view_alpha(ayame).round(), 119.);
            assert_eq!(fade.view_alpha(1 - ayame), 0.);
            assert!(
                w.mission
                    .hit_events
                    .contains(&HitEvent::KillPlayerTechCamera {
                        player: ayame,
                        mode: 0x20000000,
                    })
            );
            for _ in 145..=202 {
                let cameras = [
                    w.camera.scripted(),
                    w.partner.as_ref().unwrap().camera.scripted(),
                ];
                assert!(!cameras[ayame] && cameras[1 - ayame]);
                step(w, &Port::default());
            }
            assert!(!w.camera.scripted() && !w.partner.as_ref().unwrap().camera.scripted());
            assert_eq!(w.mission.camera_flags & 0x14, 0);
            let fade = &w.mission.game.fade;
            assert_eq!(fade.view_alpha(1 - ayame).round(), 119.);
            assert_eq!(fade.view_alpha(ayame), 0.);
            assert!(
                w.mission
                    .hit_events
                    .contains(&HitEvent::KillPlayerTechCamera {
                        player: 1 - ayame,
                        mode: 0x20000000,
                    })
            );
        };
        finish(&mut w);
        let end = world_state(&w)?;
        w.restore(handoff.decode::<WorldSnapshot>()?)?;
        finish(&mut w);
        compare(&w, &end, 34, 202)?;

        // Both players can toggle their weapons before Rin's fade ends.
        for _ in 203..=208 {
            step(&mut w, &Port::default());
        }
        w.mission.practice.actions.sheathing.controls.enabled = true;
        let mut port = Port::default();
        port.update(Pad {
            buttons: R3,
            ..Default::default()
        });
        w.tick_coop([&port; 2], [Control::default(); 2], &mut || 7)?;
        assert_eq!(w.mission.weapon_display(ayame), Some(false));
        assert_eq!(w.mission.weapon_display(1 - ayame), Some(true));
        let both = world_state(&w)?;
        for _ in 210..=218 {
            step(&mut w, &Port::default());
        }
        assert_eq!(w.mission.game.fade.alpha, 0.);
        w.restore(both.decode::<WorldSnapshot>()?)?;
        // Practice options are supplied by the host after loading.
        w.mission.practice.actions.sheathing.controls.enabled = true;
        assert_eq!(w.mission.weapon_display(ayame), Some(false));
        assert_eq!(w.mission.weapon_display(1 - ayame), Some(true));
        assert_eq!(w.mission.game.fade.view_alpha(ayame), 0.);
        assert_eq!(w.mission.game.fade.view_alpha(1 - ayame).round(), 60.);
        compare(&w, &both, 34, 209)?;
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_unlinked_drowning_cameras() {
    let water = [
        Vec3::new(10462.5, -919., -9162.5),
        Vec3::new(9462.5, -919., -9337.5),
    ];
    for first in [0, 1] {
        let mut w = super::load(0, false);
        for t in 0..=135 {
            if t == 18 || t == 23 {
                let owner = if t == 18 { first } else { 1 - first };
                let player = if owner == 0 {
                    &mut w.player
                } else {
                    &mut w.partner.as_mut().unwrap().player
                };
                player.actor.life = 0.;
                place_hero(&mut w, owner, water[owner], 0.);
            }
            step(&mut w, &Port::default());
            let (actor, mode) = match t {
                19 => (first, 38),
                24 => (1 - first, 38),
                130 => (first, 41),
                135 => (1 - first, 41),
                _ => continue,
            };
            let m = &w.mission;
            assert!(m.combat.players[actor].is_none());
            assert!(m.hit_events.contains(&HitEvent::TechCamera {
                actor,
                target: None,
                action: 0x5e,
                mode,
            }));
            let cameras = [
                w.camera.scripted(),
                w.partner.as_ref().unwrap().camera.scripted(),
            ];
            assert!(cameras[first]);
            assert_eq!(cameras[1 - first], t >= 24);
            assert!(!m.hit_events.iter().any(|event| matches!(
                event,
                HitEvent::KillPlayerTechCamera { .. } | HitEvent::KillTechCamera(_)
            )));
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_substitution_camera() -> Result<()> {
    for lead in [Hero::Rin, Hero::Ayame] {
        for (owner, revival) in [(0, 419), (1, 420)] {
            let mut baseline = super::layout_hero(0, false, 0, lead);
            let mut w = super::layout_hero(0, false, 0, lead);
            let mut ports = [Port::default(), Port::default()];
            for t in 0..=revival + 1 {
                if t == 12 {
                    let hero = if owner == 0 {
                        &mut w.player
                    } else {
                        &mut w.partner.as_mut().unwrap().player
                    };
                    assert!(hero.actor.inventory.add(10036, 1));
                    hero.actor.life = 0.;
                    hero.actor.change_action(0x20);
                }
                // The surviving hero pans throughout the revival. Snapping the
                // damped camera to the new target changes this trajectory.
                ports[1 - owner].update(Pad {
                    right: [222, 127],
                    ..Default::default()
                });
                for world in [&mut baseline, &mut w] {
                    world.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)?;
                }
                let view = |world: &World| {
                    if owner == 1 {
                        world.camera.view()
                    } else {
                        world.partner.as_ref().unwrap().camera.view()
                    }
                };
                assert_eq!(view(&w).eye, view(&baseline).eye, "owner {owner} tick {t}");
                if t == revival {
                    assert!(w.mission.hit_events.contains(&HitEvent::RenewPlayerCamera {
                        player: owner,
                        mode: 0
                    }));
                    assert_eq!(w.mission.clash_plates_for(owner).count(), 2);
                    assert_eq!(w.mission.clash_plates_for(1 - owner).count(), 0);
                }
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_item_quakes() -> Result<()> {
    use tenchu_kurenai::{input::TRIANGLE, projection::Projection, world::ActorEdit};
    for (item, owner, near) in [
        (0x2715, 1, false),
        (0x2715, 0, true),
        (0x2738, 0, false),
        (0x2738, 1, true),
    ] {
        let mut w = super::load(0, false);
        let mut ports = [Port::default(), Port::default()];
        for _ in 0..12 {
            step(&mut w, &Port::default());
        }
        w.mission.game.flags = 0;
        w.mission.enemy_control = 1;
        if !near {
            w.edit_actor(
                1 - owner,
                ActorEdit::Move(Vec3::new(3487.5, -1300., -1487.5)),
            )?;
        }
        let bag = if owner == 0 {
            &mut w.player.actor.inventory
        } else {
            &mut w.partner.as_mut().unwrap().player.actor.inventory
        };
        assert!(bag.add(item, 1));
        bag.selected = bag.active().iter().position(|s| s.item == item).unwrap() as i8;
        let blast = if item == 0x2715 { 334 } else { 36 - owner };
        for t in 0..=blast {
            ports[owner].update(Pad {
                buttons: if t == 0 { TRIANGLE } else { 0 },
                ..Default::default()
            });
            w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || {
                32768
            })?;
        }
        for i in [0, 1] {
            let (view, center, roll) = w.sky_camera(i, None);
            assert_eq!(center.y, if i == owner || near { 2054. } else { 2048. });
            assert_eq!(center.x, 2048.);
            let p = w.projection_for(i);
            assert_eq!(
                p.matrix,
                Projection::camera(view, p.focal_length, center, roll).matrix
            );
        }
        if item == 0x2715 && owner == 1 {
            let resume = world_state(&w)?;
            let advance = |w: &mut World| {
                for _ in 0..16 {
                    step(w, &Port::default());
                }
            };
            advance(&mut w);
            let next = world_state(&w)?;
            w.restore(resume.decode::<WorldSnapshot>()?)?;
            assert_eq!(w.sky_camera(1, None).1.y, 2054.);
            advance(&mut w);
            compare(&w, &next, 0, 350)?;
        }
    }
    Ok(())
}

#[test]
fn legacy_quake_records() {
    use tenchu_kurenai::camera::Quake;
    // Pre-extension Option<Oscillation>, inactive and a zero-position bomb.
    let off: &[u8] = &[0, 0, 0, 0, 69, 0, 0, 0, 69, 0, 0, 0, 0, 0];
    let active: &[u8] = &[
        1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 69, 0, 0, 0, 69, 0, 0, 0, 0, 1, 0, 0, 192,
        64, 0, 0, 128, 63, 51, 51, 179, 62, 100, 1, 0, 54, 250, 142, 60, 54, 250, 142, 60, 4,
    ];
    for (encoded, expected) in [(off, 2048.), (active, 2054.)] {
        let mut q = postcard::from_bytes::<Quake>(encoded).unwrap();
        assert_eq!(postcard::to_allocvec(&q).unwrap(), encoded);
        q.tick(&mut Default::default(), &mut || 0);
        assert_eq!(q.center.y, expected);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_legacy_tech_camera_command() -> Result<()> {
    let mut w = simultaneous_throws(Hero::Rin);
    let reset = postcard::from_bytes(&[12, 1]).unwrap();
    assert_eq!(reset, HitEvent::RenewCamera(1));
    w.mission.hit_events = vec![reset];
    w.camera.tick(
        (&w.player, &w.roster),
        &w.data.camera,
        &w.stage,
        &Port::default(),
        &mut w.mission,
        &mut || 7,
    )?;
    assert_eq!(w.camera.reset & 3, 3);
    // Older checkpoints stored the direct KillTechCamera(0) as variant nine.
    let legacy = postcard::from_bytes(&[9, 0]).unwrap();
    assert_eq!(legacy, HitEvent::KillTechCamera(0));
    w.mission.hit_events = vec![legacy];
    w.camera.tick(
        (&w.player, &w.roster),
        &w.data.camera,
        &w.stage,
        &Port::default(),
        &mut w.mission,
        &mut || 7,
    )?;
    assert!(!w.camera.scripted());
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_hook_into_story() -> Result<()> {
    use tenchu_kurenai::{
        camera::Camera,
        cutscene::Phase,
        input::{START, TRIANGLE},
        world::ActorEdit,
    };
    for hero in [Hero::Rin, Hero::Ayame] {
        let mut w = super::layout_hero(0, true, 0, hero);
        for _ in 0..12 {
            step(&mut w, &Port::default());
        }
        w.mission.game.flags = 0;
        w.mission.enemy_control = 1;
        place_hero(&mut w, 1, Vec3::new(7512.5, -1400., -6812.5), 0.);
        let p = w.partner.as_mut().unwrap();
        p.camera = Camera::new(&p.player, &p.data.camera);
        let bag = &mut p.player.actor.inventory;
        if bag.count(0x2710) == 0 {
            assert!(bag.add(0x2710, 1));
        }
        bag.selected = bag.active().iter().position(|s| s.item == 0x2710).unwrap() as i8;
        let mut lead = Port::default();
        let mut partner = Port::default();
        let mut hook = None;
        for t in 0..=204 {
            if t == 50 {
                // The lead enters the boss trigger while the partner aims.
                w.edit_actor(0, ActorEdit::Move(Vec3::new(8200., -1401., -6750.)))?;
            }
            lead.update(Pad {
                buttons: if t == 195 { START } else { 0 },
                ..Default::default()
            });
            partner.update(Pad {
                buttons: if t < 60 { TRIANGLE } else { 0 },
                ..Default::default()
            });
            w.tick_coop([&lead, &partner], [Control::default(); 2], &mut || 7)?;

            let p = w.partner.as_ref().unwrap();
            let c = &p.player;
            let scene = w.story.as_ref().unwrap().director.phase;
            match t {
                50 => {
                    assert_eq!(scene, Phase::Waiting);
                    assert_ne!(w.mission.game.cutscene_status & 0x200, 0);
                    assert_eq!(c.actor.action, 0x61);
                }
                122 => {
                    assert_eq!(scene, Phase::ReadSound);
                    assert!(p.visible);
                    assert_eq!((c.actor.action, c.camera_action), (0x64, 0x13));
                    hook = c.item.held;
                    let item = w.mission.items.item(hook.unwrap()).unwrap();
                    assert!(!item.rope_points().is_empty());
                }
                123 => {
                    assert!(!p.visible);
                    assert_eq!((c.actor.action, c.camera_action), (1, 0));
                    let item = w.mission.items.item(hook.unwrap()).unwrap();
                    assert_ne!(item.body.flags & 8, 0);
                    assert!(item.rope_points().is_empty());
                }
                150 => {
                    assert_eq!(scene, Phase::Playing);
                    assert!(w.mission.items.item(hook.unwrap()).is_none());
                }
                204 => {
                    assert!(p.visible);
                    assert_eq!(w.mission.game.episode_step, 3);
                    assert!(c.actor.position.distance(w.player.actor.position) < 150.);
                }
                _ => (),
            }
        }
    }
    Ok(())
}
