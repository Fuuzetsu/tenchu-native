use super::{Control, Hero, Pad, Port, Vec3, World, party};
use crate::kurenai::checkpoint_tests::world_state;
use tenchu_assets::Result;
use tenchu_kurenai::{
    camera::Camera,
    checkpoint::WorldSnapshot,
    game::Screen,
    input::{Pulse, R1},
    mission::HitEvent,
    particles::render::{self, Blend, Primitive, Texture},
    player::Player,
    projection::Projection,
    world::ActorEdit,
};

pub(super) fn advance(w: &mut World, rider: usize, port: &Port) -> Result<()> {
    if w.partner.is_some() {
        let idle = Port::default();
        let mut ports = [&idle; 2];
        ports[rider] = port;
        w.tick_coop(ports, [Control::default(); 2], &mut || 7)
    } else {
        w.tick(port, Control::default(), &mut || 7)
    }
}

pub(super) fn setup(ep: u8, coop: bool) -> Result<World> {
    let mut w = party(ep, false, 0, Hero::for_episode(ep).unwrap(), coop);
    for _ in 0..8 {
        advance(&mut w, 0, &Port::default())?;
    }
    w.mission.game.flags = 0;
    Ok(w)
}

pub(super) fn face(w: &mut World, rider: usize, yaw: f32) {
    let p = if rider == 0 {
        &mut w.player
    } else {
        &mut w.partner.as_mut().unwrap().player
    };
    p.actor.rotation.y = yaw;
    p.model.set_direction(p.actor.rotation);
}

pub(super) fn spear_shadow(w: &World, camera: Projection, viewer: Vec3, alpha: u8) -> bool {
    let mut found = false;
    render::draw(w, camera, viewer, |texture, blend, primitive| {
        if let (Texture::Solid, Blend::Alpha, Primitive::Quad(v)) = (texture, blend, primitive)
            && v.iter().all(|p| p.color == [0, 0, 0, alpha])
        {
            found = true;
        }
    });
    found
}

