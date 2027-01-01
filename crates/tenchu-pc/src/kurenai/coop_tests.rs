#[path = "coop_tests/areas.rs"]
pub(crate) mod areas;
#[path = "coop_tests/attachments.rs"]
mod attachments;
#[path = "coop_tests/bow.rs"]
mod bow;
#[path = "coop_tests/cameras.rs"]
pub(crate) mod cameras;
#[path = "coop_tests/edits.rs"]
mod edits;
#[path = "coop_tests/events.rs"]
mod events;
#[path = "coop_tests/flashes.rs"]
pub(crate) mod flashes;
#[path = "coop_tests/fog.rs"]
mod fog;
#[path = "coop_tests/gates.rs"]
mod gates;
#[path = "coop_tests/item_pause.rs"]
mod item_pause;
#[path = "coop_tests/items.rs"]
mod items;
#[path = "coop_tests/lamps.rs"]
pub(crate) mod lamps;
#[path = "coop_tests/maps.rs"]
pub(crate) mod maps;
#[path = "coop_tests/markers.rs"]
mod markers;
#[path = "coop_tests/objects.rs"]
mod objects;
#[path = "coop_tests/passages.rs"]
mod passages;
#[path = "coop_tests/pickup.rs"]
mod pickup;
#[path = "coop_tests/pond.rs"]
mod pond;
#[path = "coop_tests/rescue.rs"]
mod rescue;
#[path = "coop_tests/rounds.rs"]
pub(crate) mod rounds;
#[path = "coop_tests/scoring.rs"]
mod scoring;
#[path = "coop_tests/shooter.rs"]
mod shooter;
#[path = "coop_tests/sight.rs"]
mod sight;
#[path = "coop_tests/snare.rs"]
mod snare;
#[path = "coop_tests/sole.rs"]
mod sole;
#[path = "coop_tests/substitution.rs"]
mod substitution;
#[path = "coop_tests/terrain.rs"]
mod terrain;
#[path = "coop_tests/traps.rs"]
mod traps;
#[path = "coop_tests/traversal.rs"]
pub(crate) mod traversal;
#[path = "coop_tests/turn_attack.rs"]
mod turn_attack;
use super::Assets;
use glam::Vec3;
use tenchu_assets::kurenai::player::Hero;
use tenchu_kurenai::{
    combat::Hit,
    input::{Pad, Port, R2},
    items::Rack,
    mission::Mission,
    player::Control,
    world::{Phase, World},
};

fn load(ep: u8, scene: bool) -> World {
    layout(ep, scene, 0)
}

fn layout(ep: u8, scene: bool, route: u8) -> World {
    layout_hero(ep, scene, route, Hero::for_episode(ep).unwrap())
}

fn layout_hero(ep: u8, scene: bool, route: u8, hero: Hero) -> World {
    party(ep, scene, route, hero, true)
}

fn party(ep: u8, scene: bool, route: u8, hero: Hero, coop: bool) -> World {
    mission_party(Mission::new(i16::from(ep), 1), scene, route, hero, coop)
}

fn mission_party(mission: Mission, scene: bool, route: u8, hero: Hero, coop: bool) -> World {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut world = World::load(
        &assets,
        hero,
        route,
        mission,
        0,
        &Rack::from_save([-1; 100]),
    )
    .unwrap();
    if !scene {
        world.story = None;
        world.mission.game.cutscene_status = 0;
        world.mission.game.cutscene_mode = 0;
        world.mission.game.hidden = false;
    }
    if coop {
        world.enable_coop(&assets, 0).unwrap();
    }
    world
}

