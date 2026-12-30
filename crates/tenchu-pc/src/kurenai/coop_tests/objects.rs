use super::{Port, Vec3, World, load, step};
use crate::rewind::{Recorder, Snapshot};
use tenchu_assets::Result;
use tenchu_kurenai::{checkpoint::WorldSnapshot, world::ActorEdit};

fn capture(world: &World) -> Result<Snapshot> {
    let mut recorder = Recorder::default();
    world.capture(&mut recorder)?;
    recorder.finish()
}

fn active_torch(w: &World) -> Vec3 {
    let mut flames = w
        .mission
        .combat
        .targets
        .iter()
        .filter(|o| o.strike.id == 55000);
    let point = flames.next().unwrap().position;
    assert!(flames.next().is_none());
    point
}

fn flames(w: &World, kind: u16) -> Vec<Vec3> {
    w.mission
        .particles
        .stage
        .frames(&w.display.environment, false)
        .filter(|&(k, _, _)| k == kind)
        .map(|(_, p, _)| p)
        .collect()
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_torches() -> Result<()> {
    let mut w = load(0, false);
    let port = Port::default();
    for _ in 0..8 {
        step(&mut w, &port);
    }
    // Both heroes start in the same region. There is a single task per
    // flame, with one hit cylinder rotating across the three positions.
    let near = flames(&w, 1);
    assert_eq!(near.len(), 3);
    let remote = Vec3::new(12801., -1758., -3018.);
    w.edit_actor(1, ActorEdit::Move(remote))?;
    for _ in 0..3 {
        step(&mut w, &port);
    }
    let all = flames(&w, 1);
    assert_eq!(all.len(), 10);
    assert!(near.iter().all(|p| all.contains(p)));
    assert!(all.contains(&remote));
    assert_eq!(active_torch(&w), remote);
    assert!(
        w.display
            .lights
            .iter()
            .all(|l| l.position != remote.to_array())
    );
    let life = |w: &World| w.partner.as_ref().unwrap().player.actor.life;
    let before = life(&w);
    w.mission.game.paused = true;
    for _ in 0..2 {
        step(&mut w, &port);
    }
    assert_eq!(active_torch(&w), remote);
    assert_eq!(life(&w), before);
    w.mission.game.paused = false;
    let checkpoint = capture(&w)?;
    let cycle = |w: &mut World| {
        (0..10)
            .map(|_| {
                step(w, &port);
                active_torch(w)
            })
            .collect::<Vec<_>>()
    };
    let hits = cycle(&mut w);
    assert!(life(&w) < before);
    assert_eq!(hits[9], remote);
    assert!(all.iter().all(|p| hits.contains(p)));
    let end = capture(&w)?;
    w.restore(checkpoint.decode::<WorldSnapshot>()?)?;
    assert_eq!(cycle(&mut w), hits);
    assert!(end.bytes()? == capture(&w)?.bytes()?);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_waterwheel() -> Result<()> {
    let mut w = load(14, false);
    let port = Port::default();
    for _ in 0..14 {
        step(&mut w, &port);
    }
    let wheel = |w: &World| {
        w.objects
            .models
            .iter()
            .find(|m| m.model == 1)
            .map(|m| m.matrix.y_axis)
    };
    let start = wheel(&w).unwrap();
    let far = Vec3::new(5464., -2500., -8455.);
    w.edit_actor(0, ActorEdit::Move(far))?;
    step(&mut w, &port);
    let next = wheel(&w).unwrap();
    assert!((start.dot(next) - 0.04f32.cos()).abs() < 1e-6);
    // Fourteen lead-view torches get the first fourteen slots. The
    // partner sees another eight, of which only two fit this bank.
    let fires = flames(&w, 198);
    assert_eq!(fires.len(), 16);
    assert_eq!(fires.iter().filter(|p| p.z > -5000.).count(), 2);
    w.mission.game.paused = true;
    step(&mut w, &port);
    assert_eq!(wheel(&w), Some(next));
    w.mission.game.paused = false;
    w.edit_actor(1, ActorEdit::Move(far))?;
    step(&mut w, &port);
    assert!(wheel(&w).is_none());
    assert_eq!(flames(&w, 198).len(), 14);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_river() -> Result<()> {
    let mut w = load(7, false);
    let port = Port::default();
    for _ in 0..14 {
        step(&mut w, &port);
    }
    let point = Vec3::new(4300., -2000., -7200.);
    assert_eq!(w.stage.events[0].lookup(point.into()), 6);
    let lead = w.player.actor.position;
    assert!(!w.stage.object_visible(lead.into(), point.into()));
    w.edit_actor(1, ActorEdit::Move(point))?;
    let id = (0..w.roster.slot_count())
        .find(|&i| w.roster.get(i).is_some())
        .unwrap();
    let enemy = w.roster.get_mut(id).unwrap();
    enemy.state.sleep = false;
    enemy.unit.actor.life = 0.;
    enemy.unit.actor.action_flags = 0x20000020;
    enemy.unit.actor.position = point;
    enemy.unit.actor.stage_position = point;
    enemy.unit.actor.previous_stage_position = point;
    enemy.unit.model.set_position(point);
    step(&mut w, &port);
    let enemy = w.roster.get(id).unwrap();
    assert!(!enemy.state.sleep);
    assert_eq!(enemy.state.removal_flags, 1);
    assert_eq!(enemy.unit.actor.position, point + Vec3::X);
    w.edit_actor(1, ActorEdit::Move(lead))?;
    step(&mut w, &port);
    assert!(w.roster.get(id).unwrap().state.sleep);
    Ok(())
}

fn start_wall(w: &mut World, rider: usize, position: Vec3) -> Result<()> {
    use tenchu_kurenai::{
        input::{Pad, R1},
        player::Control,
    };
    w.edit_actor(rider, ActorEdit::Move(position))?;
    let a = if rider == 0 {
        &mut w.player.actor
    } else {
        &mut w.partner.as_mut().unwrap().player.actor
    };
    a.change_action(0x1c);
    a.step = 2;
    a.action_flags |= 8;
    let mut pads: [Port; 2] = Default::default();
    for _ in 0..2 {
        pads[rider].update(Pad {
            buttons: R1,
            ..Default::default()
        });
        w.tick_coop([&pads[0], &pads[1]], [Control::default(); 2], &mut || 7)?;
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_move_wall_rider() -> Result<()> {
    for (ep, position) in [
        (7, Vec3::new(13400., -2000., -1300.)),
        (9, Vec3::new(4820., -2000., -1300.)),
    ] {
        for rider in [0, 1] {
            let mut w = load(ep, false);
            for _ in 0..8 {
                step(&mut w, &Port::default());
            }
            w.mission.game.flags = 0;
            let home = Vec3::from(w.stage.start.position);
            start_wall(&mut w, rider, position)?;
            let cameras = |w: &World| {
                [
                    w.camera.scripted(),
                    w.partner.as_ref().unwrap().camera.scripted(),
                ]
            };
            let busy = if ep == 7 { 0x40000100 } else { 0x40000000 };
            assert_eq!(w.streaming.gimmicks, busy);
            w.edit_actor(1 - rider, ActorEdit::Move(home))?;
            assert!(w.edit_actor(rider, ActorEdit::Move(Vec3::NAN)).is_err());
            assert_eq!(w.streaming.gimmicks, busy);
            assert_eq!(cameras(&w)[rider], ep == 9);
            assert_eq!(w.mission.game.flags & 9, 9);
            w.edit_actor(rider, ActorEdit::Move(home))?;
            assert_eq!(w.streaming.gimmicks, 0x80000000);
            assert_eq!(cameras(&w), [false; 2]);
            if ep == 7 {
                // The stage 3 gate retains its lock through the bank load.
                assert_eq!(w.mission.game.stage_read_status, 4);
                assert_eq!(w.mission.game.flags & 9, 9);
                for _ in 0..100 {
                    step(&mut w, &Port::default());
                    if w.mission.game.stage_read_status == 1 {
                        break;
                    }
                }
            }
            assert_eq!(w.mission.game.stage_read_status, 1);
            assert_eq!(w.mission.game.flags & 9, 0);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_stone_gate() -> Result<()> {
    // Enter the switch with the partner either facing sideways on the
    // wall or about to leave it three fields into the shared fade.
    stone_gate(46)?;
    stone_gate(101)
}

fn stone_gate(wait: usize) -> Result<()> {
    use tenchu_kurenai::{
        cutscene::Phase,
        input::{Pad, START},
        player::Control,
    };
    let mut w = load(10, true);
    let mut port = Port::default();
    let plate = Vec3::new(2350., -1000., -2700.);
    assert_eq!(w.stage.events[1].lookup(plate.into()), b'H');
    let mut wall_finished_in_fade = false;
    for step_number in [1, 2] {
        for _ in 0..80 {
            port.update(Pad {
                buttons: START,
                ..Default::default()
            });
            w.tick_coop(
                [&port, &Port::default()],
                [Control::default(); 2],
                &mut || 7,
            )?;
            let phase = w.story.as_ref().unwrap().director.phase;
            if step_number == 2 && phase == Phase::Fade {
                assert_eq!(w.mission.game.flags & 9, 9);
                assert_eq!(w.mission.enemy_control & 1, 1);
                if w.streaming.gimmicks == 0x80000000 {
                    assert!(!w.partner.as_ref().unwrap().camera.scripted());
                    wall_finished_in_fade = true;
                }
            }
            if w.mission.game.judgment == step_number && phase == Phase::Waiting {
                break;
            }
        }
        if step_number == 1 {
            // The corridor switch is scripted. P2 can inspect the gate
            // without starting the scene on the other hero's behalf.
            w.edit_actor(1, ActorEdit::Move(plate))?;
            step(&mut w, &Port::default());
        }
        let d = &w.story.as_ref().unwrap().director;
        assert_eq!(
            (d.phase, d.scene),
            (Phase::Waiting, if step_number == 1 { 0 } else { 2 })
        );
        assert_eq!(w.mission.game.judgment, step_number);
        assert!(w.partner.as_ref().unwrap().visible);
        let enabled: Vec<_> = w
            .stage
            .groups
            .iter()
            .filter(|g| g.flags & 0x50 == 0x40 && g.object >= 4)
            .map(|g| g.object)
            .collect();
        let prop = |model| {
            w.objects
                .models
                .iter()
                .find(|p| p.model == model)
                .unwrap()
                .matrix
                .w_axis
        };
        let positions = (prop(13).x, prop(14).x, prop(17).x, prop(70).y);
        if step_number == 1 {
            assert_eq!(enabled, [4, 6]);
            assert_eq!(positions, (2525., 2675., 2599., -1002.));
            // A distant wall rider rejoins at the gate after the scene.
            // Neither player will see the old wall to tick it to completion.
            start_wall(&mut w, 1, Vec3::new(4820., -2000., -1300.))?;
            for _ in 0..wait {
                step(&mut w, &Port::default());
            }
            let wall = w.objects.models.iter().find(|m| m.model == 12).unwrap();
            assert_eq!(wall.matrix.z_axis.z.abs() < 0.1, wait == 46);
            assert_eq!(w.streaming.gimmicks, 0x40000000);
            assert!(w.partner.as_ref().unwrap().camera.scripted());
            w.edit_actor(0, ActorEdit::Move(plate))?;
            assert_eq!(w.streaming.gimmicks, 0x40000000);
        } else {
            let p = w.partner.as_ref().unwrap();
            assert_eq!(w.streaming.gimmicks, 0x80000000);
            assert_eq!(w.mission.game.flags & 9, 0);
            assert!(!p.camera.scripted());
            assert_ne!(p.player.wall_state(), 5);
            assert_eq!(wall_finished_in_fade, wait == 101);
            assert_eq!(enabled, [5, 7]);
            assert_eq!(positions, (2820., 2820., 2899., -999.));
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_remote_water() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = super::Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut w = load(0, false);
    let scene = assets.scenery(&w.stage)?;
    let chunk = |file, slot| {
        scene
            .chunks
            .iter()
            .find(|c| (c.file, c.model) == (file, slot))
            .unwrap()
    };
    let port = Port::default();
    let inspect = |w: &World| {
        let s = &w.streaming;
        let surface = |file, slot| s.animations.surface(&s.resident, chunk(file, slot));
        let (near, dry) = surface(0, 9);
        let (_, wet) = surface(3, 9);
        assert!(dry.is_empty());
        let (far, _) = surface(3, 10);
        (near.phase, far.phase, wet.to_vec())
    };
    for _ in 0..12 {
        step(&mut w, &port);
    }
    // Two cameras in one room must not advance the scroll twice.
    assert_eq!(inspect(&w), (10., 0., Vec::new()));
    let initial = w.streaming.resident;
    w.edit_actor(1, ActorEdit::Move(assets.stage(1)?.start.position.into()))?;
    step(&mut w, &port);
    let (first, second, water) = inspect(&w);
    assert_eq!((first, second, water.len()), (11., 1., 112));
    w.mission.game.paused = true;
    step(&mut w, &port);
    let (a, b, paused) = inspect(&w);
    assert_eq!((a, b), (first, second));
    assert_ne!(water, paused);
    w.mission.game.paused = false;
    let checkpoint = capture(&w)?;
    for _ in 0..6 {
        step(&mut w, &port);
    }
    let end = capture(&w)?;
    assert_eq!(w.streaming.resident, initial);
    assert_eq!(inspect(&w).1, 7.);
    w.restore(checkpoint.decode::<WorldSnapshot>()?)?;
    assert_eq!(inspect(&w), (first, second, paused));
    for _ in 0..6 {
        step(&mut w, &port);
    }
    assert!(end.bytes()? == capture(&w)?.bytes()?);
    w.edit_actor(1, ActorEdit::Move(w.player.actor.position))?;
    step(&mut w, &port);
    assert_eq!(inspect(&w), (18., 0., Vec::new()));
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_paralysis_ring() -> Result<()> {
    use tenchu_kurenai::particles::Task;
    let mut w = load(15, false);
    for _ in 0..12 {
        step(&mut w, &Port::default());
    }
    let at = w.player.actor.position + Vec3::X * 350.;
    w.edit_actor(1, ActorEdit::Move(at))?;
    let id = w.spawn_actor(0, at + Vec3::Z * 250., 0, &mut || 0)?;
    let caster = &mut w.roster.get_mut(id - 0x100).unwrap().unit.actor;
    assert_eq!(caster.definition, 5);
    caster.flags |= 0x80008000;
    caster.behavior_state = 17;
    caster.change_action(0x35);
    caster.target = Some(1);
    w.mission.enemy_control = 1;
    for tick in 0..=62 {
        w.tick_coop([&Port::default(); 2], [Default::default(); 2], &mut || 0)?;
        let ring = w
            .mission
            .particles
            .tasks
            .iter()
            .find_map(|task| match task {
                Task::Animation(a) if a.kind == 92 => Some(a.position),
                _ => None,
            });
        let partner = &w.partner.as_ref().unwrap().player.actor;
        assert_ne!(w.player.actor.action, 0x27);
        assert_eq!(partner.action == 0x27, tick >= 60);
        assert_eq!(ring, (tick >= 60).then_some(partner.stage_position));
    }
    Ok(())
}