pub(super) fn actor(w: &World, rider: usize) -> (&Player, &Camera) {
    if rider == 0 {
        (&w.player, &w.camera)
    } else {
        let p = w.partner.as_ref().unwrap();
        (&p.player, &p.camera)
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_pit_lance_after_ledge_release() -> Result<()> {
    for (ep, coop, rider, trap) in [
        (9, false, 0, 0),
        (10, true, 0, 1),
        (9, true, 1, 0),
        (10, true, 1, 1),
    ] {
        let mut w = setup(ep, coop)?;
        w.mission.difficulty = 0;
        // The early arrival in 9 prevents rearming. In 10 let the lance
        // fire before the panel breaks and face the camera toward its tip.
        if ep == 10 {
            for _ in 0..24 {
                advance(&mut w, rider, &Port::default())?;
            }
            face(&mut w, rider, -std::f32::consts::FRAC_PI_2);
        }
        let position = Vec3::new(500. + 400. * f32::from(trap), -1200., -3899.);
        w.edit_actor(rider, ActorEdit::Move(position))?;
        let group = w
            .stage
            .groups
            .iter()
            .position(|g| g.flags & 0x40 != 0 && g.object == 2 && g.index == trap)
            .unwrap();
        let board = |w: &World| {
            w.objects
                .models
                .iter()
                .find(|i| i.model == 15 + u32::from(trap))
                .map(|m| m.matrix.w_axis.y)
        };
        let mut port = Port::default();
        for field in 0..216 {
            let mut pad = Pad::default();
            if (100..104).contains(&field) {
                pad.left = [127, 255];
            }
            port.update(pad);
            advance(&mut w, rider, &port)?;
            assert_eq!(w.stage.groups[group].flags & 0x10 != 0, field >= 60);
            let (hero, camera) = actor(&w, rider);
            match field {
                0 => assert!(w.mission.hit_events.contains(&HitEvent::Rumble {
                    pulse: Pulse::Trap,
                    port: rider as u8,
                    small: 1,
                    large: 100,
                    frames: 15,
                })),
                59 => assert_eq!(board(&w), Some(-1190.)),
                60 => {
                    assert_eq!(board(&w), Some(-1140.));
                    assert!(
                        w.mission
                            .hit_events
                            .iter()
                            .any(|e| matches!(e, HitEvent::PositionSound(3156, _)))
                    );
                }
                99 => assert_eq!(hero.actor.action, 0x1a),
                100 => assert_eq!(hero.actor.action, 0x1b),
                112 => {
                    assert!(hero.actor.pitfall && w.mission.combat.players[rider].is_none());
                    assert_eq!(hero.camera_action, 22);
                    let spear = w
                        .mission
                        .items
                        .items
                        .iter()
                        .find(|i| i.code == 0x2781)
                        .unwrap();
                    let visible = |viewer| {
                        w.item_models(camera.view().eye, viewer)
                            .any(|m| m.id == spear.id)
                    };
                    assert!(visible(hero.actor.stage_position));
                    if ep == 10 {
                        assert!(hero.actor.life < 100.);
                        assert_eq!((spear.body.position.x, spear.alpha), (1130., 33.));
                        let projection = Projection::player(camera.view(), camera.focal());
                        assert!(spear_shadow(&w, projection, hero.actor.stage_position, 8));
                        assert!(!spear_shadow(
                            &w,
                            projection,
                            actor(&w, 1 - rider).0.actor.stage_position,
                            8
                        ));
                    }
                    if coop {
                        assert!(!visible(actor(&w, 1 - rider).0.actor.stage_position));
                    }
                }
                159 => assert!(board(&w).is_none()),
                215 => assert_eq!(w.mission.game.screen, Screen::Continue),
                _ => (),
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_wall_cameras_and_midturn_exit() -> Result<()> {
    // Approach each wall with the regular R1 attachment. Scene 1 holds
    // still. Scenes 2 through 8 decelerate over 59 increments in EC.BIN.
    for (ep, coop, rider, model, scene, position, pivot) in [
        (
            7,
            false,
            0,
            30,
            1,
            Vec3::new(13400., -2000., -1300.),
            Vec3::new(13355., -2100., -1300.),
        ),
        (
            9,
            true,
            1,
            4,
            3,
            Vec3::new(200., -1500., -2910.),
            Vec3::new(200., -1600., -2955.),
        ),
        (
            10,
            true,
            0,
            5,
            5,
            Vec3::new(3520., -1500., -3300.),
            Vec3::new(3575., -1600., -3300.),
        ),
        (
            9,
            false,
            0,
            12,
            7,
            Vec3::new(4820., -2000., -1300.),
            Vec3::new(4875., -2100., -1300.),
        ),
    ] {
        let mut w = setup(ep, coop)?;
        let delta = pivot - position;
        face(&mut w, rider, delta.x.atan2(delta.z));
        w.edit_actor(rider, ActorEdit::Move(position))?;
        let axis = |w: &World| {
            w.objects
                .models
                .iter()
                .find(|m| m.model == model)
                .unwrap()
                .matrix
                .z_axis
                .truncate()
        };
        let begin = if ep == 7 { 48 } else { 15 };
        let mut port = Port::default();
        for n in 0..=begin + 105 {
            let buttons = if n < 22 { R1 } else { 0 };
            port.update(Pad {
                buttons,
                ..Default::default()
            });
            advance(&mut w, rider, &port)?;
            let (hero, camera) = actor(&w, rider);
            if coop {
                assert!(!actor(&w, 1 - rider).1.scripted());
            }
            if n == 0 {
                assert_eq!(hero.actor.action, 0x1c);
            }
            let elapsed = n - begin;
            assert_eq!(camera.scripted(), (0..105).contains(&elapsed));
            if !(0..105).contains(&elapsed) {
                continue;
            }
            let (id, frame) = if elapsed < 52 {
                (scene, elapsed)
            } else {
                (scene + 1, elapsed - 52)
            };
            let events = &w.data.camera.events;
            let (count, shot) = events.cuts[events.scenes[id].start];
            assert_eq!((count, shot.move_frames), (120, 60));
            let blend = if id == 1 {
                0.
            } else {
                1. - (1. - frame as f32 / 59.).powi(2)
            };
            let at = |start: [f32; 3], end: [f32; 3]| Vec3::from(start).lerp(end.into(), blend);
            let view = camera.view();
            assert!(view.eye.abs_diff_eq(at(shot.start.eye, shot.end.eye), 0.01));
            assert!(
                view.target
                    .abs_diff_eq(at(shot.start.target, shot.end.target), 0.01)
            );
            if elapsed == 46 {
                let before = axis(&w);
                assert!(before.z.abs() < 0.1);
                let point = world_state(&w)?;
                w.mission.game.paused = true;
                advance(&mut w, rider, &port)?;
                assert_eq!(actor(&w, rider).1.view().eye, view.eye);
                assert_eq!(axis(&w), before);
                w.edit_actor(rider, ActorEdit::Move(position + Vec3::Z * 200.))?;
                assert_eq!(axis(&w), Vec3::Z);
                assert!(!actor(&w, rider).1.scripted());
                assert_eq!(w.streaming.gimmicks, 0x80000000);
                assert_eq!(w.mission.game.flags & 9, 0);
                w.restore(point.decode::<WorldSnapshot>()?)?;
                assert_eq!(axis(&w), before);
            }
        }
        assert_eq!(axis(&w), Vec3::Z);
        assert_eq!(w.streaming.gimmicks, 0x80000000);
        assert_eq!(w.mission.game.flags & 9, 0);
    }
    Ok(())
}