fn step(w: &mut World, port: &Port) {
    w.tick_coop([&Port::default(), port], [Control::default(); 2], &mut || 7)
        .unwrap();
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_alert_and_talk() {
    let mut w = load(0, false);
    let pad = Port::default();
    for _ in 0..12 {
        step(&mut w, &pad);
    }
    let lead = w.player.actor.stage_position;
    let second = w.partner.as_ref().unwrap().player.actor.stage_position;
    let radius = w.roster.layout.talk.as_ref().unwrap().range;
    let midpoint = second + (second - lead).normalize() * (radius - 1.);
    assert!(midpoint.distance(lead) > radius);
    let master = &mut w.mission.master;
    master.talk.step = 1;
    master.talk.midpoint = midpoint;
    master.precaution = 12;
    master.frames = 600;
    w.player.actor.status |= 0x20;
    w.player.actor.disguise_time = 120;
    // Observe the master before individual guard tasks can renew the alert.
    w.roster
        .tick_master(
            &w.data,
            &mut w.mission,
            &w.player.actor,
            Some(&w.partner.as_ref().unwrap().player.actor),
        )
        .unwrap();
    assert_eq!(w.mission.master.frames, 599);
    w.mission.master.talk.step = 1;
    step(&mut w, &pad);
    assert_eq!(w.mission.master.talk.step, 2);
    assert_eq!(w.mission.master.precaution, 12);
    let remaining = w.mission.master.frames;
    assert!(remaining > 0);
    w.mission.master.talk.step = 100;
    w.player.actor.status &= !0x20;
    let p = &mut w.partner.as_mut().unwrap().player.actor;
    p.status |= 0x20;
    p.disguise_time = 120;
    step(&mut w, &pad);
    assert_eq!(w.mission.master.frames, remaining - 1);
    w.player.actor.status |= 0x20;
    step(&mut w, &pad);
    assert_eq!(
        (w.mission.master.precaution, w.mission.master.frames),
        (1, 0)
    );
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_actor_edit() {
    use tenchu_kurenai::world::ActorEdit;
    let mut w = load(1, false);
    for _ in 0..12 {
        step(&mut w, &Port::default());
    }
    let host = w.player.actor.position;
    let target = w.partner.as_ref().unwrap().player.actor.position + Vec3::Z * 50.;
    let eye = w.camera.view().eye;
    w.edit_actor(1, ActorEdit::Move(target)).unwrap();
    assert_eq!(w.player.actor.position, host);
    assert_eq!(w.camera.view().eye, eye);
    assert_eq!(
        w.mission.combat.object(Some(1)).unwrap().stage_position,
        target
    );
    assert_eq!(w.partner.as_ref().unwrap().player.actor.position, target);
    assert!(w.edit_actor(1, ActorEdit::Remove).is_err());
    let stamp = (w.mission.total_count, w.mission.random);
    w.edit_actor(0, ActorEdit::Move(host - Vec3::Z * 90.))
        .unwrap();
    let mut mounts = 0;
    for hero in [&w.player, &w.partner.as_ref().unwrap().player] {
        let pose = &w.mission.combat.poses[&hero.actor.id];
        for mount in std::iter::once(&hero.weapons.primary).chain(&hero.weapons.secondary) {
            mounts += 1;
            assert_eq!(mount.matrix.w_axis, pose.bones[mount.bone].w_axis);
            assert_eq!(mount.current.start, mount.previous.start);
            assert_eq!(mount.current.end, mount.previous.end);
        }
    }
    assert_eq!(mounts, 3);
    assert_eq!((w.mission.total_count, w.mission.random), stamp);
    step(&mut w, &Port::default());
    assert_eq!(w.mission.combat.players.map(|p| p.unwrap().id), [0, 1]);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_beniya_spy() {
    use tenchu_kurenai::world::ActorEdit;
    let mut w = load(16, false);
    for _ in 0..12 {
        step(&mut w, &Port::default());
    }
    let position = w.objects.spy.as_ref().unwrap().model.translation;
    let flag = match position.x as i32 {
        940 => 0x20,
        260 => 0x40,
        4740 => 0x10,
        2370 => 0x80,
        _ => panic!("unexpected spy position {position:?}"),
    };
    assert!(
        !w.stage
            .object_visible(w.player.actor.position.into(), position.into())
    );
    assert!(!w.objects.spy.as_ref().unwrap().visible);
    w.edit_actor(1, ActorEdit::Move(position)).unwrap();
    w.mission.game.judgment = 1;
    w.mission.game.shift_locks = 1;
    step(&mut w, &Port::default());
    assert!(w.objects.spy.as_ref().unwrap().visible);
    assert_eq!(w.mission.game.stage_events & 0xf0, 0);
    w.mission.game.shift_locks = 0;
    step(&mut w, &Port::default());
    assert_eq!(w.mission.game.stage_events & 0xf0, flag);
    w.mission.game.stage_events &= !0xf0;
    step(&mut w, &Port::default());
    assert_eq!(w.mission.game.stage_events & 0xf0, 0);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_startup() {
    for ep in [0, 1, 7, 9, 13, 14, 16] {
        let mut w = load(ep, false);
        assert_eq!(w.phase(), Phase::Player);
        step(&mut w, &Port::default());
        let p = w.partner.as_ref().unwrap();
        assert_ne!(p.data.definition.hero, w.data.definition.hero);
        assert_eq!(w.mission.combat.players.map(|p| p.unwrap().id), [0, 1]);
        assert_eq!(w.mission.combat.poses.len(), 2);
        assert!(w.display.skins.contains_key(&p.archive()));
        let start = p.player.actor.position;
        for _ in 0..3 {
            step(&mut w, &Port::default());
        }
        assert_eq!(w.phase(), Phase::Running);
        assert_eq!(w.mission.stage_ticks, 1);
        assert_eq!(w.mission.items.phase, 2);
        let p = w.partner.as_ref().unwrap();
        assert!(p.visible);
        assert!((start - p.player.actor.position).length() < 150.);
        let spacing = p.player.actor.body_radius + w.player.actor.body_radius;
        let separation = p.player.actor.position - w.player.actor.position;
        assert!(separation.with_y(0.).length() >= spacing, "episode {ep}");
        assert!(separation.y.abs() <= 45., "episode {ep}");
        assert_eq!(p.player_life.maximum, p.player.actor.maximum_life);
        assert_eq!(w.mission.player_life.maximum, w.player.actor.maximum_life);
        assert!(p.player.model.matrix.is_finite());
        assert!(w.projection_for(1).matrix.is_finite());
        let seed = w.mission.random;
        let hud = p.hud_quads();
        assert_eq!(hud.len(), p.hud_quads().len());
        assert_eq!(seed, w.mission.random);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_controls_and_contacts() {
    let mut w = load(0, false);
    for _ in 0..8 {
        step(&mut w, &Port::default());
    }
    w.mission.game.flags = 0;
    let mut pad = Port::default();
    pad.update(Pad {
        buttons: R2,
        ..Default::default()
    });
    step(&mut w, &pad);
    let p = w.partner.as_ref().unwrap();
    assert_eq!(w.player.input.buttons.held & R2, 0);
    assert_eq!(p.player.input.buttons.held & R2, R2);
    assert_ne!(w.projection_for(0).eye, w.projection_for(1).eye);

    let combat = &mut w.mission.combat;
    let one = combat.players[0].unwrap();
    let two = combat.players[1].as_mut().unwrap();
    two.strike.hits[0] = one.body;
    combat.contacts(0);
    assert_ne!(combat.players[0].unwrap().last_hit, Some(1));
    let target = *combat
        .targets
        .iter()
        .find(|o| (1000..10000).contains(&o.category) && o.body != Hit::None)
        .unwrap();
    let two = combat.players[1].as_mut().unwrap();
    two.position = target.position;
    two.strike.hits[0] = Hit::Sphere {
        center: target.position - Vec3::Y * 40.,
        radius: 30.,
    };
    combat.contacts(0);
    assert_eq!(combat.object(Some(target.id)).unwrap().last_hit, Some(1));
    assert_eq!(
        combat.players[1].unwrap().strike.hit_object,
        Some(target.id)
    );
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_cast_during_attack() -> tenchu_assets::Result<()> {
    use tenchu_kurenai::input::{SQUARE, START};

    for (lead, coop, skip) in [
        (Hero::Rin, false, false),
        (Hero::Rin, true, true),
        (Hero::Ayame, true, false),
        (Hero::Ayame, true, true),
    ] {
        let mut w = party(0, true, 0, lead, coop);
        let mut port = Port::default();
        for _ in 0..12 {
            w.tick(&port, Control::default(), &mut || 7)?;
        }
        // The first swing settles onto the floor across the y > -1410
        // threshold. Rin's attack is still active at CutReadSeTask.
        place_hero(&mut w, 0, Vec3::new(8200., -1410., -6750.), 0.);
        let resume = if skip { 38 } else { 4483 };
        for t in 0..=resume {
            port.update(Pad {
                buttons: match t {
                    0 => SQUARE,
                    29.. if skip => START,
                    _ => 0,
                },
                ..Default::default()
            });
            if coop {
                w.tick_coop([&port; 2], [Control::default(); 2], &mut || 7)?;
            } else {
                w.tick(&port, Control::default(), &mut || 7)?;
            }
            let players = &w.mission.combat.players;
            if t == 17 {
                let rin = usize::from(lead != Hero::Rin);
                assert!(players[rin].unwrap().strike.active());
            } else if t >= 18 {
                let in_scene = t < resume;
                assert_eq!(w.story.as_ref().unwrap().cast.player.active, in_scene);
                assert!(!w.player.actor.strike.active());
                if let Some(p) = &w.partner {
                    assert_eq!(p.visible, !in_scene);
                    assert!(!p.player.actor.strike.active());
                }
                for player in players.iter().flatten() {
                    assert_eq!(player.strike.hits, [Hit::None; 2]);
                }
            }
        }
        assert_eq!(w.mission.game.episode_step, 3);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_weapons_across_scene() {
    use tenchu_kurenai::{
        input::{RIGHT, START, TRIANGLE},
        mission::GameMode,
        world::ActorEdit,
    };
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    for hero in [Hero::Ayame, Hero::Rin] {
        let mut m = Mission::new(0, 1);
        m.mode = GameMode::AllMissions;
        let mut w = World::load(&assets, hero, 0, m, 2, &Rack::from_save([-1; 100])).unwrap();
        w.enable_coop(&assets, 2).unwrap();
        let (codes, kinds) = match hero {
            Hero::Ayame => ([0x2761, 0x2767], [4, 25]),
            Hero::Rin => ([0x2766, 0x2761], [19, 4]),
        };
        let mut port = Port::default();
        for tick in 0..=206 {
            if tick == 15 {
                let partner = &mut w.partner.as_mut().unwrap().player;
                for (p, code) in [&mut w.player, partner].into_iter().zip(codes) {
                    assert!(p.actor.inventory.add(code, 1));
                    assert!(p.actor.inventory.add(0x2765, 1));
                }
            }
            if tick == 112 {
                // Interrupt just the lead's bow at the boss scene trigger.
                w.edit_actor(0, ActorEdit::Move(Vec3::new(8200., -1401., -6750.)))
                    .unwrap();
            }
            port.update(Pad {
                buttons: match tick {
                    15 | 91..=118 => TRIANGLE,
                    83 => RIGHT,
                    120.. => START,
                    _ => 0,
                },
                ..Default::default()
            });
            w.tick_coop([&port, &port], [Control::default(); 2], &mut || 7)
                .unwrap();
            let partner = w.partner.as_ref().unwrap();
            let players = [&w.player, &partner.player];
            let mounted = players.map(|p| p.weapons.primary.kind);
            match tick {
                15 => assert_eq!(mounted, kinds),
                91 => {
                    for p in players {
                        let bow = &p.weapons.primary;
                        let arrows = p.weapons.secondary.as_ref().unwrap();
                        assert_eq!(
                            (bow.kind, bow.bone, arrows.kind, arrows.bone),
                            (20, 4, 28, 9)
                        );
                        assert!(bow.visible && arrows.visible);
                    }
                }
                112 => {
                    assert_eq!(mounted, [kinds[0], 20]);
                    assert_ne!(w.mission.game.cutscene_status & 0x200, 0);
                }
                205 => assert!(!partner.visible),
                206 => {
                    assert!(partner.visible);
                    assert_eq!(w.mission.game.episode_step, 3);
                    assert_eq!(players.map(|p| p.actor.inventory.equipped), codes);
                    assert_eq!(mounted, kinds);
                    for p in players {
                        let mount = &p.weapons.primary;
                        assert!(mount.visible);
                        assert_eq!(mount.matrix.w_axis.truncate(), p.model.bone_position(5));
                        assert_eq!(
                            p.weapons.secondary.as_ref().map(|m| m.kind),
                            (mount.kind == 4).then_some(4)
                        );
                    }
                }
                _ => (),
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_scene_and_pause() {
    let mut w = load(0, false);
    for _ in 0..4 {
        step(&mut w, &Port::default());
    }
    w.mission.game.cutscene_status = 1;
    step(&mut w, &Port::default());
    assert!(!w.partner.as_ref().unwrap().visible);
    assert!(w.mission.combat.players[1].is_none());
    assert_eq!(w.projection_for(0).matrix, w.projection_for(1).matrix);
    w.mission.game.cutscene_status = 0;
    step(&mut w, &Port::default());
    let p = w.partner.as_ref().unwrap();
    assert!(p.visible);
    assert_eq!(w.mission.combat.players[1].unwrap().id, 1);
    let before = (
        w.mission.stage_ticks,
        w.player.model.frame,
        p.player.model.frame,
        w.mission.items.phase,
    );
    w.mission.game.paused = true;
    step(&mut w, &Port::default());
    assert_eq!(
        before,
        (
            w.mission.stage_ticks,
            w.player.model.frame,
            w.partner.as_ref().unwrap().player.model.frame,
            w.mission.items.phase
        )
    );
}

fn place_partner(w: &mut World, position: Vec3, yaw: f32) {
    place_hero(w, 1, position, yaw);
}

pub(super) fn place_hero(w: &mut World, index: usize, position: Vec3, yaw: f32) {
    let unit = if index == 0 {
        &mut w.player
    } else {
        &mut w.partner.as_mut().unwrap().player
    };
    unit.actor.position = position;
    unit.actor.stage_position = position;
    unit.actor.previous_stage_position = position;
    unit.actor.rotation.y = yaw;
    unit.model.set_position(position);
    unit.model.set_direction(unit.actor.rotation);
    w.mission.combat.players.swap(0, index);
    unit.actor.update_contact(&mut w.mission.combat, true);
    w.mission.combat.players.swap(0, index);
}

fn east(yaw: f32, buttons: u16) -> Pad {
    let (x, y) = (yaw + std::f32::consts::FRAC_PI_2).sin_cos();
    Pad {
        buttons,
        left: [(127. + 127. * x) as u8, (127. + 127. * y) as u8],
        ..Default::default()
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_pursuit_event_grab() {
    use std::f32::consts::FRAC_PI_2;
    use tenchu_kurenai::{
        game::{Exit, Screen},
        input::{CIRCLE, CROSS, START},
    };

    for (owner, button, exit) in [(0, CROSS, Exit::GameOver), (1, START, Exit::ItemSelect)] {
        let mut w = load(3, false);
        for _ in 0..12 {
            step(&mut w, &Port::default());
        }
        w.player.actor.inventory.add(10008, 1);
        w.mission.game.judgment = 1;
        let slot = w.mission.game.targets[1].unwrap();
        let target = &mut w.roster.get_mut(slot).unwrap().unit;
        // Start just outside the event rectangle. The guard walks into
        // the trigger while the attacker is pressing Circle.
        let pos = Vec3::new(4140., -1150., -6350.);
        target.model.set_position(pos);
        target.actor.position = pos;
        target.actor.stage_position = pos;
        target.actor.previous_stage_position = pos;
        target.actor.update_contact(&mut w.mission.combat, false);
        place_hero(&mut w, owner, pos - Vec3::X * 64., -FRAC_PI_2);
        place_hero(&mut w, 1 - owner, pos - Vec3::Z * 220., -FRAC_PI_2);
        let mut ports = [Port::default(), Port::default()];
        for t in 0..450 {
            let mut pads = [Pad::default(); 2];
            if t == 2 {
                w.mission.master.precaution = 17;
                w.mission.pending_precaution = 17;
                let camera = [&w.camera, &w.partner.as_ref().unwrap().camera][owner];
                pads[owner] = east(camera.view().yaw, CIRCLE);
            }
            if w.mission.game.step == 106 {
                assert_eq!(w.mission.game.screen, Screen::GameOver);
                pads[0].buttons = button;
            }
            for (port, pad) in ports.iter_mut().zip(pads) {
                port.update(pad);
            }
            w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)
                .unwrap();
            let g = &w.mission.game;
            assert!(!g.event_active);
            if t == 2 {
                let heroes = [&w.player.actor, &w.partner.as_ref().unwrap().player.actor];
                assert_eq!(heroes[owner].action, 0x42);
                assert_eq!(g.episode_step, 4);
                assert!(w.roster.get(slot).unwrap().unit.actor.stage_position.x >= 4145.);
            }
            if matches!(g.screen, Screen::Leaving(_)) {
                break;
            }
        }
        assert!(w.mission.game.special_end);
        assert_eq!(w.mission.game.screen, Screen::Leaving(exit));
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_pursuit_grab() {
    use std::f32::consts::FRAC_PI_2;
    use tenchu_kurenai::input::CIRCLE;

    let mut w = load(3, false);
    for _ in 0..12 {
        step(&mut w, &Port::default());
    }
    w.mission.game.judgment = 1;
    let guard = &w.roster.get(0).unwrap().unit.actor;
    assert_eq!(guard.guard.mode, 45);
    let id = guard.id;
    let start = guard.position - Vec3::X * 64.;
    // P1 is on the roof next to the boundary. P2 faces the pursuit target.
    place_hero(&mut w, 0, Vec3::new(12020., -1600., -10560.), -FRAC_PI_2);
    place_partner(&mut w, start, -FRAC_PI_2);
    let mut ports = [Port::default(), Port::default()];
    for t in 0..230 {
        if t == 4 {
            w.mission.master.precaution = 17;
            w.mission.pending_precaution = 17;
        }
        ports[0].update(if (7..36).contains(&t) {
            east(w.camera.view().yaw, 0)
        } else {
            Pad::default()
        });
        ports[1].update(if t == 4 {
            east(w.partner.as_ref().unwrap().camera.view().yaw, CIRCLE)
        } else {
            Pad::default()
        });
        w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)
            .unwrap();
        let guard = &w.roster.get(0).unwrap().unit.actor;
        let p = &w.partner.as_ref().unwrap().player.actor;
        match t {
            3 => assert_eq!(guard.target, Some(0)),
            6 => assert_eq!(
                (p.action, p.offset_partner, guard.offset_partner),
                (0x42, Some(id), Some(1))
            ),
            36 => {
                let body = guard.stage_position.into();
                assert!(!w.stage.object_visible(w.player.actor.position.into(), body));
                assert!(w.stage.object_visible(p.position.into(), body));
                assert!(w.mission.combat.object(Some(id)).is_some());
                assert_eq!((guard.action, guard.target), (0x43, Some(1)));
            }
            229 => {
                assert_eq!((p.action, p.offset_partner), (1, None));
                assert_eq!((guard.action, guard.target), (5, Some(0)));
            }
            _ => (),
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_inventory_pause() {
    use tenchu_assets::kurenai::items::Stack;
    use tenchu_kurenai::input::{L2, LEFT, RIGHT, UP};
    let mut w = load(0, false);
    for _ in 0..12 {
        step(&mut w, &Port::default());
    }
    w.mission.game.flags = 0;
    let mut pack = [Stack::default(); 6];
    for (slot, id) in pack.iter_mut().zip([10000, 10001, 10002]) {
        *slot = Stack { item: id, count: 3 };
    }
    w.player.actor.inventory.preset(&pack);
    w.partner
        .as_mut()
        .unwrap()
        .player
        .actor
        .inventory
        .preset(&pack);
    let field = |w: &mut World, buttons: [u16; 2]| {
        let ports = buttons.map(|buttons| {
            let mut port = Port::default();
            port.update(Pad {
                buttons,
                ..Default::default()
            });
            port
        });
        w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)
            .unwrap();
        (
            w.player.actor.inventory.selected,
            w.partner.as_ref().unwrap().player.actor.inventory.selected,
        )
    };
    // Digital repeat is current. L2 comes from each actor's previous update.
    assert_eq!(field(&mut w, [RIGHT, L2]), (2, 0));
    assert_eq!(field(&mut w, [0, 0]), (2, 1));
    assert_eq!(field(&mut w, [LEFT, LEFT]), (0, 2));

    let p = w.partner.as_mut().unwrap();
    p.player.actor.inventory.full_message_time = 5;
    p.selection.mark_acquired(10002);
    p.player_life.current = 0.;
    p.player.reticle = Some(true);
    w.mission.game.paused = true;
    assert_eq!(field(&mut w, [RIGHT, UP]), (0, 2));
    let p = w.partner.as_ref().unwrap();
    let first = p.hud_quads();
    assert!(first.iter().any(|q| q.page == 3 && q.xy[0] == [452., 172.]));
    assert!(first.iter().any(|q| q.page == 2 && q.xy[0] == [256., 166.]));
    assert!(!first.iter().any(|q| q.page == 4 || q.xy[0] == [75., 193.]));
    let zero_alpha = |p: &tenchu_kurenai::coop::Partner| {
        p.hud_quads()
            .into_iter()
            .find(|q| q.xy[0] == [138., 200.])
            .unwrap()
            .color[0][3]
    };
    assert_eq!(zero_alpha(p), 128);
    assert_eq!(field(&mut w, [RIGHT, UP]), (0, 2));
    assert_eq!(w.partner.as_ref().unwrap().hud_quads(), first);
    w.mission.game.paused = false;
    w.mission.game.player_pauses = 1;
    assert_eq!(field(&mut w, [RIGHT, UP]), (0, 2));
    let p = w.partner.as_ref().unwrap();
    assert_eq!(zero_alpha(p), 120);
    assert_eq!(p.selection.acquired[0].delay, 2);
    assert_eq!(p.player.actor.inventory.full_message_time, 5);

    w.mission.game.player_pauses = 0;
    assert_eq!(field(&mut w, [RIGHT, UP]), (2, 0));
    let p = w.partner.as_ref().unwrap();
    assert_eq!(p.selection.acquired[0].delay, 1);
    assert_eq!(p.player.actor.inventory.full_message_time, 4);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_remote_sensor() {
    let mut w = load(0, false);
    let port = Port::default();
    for _ in 0..12 {
        step(&mut w, &port);
    }
    let lead = w.player.actor.position;
    let slot = (0..w.roster.slot_count())
        .find(|&slot| {
            w.roster.get(slot).is_some_and(|enemy| {
                let p = enemy.unit.actor.position;
                !enemy.state.sleep
                    && enemy.unit.actor.life > 0.
                    && p.distance(lead) > 2200.
                    && !w.stage.object_visible(lead.into(), p.into())
                    && w.stage.object_visible(p.into(), p.into())
            })
        })
        .unwrap();
    for i in 0..w.roster.slot_count() {
        if let Some(enemy) = w.roster.get_mut(i) {
            enemy.state.sleep = i != slot;
        }
    }
    let position = w.roster.get(slot).unwrap().unit.actor.position;
    place_partner(&mut w, position, 0.);
    step(&mut w, &port);
    let distance = w.roster.get(slot).unwrap().state.player_distance;
    assert!(distance < 200.);
    assert_eq!(w.mission.master.distance, 2000.);
    // The next sensor task sees the preceding 9100 enemy sample even
    // after the player is moved. The game still shares the alert state.
    place_partner(&mut w, lead, 0.);
    w.mission.master.status = 8;
    step(&mut w, &port);
    let lead = w.display.hud.quads(&w.mission, &w.player);
    let second = w.partner.as_ref().unwrap().hud_quads();
    assert!(!lead.iter().any(|q| q.uv[0] == [96.5, 192.5]));
    assert!(second.iter().any(|q| q.uv[0] == [96.5, 192.5]));
    let pulses = w
        .mission
        .hit_events
        .iter()
        .filter_map(|event| match event {
            tenchu_kurenai::mission::HitEvent::Rumble {
                pulse: tenchu_kurenai::input::Pulse::Alert,
                port,
                ..
            } => Some(*port),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(pulses, [1]);
    step(&mut w, &port);
    let second = w.partner.as_ref().unwrap().hud_quads();
    assert!(!second.iter().any(|q| q.uv[0] == [96.5, 192.5]));
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_remote_room() {
    let mut w = load(0, false);
    let port = Port::default();
    for _ in 0..12 {
        step(&mut w, &port);
    }
    let position = (0..w.roster.slot_count())
        .filter_map(|i| w.roster.get(i))
        .map(|e| e.unit.actor.stage_position)
        .find(|&p| {
            !w.stage
                .object_visible(w.player.actor.position.into(), p.into())
                && w.stage.object_visible(p.into(), p.into())
        })
        .unwrap();
    place_partner(&mut w, position, 0.);
    for _ in 0..35 {
        step(&mut w, &port);
    }
    let remote = (0..w.roster.slot_count())
        .filter_map(|i| w.roster.get(i))
        .filter(|e| {
            let c = &e.unit.actor;
            c.target == Some(1)
                && c.flags & 0x4000 == 0
                && !w
                    .stage
                    .object_visible(w.player.actor.position.into(), c.position.into())
        })
        .count();
    assert!(remote > 0);
    assert_eq!(w.mission.items.phase, 45);
    assert_eq!(w.mission.combat.players.map(|p| p.unwrap().id), [0, 1]);

    let mut w = load(7, false);
    for _ in 0..4 {
        step(&mut w, &port);
    }
    let group = w
        .stage
        .groups
        .iter()
        .position(|g| g.flags & 0x40 != 0 && g.object == 0 && g.index == 0)
        .unwrap();
    assert_eq!(w.stage.groups[group].flags & 0x10, 0);
    place_partner(
        &mut w,
        Vec3::new(13640., -2100., -970.),
        -std::f32::consts::FRAC_PI_2,
    );
    step(&mut w, &port);
    assert_ne!(w.stage.groups[group].flags & 0x10, 0);
    assert!(
        w.mission
            .hit_events
            .iter()
            .any(|s| matches!(s, tenchu_kurenai::mission::HitEvent::PositionSound(3153, _)))
    );
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_maps() {
    use tenchu_assets::kurenai::ui::RELOADED;
    use tenchu_kurenai::input::SELECT;
    let mut w = load(0, false);
    let mut partner = Port::default();
    for _ in 0..8 {
        step(&mut w, &partner);
    }
    assert!(w.minimap_quads(1, true).is_empty());
    let press = Pad {
        buttons: SELECT,
        ..Default::default()
    };
    partner.update(press);
    step(&mut w, &partner);
    assert!(w.minimap_quads(0, true).is_empty());
    for _ in 0..32 {
        partner.update(Pad::default());
        step(&mut w, &partner);
    }
    let quads = w.minimap_quads(1, true);
    assert_eq!(quads[0].page, RELOADED + 2);
    assert_eq!(quads[0].xy[0], [64., 56.]);
    assert_eq!(quads[0].color[0], [128, 128, 128, 64]);
    assert_eq!(quads.last().unwrap().color[0], [128, 32, 32, 128]);
    let marker = quads.len() - 3;
    let mut without = quads.clone();
    assert_eq!(without.remove(marker).color[0], [32, 192, 255, 128]);
    assert_eq!(without, w.minimap_quads(1, false));
    w.mission.game.paused = true;
    step(&mut w, &partner);
    let paused = w.minimap_quads(1, true);
    assert_eq!(paused[0].color[0][3], 32);
    assert_eq!(paused[marker].color[0][3], 64);
    assert_eq!(paused[marker].xy, quads[marker].xy);
    assert_eq!(paused.last().unwrap().xy, quads.last().unwrap().xy);
    step(&mut w, &partner);
    assert_eq!(paused, w.minimap_quads(1, true));
    w.mission.game.paused = false;
    partner.update(press);
    step(&mut w, &partner);
    for _ in 0..33 {
        partner.update(Pad::default());
        step(&mut w, &partner);
    }
    assert!(w.minimap_quads(1, true).is_empty());
    assert!(w.minimap_quads(0, true).is_empty());
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_map_pages() {
    use tenchu_kurenai::input::SELECT;
    for (episode, remote) in [
        (7, Vec3::new(6380., -1822., -2445.)),
        (8, Vec3::new(17640., -3000., -2220.)),
        (15, Vec3::new(19350., -2200., -7825.)),
    ] {
        let mut w = load(episode, false);
        let mut p = Port::default();
        for field in 0..48 {
            if field == 12 {
                w.mission.game.flags = 0;
            }
            p.update(Pad {
                buttons: if field == 12 { SELECT } else { 0 },
                ..Default::default()
            });
            w.tick_coop([&p; 2], [Control::default(); 2], &mut || 7)
                .unwrap();
        }
        for side in 0..2 {
            let q = w.minimap_quads(side, true);
            let other = w.minimap_quads(1 - side, false);
            assert_eq!(q[q.len() - 3].xy, other.last().unwrap().xy);
        }

        // Only one player has gone through the crawl to the next sheet.
        w.edit_actor(1, tenchu_kurenai::world::ActorEdit::Move(remote))
            .unwrap();
        for _ in 0..2 {
            p.update(Pad::default());
            w.tick_coop([&p; 2], [Control::default(); 2], &mut || 7)
                .unwrap();
            for side in 0..2 {
                let q = w.minimap_quads(side, true);
                assert!(!q.is_empty());
                assert_eq!(q, w.minimap_quads(side, false));
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_door() {
    use std::f32::consts::FRAC_PI_2;
    use tenchu_kurenai::{
        input::{CIRCLE, R1},
        world::ActorEdit,
    };
    for (opener, peek_ticks) in [(1, 6), (0, 6), (1, 0)] {
        let mut w = load(7, false);
        for _ in 0..6 {
            step(&mut w, &Port::default());
        }
        w.mission.game.flags = 0;
        let door = w
            .stage
            .groups
            .iter()
            .position(|g| g.flags & 0x40 != 0 && g.object == 0 && g.index == 0)
            .unwrap();
        // Approach opposite faces of the first pair of sliding panels.
        let mut pads: [Port; 2] = Default::default();
        for (id, x) in [13640., 13730.].into_iter().enumerate() {
            let position = Vec3::new(x, -2000., -970.);
            assert_eq!(w.stage.events[3].lookup(position.into()), [0x21, 0x22][id]);
            w.edit_actor(id, ActorEdit::Move(position)).unwrap();
            let p = if id == 0 {
                &mut w.player
            } else {
                &mut w.partner.as_mut().unwrap().player
            };
            p.actor.rotation.y = [-FRAC_PI_2, FRAC_PI_2][id];
            p.model.set_direction(p.actor.rotation);
            if id != opener || peek_ticks != 0 {
                p.actor.change_action(8);
                pads[id].update(Pad {
                    buttons: R1,
                    ..Default::default()
                });
            }
        }
        for _ in 0..peek_ticks {
            w.tick_coop([&pads[0], &pads[1]], [Control::default(); 2], &mut || 7)
                .unwrap();
            assert_eq!(w.stage.groups[door].flags & 0x10, 0);
        }
        if peek_ticks != 0 {
            let panel = w.objects.models.iter().find(|m| m.model == 2).unwrap();
            assert!((-990. ..-987.).contains(&panel.matrix.w_axis.z));
            pads[opener].update(Pad {
                buttons: R1 | CIRCLE,
                ..Default::default()
            });
        }
        w.tick_coop([&pads[0], &pads[1]], [Control::default(); 2], &mut || 7)
            .unwrap();
        assert_ne!(w.stage.groups[door].flags & 0x10, 0);
        assert_eq!(
            w.mission
                .hit_events
                .iter()
                .filter(|e| matches!(e, tenchu_kurenai::mission::HitEvent::PositionSound(3153, _)))
                .count(),
            1
        );
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_revolving_wall() {
    use tenchu_kurenai::{input::R1, world::ActorEdit};
    for rider in [1, 0] {
        let mut w = load(7, false);
        for _ in 0..6 {
            step(&mut w, &Port::default());
        }
        let start = Vec3::new(13400., -2000., -1300.);
        w.mission.game.flags = 0;
        assert_eq!(w.stage.events[1].lookup(start.into()), 40);
        w.edit_actor(rider, ActorEdit::Move(start)).unwrap();
        let p = if rider == 0 {
            &mut w.player
        } else {
            &mut w.partner.as_mut().unwrap().player
        };
        p.actor.change_action(0x1c);
        p.actor.step = 2;
        p.actor.action_flags |= 8;
        let mut pads: [Port; 2] = Default::default();
        let mut entry = None;
        let mut released = false;
        for tick in 0..210 {
            pads[rider].update(Pad {
                buttons: R1,
                ..Default::default()
            });
            w.tick_coop([&pads[0], &pads[1]], [Control::default(); 2], &mut || 7)
                .unwrap();
            let partner = w.partner.as_ref().unwrap();
            let cameras = [w.camera.scripted(), partner.camera.scripted()];
            let players = [&w.player, &partner.player];
            assert!(!cameras[1 - rider]);
            if tick == 1 {
                assert_eq!(w.streaming.gimmicks, 0x40000100);
                assert!(!cameras[rider]);
                assert_eq!(players[rider].wall_state(), 5);
                assert_ne!(players[1 - rider].wall_state(), 5);
            }
            if cameras[rider] {
                entry.get_or_insert(tick);
                assert_eq!(w.streaming.gimmicks, 0x40000000);
            }
            if let Some(begin) = entry
                && w.streaming.gimmicks == 0x80000000
            {
                // Entry delay, turn and exit delay run on the wall task's clock.
                assert_eq!(tick - begin, 30 + 45 + 30);
                assert!(!cameras[rider]);
                let end = players[rider].actor.position;
                assert!((end.x - 13310.).abs() < 0.01 && (end.z + 1300.).abs() < 0.1);
                released = true;
                break;
            }
        }
        assert!(released);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_item_variants() {
    use tenchu_kurenai::world::ActorEdit;
    for (ep, route, code, other, interrupt) in [
        (2, 2, 0x2748, None, false),
        (6, 0, 0x274e, None, false),
        (5, 2, 0x2720, Some(0x2723), false),
        (6, 0, 0x2721, Some(0x271c), false),
        (5, 2, 0x2720, Some(0x2723), true),
        (6, 0, 0x2721, Some(0x271c), true),
    ] {
        let mut w = layout(ep, false, route);
        let idle = Port::default();
        for _ in 0..60 {
            step(&mut w, &idle);
        }
        w.mission.game.flags = 0;
        let item = w
            .mission
            .items
            .items
            .iter()
            .find(|i| i.code == code || i.stored_code == code)
            .unwrap();
        let point = item.body.position;
        let count = if item.code == code {
            1
        } else {
            item.stored_count as u8
        };
        w.edit_actor(1, ActorEdit::Move(point)).unwrap();
        let mut reserved = false;
        for _ in 0..64 {
            step(&mut w, &idle);
            let partner = &mut w.partner.as_mut().unwrap().player.actor;
            if partner.action == 0x62 {
                reserved = true;
                if interrupt {
                    partner.change_action(1);
                    break;
                }
            }
        }
        let partner = &w.partner.as_ref().unwrap().player.actor;
        assert_eq!(reserved, other.is_some());
        assert_eq!(partner.inventory.count(code), 0);
        if let Some(variant) = other {
            assert_eq!(
                partner.inventory.count(variant),
                if interrupt { 0 } else { count }
            );
            if !interrupt {
                continue;
            }
        }
        // An incompatible or interrupted pickup leaves the original
        // stack and count for the hero the map was loaded for.
        let away = partner.position + Vec3::X * 180.;
        w.edit_actor(1, ActorEdit::Move(away)).unwrap();
        w.edit_actor(0, ActorEdit::Move(point)).unwrap();
        for _ in 0..64 {
            step(&mut w, &idle);
            if w.player.actor.inventory.count(code) > 0 {
                break;
            }
        }
        assert_eq!(w.player.actor.inventory.count(code), count);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_equipment() {
    use tenchu_assets::kurenai::items::{BASE, Stack};
    use tenchu_kurenai::{
        items::Inventory,
        practice::{SUPPLIES, allows},
        save::Save,
    };
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let menu = assets.save_tables().unwrap().item_menu;
    let stock = Rack::from_save([9; 100]);
    for (hero, exclusive, common, mapped) in [
        (Hero::Rin, 0x2748, 0x271f, 0x2722),
        (Hero::Ayame, 0x274e, 0x274d, 0x2746),
    ] {
        for (i, id) in SUPPLIES.into_iter().enumerate() {
            let mut loadout = Save::default().loadout(hero);
            loadout.rack = stock.clone();
            let code = BASE + i16::from(id);
            let selectable = loadout.take(&menu, code).is_ok();
            let mut bag = Inventory::default();
            let mut counts = [None; SUPPLIES.len()];
            counts[i] = Some(1);
            bag.edit_supplies(hero, &counts).unwrap();
            assert_eq!(allows(hero, id), selectable, "{hero:?} {code:#x}");
            assert_eq!(bag.count(code), u8::from(selectable));
        }
        let mut m = Mission::new(0, 1);
        for (slot, item) in m.selection.chosen.iter_mut().zip([BASE, exclusive, common]) {
            *slot = Stack { item, count: 1 };
        }
        let mut w = World::load(&assets, hero, 0, m, 0, &stock).unwrap();
        w.enable_coop(&assets, 0).unwrap();
        let partner = &w.partner.as_ref().unwrap().player.actor.inventory;
        assert_eq!(w.player.actor.inventory.count(exclusive), 1);
        assert_eq!(partner.count(exclusive), 0);
        assert_eq!(partner.count(common), 0);
        assert_eq!(partner.count(mapped), 1);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_shared_route_item() {
    use tenchu_kurenai::{game::Exit, world::ActorEdit};
    for ep in [7, 8] {
        for route in 0..3 {
            let mut w = layout(ep, false, route);
            for _ in 0..30 {
                step(&mut w, &Port::default());
            }
            w.mission.game.flags = 0;
            let item = w
                .mission
                .items
                .items
                .iter()
                .find(|i| i.stored_code == 0x277e || i.code == 0x277e)
                .unwrap();
            let point = item.body.position;
            w.edit_actor(1, ActorEdit::Move(point)).unwrap();
            for _ in 0..100 {
                step(&mut w, &Port::default());
                if w.partner
                    .as_ref()
                    .unwrap()
                    .player
                    .actor
                    .inventory
                    .count(0x277e)
                    > 0
                {
                    break;
                }
            }
            let partner = &w.partner.as_ref().unwrap().player.actor;
            assert_eq!(w.player.actor.inventory.count(0x277e), 0);
            assert_ne!(
                partner.inventory.count(0x277e),
                0,
                "Episode {ep} layout {route} at {point:?}, player at {:?} action {} flags {:x}",
                partner.position,
                partner.action,
                w.mission.game.flags
            );
            w.mission.game.end = Some(Exit::Results);
            step(&mut w, &Port::default());
            assert_eq!(w.mission.game.next_episode, Some(10));
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_move_during_pitfall() -> tenchu_assets::Result<()> {
    use tenchu_kurenai::world::ActorEdit;
    let idle = Port::default();
    let pit = ActorEdit::Move(Vec3::new(6750., -1599., -4650.));
    let mut w = load(5, false);
    w.mission.practice.stealth = true;
    for _ in 0..20 {
        step(&mut w, &idle);
    }
    w.mission.game.flags = 0;
    for (id, fields) in [(0, 1), (1, 38)] {
        let home = w.mission.combat.players[id].as_ref().unwrap().position;
        w.edit_actor(id, pit)?;
        for _ in 0..fields {
            step(&mut w, &idle);
        }
        assert!(w.mission.combat.players[id].is_none());
        w.edit_actor(id, ActorEdit::Move(home))?;
        for _ in 0..120 {
            let c = &w.mission.combat;
            assert_eq!(c.players.map(|p| p.unwrap().id), [0, 1]);
            assert!(c.poses.contains_key(&id));
            step(&mut w, &idle);
        }
    }

    let bank = Vec3::new(6625., -1433., -4525.);
    w.edit_actor(0, ActorEdit::Move(bank))?;
    let (template, _) = w
        .actor_templates()
        .find(|(_, d)| (1000..5100).contains(&d.category))
        .unwrap();
    let guard = w.spawn_actor(template, bank + Vec3::X * 100., 0, &mut || 7)?;
    for _ in 0..5 {
        step(&mut w, &idle);
    }
    w.edit_actor(guard, pit)?;
    for _ in 0..5 {
        step(&mut w, &idle);
    }
    let registered = |w: &World| {
        w.mission
            .combat
            .targets
            .iter()
            .filter(|c| c.id == guard)
            .count()
    };
    assert!(w.roster.get(guard - 0x100).unwrap().unit.actor.pitfall);
    assert_eq!(registered(&w), 0);
    w.edit_actor(guard, ActorEdit::Move(bank))?;
    for _ in 0..120 {
        assert_eq!(registered(&w), 1);
        assert!(w.mission.combat.poses.contains_key(&guard));
        step(&mut w, &idle);
    }
    assert_eq!(w.mission.score.continues, 0);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_overlapping_pitfalls() -> tenchu_assets::Result<()> {
    use tenchu_kurenai::{input::CIRCLE, world::ActorEdit};
    let idle = Port::default();
    let pit = Vec3::new(6750., -1599., -4650.);
    // Both orders, a fall starting after the prompt is armed, and a
    // higher approach which lands safely on the bridge over the pit.
    for (first, second, height) in [
        (0, 0, 0.),
        (0, 12, 0.),
        (4, 0, 0.),
        (41, 0, 64.),
        (40, 0, 480.),
    ] {
        let mut w = load(5, false);
        w.mission.difficulty = 0;
        for _ in 0..20 {
            step(&mut w, &idle);
        }
        w.mission.game.flags = 0;
        w.mission.practice.stealth = true;
        w.edit_actor(0, ActorEdit::Move(Vec3::new(6625., -1000., -4525.)))?;
        w.mission.game.record_position(&w.stage, &w.player);
        assert!(w.mission.game.stage_checkpoint.is_some());
        let mut pad = Port::default();
        for field in 0..320 {
            if field == first {
                w.edit_actor(0, ActorEdit::Move(pit - Vec3::Y * height))?;
            }
            if field == second {
                w.edit_actor(1, ActorEdit::Move(pit + Vec3::X * 50.))?;
            }
            let g = &w.mission.game;
            let accept = g.step == 2 && g.prompt_alpha >= 128. && w.mission.score.continues == 0;
            pad.update(Pad {
                buttons: if accept { CIRCLE } else { 0 },
                ..Default::default()
            });
            w.tick_coop([&pad, &idle], [Control::default(); 2], &mut || 7)?;
            if field == 224 {
                let point = w.mission.game.slots[0].point.position;
                if height == 480. {
                    assert_eq!(&point[1..], &[-1800., -4650.]);
                } else {
                    assert_eq!(point, w.stage.pitfall(pit.into()).unwrap().rebirth.position);
                }
            }
        }
        assert!(w.playing() && !w.mission.game.timer_stopped);
        assert_eq!(w.mission.score.continues, 1);
        for p in [&w.player, &w.partner.as_ref().unwrap().player] {
            assert_eq!(p.actor.alive_check(), 1);
            assert!(!p.actor.pitfall);
        }
        assert_eq!(w.mission.combat.players.map(|p| p.unwrap().id), [0, 1]);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_pitfall_continue() {
    use tenchu_kurenai::{game::Screen, input::CIRCLE, mission::HitEvent, world::ActorEdit};
    let mut w = load(5, false);
    w.mission.difficulty = 0;
    let idle = Port::default();
    for _ in 0..12 {
        step(&mut w, &idle);
    }
    w.edit_actor(1, ActorEdit::Move(Vec3::new(6750., -1599., -4650.)))
        .unwrap();
    assert!(
        w.mission
            .hit_events
            .contains(&HitEvent::RenewPlayerCamera { player: 1, mode: 1 })
    );
    let p = w.partner.as_mut().unwrap();
    assert!(p.player.actor.inventory.add(10036, 1));
    for _ in 0..210 {
        step(&mut w, &idle);
        if w.mission.game.prompt_alpha >= 128. {
            break;
        }
    }
    let p = w.partner.as_ref().unwrap();
    assert!(p.player.actor.pitfall);
    assert_eq!(p.player.actor.alive_check(), 3);
    assert!(w.mission.combat.players[1].is_none());
    assert_eq!(w.mission.game.screen, Screen::Continue);
    assert_eq!(w.mission.game.prompt_alpha, 128.);
    let host = w.player.actor.position;
    let mut confirm = Port::default();
    confirm.update(Pad {
        buttons: CIRCLE,
        ..Default::default()
    });
    step(&mut w, &confirm);
    assert_eq!(w.mission.game.step, 2);
    w.tick_coop([&confirm, &idle], [Control::default(); 2], &mut || 7)
        .unwrap();
    assert_eq!(w.mission.game.step, 50);
    let mut reset = [false; 2];
    for _ in 0..120 {
        step(&mut w, &idle);
        for event in &w.mission.hit_events {
            if let HitEvent::RenewPlayerCamera { player, mode: 1 } = *event {
                reset[player] = true;
            }
        }
        if !w.mission.game.timer_stopped {
            break;
        }
    }
    assert_eq!(reset, [true; 2]);
    assert_eq!(w.mission.game.screen, Screen::Playing);
    assert!(!w.mission.game.timer_stopped);
    assert_eq!(w.mission.score.continues, 1);
    assert_eq!(w.player.actor.position, host);
    let p = w.partner.as_ref().unwrap();
    assert!(!p.player.actor.pitfall);
    assert_eq!(p.player.actor.inventory.count(10036), 1);
    assert_eq!(p.player.actor.alive_check(), 1);
    assert_eq!(p.player_life.current, p.player.actor.maximum_life);
    assert!(p.player.actor.position.distance(host) < 150.);
    assert_eq!(w.mission.combat.players.map(|p| p.unwrap().id), [0, 1]);
    assert!(w.mission.combat.poses.contains_key(&1));
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_defeat_and_revival() {
    use tenchu_kurenai::game::Screen;
    let idle = Port::default();
    for medicine in [false, true] {
        let mut w = load(0, false);
        for _ in 0..12 {
            step(&mut w, &idle);
        }
        let c = &mut w.partner.as_mut().unwrap().player.actor;
        if medicine {
            assert!(c.inventory.add(10036, 1));
        }
        c.life = 0.;
        c.change_action(0x20);
        let mut substituting = false;
        for _ in 0..660 {
            step(&mut w, &idle);
            let c = &w.partner.as_ref().unwrap().player.actor;
            substituting |= c.action == 0x65;
            if w.mission.game.screen == Screen::GameOver || (substituting && c.action == 1) {
                break;
            }
        }
        let c = &w.partner.as_ref().unwrap().player.actor;
        assert_eq!(w.mission.score.continues, 0);
        assert_eq!(c.inventory.count(10036), 0);
        assert_eq!(w.player.actor.alive_check(), 1);
        if medicine {
            assert!(substituting);
            assert_eq!(c.action, 1, "substitution step {}", c.step);
            assert_eq!(c.life, c.maximum_life);
            assert_eq!(w.mission.combat.players.map(|p| p.unwrap().id), [0, 1]);
            assert_eq!(c.alive_check(), 1);
            assert!(!w.mission.game.timer_stopped);
            assert_eq!(w.mission.game.screen, Screen::Playing);
        } else {
            assert_eq!(w.mission.game.screen, Screen::GameOver);
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_simultaneous_defeat() {
    use tenchu_kurenai::{game::Screen, input::CIRCLE};
    let mut w = load(0, false);
    let idle = Port::default();
    for _ in 0..12 {
        step(&mut w, &idle);
    }
    w.mission.difficulty = 0;
    for c in [
        &mut w.player.actor,
        &mut w.partner.as_mut().unwrap().player.actor,
    ] {
        c.life = 0.;
        c.change_action(0x20);
    }
    for _ in 0..500 {
        step(&mut w, &idle);
        if w.mission.game.prompt_alpha >= 128. {
            break;
        }
    }
    assert_eq!(w.mission.game.screen, Screen::Continue);
    assert_eq!(w.mission.game.prompt_alpha, 128.);
    let mut confirm = Port::default();
    confirm.update(Pad {
        buttons: CIRCLE,
        ..Default::default()
    });
    w.tick_coop([&confirm, &idle], [Control::default(); 2], &mut || 7)
        .unwrap();
    for _ in 0..125 {
        step(&mut w, &idle);
    }
    assert!(w.gameplay());
    assert_eq!(w.mission.score.continues, 1);
    for c in [&w.player.actor, &w.partner.as_ref().unwrap().player.actor] {
        assert_eq!(c.life, c.maximum_life);
        assert_eq!(c.alive_check(), 1);
    }
    assert_eq!(w.mission.combat.players.map(|p| p.unwrap().id), [0, 1]);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_remote_fire_scroll() {
    use tenchu_kurenai::{input::TRIANGLE, world::ActorEdit};
    let mut w = load(0, false);
    let mut port = Port::default();
    for _ in 0..12 {
        step(&mut w, &port);
    }
    let caster = w.partner.as_ref().unwrap().player.actor.position;
    let remote = (0..w.roster.slot_count())
        .filter_map(|i| w.roster.get(i))
        .map(|e| e.unit.actor.stage_position)
        .find(|p| p.distance(caster) > 4000. && !w.stage.object_visible(caster.into(), (*p).into()))
        .unwrap();
    w.edit_actor(0, ActorEdit::Move(remote)).unwrap();
    let bag = &mut w.partner.as_mut().unwrap().player.actor.inventory;
    assert!(bag.add(0x2738, 1));
    bag.selected = bag.active().iter().position(|s| s.item == 0x2738).unwrap() as i8;
    let mut flight = false;
    let mut blast = false;
    for t in 0..180 {
        port.update(Pad {
            buttons: if t == 0 { TRIANGLE } else { 0 },
            ..Default::default()
        });
        step(&mut w, &port);
        for hit in w
            .mission
            .combat
            .targets
            .iter()
            .filter(|o| o.category == 0x2738)
        {
            assert_eq!(hit.owner, Some(1));
            assert!(w.projection_for(0).eye.distance(hit.position) > 3000.);
            if hit.strike.damage == 15. {
                flight = true;
            } else if hit.strike.damage == 50. {
                blast = true;
            }
        }
    }
    assert!(flight && blast, "flight {flight}, ground hit {blast}");
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_cord_owner() -> tenchu_assets::Result<()> {
    use tenchu_kurenai::{
        input::{CIRCLE, TRIANGLE},
        world::ActorEdit,
    };
    fn rin(w: &World, owner: usize) -> &tenchu_kurenai::player::Player {
        if owner == 0 {
            &w.player
        } else {
            &w.partner.as_ref().unwrap().player
        }
    }
    fn equip(w: &mut World, owner: usize, item: i16) {
        let bag = if owner == 0 {
            &mut w.player.actor.inventory
        } else {
            &mut w.partner.as_mut().unwrap().player.actor.inventory
        };
        if bag.count(item) == 0 {
            assert!(bag.add(item, 1));
        }
        bag.selected = bag.active().iter().position(|s| s.item == item).unwrap() as i8;
    }
    for (lead, coop, reuse) in [
        (Hero::Rin, false, false),
        (Hero::Rin, true, false),
        (Hero::Ayame, true, false),
        (Hero::Rin, true, true),
        (Hero::Ayame, true, true),
    ] {
        let owner = usize::from(lead != Hero::Rin);
        let mut w = party(0, false, 0, lead, coop);
        let mut ports = [Port::default(), Port::default()];
        for _ in 0..16 {
            w.tick(&ports[0], Control::default(), &mut || 7)?;
        }
        w.mission.game.flags = 0;
        w.mission.enemy_control = 1;
        let (source, _, _) = active_guard(&w);
        let pos = rin(&w, owner).actor.position + Vec3::new(-185., 0., -116.);
        let id = w.spawn_actor(source, pos, 270, &mut || 7)?;
        if coop {
            // Ayame stands nearer to the victim than the hero firing the cord.
            w.edit_actor(1 - owner, ActorEdit::Move(pos + Vec3::X * 70.))?;
        }
        equip(&mut w, owner, 0x2748);
        if reuse {
            equip(&mut w, 1 - owner, 0x2710);
        }
        for tick in 0..=377 {
            ports[owner].update(Pad {
                buttons: if tick < 48 { TRIANGLE } else { 0 },
                ..Default::default()
            });
            if coop {
                ports[1 - owner].update(Pad {
                    buttons: if reuse && (98..360).contains(&tick) {
                        TRIANGLE
                    } else if tick == 347 {
                        CIRCLE
                    } else {
                        0
                    },
                    ..Default::default()
                });
                w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)?;
            } else {
                w.tick(&ports[0], Control::default(), &mut || 7)?;
            }
            if tick == 64 {
                let rope = w
                    .mission
                    .items
                    .items
                    .iter()
                    .find(|i| i.code == 0x2748)
                    .unwrap();
                let body = w.mission.combat.object_mut(Some(id)).unwrap();
                body.position = rope.body.position;
                body.body = Hit::Sphere {
                    center: body.position,
                    radius: 10.,
                };
            }
            if tick < 65 {
                continue;
            }
            let victim = &w.roster.get(id - 0x100).unwrap().unit;
            let c = &victim.actor;
            let p = rin(&w, owner);
            assert_eq!((c.action, c.motion, c.target), (0x47, 228, Some(owner)));
            if tick == 66 {
                assert_eq!(p.actor.motion, 227);
                assert_ne!(c.damage.source, Some(owner));
                assert_eq!(c.damage.owner, Some(owner));
            }
            if tick == 345 {
                assert_eq!((c.life, c.damage.last_category), (0., 0x2748));
                if reuse {
                    let hook = w.mission.items.item(c.damage.source.unwrap()).unwrap();
                    assert_eq!((hook.code, hook.owner), (0x2710, Some(1 - owner)));
                }
            }
            if tick >= 345 {
                // The hit retracts one point on t345. The new pause holds
                // the two ropes at the animated hand and neck through t376.
                let cord = p.cord.as_ref().unwrap();
                assert_eq!(cord.start, p.model.bone_position(7));
                assert_eq!(
                    victim.cord.as_ref().unwrap().start,
                    victim.model.bone_position(10)
                );
                assert_eq!(cord.count, if tick == 377 { 13 } else { 14 });
                assert_eq!(
                    w.mission.game.player_pauses,
                    i16::from((346..=376).contains(&tick))
                );
            }
        }
        assert_eq!(w.mission.score.stealth_types[7], 1);
    }
    Ok(())
}

pub(crate) fn active_guard(w: &World) -> (usize, u16, f32) {
    w.actor_templates()
        .find_map(|(i, d)| {
            ((1000..5100).contains(&d.category)
                && w.roster.get(i).is_some()
                && !w.roster.layout.placements[i].routes.is_empty())
            .then_some((i, d.model, d.life))
        })
        .unwrap()
}

pub(crate) fn fallen_guard(story: bool) -> (World, usize) {
    use tenchu_kurenai::world::ActorEdit;
    let mut w = load(0, story);
    for _ in 0..12 {
        step(&mut w, &Port::default());
    }
    let (placement, _, _) = active_guard(&w);
    let pos = w.player.actor.position + Vec3::new(200., 0., -60.);
    let id = w.spawn_actor(placement, pos, 0, &mut || 7).unwrap();
    let slot = id - 0x100;
    w.edit_actor(id, ActorEdit::Defeat).unwrap();
    for _ in 0..360 {
        step(&mut w, &Port::default());
        if w.roster.get(slot).unwrap().unit.actor.action_flags2 & 0x40000000 != 0 {
            break;
        }
    }

    assert_eq!(w.mission.combat.corpses.ids().collect::<Vec<_>>(), [id]);
    (w, slot)
}

pub(crate) fn position_for_carry(w: &mut World, slot: usize, owner: usize) {
    let body = &mut w.roster.get_mut(slot).unwrap().unit.actor;
    body.target = Some(1 - owner);
    for (p, z) in [
        (&mut w.player, 16.),
        (&mut w.partner.as_mut().unwrap().player, -30.),
    ] {
        p.actor.position = body.position + Vec3::Z * z;
        p.actor.stage_position = p.actor.position;
        p.model.set_position(p.actor.position);
        p.actor.change_action(8);
        p.actor.update_contact(&mut w.mission.combat, true);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_carry_into_story() {
    use tenchu_kurenai::{
        cutscene::Phase as Scene,
        input::{CIRCLE, R1, START},
        world::ActorEdit,
    };
    let (mut w, slot) = fallen_guard(true);
    position_for_carry(&mut w, slot, 1);
    let mut lead = Port::default();
    let mut partner = Port::default();
    let mut dropped = false;
    for t in 0..240 {
        if t == 66 {
            assert_eq!(
                w.roster.get(slot).unwrap().unit.actor.offset_partner,
                Some(1)
            );
            w.edit_actor(0, ActorEdit::Move(Vec3::new(8200., -1401., -6750.)))
                .unwrap();
        }
        lead.update(Pad {
            buttons: if t >= 66 { START } else { 0 },
            ..Default::default()
        });
        partner.update(Pad {
            buttons: if t < 120 { R1 | CIRCLE } else { 0 },
            ..Default::default()
        });
        w.tick_coop([&lead, &partner], [Control::default(); 2], &mut || 7)
            .unwrap();
        let p = w.partner.as_ref().unwrap();
        let g = &w.mission.game;
        let d = &w.story.as_ref().unwrap().director;
        if t == 66 {
            assert_eq!(d.phase, Scene::Waiting);
            assert_ne!(g.cutscene_status & 0x200, 0);
            assert_eq!(p.player.actor.motion, 0xd5);
        }
        if d.phase == Scene::Fade && !dropped {
            assert!(p.visible);
            assert_eq!(p.player.actor.offset_partner, None);
            let body = &w.roster.get(slot).unwrap().unit.actor;
            assert_eq!((body.step, body.offset_partner), (6, None));
            assert!(w.mission.combat.corpses.ids().any(|id| id == body.id));
            dropped = true;
        }
        if g.episode_step == 3 && d.phase == Scene::Waiting {
            assert!(dropped && p.visible);
            assert_eq!(g.cutscene_status & 0x200, 0);
            assert!(p.player.actor.position.distance(w.player.actor.position) < 150.);
            return;
        }
    }
    panic!("The boss fight never started");
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_carry() {
    use tenchu_kurenai::{
        input::{CIRCLE, R1},
        world::ActorEdit,
    };
    let (mut w, slot) = fallen_guard(false);
    let id = w.roster.get(slot).unwrap().unit.actor.id;
    let pos = w.roster.get(slot).unwrap().unit.actor.position;

    // Player 2 lifts it first despite the previous target. After the
    // drop both players request the same body on the same field.
    for owner in [1, 0] {
        position_for_carry(&mut w, slot, owner);
        let mut controls = [Port::default(), Port::default()];
        for t in 0..196 {
            for (i, port) in controls.iter_mut().enumerate() {
                port.update(Pad {
                    buttons: if t < 87 && (owner == 0 || i == owner) {
                        R1 | CIRCLE
                    } else {
                        R1
                    },
                    ..Default::default()
                });
            }
            let [a, b] = &controls;
            w.tick_coop([a, b], [Control::default(); 2], &mut || 7)
                .unwrap();
            let body = &w.roster.get(slot).unwrap().unit.actor;
            let heroes = [&w.player.actor, &w.partner.as_ref().unwrap().player.actor];
            match t {
                0 => {
                    assert_eq!((body.damage.source, body.motion), (Some(owner), 0xd4));
                    assert_eq!(body.damage.target_motions, Some(heroes[owner].definition));
                    assert_eq!(heroes[owner].action, 0x40);
                    assert_eq!(heroes[1 - owner].action, 8);
                    assert!(w.mission.combat.corpses.ids().next().is_none());
                    assert!(w.edit_actor(id, ActorEdit::Remove).is_err());
                    assert!(w.edit_actor(owner, ActorEdit::Move(pos)).is_err());
                }
                66 => {
                    assert_eq!(body.offset_partner, Some(owner));
                    assert_eq!(heroes[owner].offset_partner, Some(id));
                    assert_eq!((heroes[owner].motion, body.motion), (0xd9, 0xda));
                }
                88 => assert_eq!(body.motion, 0xd6),
                _ => {}
            }
        }
        assert_eq!(w.mission.combat.corpses.ids().collect::<Vec<_>>(), [id]);
        assert_eq!(w.roster.get(slot).unwrap().unit.actor.offset_partner, None);
    }
    w.edit_actor(id, ActorEdit::Remove).unwrap();
    assert!(w.mission.combat.corpses.ids().next().is_none());
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_removed_body_pickup() {
    use tenchu_kurenai::{
        input::{CIRCLE, R1},
        world::ActorEdit,
    };

    // Pickup before the retiring task runs used to leave the carrier
    // waiting at step 0. After retirement the stale pose could still be lifted.
    for (owner, pickup) in [(0, 0), (1, 4)] {
        let (mut w, slot) = fallen_guard(false);
        let id = w.roster.get(slot).unwrap().unit.actor.id;
        position_for_carry(&mut w, slot, owner);
        assert!(w.mission.combat.poses.contains_key(&id));
        w.edit_actor(id, ActorEdit::Remove).unwrap();
        let mut ports = [Port::default(), Port::default()];
        for t in 0..12 {
            ports[owner].update(Pad {
                buttons: if t < pickup { R1 } else { R1 | CIRCLE },
                ..Default::default()
            });
            w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)
                .unwrap();
            let heroes = [&w.player.actor, &w.partner.as_ref().unwrap().player.actor];
            assert_eq!(heroes[owner].action, 8);
            assert_eq!(heroes[owner].offset_partner, None);
            assert!(w.mission.combat.corpses.ids().next().is_none());
            assert_eq!(w.roster.get(slot).is_some(), t < 2);
            assert_eq!(w.mission.combat.poses.contains_key(&id), t < 2);
        }
    }
}

fn overhead_archer(selected: usize) -> (World, usize) {
    use tenchu_kurenai::world::ActorEdit;

    let mut w = load(13, false);
    let idle = Port::default();
    for _ in 0..12 {
        step(&mut w, &idle);
    }
    w.mission.game.flags = 0;
    let arena = w.roster.get(1).unwrap().unit.actor.stage_position;
    for hero in 0..2 {
        let x = if hero == selected { 150. } else { 605. };
        let point = w.floor_below(arena + Vec3::new(x, -180., -160.)).unwrap();
        w.edit_actor(hero, ActorEdit::Move(point)).unwrap();
    }
    let id = w.spawn_actor(1, arena, 180, &mut || 7).unwrap();
    let c = &mut w.roster.get_mut(id - 0x100).unwrap().unit.actor;
    c.flags |= 0x80008000;
    c.target = Some(selected);
    c.behavior_state = 17;
    c.change_action(0x38);
    w.mission.enemy_control |= 1;
    (w, id)
}

fn volley_center(w: &World, id: usize, selected: usize) -> Vec3 {
    use tenchu_kurenai::{math::sin_cos, mission::HitEvent};

    assert!(w.mission.hit_events.iter().any(|e| matches!(
        e, HitEvent::Communication {sender, target, kind: 6, frames: 20} if *sender == id && *target == Some(selected)
    )));
    let hero = [&w.player, &w.partner.as_ref().unwrap().player][selected];
    let (s, c) = sin_cos(hero.model.rotation.y);
    hero.actor.stage_position - Vec3::new(20. * s, 900., 20. * c)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_overhead_after_removal() -> tenchu_assets::Result<()> {
    use crate::kurenai::checkpoint_tests::world_state;
    use tenchu_kurenai::{checkpoint::WorldSnapshot, world::ActorEdit};

    for (victim, retire) in [(0, true), (1, true), (0, false), (1, false)] {
        let (mut w, id) = overhead_archer(if retire { 1 - victim } else { victim });
        let idle = Port::default();
        let slot = id - 0x100;
        if retire {
            let arena = w.roster.get(1).unwrap().unit.actor.stage_position;
            for _ in 0..32 {
                step(&mut w, &idle);
            }
            // Change targets during the ascent, then retire the archer.
            let point = w.floor_below(arena + Vec3::new(60., -180., -86.)).unwrap();
            w.edit_actor(victim, ActorEdit::Move(point))?;
            for _ in 32..49 {
                step(&mut w, &idle);
            }
            assert_eq!(w.roster.get(slot).unwrap().unit.actor.target, Some(victim));
            w.edit_actor(id, ActorEdit::Remove)?;
            for _ in 49..56 {
                step(&mut w, &idle);
            }
            assert!(w.roster.get(slot).is_none());
            w.restore(world_state(&w)?.decode::<WorldSnapshot>()?)?;
            let moved = w.floor_below(point + Vec3::new(0., -240., 120.)).unwrap();
            w.edit_actor(victim, ActorEdit::Move(moved))?;
        } else {
            // Death unlinks the target before the projectile turns back.
            let dead = if victim == 0 {
                &mut w.player.actor
            } else {
                &mut w.partner.as_mut().unwrap().player.actor
            };
            dead.life = 0.;
            dead.change_action(0x20);
            for _ in 0..56 {
                step(&mut w, &idle);
            }
        }
        for _ in 56..85 {
            step(&mut w, &idle);
        }
        assert_eq!(w.mission.combat.players[victim].is_some(), retire);
        let center = volley_center(&w, id, victim);
        let bolt = w
            .mission
            .items
            .items
            .iter()
            .find(|i| i.owner == Some(id) && i.code == 0x276d)
            .unwrap();
        assert_eq!(bolt.body.position, center);
        for _ in 85..=140 {
            step(&mut w, &idle);
        }
        let heroes = [&w.player.actor, &w.partner.as_ref().unwrap().player.actor];
        assert_eq!(heroes[1 - victim].life, 100.);
        if retire {
            assert!(heroes[victim].life < 100.);
            assert_eq!(heroes[victim].damage.owner, Some(id));
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_overhead_bolts() {
    for selected in [0, 1] {
        let (mut w, id) = overhead_archer(selected);
        let idle = Port::default();
        for _ in 0..85 {
            step(&mut w, &idle);
        }
        assert_eq!(
            w.roster.get(id - 0x100).unwrap().unit.actor.target,
            Some(selected)
        );
        let center = volley_center(&w, id, selected);
        let bolts = |world: &World| {
            world
                .mission
                .items
                .items
                .iter()
                .filter(|i| i.owner == Some(id) && i.code == 0x276d)
                .map(|i| i.body.position)
                .collect::<Vec<_>>()
        };
        assert_eq!(bolts(&w), [center]);
        // The other boss starts a combo near P1. He should step out
        // only if the warning places the volley near him, even after
        // the archer switches targets.
        let position = w.player.actor.stage_position + Vec3::Z * 185.;
        let ally = w.spawn_actor(0, position, 0, &mut || 7).unwrap() - 0x100;
        let c = &mut w.roster.get_mut(ally).unwrap().unit.actor;
        c.flags |= 0x80008000;
        c.target = Some(0);
        c.behavior_state = 17;
        c.change_action(0x33);
        w.roster.get_mut(id - 0x100).unwrap().unit.actor.target = Some(1 - selected);
        for (i, axis) in [Vec3::Z, Vec3::NEG_Z, Vec3::X, Vec3::NEG_X]
            .into_iter()
            .enumerate()
        {
            step(&mut w, &idle);
            assert_eq!(bolts(&w)[i + 1], center + axis * 60.);
        }
        for _ in 90..=107 {
            step(&mut w, &idle);
        }
        let ally = &w.roster.get(ally).unwrap().unit.actor;
        assert_eq!(ally.action, if selected == 0 { 0x3e } else { 0x33 });
    }
}

fn paired_combat(clash: bool, initiators: [bool; 2]) -> (World, usize, [Port; 2]) {
    paired_combat_at(clash, initiators, 200.)
}

pub(crate) fn paired_combat_at(
    clash: bool,
    initiators: [bool; 2],
    offset: f32,
) -> (World, usize, [Port; 2]) {
    let mut w = load(0, false);
    for _ in 0..12 {
        step(&mut w, &Port::default());
    }
    let (place, _, _) = active_guard(&w);
    let pos = w.player.actor.position + Vec3::X * offset;
    pair_at(w, place, pos, clash, initiators)
}

fn pair_at(
    mut w: World,
    place: usize,
    pos: Vec3,
    clash: bool,
    initiators: [bool; 2],
) -> (World, usize, [Port; 2]) {
    use tenchu_assets::kurenai::sequence::Attack;
    use tenchu_kurenai::input::CIRCLE;

    let blade = Attack {
        slot: 0,
        shape: 1,
        radius: 10,
        height: 0,
        damage: 1,
        impact: 0,
        offset: [0; 3],
        flags: 0x100000,
        bones: [0; 2],
    };
    let distance = if clash { 110. } else { 60. };
    let id = w
        .spawn_actor(place, pos - Vec3::Z * distance, 180, &mut || 7)
        .unwrap();
    w.mission.master.precaution = 17;
    w.mission.pending_precaution = 17;
    w.mission.enemy_control = 1;
    w.mission.random = Default::default();
    let guard = &mut w.roster.get_mut(id - 0x100).unwrap().unit;
    let partner = w.partner.as_mut().unwrap();
    if clash {
        guard.actor.strike.slots[0] = Some(blade);
        guard.actor.strike.flags = blade.flags;
        guard.weapons.attach(&guard.actor);
    } else {
        // A boosted Hard-mode guard always escapes the first reversible grab.
        guard.actor.change_action(1);
        guard.actor.guard.boost = 75;
        w.mission.difficulty = 2;
        w.data.rates.level[2].offset_reversal = 0.;
        partner.data.rates.level[2].offset_reversal = 0.;
    }
    guard.actor.update_contact(&mut w.mission.combat, false);
    let mut controls = [Port::default(), Port::default()];
    for (i, (p, camera)) in [
        (&mut w.player, &w.camera),
        (&mut partner.player, &partner.camera),
    ]
    .into_iter()
    .enumerate()
    {
        p.actor.position = pos + Vec3::X * if i == 0 { -30. } else { 30. };
        p.actor.stage_position = p.actor.position;
        p.actor.previous_stage_position = p.actor.position;
        p.actor.rotation.y = 0.;
        p.model.set_position(p.actor.position);
        p.model.set_direction(p.actor.rotation);
        if initiators[i] {
            if clash {
                p.actor.strike.slots[0] = Some(blade);
                p.actor.strike.flags = blade.flags;
                p.weapons.attach(&p.actor);
            } else {
                let (x, y) = camera.view().yaw.sin_cos();
                controls[i].update(Pad {
                    buttons: CIRCLE,
                    left: [(127. + 127. * x) as u8, (127. + 127. * y) as u8],
                    ..Default::default()
                });
            }
        }
        w.mission.combat.players.swap(0, i);
        p.actor.update_contact(&mut w.mission.combat, true);
        w.mission.combat.players.swap(0, i);
    }
    (w, id, controls)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_pit_pairs() {
    use tenchu_kurenai::{game::Screen, input::CIRCLE};

    let edge = Vec3::new(7260., -1600., -4230.);
    for (owner, clash) in [(0, true), (1, true), (1, false)] {
        let mut w = load(5, false);
        for _ in 0..12 {
            step(&mut w, &Port::default());
        }
        let (mut w, id, mut ports) = pair_at(w, 0, edge, clash, [owner == 0, owner == 1]);
        let guard = &mut w.roster.get_mut(id - 0x100).unwrap().unit.actor;
        guard.guard.boost = 0;
        guard.update_contact(&mut w.mission.combat, false);
        w.mission.difficulty = 0;
        w.mission.game.flags = 0;
        for data in [&mut w.data, &mut w.partner.as_mut().unwrap().data] {
            data.rates.level[0].offset_escape = 0.;
            data.rates.level[0].offset_reversal = 0.;
        }

        let mut confirmed = false;
        let finish = if clash { 112 } else { 385 };
        for t in 0..=finish {
            if !confirmed
                && w.mission.game.screen == Screen::Continue
                && w.mission.game.prompt_alpha >= 128.
            {
                ports[0].update(Pad {
                    buttons: CIRCLE,
                    ..Default::default()
                });
                confirmed = true;
            }
            w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 0)
                .unwrap();
            let heroes = [&w.player.actor, &w.partner.as_ref().unwrap().player.actor];
            let actor = heroes[owner];
            match (t, clash) {
                (0, true) => assert_eq!(actor.action, 0x4a),
                (22, true) => {
                    // A natural loss of the clash opponent during recovery.
                    assert_eq!((actor.action, actor.step), (0x4a, 6));
                    assert!(w.roster.get(id - 0x100).unwrap().unit.actor.pitfall);
                    assert!(w.mission.combat.object(Some(id)).is_none());
                }
                (2, false) => assert_eq!((actor.action, actor.offset_partner), (0x42, Some(id))),
                (160, false) => {
                    assert!(actor.pitfall);
                    assert!(w.mission.combat.players[owner].is_none());
                }
                (262, false) => assert_eq!(w.mission.game.screen, Screen::Continue),
                _ => {}
            }
            for p in &mut ports {
                p.update(Pad::default());
            }
        }

        let combat = &w.mission.combat;
        let heroes = [&w.player.actor, &w.partner.as_ref().unwrap().player.actor];
        assert_eq!(heroes[owner].action, 1);
        assert!(
            heroes
                .iter()
                .all(|p| !p.pitfall && p.offset_partner.is_none())
        );
        assert!(combat.players.iter().all(Option::is_some));
        assert_eq!(w.mission.game.screen, Screen::Playing);
        assert_eq!(w.mission.score.continues, i16::from(!clash));
        if clash {
            assert!(combat.corpses.ids().next().is_none());
        } else {
            assert_eq!(combat.corpses.ids().collect::<Vec<_>>(), [id]);
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_edit_before_pair() {
    use tenchu_kurenai::world::ActorEdit;
    for edit in [ActorEdit::Remove, ActorEdit::Defeat] {
        for clash in [false, true] {
            for owner in 0..2 {
                let (mut w, id, mut ports) = paired_combat(clash, [owner == 0, owner == 1]);
                w.edit_actor(id, edit).unwrap();
                for _ in 0..5 {
                    w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)
                        .unwrap();
                    let hero = [&w.player, &w.partner.as_ref().unwrap().player][owner];
                    assert!(!matches!(hero.actor.action, 0x42 | 0x4a));
                    for port in &mut ports {
                        port.update(Pad::default());
                    }
                }
                let guard = w.roster.get(id - 0x100);
                if matches!(edit, ActorEdit::Remove) {
                    assert!(guard.is_none());
                } else {
                    let c = &guard.unwrap().unit.actor;
                    assert_eq!((c.action, c.life), (0x20, 0.));
                }
            }
        }
    }
}

fn lock_targets(closer: usize) -> (World, Vec3, usize, usize) {
    let mut w = load(0, false);
    for _ in 0..12 {
        step(&mut w, &Port::default());
    }
    w.mission.game.flags = 0;
    w.mission.enemy_control = 1;
    let at = Vec3::new(3487.5, -1300., -1487.5);
    place_hero(&mut w, closer, at, 0.);
    place_hero(&mut w, 1 - closer, at + Vec3::X * 130., 0.);
    let first = w
        .spawn_actor(0, at - Vec3::Z * 260., 180, &mut || 7)
        .unwrap();
    let next = w
        .spawn_actor(0, at - Vec3::Z * 410., 180, &mut || 7)
        .unwrap();
    (w, at, first, next)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_retired_lock() {
    use tenchu_kurenai::world::ActorEdit;

    for (closer, edit) in [
        (0, None),
        (1, None),
        (0, Some(ActorEdit::Remove)),
        (1, Some(ActorEdit::Defeat)),
    ] {
        let (mut w, _, first, next) = lock_targets(closer);
        let mut port = Port::default();
        for tick in 0..8 {
            if tick == 4 {
                if let Some(edit) = edit {
                    w.edit_actor(first, edit).unwrap();
                } else {
                    assert!(w.roster.kill_enemy(first - 0x100));
                }
            }
            if matches!(tick, 0 | 5) {
                w.mission.master.precaution = 17;
                w.mission.pending_precaution = 17;
            }
            port.update(Pad {
                buttons: R2,
                ..Default::default()
            });
            w.tick_coop([&port; 2], [Control::default(); 2], &mut || 7)
                .unwrap();
            let p = w.partner.as_ref().unwrap();
            let locks = [&w.player, &p.player].map(|h| h.lock_target.map(|t| t.id));
            let gauges = [&w.mission.lock_gauge, &p.lock_gauge].map(|g| (g.target, g.alpha));
            match tick {
                3 => assert_eq!(locks, [Some(first); 2]),
                4 => assert_eq!(locks, [None; 2]),
                5 => assert_eq!(locks, [Some(next); 2]),
                6 => assert_eq!(gauges, [(Some(first), 124); 2]),
                7 => assert_eq!(gauges, [(Some(next), 128); 2]),
                _ => (),
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_cannot_remove_guard_mid_throw() {
    use tenchu_kurenai::world::ActorEdit;

    for (owner, hit) in [(0, 51), (1, 64)] {
        let (mut w, id, mut controls) = paired_combat(false, [owner == 0, owner == 1]);
        let slot = id - 0x100;
        let guard = &mut w.roster.get_mut(slot).unwrap().unit.actor;
        guard.life = 2.;
        guard.guard.boost = 0;
        guard.update_contact(&mut w.mission.combat, false);
        w.data.rates.level[2].offset_escape = 0.;
        w.partner.as_mut().unwrap().data.rates.level[2].offset_escape = 0.;
        for t in 0..=208 {
            let [a, b] = &controls;
            w.tick_coop([a, b], [Control::default(); 2], &mut || 0)
                .unwrap();
            if t == hit {
                let c = &w.roster.get(slot).unwrap().unit.actor;
                assert_eq!((c.life, c.action), (0., 0x43));
                // Ayame already released wall alignment while Rin still holds the guard.
                assert_eq!(c.offset_partner, (owner == 1).then_some(owner));
                assert!(w.edit_actor(id, ActorEdit::Remove).is_err());
            }
            if t == 205 {
                let c = &w.roster.get(slot).unwrap().unit.actor;
                assert_eq!((c.life, c.action), (0., 0x21));
                w.edit_actor(id, ActorEdit::Remove).unwrap();
            }
            for control in &mut controls {
                control.update(Pad::default());
            }
        }
        assert!(w.roster.get(slot).is_none());
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_contested_combat() {
    // Both heroes attempt the same guard, then repeat with only P2.
    for (clash, owner) in [(true, 0), (true, 1), (false, 0), (false, 1)] {
        let (mut w, id, mut controls) = paired_combat(clash, [owner == 0, true]);
        for t in 0..=250 {
            let [a, b] = &controls;
            w.tick_coop([a, b], [Control::default(); 2], &mut || 0)
                .unwrap();
            let guard = &w.roster.get(id - 0x100).unwrap().unit.actor;
            let heroes = [&w.player.actor, &w.partner.as_ref().unwrap().player.actor];
            let (actor, other) = (heroes[owner], heroes[1 - owner]);
            assert_eq!(other.offset_partner, None);
            match t {
                0 => {
                    assert_eq!(guard.damage.source, Some(owner));
                    assert_eq!(actor.damage.target, Some(id));
                    assert_eq!(actor.action, if clash { 0x4a } else { 0x42 });
                    assert!(!matches!(other.action, 0x42..=0x47 | 0x4a));
                }
                1 if clash => {
                    assert_eq!(actor.offset_partner, Some(id));
                    assert_eq!(guard.offset_partner, Some(owner));
                }
                2 if !clash => assert_eq!((actor.action, guard.action), (0x49, 0x48)),
                250 => {
                    assert_eq!((actor.action, other.action), (1, 1));
                    assert_eq!((actor.offset_partner, guard.offset_partner), (None, None));
                }
                _ => (),
            }
            for control in &mut controls {
                control.update(Pad::default());
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_clash_interruption() {
    use tenchu_kurenai::{
        input::{Pulse, SQUARE},
        mission::HitEvent,
        world::ActorEdit,
    };
    for (owner, impact) in [(0, 24), (1, 22)] {
        let striker = 1 - owner;
        let (mut w, id, mut ports) = paired_combat(true, [owner == 0, owner == 1]);
        let guard = &mut w.roster.get_mut(id - 0x100).unwrap().unit.actor;
        guard.flags |= 0x8000;
        guard.update_contact(&mut w.mission.combat, false);
        let mut frame = 0.;
        for tick in 0..=impact + 4 {
            if tick == 8 {
                let heroes = [
                    &mut w.player.actor,
                    &mut w.partner.as_mut().unwrap().player.actor,
                ];
                heroes[striker].status |= 0x20;
                heroes[striker].disguise_time = 180;
            }
            ports[striker].update(Pad {
                buttons: if tick == 8 { SQUARE } else { 0 },
                ..Default::default()
            });
            w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 0)
                .unwrap();
            let guard = &w.roster.get(id - 0x100).unwrap().unit.actor;
            let heroes = [&w.player, &w.partner.as_ref().unwrap().player];
            let attacker = heroes[striker];
            if tick == 1 {
                assert_eq!(w.mission.clash_plates_for(owner).count(), 2);
                assert_eq!(w.mission.clash_plates_for(striker).count(), 0);
            } else if tick + 1 == impact {
                assert_eq!(guard.offset_partner, Some(owner));
                assert!(attacker.actor.disguise_time > 0);
            } else if tick == impact {
                assert_eq!((guard.action, guard.life), (0x24, 31.5));
                assert_eq!(guard.offset_partner, None);
                assert_eq!(heroes[owner].actor.offset_partner, None);
                assert_eq!(attacker.actor.disguise_time, 0);
                let hits = w
                    .mission
                    .hit_events
                    .iter()
                    .filter_map(|event| match event {
                        HitEvent::Rumble {
                            port,
                            pulse: Pulse::Hit,
                            ..
                        } => Some(*port),
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                assert_eq!(hits, [striker as u8]);
                // In this opening Ayame has only her right blade active.
                let sprays = w.mission.particles.tasks.iter().filter(|task|
                    matches!(task, tenchu_kurenai::particles::Task::Animation(a) if a.kind == 294)
                ).count();
                assert_eq!(sprays, usize::from(attacker.actor.model_resource == 5));
                frame = attacker.model.frame;
            } else if tick == impact + 4 {
                assert!((attacker.model.frame - frame - 1.).abs() < 1e-5);
                assert_eq!(attacker.actor.status & 0x20, 0);
            }
        }
        // After the partner's hit, the guard can leave while the original
        // attacker still has to finish motion 39.
        let heroes = [&w.player, &w.partner.as_ref().unwrap().player];
        let actor = &heroes[owner].actor;
        assert_eq!((actor.action, actor.step, actor.motion), (0x4a, 6, 39));
        w.edit_actor(id, ActorEdit::Remove).unwrap();
        for _ in 0..120 {
            w.tick_coop([&Port::default(); 2], [Control::default(); 2], &mut || 0)
                .unwrap();
        }
        assert!(w.roster.get(id - 0x100).is_none());
        let heroes = [&w.player, &w.partner.as_ref().unwrap().player];
        assert_eq!(heroes[owner].actor.action, 1);
    }
}

fn boss_hold(victim: usize) -> (World, usize, usize) {
    let mut w = load(14, false);
    for _ in 0..12 {
        step(&mut w, &Port::default());
    }
    let pos = w.player.actor.position;
    let owner = w
        .spawn_actor(0, pos - Vec3::Z * 60., 180, &mut || 7)
        .unwrap();
    let ally = w
        .spawn_actor(1, pos + Vec3::X * 500., 180, &mut || 7)
        .unwrap();
    start_boss_pair(&mut w, owner, victim, 0x46);
    (w, owner, ally)
}

fn start_boss_pair(w: &mut World, owner: usize, victim: usize, action: i32) {
    use tenchu_kurenai::mission::ActorResponse;

    let slot = owner - 0x100;
    let m = &mut w.mission;
    m.enemy_control = 1;
    let pair = |other| ActorResponse::Grapple {
        source: owner,
        target: victim,
        other,
        special: false,
    };
    let boss = &mut w.roster.get_mut(slot).unwrap().unit;
    boss.actor.target = Some(victim);
    let player = if victim == 0 {
        &mut w.player
    } else {
        &mut w.partner.as_mut().unwrap().player
    };
    m.apply_response(
        &mut boss.actor,
        &mut boss.model,
        pair(player.actor.definition),
    );
    m.apply_response(
        &mut player.actor,
        &mut player.model,
        pair(boss.actor.definition),
    );
    match action {
        0x42 => (),
        0x44 => {
            boss.actor.change_action(0x44);
            player.actor.change_action(0x45);
        }
        0x46 => {
            boss.actor.alternate_grab = true;
            player.actor.alternate_grab = true;
        }
        _ => unreachable!(),
    }
    boss.actor.update_contact(&mut m.combat, false);
    m.combat.players.swap(0, victim);
    player.actor.update_contact(&mut m.combat, true);
    m.combat.players.swap(0, victim);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_boss_throw_recovery() {
    use tenchu_kurenai::world::ActorEdit;

    // The boss can return to AI while the recipient still has to stand up.
    for (episode, place, victim, attack, stand) in [
        (3, 0, 0, 0x42, 182),
        (3, 0, 1, 0x44, 63),
        (14, 0, 0, 0x44, 184),
        (14, 1, 1, 0x42, 62),
    ] {
        let mut w = load(episode, false);
        for _ in 0..12 {
            step(&mut w, &Port::default());
        }
        if episode == 3 {
            // Place the extra combatant after the pursuit camera.
            w.mission.game.episode_step = 8;
            w.mission.game.judgment = 2;
        }
        let pos = w.player.actor.position - Vec3::Z * 60.;
        let owner = w.spawn_actor(place, pos, 180, &mut || 7).unwrap();
        let slot = owner - 0x100;
        start_boss_pair(&mut w, owner, victim, attack);
        w.mission.game.flags = 0;
        let mut removed = false;
        for _ in 0..540 {
            w.tick_coop([&Port::default(); 2], [Control::default(); 2], &mut || 0)
                .unwrap();
            let heroes = [&w.player.actor, &w.partner.as_ref().unwrap().player.actor];
            let actor = heroes[victim];
            if !removed && w.roster.get(slot).unwrap().unit.actor.action == 5 {
                assert_eq!((actor.action, actor.motion), (attack + 1, stand));
                assert_eq!(actor.offset_partner, None);
                w.edit_actor(owner, ActorEdit::Remove).unwrap();
                removed = true;
            } else if removed && actor.action == 1 {
                break;
            }
        }
        assert!(removed && w.roster.get(slot).is_none());
        let heroes = [&w.player.actor, &w.partner.as_ref().unwrap().player.actor];
        assert_eq!(heroes[victim].action, 1);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_boss_hold_rescue() {
    use tenchu_kurenai::{input::SQUARE, world::ActorEdit};

    for (victim, hit) in [(0, 99), (1, 101)] {
        for lethal in [false, true] {
            let (mut w, owner, _) = boss_hold(victim);
            let slot = owner - 0x100;
            w.mission.game.flags = 0;
            if lethal {
                let boss = &mut w.roster.get_mut(slot).unwrap().unit.actor;
                boss.life = 1.;
                boss.update_contact(&mut w.mission.combat, false);
            }
            let striker = 1 - victim;
            let mut ports = [Port::default(), Port::default()];
            for t in 0..=hit + 60 {
                if t == 85 {
                    let boss = &w.roster.get(slot).unwrap().unit.actor;
                    let pos = boss.position + Vec3::Z * 90.;
                    place_hero(&mut w, striker, pos, 0.);
                }
                ports[striker].update(Pad {
                    buttons: if t == 85 { SQUARE } else { 0 },
                    ..Default::default()
                });
                w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 0)
                    .unwrap();
                let heroes = [&w.player.actor, &w.partner.as_ref().unwrap().player.actor];
                let p = heroes[victim];
                if t == hit {
                    assert_eq!((p.action, p.step, p.motion), (0x43, 3, 171));
                    let boss = &w.roster.get(slot).unwrap().unit.actor;
                    assert_eq!(boss.action, if lethal { 0x20 } else { 0x24 });
                    if !lethal {
                        w.edit_actor(owner, ActorEdit::Remove).unwrap();
                    }
                } else if t == hit + 1 {
                    assert_eq!((p.action, p.step, p.motion), (0x43, 4, 173));
                } else if t == hit + 60 {
                    assert_eq!((p.action, p.offset_partner), (1, None));
                    assert_eq!(w.roster.get(slot).is_some(), lethal);
                }
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_boss_hold_removal() {
    use tenchu_kurenai::world::ActorEdit;
    let (mut w, owner, ally) = boss_hold(0);
    let slot = owner - 0x100;

    for tick in 0..=170 {
        if tick == 91 {
            w.edit_actor(ally, ActorEdit::Remove).unwrap();
        }
        if tick == 170 {
            // A later target selection must survive the previous victim's
            // retained hold pointer, even if the boss has not moved away.
            w.roster.get_mut(slot).unwrap().unit.actor.target = Some(1);
        }
        w.tick_coop(
            [&Port::default(), &Port::default()],
            [Control::default(); 2],
            &mut || 0,
        )
        .unwrap();
        let boss = &w.roster.get(slot).unwrap().unit.actor;
        let p = &w.player.actor;
        match tick {
            90 => {
                assert_eq!(
                    (boss.hold_partner, p.hold_partner),
                    (Some(ally), Some(owner))
                );
                assert_eq!((boss.motion, p.motion), (170, 171));
            }
            93 => assert_eq!((boss.motion, p.motion), (172, 171)),
            94 => assert_eq!((boss.motion, p.motion), (172, 173)),
            170 => {
                assert_eq!((p.action, p.offset_partner), (1, None));
                assert_eq!((boss.target, boss.offset_partner), (Some(1), None));
            }
            _ => (),
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_place_guard() {
    use tenchu_kurenai::world::ActorEdit;
    let mut w = load(0, false);
    let idle = Port::default();
    for _ in 0..12 {
        step(&mut w, &idle);
    }
    let (source, model, health) = active_guard(&w);
    let original = w.roster.get(source).unwrap().unit.actor.id;
    let pos = w.player.actor.position - Vec3::Z * 180.;
    let before = (w.roster.active_count(), w.mission.enemies.alive);
    assert!(w.spawn_actor(usize::MAX, pos, 0, &mut || panic!()).is_err());
    assert!(
        w.spawn_actor(source, Vec3::NAN, 0, &mut || panic!())
            .is_err()
    );
    let id = w.spawn_actor(source, pos, 270, &mut || 7).unwrap();
    assert_ne!(id, original);
    let copy = w.roster.get(id - 0x100).unwrap();
    assert_eq!(copy.state.placement, source);
    let c = &copy.unit.actor;
    assert_eq!(
        (c.position, c.stage_position, c.previous_stage_position),
        (pos, pos, pos)
    );
    assert!((c.rotation.y + std::f32::consts::FRAC_PI_2).abs() < 1e-5);
    assert_eq!((c.life, c.model_resource), (health, model));
    assert!(w.mission.combat.poses.contains_key(&id));
    assert_eq!(w.mission.enemies.alive, before.1 + 1);
    assert_eq!(w.roster.active_count(), before.0 + 1);
    for _ in 0..8 {
        step(&mut w, &idle);
    }
    assert!(w.mission.combat.object(Some(id)).is_some());
    assert_eq!(w.roster.get(source).unwrap().unit.actor.id, original);
    w.edit_actor(id, ActorEdit::Remove).unwrap();
    for _ in 0..8 {
        step(&mut w, &idle);
    }
    assert_eq!(w.roster.active_count(), before.0);
    assert!(w.mission.combat.object(Some(id)).is_none());
    assert_eq!(w.mission.combat.players.map(|p| p.unwrap().id), [0, 1]);
    assert_eq!(w.spawn_actor(source, pos, 0, &mut || 7).unwrap(), id);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_spear_trap() {
    use tenchu_kurenai::{input::START, player::View, projection::Projection, world::ActorEdit};

    for ep in [9, 10] {
        let mut w = load(ep, true);
        let idle = Port::default();
        let mut skip = Port::default();
        skip.digital.held = START;
        for _ in 0..160 {
            w.tick_coop([&skip, &idle], [Control::default(); 2], &mut || 7)
                .unwrap();
        }
        assert_eq!(w.mission.game.flags & 9, 0);
        let first = w.player.actor.id;
        let second = w.partner.as_ref().unwrap().player.actor.id;
        let [runner, other] = if ep == 9 {
            [first, second]
        } else {
            [second, first]
        };
        let start = w.player.actor.stage_position;
        let spear = w
            .mission
            .items
            .items
            .iter()
            .find(|i| i.code == 0x2781)
            .unwrap()
            .id;
        let item = |w: &World| w.mission.items.item(spear).unwrap().body.position;
        let pos = w.floor_below(Vec3::new(510., -1350., -3950.)).unwrap();
        w.edit_actor(runner, ActorEdit::Move(pos)).unwrap();
        step(&mut w, &idle);
        let strike = |w: &World| w.mission.combat.object(Some(spear)).map(|o| o.strike);
        let shot = strike(&w).unwrap();
        assert_eq!(
            (shot.flags, shot.damage, shot.hits[0]),
            (0x2000c, 10., Hit::None)
        );
        assert_eq!(item(&w).x, -120.);
        for _ in 1..=8 {
            step(&mut w, &idle);
        }
        assert_eq!(
            strike(&w).unwrap().hits[0],
            Hit::Sphere {
                center: Vec3::new(490., -1330., -3950.),
                radius: 15.,
            }
        );
        let camera = Projection::player(
            View {
                eye: Vec3::new(360., -1660., -3400.),
                target: Vec3::new(360., -1250., -3950.),
                ..Default::default()
            },
            450.,
        );
        let model = w
            .item_models(camera.eye, pos)
            .find(|i| i.id == spear)
            .unwrap();
        assert_eq!((model.slot, model.index), (77, 19));
        assert_eq!(model.matrix.w_axis.truncate(), item(&w));
        assert!(!w.item_models(camera.eye, start).any(|i| i.id == spear));
        let shadow = |viewer| traps::spear_shadow(&w, camera, viewer, 32);
        assert!(shadow(pos) && !shadow(start));
        step(&mut w, &idle);
        let runner_state = w.mission.combat.object(Some(runner)).unwrap();
        assert_eq!(runner_state.last_hit, Some(spear));
        assert!(runner_state.life < 100.);
        assert_eq!(w.mission.combat.object(Some(other)).unwrap().life, 100.);
        for _ in 10..=17 {
            step(&mut w, &idle);
        }
        assert_eq!(item(&w).x, 1130.);
        assert_eq!(strike(&w).unwrap().id, shot.id);
        step(&mut w, &idle);
        assert!(strike(&w).is_none());
        let lodged = w
            .item_models(camera.eye, pos)
            .find(|i| i.id == spear)
            .unwrap();
        assert!(
            (lodged
                .matrix
                .w_axis
                .truncate()
                .distance(Vec3::new(1320., -1330., -3950.))
                - 190.)
                .abs()
                < 0.001
        );
        assert_eq!(lodged.color[3], 127. / 128.);

        // Both stages have a pit under the lane. Wait for the reset
        // with one player just inside the wider rearm region.
        w.edit_actor(runner, ActorEdit::Move(start)).unwrap();
        let edge = w.floor_below(Vec3::new(1280., -1350., -3950.)).unwrap();
        w.edit_actor(other, ActorEdit::Move(edge)).unwrap();
        for _ in 19..=136 {
            step(&mut w, &idle);
        }
        assert_eq!(w.mission.items.item(spear).unwrap().alpha, 9.);
        for _ in 137..=176 {
            step(&mut w, &idle);
            assert!(!w.mission.items.item(spear).unwrap().visible);
        }
        for _ in 177..=191 {
            step(&mut w, &idle);
        }
        assert_eq!(item(&w).x, -120.);
        w.edit_actor(runner, ActorEdit::Move(pos)).unwrap();
        step(&mut w, &idle);
        assert!(strike(&w).is_none());
        w.edit_actor(other, ActorEdit::Move(start)).unwrap();
        w.edit_actor(runner, ActorEdit::Move(start)).unwrap();
        step(&mut w, &idle);
        w.edit_actor(runner, ActorEdit::Move(pos)).unwrap();
        step(&mut w, &idle);
        assert_ne!(strike(&w).unwrap().id, shot.id);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_bandages() {
    use tenchu_core::game::bleeding::Settings;
    use tenchu_kurenai::{
        combat::Opponent,
        input::{RIGHT, TRIANGLE},
    };
    for hook in [false, true] {
        let mut w = load(0, false);
        for _ in 0..12 {
            step(&mut w, &Port::default());
        }
        w.mission.game.flags = 0;
        let settings = Settings {
            enabled: true,
            chance: 100,
            bandages: 1,
            ..Default::default()
        };
        let attacker = Opponent {
            category: 1000,
            id: 256,
            ..Default::default()
        };
        for c in [
            &mut w.player.actor,
            &mut w.partner.as_mut().unwrap().player.actor,
        ] {
            if hook {
                let kit = tenchu_kurenai::save::Save::default().loadout(Hero::Rin);
                c.inventory.preset(&kit.chosen);
            }
            c.wound.configure(settings, c.id as u32);
            w.mission.lose_life(c, 2., Some(&attacker), 0, &mut || 7);
            assert!(c.wound.state().unwrap().active);
        }
        let mut port = Port::default();
        port.update(Pad {
            buttons: RIGHT,
            ..Default::default()
        });
        step(&mut w, &port);
        let partner = w.partner.as_ref().unwrap();
        assert!(partner.player.actor.wound.selected());
        assert!(!w.player.actor.wound.selected());
        assert!(!partner.placed_hud(Default::default()).is_empty());
        port.update(Pad {
            buttons: TRIANGLE,
            ..Default::default()
        });
        step(&mut w, &port);
        for _ in 0..7 {
            port.update(Pad::default());
            step(&mut w, &port);
        }
        let p = &w.partner.as_ref().unwrap().player.actor;
        assert_eq!(p.inventory.count(10000), u8::from(hook));
        assert_ne!(p.action, 0x61);
        let other = p.wound.state().unwrap();
        assert_eq!((other.active, other.bandages), (false, 0));
        let first = w.player.actor.wound.state().unwrap();
        assert_eq!((first.active, first.bandages), (true, 1));
        w.player.actor.wound.input(true);
        step(&mut w, &port);
        assert!(!w.player.actor.wound.state().unwrap().active);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_stealth_pairs() {
    use tenchu_kurenai::input::SQUARE;
    // Competing for one target, independent kills, and Rin's double kill.
    for (offset, owners) in [
        (None, &[0][..]),
        (Some(-300.), &[1, 0]),
        (Some(120.), &[1, 1]),
    ] {
        let mut w = load(0, false);
        for _ in 0..12 {
            step(&mut w, &Port::default());
        }
        let (place, _, _) = active_guard(&w);
        let pos = w.player.actor.position + Vec3::new(200., 0., -60.);
        let ids: Vec<_> = std::iter::once(0.)
            .chain(offset)
            .map(|x| {
                w.spawn_actor(place, pos + Vec3::new(x, 0., -60.), 0, &mut || 7)
                    .unwrap()
            })
            .collect();
        w.mission.master.precaution = 1;
        let mut controls = [Port::default(), Port::default()];
        for (i, p) in [&mut w.player, &mut w.partner.as_mut().unwrap().player]
            .into_iter()
            .enumerate()
        {
            p.actor.position = pos
                + Vec3::X
                    * if i == 1 {
                        0.
                    } else if owners == [1, 0] {
                        -300.
                    } else {
                        -50.
                    };
            p.actor.stage_position = p.actor.position;
            p.actor.rotation.y = 0.;
            p.model.set_position(p.actor.position);
            p.model.set_direction(p.actor.rotation);
            p.actor.change_action(1);
            p.actor.update_contact(&mut w.mission.combat, true);
            if owners.contains(&i) || i == 1 {
                controls[i].update(Pad {
                    buttons: SQUARE,
                    ..Default::default()
                });
            }
        }
        for (&id, &owner) in ids.iter().zip(owners) {
            w.roster.get_mut(id - 0x100).unwrap().unit.actor.target = Some(1 - owner);
        }
        let [a, b] = &controls;
        w.tick_coop([a, b], [Control::default(); 2], &mut || 7)
            .unwrap();
        let partner = w.partner.as_ref().unwrap();
        for (i, event) in [&w.mission.stealth.event, &partner.stealth.event]
            .into_iter()
            .enumerate()
        {
            assert_eq!(event.is_some(), owners.contains(&i));
        }
        for (&id, &owner) in ids.iter().zip(owners) {
            let c = &w.roster.get(id - 0x100).unwrap().unit.actor;
            let attacker = [&w.player, &partner.player][owner];
            assert_eq!(c.damage.source, Some(owner));
            assert_eq!(c.damage.target_motions, Some(attacker.actor.definition));
            assert_eq!(c.action, attacker.actor.action + 1);
            assert_eq!(c.life, 0.);
        }
        for _ in 0..600 {
            step(&mut w, &Port::default());
            if w.mission.game.shift_locks == 0 {
                break;
            }
        }
        assert_eq!(w.mission.game.shift_locks, 0);
        assert_eq!(w.mission.game.player_pauses, 0);
        assert!(w.mission.stealth.event.is_none());
        assert!(w.partner.as_ref().unwrap().stealth.event.is_none());
        assert_eq!(w.mission.score.stealth_kills as usize, owners.len());
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_stow_unarmed_stealth() {
    use tenchu_kurenai::{
        input::{R3, SQUARE},
        practice::StealthStyle::*,
    };

    for (hero, owner, style, enabled, action, kept) in [
        (Hero::Rin, 0, Front, true, 0x4b, true),
        (Hero::Rin, 1, FromAbove, true, 0x53, true),
        (Hero::Rin, 0, Uneven, true, 0x55, true),
        (Hero::Rin, 1, Front, false, 0x4b, false),
        (Hero::Rin, 0, Back, true, 0x4d, false),
        (Hero::Rin, 1, Left, true, 0x4f, false),
        (Hero::Ayame, 0, Front, true, 0x4b, false),
    ] {
        let mut w = layout_hero(0, false, 0, if owner == 0 { hero } else { hero.other() });
        w.mission.practice.actions.stealth_style = style;
        let controls = &mut w.mission.practice.actions.sheathing.controls;
        controls.enabled = true;
        controls.stay_unarmed = enabled;
        let mut ports = [Port::default(), Port::default()];
        let mut tick = |w: &mut World, buttons| {
            ports[owner].update(Pad {
                buttons,
                ..Default::default()
            });
            w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)
                .unwrap();
        };
        for _ in 0..12 {
            tick(&mut w, 0);
        }
        // Rin starts with her weapon put away. Draw and stow to make
        // this a manual stance, with the configured movement rules.
        tick(&mut w, R3);
        if hero == Hero::Rin {
            tick(&mut w, 0);
            tick(&mut w, R3);
        }
        tick(&mut w, 0);
        assert!(w.mission.weapon_stowed(owner));
        let (place, _, _) = active_guard(&w);
        let pos = w.player.actor.position + Vec3::new(200., 0., -60.);
        let id = w
            .spawn_actor(place, pos - Vec3::Z * 60., 0, &mut || 7)
            .unwrap();
        w.mission.master.precaution = 1;
        place_hero(&mut w, owner, pos, 0.);
        tick(&mut w, SQUARE);
        let p = [&w.player, &w.partner.as_ref().unwrap().player][owner];
        assert_eq!(p.actor.action, action, "{hero:?} {style:?}");
        assert_eq!(w.roster.get(id - 0x100).unwrap().unit.actor.life, 0.);
        assert_eq!(w.mission.weapon_stowed(owner), kept);
        for _ in 0..600 {
            tick(&mut w, 0);
            if w.mission.game.shift_locks == 0 {
                break;
            }
        }
        assert_eq!(w.mission.game.shift_locks, 0);
        assert_eq!(w.mission.weapon_stowed(owner), kept);
        assert_eq!(w.mission.weapon_display(1 - owner), None);
        assert_eq!(w.mission.score.stealth_kills, 1);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_change_patrol_roles() {
    use tenchu_core::ai::profiles::{Idle, Overrides};

    let mut w = load(0, false);
    w.mission.practice.stealth = true;
    w.mission.practice.keep_active = true;
    w.mission.practice.behavior.enabled = true;
    let guard = |w: &World| {
        let c = &w.roster.get(1).unwrap().unit.actor;
        (c.action, c.position, c.rotation.y)
    };
    let advance = |w: &mut World, ticks| {
        for _ in 0..ticks {
            step(w, &Port::default());
        }
        guard(w)
    };
    let change = |w: &mut World, idle| {
        w.set_guard_behavior(0x101, Overrides { idle, combat: None })
            .unwrap();
    };
    let (walk, at, _) = advance(&mut w, 40);
    assert_eq!(walk, 6);
    change(&mut w, Some(Idle::Lookout));
    let (idle, stop, yaw) = advance(&mut w, 16);
    assert_eq!(idle, 5);
    assert!(at.distance(stop) < 10.);
    assert_eq!(advance(&mut w, 80), (idle, stop, yaw));
    change(&mut w, Some(Idle::TracePlayer));
    let (watch, position, bearing) = advance(&mut w, 80);
    assert_eq!((watch, position), (idle, stop));
    assert!((bearing - yaw).abs() > 1.);
    let c = &w.roster.get(1).unwrap().unit.actor;
    let hero = if c.target == Some(1) {
        &w.partner.as_ref().unwrap().player
    } else {
        &w.player
    };
    let delta = stop - hero.actor.position;
    assert!((bearing - delta.x.atan2(delta.z)).abs() < 0.001);
    change(&mut w, None);
    assert!(advance(&mut w, 80).1.distance(stop) > 30.);
}

fn alert_patrol(w: &mut World, slot: usize) {
    let guard = w.roster.get_mut(slot).unwrap();
    let c = &mut guard.unit.actor;
    c.target = Some(0);
    c.think = 0;
    c.change_action(1);
    c.step = 4;
    c.behavior_state = 17;
    c.behavior_step = 10;
    c.target_distance = 149.;
    c.flags = (c.flags | 0x80008000) & !0x30000;
    guard.state.behavior_time = 50;
    w.mission.master.precaution = 17;
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_reinforcement_cover() {
    use tenchu_core::ai::profiles::{Combat, Overrides};
    use tenchu_kurenai::{collision::enemy_eyes, world::ActorEdit};
    let mut w = load(0, false);
    for _ in 0..12 {
        step(&mut w, &Port::default());
    }
    let initial = w.roster.active_count();
    w.mission.practice.behavior.enabled = true;
    w.mission.practice.keep_active = true;
    w.mission.practice.reinforcement_call.count = 4;
    w.mission.practice.reinforcement_limit = initial as u16 + 2;
    w.set_guard_behavior(
        0x105,
        Overrides {
            combat: Some(Combat::Coward),
            ..Default::default()
        },
    )
    .unwrap();
    let start = w.partner.as_ref().unwrap().player.actor.position;
    let near = w.roster.get(5).unwrap().unit.actor.position + Vec3::Z * 220.;
    w.edit_actor(1, ActorEdit::Move(near)).unwrap();
    alert_patrol(&mut w, 5);
    for _ in 0..4 {
        step(&mut w, &Port::default());
    }
    assert_eq!(w.roster.get(5).unwrap().unit.actor.behavior_step, 85);
    assert_eq!(w.roster.active_count(), initial);
    w.edit_actor(1, ActorEdit::Move(start)).unwrap();
    for _ in 0..8 {
        step(&mut w, &Port::default());
    }
    assert_eq!(w.roster.active_count(), initial + 2);
    for i in initial..initial + 2 {
        let e = w.roster.get(i).unwrap();
        let c = &e.unit.actor;
        assert_eq!(e.state.placement, w.roster.get(5).unwrap().state.placement);
        assert!(w.guard_behavior(c.id).is_none());
        for player in [&w.player.actor, &w.partner.as_ref().unwrap().player.actor] {
            let eye = player.stage_position + Vec3::Y * player.height * 0.9;
            assert!(c.stage_position.distance(eye) > 1650.);
            assert!(!enemy_eyes(
                &w.stage,
                eye,
                c.stage_position + Vec3::Y * c.height * 0.5 - eye,
                !0x10,
                0x4010
            ));
        }
    }
    w.mission.practice.reinforcement_limit = 0;
    w.mission.practice.behavior.enabled = false;
    step(&mut w, &Port::default());
    w.mission.practice.behavior.enabled = true;
    alert_patrol(&mut w, 5);
    for _ in 0..40 {
        step(&mut w, &Port::default());
    }
    assert_eq!(w.roster.active_count(), initial + 2);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_reinforcement_witness() {
    use tenchu_kurenai::world::ActorEdit;
    for sight in [0, 100] {
        let mut w = load(0, false);
        w.mission.practice.keep_active = true;
        w.mission.practice.sight_percent = sight;
        w.mission.practice.reinforcement_call.witnessed_kills = true;
        for _ in 0..18 {
            step(&mut w, &Port::default());
        }
        let initial = w.roster.active_count();
        let witness = &w.roster.get(5).unwrap();
        let placement = witness.state.placement;
        let yaw = witness.unit.actor.rotation.y;
        let near = witness.unit.actor.position - Vec3::new(yaw.sin(), 0., yaw.cos()) * 175.;
        w.edit_actor(0x108, ActorEdit::Move(near)).unwrap();
        alert_patrol(&mut w, 5);
        alert_patrol(&mut w, 8);
        step(&mut w, &Port::default());
        w.edit_actor(0x108, ActorEdit::Defeat).unwrap();
        for _ in 0..32 {
            step(&mut w, &Port::default());
        }
        assert_eq!(w.roster.active_count(), initial + usize::from(sight > 0));
        if sight > 0 {
            assert_eq!(w.roster.get(initial).unwrap().state.placement, placement);
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_ground_shortcuts() {
    use tenchu_core::input::CircleAction;
    use tenchu_kurenai::input::{CIRCLE, R1, SQUARE};
    let mut w = load(0, false);
    for _ in 0..12 {
        step(&mut w, &Port::default());
    }
    let tick = |w: &mut World, button, tilt| {
        let mut port = Port::default();
        port.update(Pad {
            buttons: button,
            left: [127, tilt],
            ..Default::default()
        });
        w.tick_coop([&port, &port], [Control::default(); 2], &mut || 7)
            .unwrap();
        [
            w.player.actor.action,
            w.partner.as_ref().unwrap().player.actor.action,
        ]
    };
    w.mission.practice.actions.circle = CircleAction::Crouch;
    assert_eq!(tick(&mut w, CIRCLE, 127), [8, 8]);
    for _ in 0..30 {
        step(&mut w, &Port::default());
    }
    assert_eq!(tick(&mut w, R1, 127), [0, 0]);
    for _ in 0..30 {
        step(&mut w, &Port::default());
    }
    assert_eq!(tick(&mut w, SQUARE, 255), [0x33, 0x33]);

    let mut w = load(0, false);
    for _ in 0..12 {
        step(&mut w, &Port::default());
    }
    w.mission.practice.actions.back_special = true;
    assert_eq!(tick(&mut w, SQUARE, 255), [0x35, 0x35]);
    step(&mut w, &Port::default());
    assert_eq!(
        [
            w.player.actor.motion,
            w.partner.as_ref().unwrap().player.actor.motion
        ],
        [93, 93]
    );
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_align_aim() {
    use tenchu_kurenai::{
        input::{L1, TRIANGLE},
        math::wrap,
    };
    for (code, entry, mode, align) in [
        (0, 54, 0x17, true),
        (0x2710, 54, 0x24, false),
        (0x2710, 54, 0x24, true),
        (0x2713, 61, 0x25, true),
        (0x2713, 61, 0, true), // A tap throws without entering aim.
        (0x2716, 61, 0x26, true),
    ] {
        let mut w = load(0, false);
        w.mission.practice.actions.align_aim = align;
        let mut ports = [Port::default(), Port::default()];
        let mut expected = [0.; 2];
        for tick in 0..80 {
            if tick == 15 {
                w.mission.game.flags = 0;
                if code != 0 {
                    w.player.actor.inventory.add(code, 3);
                    w.partner
                        .as_mut()
                        .unwrap()
                        .player
                        .actor
                        .inventory
                        .add(code, 3);
                }
            }
            for (i, p) in ports.iter_mut().enumerate() {
                p.update(Pad {
                    buttons: if tick < 54 || mode == 0 && tick > 54 {
                        0
                    } else if code == 0 {
                        L1
                    } else {
                        TRIANGLE
                    },
                    right: if (16..54).contains(&tick) {
                        [if i == 0 { 255 } else { 0 }, 127]
                    } else {
                        [127; 2]
                    },
                    ..Default::default()
                });
            }
            if tick == entry {
                let partner = w.partner.as_ref().unwrap();
                expected = [(&w.camera, &w.player), (&partner.camera, &partner.player)].map(
                    |(camera, player)| {
                        let d = camera.view().target - camera.view().eye;
                        let heading = (-d.x).atan2(-d.z);
                        let facing = player.model.rotation.y;
                        assert!(wrap(heading - facing).abs() > 1.);
                        if align && mode != 0 { heading } else { facing }
                    },
                );
            }
            w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)
                .unwrap();
            if tick == entry || tick == 79 {
                let partner = w.partner.as_ref().unwrap();
                for ((camera, player), angle) in
                    [(&w.camera, &w.player), (&partner.camera, &partner.player)]
                        .into_iter()
                        .zip(expected)
                {
                    if tick == entry {
                        assert!(
                            wrap(player.model.rotation.y - angle).abs() < 0.001,
                            "item {code:x}"
                        );
                    } else {
                        assert_eq!(camera.mode, mode, "item {code:x}");
                        let actual = if mode == 0 {
                            player.model.rotation.y
                        } else {
                            camera.yaw
                        };
                        assert!(wrap(actual - angle).abs() < 0.001);
                    }
                }
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_stow_stride_sight_and_guard() {
    use tenchu_kurenai::{
        combat::Opponent,
        enemy::SightStance,
        input::{CIRCLE, R3},
    };
    let mut w = load(0, false);
    w.mission.practice.keep_active = true;
    w.mission.practice.sight_percent = 75;
    let opt = &mut w.mission.practice.actions.sheathing.controls;
    opt.enabled = true;
    opt.speed = 150;
    opt.visibility = 50;
    let mut port = Port::default();
    for t in 0..24 {
        port.update(Pad {
            buttons: if t == 14 { R3 } else { 0 },
            left: [127, if t > 15 { 0 } else { 127 }],
            ..Default::default()
        });
        let before = [
            w.player.actor.position,
            w.partner.as_ref().unwrap().player.actor.position,
        ];
        w.tick_coop([&port; 2], [Control::default(); 2], &mut || 7)
            .unwrap();
        if t < 18 {
            continue;
        }
        let guard = w.roster.get(5).unwrap();
        for (i, p) in [&w.player, &w.partner.as_ref().unwrap().player]
            .into_iter()
            .enumerate()
        {
            let step = (p.actor.position - before[i]).with_y(0.).length();
            assert!((step - [9.75, 6.5][i]).abs() < 0.001);
            let sight = guard
                .sight(&w.data, &w.mission, p, SightStance::Stand)
                .unwrap();
            assert_eq!(sight.range, [600., 1200.][i]);
        }
    }
    port.update(Pad {
        buttons: CIRCLE,
        ..Default::default()
    });
    w.tick_coop([&port; 2], [Control::default(); 2], &mut || 7)
        .unwrap();
    let c = &mut w.player.actor;
    let strike = Opponent {
        category: 1000,
        position: c.stage_position - Vec3::new(c.rotation.y.sin(), 0., c.rotation.y.cos()) * 20.,
        ..Default::default()
    };
    for allow in [false, true] {
        w.mission.practice.actions.sheathing.unarmed_guard = allow;
        let block = c.guard_response(
            &strike,
            CIRCLE,
            &mut w.mission,
            &w.data.rates,
            &mut || panic!(),
        );
        assert_eq!(block != 0, allow);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_bandage_cursor_held_trigger() {
    use tenchu_core::game::bleeding::Settings;
    use tenchu_kurenai::{audio::Event, game::Request, input::L2, save::Save};
    for hook in [true, false] {
        let mut w = load(0, false);
        let mut port = Port::default();
        for _ in 0..12 {
            step(&mut w, &port);
        }
        w.mission.game.flags = 0;
        let c = &mut w.partner.as_mut().unwrap().player.actor;
        if hook {
            c.inventory
                .preset(&Save::default().loadout(Hero::Rin).chosen);
        }
        c.wound.configure(
            Settings {
                enabled: true,
                bandages: 3,
                ..Default::default()
            },
            1,
        );
        let mut clicks = Vec::new();
        for tick in 0..24 {
            port.update(Pad {
                buttons: if tick == 19 { 0 } else { L2 },
                ..Default::default()
            });
            w.mission.game.requests.clear();
            step(&mut w, &port);
            if w.mission
                .game
                .requests
                .contains(&Request::Audio(Event::Sound(27)))
            {
                clicks.push(tick);
            }
        }
        // The HUD consumes the previous tick's player input.
        assert_eq!(clicks, [1, 17, 21], "hook {hook}");
        let c = &w.partner.as_ref().unwrap().player.actor;
        assert!(c.wound.selected());
        assert_eq!(c.inventory.count(10000), u8::from(hook));
    }
}
