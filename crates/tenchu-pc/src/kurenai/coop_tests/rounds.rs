use super::{Assets, Control, Hero, Mission, Pad, Port, Vec3, World, place_hero, step};
use tenchu_kurenai::{
    input::SQUARE, math::wrap, mission::GameMode, results::RoundStatus, save::Save,
};

#[path = "defense.rs"]
mod defense;
#[path = "grab_terrain.rs"]
mod grab_terrain;
#[path = "movement.rs"]
mod movement;
#[path = "recovery.rs"]
mod recovery;
#[path = "victory.rs"]
mod victory;

fn arena(episode: u8) -> World {
    arena_with_hero(episode, Hero::Ayame)
}

pub(super) fn arena_with_hero(episode: u8, lead: Hero) -> World {
    arena_players(episode, lead, true)
}

fn arena_players(episode: u8, lead: Hero, coop: bool) -> World {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let save = Save::default();
    let loadout = save.loadout(lead);
    let mut m = Mission::new(i16::from(episode), 1);
    m.mode = if episode >= 33 {
        GameMode::Survival
    } else {
        GameMode::BossPractice
    };
    let mut w = loadout.load_world(&assets, 0, m, &save).unwrap();
    if coop {
        loadout.enable_partner(&assets, &mut w, &save).unwrap();
    }
    for _ in 0..640 {
        w.tick(&Port::default(), Control::default(), &mut || 7)
            .unwrap();
        if w.round.as_ref().unwrap().status == RoundStatus::Fighting {
            return w;
        }
    }
    panic!("Arena {episode} did not enter combat");
}

pub(super) fn face_opponent(w: &mut World, hero: usize, slot: usize, distance: f32) {
    let enemy = &w.roster.get(slot).unwrap().unit;
    let yaw = wrap(enemy.model.angles.y + std::f32::consts::PI);
    let (x, z) = yaw.sin_cos();
    let position = enemy.actor.position + Vec3::new(x, 0., z) * distance;
    place_hero(w, hero, position, yaw);
}

fn armored_bear_hit(coop: bool, no_blood: bool) -> usize {
    use tenchu_kurenai::{mission::HitEvent, particles::Task, player::Effect};

    let mut w = arena_players(23, Hero::Ayame, coop);
    w.mission.particles.no_blood = no_blood;
    for _ in 0..55 {
        w.tick(&Port::default(), Control::default(), &mut || 7)
            .unwrap();
    }
    face_opponent(&mut w, 0, 0, -64.);
    if coop {
        face_opponent(&mut w, 1, 0, 64.);
    }
    // Solo hits armor on the first slash. With a second attacker, a
    // regular hit first leaves the previous attack's spark and sound flags.
    let field = if coop { 167 } else { 14 };
    let mut port = Port::default();
    let mut advance = |w: &mut World, f| {
        port.update(Pad {
            buttons: if f % 18 == 0 { SQUARE } else { 0 },
            ..Default::default()
        });
        let mut samples = 0;
        let mut timer = || {
            samples += 1;
            7
        };
        if coop {
            w.tick_coop([&port, &port], [Control::default(); 2], &mut timer)
                .unwrap();
        } else {
            w.tick(&port, Control::default(), &mut timer).unwrap();
        }
        samples
    };
    for f in 0..field {
        advance(&mut w, f);
    }
    let enemy = &w.roster.get(0).unwrap().unit;
    let prior = (enemy.actor.motion, enemy.actor.damage.flags);
    assert_eq!(prior, if coop { (94, 0x402007) } else { (84, 0) });
    let root = enemy.model.bone_position(0);
    let hp = enemy.actor.life;
    let samples = advance(&mut w, field);
    let enemy = &w.roster.get(0).unwrap().unit;
    let c = &enemy.actor;
    assert!(c.life < hp);
    assert_eq!((c.motion, c.damage.flags), prior);
    let (effect, sound) = if coop { (0x3c, 9) } else { (0x36, 0x2e) };
    assert!(matches!(
        enemy.effects.as_slice(),
        [Effect::Hit { id, position: Some(p), .. }] if *id == effect && *p == root
    ));
    assert!(
        w.mission
            .hit_events
            .contains(&HitEvent::Sound(c.id, sound, root))
    );
    let layers: Vec<_> = w
        .mission
        .particles
        .tasks
        .iter()
        .filter_map(|t| match t {
            Task::Animation(a) if matches!(a.kind, 2 | 7 | 8 | 13..=17) => Some(a.kind),
            _ => None,
        })
        .collect();
    if coop {
        assert_eq!(layers, [15, 16, 17]);
    } else if no_blood {
        assert!(layers.is_empty());
    } else {
        assert_eq!(layers, [2, 7, 8, 13]);
    }
    samples
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_bear_armor() {
    assert_eq!(
        armored_bear_hit(false, false),
        armored_bear_hit(false, true) + 1
    );
    armored_bear_hit(true, false);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_boss_grab_contacts() {
    // Put both heroes inside the same attack capsule. A regular strike
    // can hit both. A grab needs one target for the entire sequence.
    for (episode, victim) in [(21, None), (23, Some(0)), (23, Some(1))] {
        let mut w = arena(episode);
        face_opponent(&mut w, 0, 0, 128.);
        face_opponent(&mut w, 1, 0, 128.);
        w.roster.get_mut(0).unwrap().unit.actor.change_action(0x35);
        for t in 0..=371 {
            if t == 95 && victim == Some(1) {
                w.player.actor.damage.invulnerable = 3;
            }
            step(&mut w, &Port::default());
            let actors = [&w.player.actor, &w.partner.as_ref().unwrap().player.actor];
            let Some(victim) = victim else {
                if t == 30 {
                    assert!(actors.iter().all(|c| c.life < 100. && c.action == 0x2c));
                    break;
                }
                continue;
            };
            let c = &w.roster.get(0).unwrap().unit.actor;
            let caught = actors[victim];
            let free = actors[1 - victim];
            if (95..369).contains(&t) {
                assert_eq!((c.action, caught.action), (0x44, 0x45));
                assert_eq!(c.target, Some(caught.id));
                assert_eq!(c.damage.target, Some(caught.id));
                assert_eq!(c.offset_partner, Some(caught.id));
                assert_eq!(caught.offset_partner, Some(c.id));
                assert_eq!((free.action, free.offset_partner), (1, None));
            } else if t == 371 {
                assert!(caught.life < 100.);
                assert_eq!(caught.action, 0x2c);
                assert_eq!(free.life, 100.);
                assert_eq!((c.offset_partner, caught.offset_partner), (None, None));
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_boss_kunai_during_death() -> tenchu_assets::Result<()> {
    for (duo, target) in [(false, 0), (true, 0), (true, 1)] {
        let mut w = arena_players(28, Hero::Ayame, duo);
        face_opponent(&mut w, target, 0, 350.);
        if duo {
            face_opponent(&mut w, 1 - target, 0, 950.);
        }
        let victim = if target == 0 {
            &mut w.player.actor
        } else {
            &mut w.partner.as_mut().unwrap().player.actor
        };
        victim.life = 0.;
        victim.change_action(0x20);
        for t in 0..=80 {
            if t == 47 {
                assert!(w.mission.combat.players[target].is_some());
                let boss = &mut w.roster.get_mut(0).unwrap().unit.actor;
                boss.target = Some(target);
                boss.change_action(0x35);
            }
            w.tick(&Port::default(), Control::default(), &mut || 7)?;
            if t == 71 || t == 80 {
                assert!(w.mission.combat.players[target].is_none());
            }
            if t >= 79 {
                let blades = w
                    .mission
                    .combat
                    .targets
                    .iter()
                    .filter(|o| o.category == 0x276a);
                assert_eq!(blades.count(), if t == 79 { 0 } else { 5 });
            }
        }
        assert_eq!(w.roster.get(0).unwrap().unit.actor.target, Some(target));
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_boss_escape_input_and_hit_vibration() -> tenchu_assets::Result<()> {
    use tenchu_kurenai::input::{Pulse, SELECT, UP};

    for victim in 0..2 {
        let mut w = arena(28);
        face_opponent(&mut w, victim, 0, 64.);
        let mut ports = [Port::default(), Port::default()];
        // BS05 moves closer before firing on Rin. The co-op splash
        // requests share the same RNG as the boss movement.
        let first_hit = [169, 161][victim];
        let mut life = 100.;
        for t in 0..=first_hit + 49 {
            for (i, port) in ports.iter_mut().enumerate() {
                let mut pad = Pad::default();
                match t {
                    28 if i != victim => pad.buttons = SELECT,
                    30 if i == victim => pad.buttons = UP,
                    31 | 32 if i == victim => pad.left = [127, 0],
                    33..=35 if i == victim => pad.buttons = SELECT,
                    _ => (),
                }
                port.update(pad);
            }
            w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)?;
            // Bs04_Hagaijime_0 uses g_apadDownNow. Digital Up, the
            // other hero and sustained inputs must not shorten the hold.
            if (28..=35).contains(&t) {
                let boss = &w.roster.get(0).unwrap().unit.actor;
                assert_eq!((boss.action, boss.step), (0x42, 2));
                let expected = match t {
                    28..=30 => 300,
                    31 | 32 => 296,
                    _ => 292,
                };
                assert_eq!(boss.hold_frames, expected);
            }

            let captive = if victim == 0 {
                &w.player
            } else {
                &w.partner.as_ref().unwrap().player
            };
            let hits = [first_hit, first_hit + 15, first_hit + 30];
            assert_eq!(
                captive.actor.life < life,
                hits.contains(&t),
                "P{} field {t}",
                victim + 1
            );
            life = captive.actor.life;
            let [a, b] = &mut ports;
            w.mission.actuate([a, b], true);
            // The next PadRead latches each 18-field pulse. Hits are
            // fifteen fields apart, renewing only the captive's pulse.
            if t >= first_hit {
                let active = (first_hit + 1..=first_hit + 48).contains(&t);
                let held = ports[victim].vibration;
                assert_eq!(held.motors, [0, if active { 100 } else { 0 }]);
                if active {
                    assert_eq!(held.pulse, Pulse::Hit);
                }
                assert_eq!(ports[1 - victim].vibration.motors, [0; 2]);
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_boss_foot_splash() -> tenchu_assets::Result<()> {
    use tenchu_assets::kurenai::sequence::Event;
    use tenchu_kurenai::{particles::Task, world::ActorEdit};

    for (near, field, bone) in [(1, 42, 2), (0, 74, 3)] {
        let mut w = arena(28);
        let position = w.roster.get(1).unwrap().unit.actor.position;
        w.edit_actor(near, ActorEdit::Move(position + Vec3::X * 60.))?;
        let p = Port::default();
        for _ in 0..field {
            step(&mut w, &p);
        }

        // BS05 is in both views. Only the hero at the water's edge is
        // inside the distance tested by the next FootEffetMake command.
        let model = &w.roster.get(1).unwrap().unit.model;
        let distance = |side| {
            let view = w.projection_for(side);
            view.eye.distance_squared(model.position) / (view.focal_length / 450.)
        };
        assert!(distance(near) < 1300. * 1300.);
        assert!(distance(1 - near) > 1300. * 1300.);
        assert_eq!(model.camera_distance_squared, distance(near));
        let splashes = |w: &World| {
            w.mission
                .particles
                .tasks
                .iter()
                .filter(|task| matches!(task, Task::Animation(a) if a.kind == 279))
                .count()
        };
        assert_eq!(splashes(&w), 0);
        step(&mut w, &p);
        let boss = &w.roster.get(1).unwrap().unit;
        assert!(boss.events.contains(&Event::Foot { kind: 10, bone }));
        assert_eq!(splashes(&w), 1);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_boss_bowgun_support() {
    let mut w = arena(28);
    face_opponent(&mut w, 1, 0, 64.);
    let mut hits = Vec::new();
    for t in 0..=453 {
        if t == 20 {
            // Move P1 nearer the shooter just after BS04 seizes P2.
            let near = w.roster.get(1).unwrap().unit.actor.position - Vec3::X * 220.;
            place_hero(&mut w, 0, near, 0.);
        }
        let before = w.partner.as_ref().unwrap().player.actor.life;
        step(&mut w, &Port::default());
        let held = &w.partner.as_ref().unwrap().player.actor;
        let owner = &w.roster.get(0).unwrap().unit.actor;
        let shooter = &w.roster.get(1).unwrap().unit.actor;
        if held.life < before {
            assert_eq!(held.damage.owner, Some(shooter.id));
            hits.push(t);
        }
        match t {
            23 => {
                assert_eq!(owner.offset_partner, Some(held.id));
                assert_eq!(shooter.target, Some(w.player.actor.id));
            }
            94..=392 => {
                assert_eq!(w.mission.master.communication, 14);
                assert_eq!(shooter.target, Some(held.id));
                assert_eq!(held.hold_partner, Some(owner.id));
            }
            407 => {
                assert_eq!(w.mission.master.communication, 0);
                assert_eq!(shooter.target, Some(w.player.actor.id));
            }
            453 => assert_eq!(held.action, 1),
            _ => (),
        }
    }
    assert_eq!(hits, [171, 186, 201, 338, 353, 368]);
    assert_eq!(w.player.actor.life, 100.);
}

fn retry_at_pause(w: &mut World) {
    use tenchu_kurenai::{
        input::{CIRCLE, DOWN, START},
        pause::{Action, Pause},
    };
    let idle = Port::default();
    let mut menu = Pause::default();
    let mut port = Port::default();
    // This field can still pause. The pending strike will land as
    // soon as the confirmed retry gives control back to the world.
    for buttons in [START, DOWN, CIRCLE, 0, CIRCLE] {
        port.update(Pad {
            buttons,
            ..Pad::default()
        });
        assert_eq!(menu.tick(w, &port, true), None);
        assert!(w.mission.game.paused);
        w.tick_coop([&port, &idle], [Control::default(); 2], &mut || 7)
            .unwrap();
    }
    port.update(Pad::default());
    assert_eq!(menu.tick(w, &port, true), Some(Action::RestartRound));
    w.restart_round(true).unwrap();
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_retry_presets() {
    use tenchu_assets::kurenai::items::Stack;
    use tenchu_kurenai::mission::HitEvent;

    let mut w = arena(21);
    // The retail start and retry presets are identical. Vary the retry
    // rows to ensure each player's own resources reach the round callback.
    w.data.items.boss_start[1] = Stack {
        item: 10001,
        count: 2,
    };
    w.partner.as_mut().unwrap().data.items.boss_start[1] = Stack {
        item: 10005,
        count: 3,
    };
    retry_at_pause(&mut w);
    for _ in 0..320 {
        step(&mut w, &Port::default());
        if w.round.as_ref().unwrap().status == RoundStatus::Fighting {
            break;
        }
    }
    assert_eq!(w.round.as_ref().unwrap().status, RoundStatus::Fighting);
    let lead = &w.player.actor.inventory;
    let other = &w.partner.as_ref().unwrap().player.actor.inventory;
    assert_eq!((lead.count(10001), lead.count(10005)), (2, 0));
    assert_eq!((other.count(10001), other.count(10005)), (0, 3));

    let mut w = arena(34);
    let cameras = &mut w.round.as_mut().unwrap().tables.stage_camera;
    cameras.swap(0, 1);
    retry_at_pause(&mut w);
    for _ in 0..120 {
        step(&mut w, &Port::default());
        if w.camera.scripted() {
            assert!(w.partner.as_ref().unwrap().camera.scripted());
            assert!(w.mission.hit_events.iter().any(|event| matches!(
                event,
                HitEvent::EventCamera {
                    owner: None,
                    scene: 10,
                    ..
                }
            )));
            return;
        }
    }
    panic!("Missing Survival intro after retry");
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_retry_on_the_clash_field() {
    let idle = Port::default();
    for (ep, lead, owner, strike, retry_early) in [
        (33, Hero::Ayame, 0, 56, 0),
        (21, Hero::Rin, 1, 133, 0),
        (33, Hero::Ayame, 0, 56, 16),
    ] {
        let retired = if ep == 33 { 17 } else { 33 } - retry_early;
        let mut w = arena_with_hero(ep, lead);
        face_opponent(&mut w, owner, 0, 117.);
        let mut port = Port::default();
        // Meet motion 94 with Ayame's second swing on the active field.
        for t in 0..=strike {
            if t + retry_early == strike + 1 {
                // Both swings are already buffered. The clash now opens
                // on enemy_reset's first field, before the boss can reply.
                retry_at_pause(&mut w);
            }
            let buttons = if t + 29 == strike || t + 16 == strike {
                SQUARE
            } else {
                0
            };
            port.update(Pad {
                buttons,
                ..Default::default()
            });
            let mut ports = [&idle; 2];
            ports[owner] = &port;
            w.tick_coop(ports, [Control::default(); 2], &mut || 7)
                .unwrap();
        }
        let opponent = &w.roster.get(0).unwrap().unit;
        let boss = opponent.actor.id;
        let hero = [&w.player.actor, &w.partner.as_ref().unwrap().player.actor][owner];
        assert_eq!((hero.motion, opponent.actor.motion), (85, 94));
        let yaw = wrap(opponent.model.angles.y + std::f32::consts::PI) + 1.;
        let (x, z) = yaw.sin_cos();
        let position = opponent.actor.position + Vec3::new(x, 0., z) * 164.;
        place_hero(&mut w, owner, position, yaw);
        if retry_early == 0 {
            retry_at_pause(&mut w);
        }
        w.mission.random = Default::default();
        w.tick_coop([&idle; 2], [Control::default(); 2], &mut || 0)
            .unwrap();
        for t in 0..600 {
            step(&mut w, &idle);
            let hero = [&w.player.actor, &w.partner.as_ref().unwrap().player.actor][owner];
            if t == 0 {
                assert_eq!(hero.action, 0x4a);
                assert_eq!(hero.offset_partner, (retry_early == 0).then_some(boss));
            }
            if t == retired {
                let expected = if retry_early == 0 { 2 } else { 0 };
                assert_eq!(
                    (hero.action, hero.step, hero.offset_partner),
                    (0x4a, expected, None)
                );
                assert!(!w.mission.combat.poses.contains_key(&boss));
                assert!(w.roster.get(0).is_none());
            }
            if w.round.as_ref().unwrap().status == RoundStatus::Fighting {
                assert!(t > retired);
                assert_eq!((hero.action, hero.offset_partner), (1, None));
                assert!(w.mission.combat.target(Some(boss)).is_some());
                break;
            }
        }
        assert_eq!(w.round.as_ref().unwrap().status, RoundStatus::Fighting);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_retry_on_the_boss_grab_field() {
    for victim in 0..2 {
        let mut w = arena(25);
        face_opponent(&mut w, victim, 0, 164.);
        let idle = Port::default();
        for _ in 0..93 {
            step(&mut w, &idle);
        }
        retry_at_pause(&mut w);
        let boss = w.roster.get(0).unwrap().unit.actor.id;
        for t in 93..=355 {
            step(&mut w, &idle);
            let c = [&w.player.actor, &w.partner.as_ref().unwrap().player.actor][victim];
            match t {
                93 => assert_eq!(c.action, 0x45),
                125 => {
                    assert_eq!(w.roster.get(0).unwrap().unit.actor.action, -1);
                    assert!(w.mission.combat.target(Some(boss)).is_none());
                    assert!(w.mission.combat.poses.contains_key(&boss));
                }
                126 => assert_eq!((c.action, c.offset_partner), (0x2c, None)),
                127 => assert!(!w.mission.combat.poses.contains_key(&boss)),
                _ => (),
            }
        }
        assert_eq!(w.round.as_ref().unwrap().status, RoundStatus::Fighting);
        for c in [&w.player.actor, &w.partner.as_ref().unwrap().player.actor] {
            assert_eq!((c.life, c.offset_partner), (100., None));
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_survival_chain() {
    use tenchu_kurenai::particles::Task;

    let mut w = arena(34);
    face_opponent(&mut w, 1, 0, 64.);
    let mut port = Port::default();
    for t in 0..=324 {
        port.update(Pad {
            buttons: if t < 210 && t % 18 == 0 { SQUARE } else { 0 },
            ..Default::default()
        });
        step(&mut w, &port);
        let r = w.round.as_ref().unwrap();
        let p = &w.partner.as_ref().unwrap().player.actor;
        match t {
            17 | 42 | 69 => {
                let c = &w.roster.get(0).unwrap().unit.actor;
                assert_eq!(c.target, Some(p.id));
                assert_eq!(c.damage.owner, Some(p.id));
                let stats = match t {
                    17 => (1, 120, 0),
                    42 => (2, 240, 0),
                    _ => (3, 1670, 1),
                };
                assert_eq!((r.combo, r.score, r.kills), stats);
            }
            140 => {
                assert!(p.life < 100.);
                assert_eq!(w.player.actor.life, 100.);
                assert_eq!((r.combo, r.score), (0, 1670));
            }
            // enemy_reset stops all four CreateKillBlood layers before the
            // next guard reuses the slot and samples the targeting timer.
            313 | 314 => {
                let c = &w.roster.get(0).unwrap().unit.actor;
                assert_ne!(c.action_flags2 & 0x1000000, 0);
                let layers: Vec<_> = w
                    .mission
                    .particles
                    .tasks
                    .iter()
                    .filter_map(|task| match task {
                        Task::Animation(a) if matches!(a.kind, 6 | 20 | 23 | 105) => Some(a.kind),
                        _ => None,
                    })
                    .collect();
                if t == 313 {
                    assert_eq!(layers, [6, 20, 23, 105]);
                } else {
                    assert!(layers.is_empty());
                }
            }
            317 | 323 | 324 => {
                let c = &w.roster.get(0).unwrap().unit.actor;
                assert!(c.life > 0.);
                assert_eq!(c.damage.owner, None);
                assert_eq!(
                    c.target,
                    Some(if t < 324 { w.player.actor.id } else { p.id })
                );
            }
            _ => (),
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_survival_simultaneous_hits() {
    let mut w = arena(34);
    for owner in 0..2 {
        face_opponent(&mut w, owner, owner, 96.);
    }
    let mut ports = [Port::default(), Port::default()];
    for t in 0..=93 {
        // The two heroes' first swings now collide on the same field.
        for (port, start) in ports.iter_mut().zip([2, 0]) {
            port.update(Pad {
                buttons: if t >= start && (t - start) % 18 == 0 {
                    SQUARE
                } else {
                    0
                },
                ..Default::default()
            });
        }
        w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)
            .unwrap();
        let r = w.round.as_ref().unwrap();
        match t {
            16 => {
                for slot in 0..2 {
                    let c = &w.roster.get(slot).unwrap().unit.actor;
                    assert_eq!((c.target, c.damage.owner), (Some(slot), Some(slot)));
                }
                assert_eq!(w.mission.score.enemy_hits, 2);
            }
            17 => assert_eq!((r.combo, r.score, w.mission.score.enemy_hits), (2, 240, 0)),
            93 => assert_eq!((r.combo, r.score, r.kills), (7, 4290, 2)),
            _ => (),
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_survival_boss_handoff() {
    let mut w = arena(33);
    face_opponent(&mut w, 1, 0, 164.);
    for t in 0..=338 {
        step(&mut w, &Port::default());
        let boss = &w.roster.get(0).unwrap().unit.actor;
        let first = &w.player.actor;
        let second = &w.partner.as_ref().unwrap().player.actor;
        match t {
            20 | 231 => {
                let captive = if t == 20 { second } else { first };
                assert_eq!((boss.action, captive.action), (0x42, 0x43));
                assert_eq!(boss.offset_partner, Some(captive.id));
                assert_eq!(boss.target, Some(captive.id));
                assert_eq!(captive.offset_partner, Some(boss.id));
            }
            127 => {
                assert_eq!((boss.offset_partner, second.offset_partner), (None, None));
                assert!(second.life < 100.);
                assert_eq!(first.life, 100.);
            }
            338 => {
                assert_eq!((boss.offset_partner, first.offset_partner), (None, None));
                assert!(first.life < 100.);
            }
            _ => (),
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_bowgun_defeat_event() {
    use tenchu_kurenai::world::ActorEdit;

    for editor in [false, true] {
        let mut w = arena(28);
        let gunner = &mut w.roster.get_mut(1).unwrap().unit.actor;
        let id = gunner.id;
        if !editor {
            gunner.life = 1.2;
            gunner.guard.enabled = false;
            gunner.update_contact(&mut w.mission.combat, false);
        }
        face_opponent(&mut w, 1, 1, 64.);
        let mut port = Port::default();
        for t in 0..=489 {
            if editor && t == 16 {
                w.edit_actor(id, ActorEdit::Defeat).unwrap();
            }
            port.update(Pad {
                buttons: if !editor && t == 0 { SQUARE } else { 0 },
                ..Default::default()
            });
            if t == 17 && !editor {
                victory::shared_shot(&mut w, &port).unwrap();
            } else {
                step(&mut w, &port);
            }
            let m = &w.mission;
            let remaining = &w.roster.get(0).unwrap().unit.actor;
            // Both player tasks consume the hide request on the next field.
            let p = w.partner.as_ref().unwrap();
            assert_eq!(
                [
                    w.player.model.skipped_request,
                    p.player.model.skipped_request
                ],
                [(18..=488).contains(&t); 2]
            );
            match t {
                16 => {
                    assert_eq!(w.roster.get(1).unwrap().unit.actor.life, 0.);
                    assert_eq!(m.score.enemy_hits, i8::from(!editor));
                    assert_eq!(m.enemy_control & 0x10, 0x10);
                    assert_eq!(remaining.action, 0x41);
                }
                17 => {
                    assert_eq!((remaining.motion, remaining.guard.mode), (0x90, 46));
                    assert_eq!(m.enemy_control & 0x30, 0x20);
                    assert_ne!(m.game.flags & 1, 0);
                }
                227 | 367 => {
                    // The next cuts start after 210 and 140 fields.
                    assert_eq!(w.camera.view().eye, p.camera.view().eye);
                    assert_eq!(w.camera.view().target, p.camera.view().target);
                }
                488 => {
                    // BS04's shared drama camera returns both views to combat.
                    let fade = &m.game.fade;
                    assert_eq!([0, 1].map(|i| fade.view_alpha(i).round()), [119.; 2]);
                }
                489 => {
                    assert_eq!(m.enemy_control & 0x30, 0);
                    assert_eq!(m.game.flags & 1, 0);
                    assert_eq!(remaining.guard.mode, 46);
                    assert_eq!(w.round.as_ref().unwrap().status, RoundStatus::Fighting);
                }
                _ => (),
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_boss_guard_handoff() -> tenchu_assets::Result<()> {
    use crate::kurenai::checkpoint_tests::world_state;
    use tenchu_kurenai::{checkpoint::WorldSnapshot, input::R2};

    for (lead, coop) in [(Hero::Rin, false), (Hero::Rin, true), (Hero::Ayame, true)] {
        let mut w = arena_players(21, lead, coop);
        let rin = usize::from(lead == Hero::Ayame);
        let ayame = 1 - rin;
        let boss = &w.roster.get(0).unwrap().unit;
        let yaw = wrap(boss.model.angles.y + std::f32::consts::PI);
        let (x, z) = yaw.sin_cos();
        let center = boss.actor.position + Vec3::new(x, 0., z) * 88.;
        let side = Vec3::new(z, 0., -x) * 16.;
        place_hero(&mut w, rin, center + side, yaw);
        if coop {
            place_hero(&mut w, ayame, center - side, yaw);
        }

        let mut ports = [Port::default(), Port::default()];
        for t in 0..=66 {
            for (i, port) in ports.iter_mut().enumerate() {
                let swing = if i == rin { 3 } else { 51 };
                port.update(Pad {
                    buttons: R2 | if t == swing { SQUARE } else { 0 },
                    ..Pad::default()
                });
            }
            if coop {
                w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)?;
            } else {
                w.tick(&ports[0], Control::default(), &mut || 11)?;
            }
            let boss = &w.roster.get(0).unwrap().unit.actor;
            match t {
                19 => {
                    assert_eq!((boss.action, boss.damage.owner), (0x1d, Some(rin)));
                    assert_eq!(boss.guard.remaining, 760);
                }
                56 if coop => {
                    // The target changed while both heroes were attacking.
                    assert_eq!((boss.target, boss.damage.owner), (Some(ayame), Some(rin)));
                    w.restore(world_state(&w)?.decode::<WorldSnapshot>()?)?;
                }
                63 => assert_ne!(boss.flags & 0x20, 0),
                64 => {
                    assert_eq!(boss.flags & 0x20, 0);
                    if let Some(p) = &w.partner {
                        let actors = [&w.player.actor, &p.player.actor];
                        assert_eq!(actors[rin].action_flags & 0x10, 0);
                        assert_ne!(actors[ayame].action_flags & 0x10, 0);
                    }
                }
                66 if coop => {
                    assert_eq!((boss.action, boss.damage.owner), (0x24, Some(ayame)));
                    assert_eq!(boss.guard.remaining, 787);
                    assert!(boss.life < 100.);
                }
                _ => (),
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_boss_counter() -> tenchu_assets::Result<()> {
    use crate::kurenai::checkpoint_tests::world_state;
    use tenchu_kurenai::checkpoint::WorldSnapshot;

    fn captured(w: &mut World, slot: usize) -> &mut tenchu_kurenai::character::Character {
        if slot == 0 {
            &mut w.player.actor
        } else {
            &mut w.partner.as_mut().unwrap().player.actor
        }
    }

    for (episode, caught, counter, intercept, damage, release, timer) in [
        (25, 0, 66, 103, 149, 180, 0),
        (25, 1, 68, 102, 151, 182, 0),
        (29, 1, 68, 70, 143, 163, 13),
    ] {
        let mut w = arena(episode);
        let enemy = &w.roster.get(0).unwrap().unit;
        let yaw = wrap(enemy.model.angles.y + std::f32::consts::PI);
        let (x, z) = yaw.sin_cos();
        let center = enemy.actor.position + Vec3::new(x, 0., z) * 88.;
        let side = Vec3::new(z, 0., -x) * 16.;
        place_hero(&mut w, 0, center + side, yaw);
        place_hero(&mut w, 1, center - side, yaw);
        // A prior hit by the other player leaves this pointer set until
        // the first offset damage command, even after the counter starts.
        captured(&mut w, caught).damage.owner = Some(1 - caught);
        let mut before_damage = None;
        let mut ports = [Port::default(), Port::default()];
        for t in 0..=release {
            // Both strikes land while the guard is active. The second
            // reaches the boss after the first counter has begun.
            for (i, port) in ports.iter_mut().enumerate() {
                let swing = if i == caught { 52 } else { 55 };
                port.update(Pad {
                    buttons: if t == swing { SQUARE } else { 0 },
                    ..Pad::default()
                });
            }
            if t == counter {
                // F1 defeat on this exact field used to let the guard
                // counter at zero HP and leave the round in Finishing.
                let before = world_state(&w)?;
                w.edit_actor(0x100, tenchu_kurenai::world::ActorEdit::Defeat)?;
                for _ in 0..240 {
                    w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || {
                        timer
                    })?;
                    if w.round.as_ref().unwrap().status == RoundStatus::Clear {
                        break;
                    }
                }
                assert_eq!(w.round.as_ref().unwrap().status, RoundStatus::Clear);
                assert_eq!(captured(&mut w, caught).life, 100.);
                w.restore(before.decode::<WorldSnapshot>()?)?;
            }
            w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || {
                timer
            })
            .unwrap();
            let boss = &w.roster.get(0).unwrap().unit.actor;
            let heroes = [&w.player.actor, &w.partner.as_ref().unwrap().player.actor];
            let (victim, free) = (heroes[caught], heroes[1 - caught]);
            if t == 51 {
                assert_eq!(boss.action, 0x36);
            }
            if t == intercept {
                let hit = w.mission.combat.target(Some(boss.id)).unwrap();
                assert_eq!((hit.hit_confirmed, hit.last_hit), (1, Some(free.id)));
                assert_eq!((boss.action, victim.action), (0x46, 0x47));
                assert_eq!(boss.damage.target, Some(victim.id));
                assert_eq!(boss.offset_partner, Some(victim.id));
                assert_eq!(victim.offset_partner, Some(boss.id));
                assert_eq!(victim.damage.owner, Some(free.id));
            }
            if t + 1 == damage {
                assert_eq!(victim.life, 100.);
                assert_eq!(victim.damage.owner, Some(free.id));
                before_damage = Some(world_state(&w)?);
            }
            if t == damage {
                assert_eq!(victim.damage.owner, Some(boss.id));
                assert_eq!(victim.damage.last_source, Some(boss.id));
                assert!(victim.life < 100.);
                assert_eq!(free.life, 100.);
            }
            assert_ne!(free.action, 0x47);
            if t == release {
                assert_eq!((boss.offset_partner, victim.offset_partner), (None, None));
                assert!(victim.life < 100.);
                assert_eq!(free.life, 100.);
            }
        }
        // Replay the same hit at lethal health. It must only affect the
        // captured hero and award no player kill to the previous attacker.
        w.restore(before_damage.unwrap().decode::<WorldSnapshot>()?)?;
        captured(&mut w, caught).life = 1.;
        w.tick_coop(
            [&Port::default(), &Port::default()],
            [Control::default(); 2],
            &mut || timer,
        )?;
        let p = w.partner.as_ref().unwrap();
        let heroes = [&w.player.actor, &p.player.actor];
        let health = [&w.mission.player_life, &p.player_life];
        assert_eq!(heroes[caught].damage.owner, Some(0x100));
        assert_eq!(heroes[caught].life, 0.);
        assert_eq!(heroes[1 - caught].life, 100.);
        assert_eq!(health[caught].current, 0.);
        assert_eq!(health[1 - caught].current, 100.);
        assert_eq!(w.round.as_ref().unwrap().status, RoundStatus::Defeated);
        let s = &w.mission.score;
        assert_eq!(
            (
                s.combat_kills,
                s.stealth_kills,
                s.enemy_hits,
                s.enemy_accidents
            ),
            (0, 0, 0, 1)
        );
        assert!(!s.clone().take_no_damage());
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_survival_mask() {
    // EM05 selects the mask grab only in range of a weakened target.
    for rescue in [false, true] {
        let mut w = arena(36);
        face_opponent(&mut w, 1, 0, 122.);
        face_opponent(&mut w, 0, 1, 122.);
        w.partner.as_mut().unwrap().player.actor.life = 24.;
        w.roster.get_mut(0).unwrap().unit.actor.life = 20.;
        let mut port = Port::default();
        for t in 0..=458 {
            if rescue && t == 224 {
                let position = w.roster.get(0).unwrap().unit.actor.position + Vec3::Z * 76.;
                place_hero(&mut w, 0, position, 0.);
            }
            port.update(Pad {
                buttons: if rescue && t == 224 { SQUARE } else { 0 },
                ..Pad::default()
            });
            w.tick_coop(
                [&port, &Port::default()],
                [Control::default(); 2],
                &mut || 12,
            )
            .unwrap();
            let c = &w.roster.get(0).unwrap().unit.actor;
            let p = &w.partner.as_ref().unwrap().player.actor;
            let mask = w.mission.items.items.iter().find(|i| i.code == 0x2769);
            match t {
                70 => assert_eq!((c.action, c.target), (0x41, Some(p.id))),
                169 => {
                    assert_eq!((c.action, p.action), (0x44, 0x45));
                    assert_eq!(
                        (c.offset_partner, p.offset_partner),
                        (Some(p.id), Some(c.id))
                    );
                }
                221 => assert_eq!(mask.unwrap().hit_target, None),
                222 => {
                    let mask = mask.unwrap();
                    assert_eq!(mask.hit_target, Some(p.id));
                    assert_eq!((mask.attached_bone, mask.user_action), (11, 0x45));
                }
                238 if rescue => {
                    assert!(c.life < 20.);
                    assert_eq!(c.offset_partner, None);
                }
                239 if rescue => {
                    assert_eq!(c.target, Some(w.player.actor.id));
                    assert_eq!((p.action, p.offset_partner), (0x2c, None));
                    assert_ne!(mask.unwrap().body.flags & 8, 0);
                }
                241 if rescue => {
                    assert!(mask.is_none());
                    assert_eq!(p.life, 24.);
                    assert_eq!(w.round.as_ref().unwrap().status, RoundStatus::Fighting);
                    break;
                }
                458 => {
                    assert_eq!(p.life, 0.);
                    assert!(w.player.actor.life > 1.);
                    assert_eq!(w.round.as_ref().unwrap().status, RoundStatus::Defeated);
                }
                _ => (),
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_survival_loss_during_time_up() {
    use tenchu_kurenai::{
        input::{CIRCLE, START},
        results::RoundChoice,
    };

    // EP36's EM05 can take a throw or a mask grab against a weakened
    // target. In both cases the clock expires before the damage event.
    for (lead, victim, mask) in [
        (Hero::Ayame, 0, false),
        (Hero::Rin, 1, false),
        (Hero::Rin, 0, true),
        (Hero::Ayame, 1, true),
    ] {
        let mut w = arena_with_hero(36, lead);
        face_opponent(&mut w, victim, 0, 122.);
        face_opponent(&mut w, 1 - victim, 1, 122.);
        w.roster.get_mut(0).unwrap().unit.actor.life = 20.;
        [
            &mut w.player.actor,
            &mut w.partner.as_mut().unwrap().player.actor,
        ][victim]
            .life = if mask { 24. } else { 8. };
        let start = if mask { 185 } else { 80 };
        let mut ports = [Port::default(), Port::default()];
        let mut choice = None;
        for t in 0..900 {
            if t == start {
                w.mission.game.mode_timer.start(1);
            }
            if w.mission.game.episode_step == 700 {
                ports[0].digital.pressed = if victim == 0 { CIRCLE } else { START };
            }
            w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 12)
                .unwrap();
            let heroes = [&w.player.actor, &w.partner.as_ref().unwrap().player.actor];
            let p = heroes[victim];
            let round = w.round.as_ref().unwrap();
            assert!(!round.record_ready());
            if t == start + 5 {
                assert_eq!(w.mission.game.episode_step, 100);
                assert_eq!(p.action, if mask { 0x45 } else { 0x43 });
                assert_eq!(round.status, RoundStatus::Clear);
                assert!(p.life > 0.);
            }
            if p.life <= 0. {
                assert_eq!(round.status, RoundStatus::Defeated);
                assert!(heroes[1 - victim].life > 0.);
            }
            choice = round.loss_choice(&w.mission);
            if choice.is_some() {
                break;
            }
        }
        if victim == 0 {
            assert_eq!(choice, Some(RoundChoice::Selector));
        } else {
            assert_eq!(choice, Some(RoundChoice::Retry));
            w.restart_round(false).unwrap();
            for _ in 0..640 {
                step(&mut w, &Port::default());
                if w.round.as_ref().unwrap().status == RoundStatus::Fighting {
                    break;
                }
            }
            assert_eq!(w.round.as_ref().unwrap().status, RoundStatus::Fighting);
            assert_eq!(w.mission.game.mode_timer.tenths, 1200);
            for p in [&w.player.actor, &w.partner.as_ref().unwrap().player.actor] {
                assert_eq!(p.life, p.maximum_life);
                assert_eq!(p.offset_partner, None);
            }
        }
    }
}

pub(crate) fn expiring_throw(coop: bool, hp: f32, expiry: usize) -> World {
    let mut w = arena_players(36, Hero::Ayame, coop);
    face_opponent(&mut w, 0, 0, 122.);
    if coop {
        face_opponent(&mut w, 1, 1, 122.);
    }
    w.player.actor.life = hp;
    w.roster.get_mut(0).unwrap().unit.actor.life = 20.;
    for t in 0..=360 {
        if t == expiry {
            w.mission.game.mode_timer.start(1);
        }
        let count = if coop { 12 } else { 22 };
        w.tick(&Port::default(), Control::default(), &mut || count)
            .unwrap();
        if t == 111 {
            assert_eq!(w.player.actor.action, 0x43);
            assert!(w.player.actor.life < hp);
            assert_eq!(w.player.actor.life <= 0., hp == 8.);
            assert_eq!(w.mission.game.mode_timer.tenths, 0);
        }
    }
    w
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_survival_throw_on_expiry() {
    for (coop, hp, expiry) in [
        (false, 8., 106),
        (false, 8., 80),
        (false, 24., 80),
        (true, 24., 80),
    ] {
        let w = expiring_throw(coop, hp, expiry);
        let round = w.round.as_ref().unwrap();
        if expiry == 106 {
            // A lethal contact on the final clock field wins over time-up.
            assert_eq!(round.status, RoundStatus::Defeated);
            assert_eq!(w.mission.game.episode_step, 700);
            assert!(!round.record_ready());
        } else if hp == 8. {
            // Keep the JP solo wait. Step 100 does not recheck death.
            assert_eq!(w.mission.game.episode_step, 100);
            assert_eq!(w.mission.game.cutscene_shift(&w.player.actor), 2);
            assert!(!round.record_ready());
        } else {
            assert!(round.record_ready());
        }
    }
}

fn finishing_blow(w: &mut World) -> Port {
    let coop = w.partner.is_some();
    let boss = &mut w.roster.get_mut(0).unwrap().unit.actor;
    boss.life = 1.2;
    boss.guard.enabled = false;
    boss.update_contact(&mut w.mission.combat, false);
    face_opponent(w, usize::from(coop), 0, 64.);
    let mut port = Port::default();
    for t in 0..24 {
        port.update(Pad {
            buttons: if t == 0 { SQUARE } else { 0 },
            ..Default::default()
        });
        if coop {
            step(w, &port);
        } else {
            w.tick(&port, Control::default(), &mut || 7).unwrap();
        }
        if w.roster.get(0).unwrap().unit.actor.life == 0. {
            break;
        }
    }
    let boss = &w.roster.get(0).unwrap().unit.actor;
    assert_eq!(
        (boss.life, boss.damage.owner),
        (0., Some(usize::from(coop)))
    );
    assert_eq!(w.round.as_ref().unwrap().status, RoundStatus::Fighting);
    port
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_boss_edits_after_last_hit() -> tenchu_assets::Result<()> {
    use crate::kurenai::checkpoint_tests::world_state;
    use tenchu_kurenai::{checkpoint::WorldSnapshot, input::START, pause::Pause, world::ActorEdit};

    for (episode, coop) in [(21, false), (21, true), (33, false), (33, true)] {
        let mut w = arena_players(episode, Hero::Ayame, coop);
        let boss = w.roster.get(0).unwrap();
        let template = boss.state.placement;
        let pos = boss.unit.actor.position;
        let at = w.floor_below(pos + Vec3::new(40., -90., -35.)).unwrap();
        finishing_blow(&mut w);
        let before = world_state(&w)?;
        if coop {
            retry_at_pause(&mut w);
            for _ in 0..480 {
                w.tick(&Port::default(), Control::default(), &mut || 7)?;
                if w.round.as_ref().unwrap().status == RoundStatus::Fighting {
                    break;
                }
            }
            assert_eq!(w.round.as_ref().unwrap().status, RoundStatus::Fighting);
            assert_eq!(w.roster.get(0).unwrap().unit.actor.life, 100.);
            w.restore(before.decode::<WorldSnapshot>()?)?;
        } else if episode == 33 {
            // On the hit field a new opponent keeps combat active.
            w.spawn_actor(template, at, 0, &mut || 7)?;
            w.tick(&Port::default(), Control::default(), &mut || 7)?;
            assert_eq!(w.round.as_ref().unwrap().status, RoundStatus::Fighting);
            w.restore(before.decode::<WorldSnapshot>()?)?;
        }

        w.tick(&Port::default(), Control::default(), &mut || 7)?;
        assert_eq!(w.round.as_ref().unwrap().status, RoundStatus::Finishing);
        let mut start = Port::default();
        start.digital.pressed = START;
        assert_eq!(Pause::default().tick(&mut w, &start, true), None);
        assert!(!w.mission.game.paused);
        if episode == 33 {
            assert!(w.spawn_actor(template, at, 0, &mut || 7).is_err());
        } else {
            // A newly spawned copy cannot occupy the pending target slot.
            assert!(w.edit_actor(0x100, ActorEdit::Remove).is_err());
            let copy = w.spawn_actor(template, at, 0, &mut || 7)?;
            assert_ne!(copy, 0x100);
            w.edit_actor(copy, ActorEdit::Remove)?;
        }
        for _ in 0..480 {
            w.tick(&Port::default(), Control::default(), &mut || 7)?;
            if matches!(
                w.round.as_ref().unwrap().status,
                RoundStatus::Clear | RoundStatus::Fighting
            ) {
                break;
            }
        }
        let r = w.round.as_ref().unwrap();
        if episode == 33 {
            assert_eq!((r.boss_index, r.status), (1, RoundStatus::Fighting));
            w.spawn_actor(template, at, 0, &mut || 7)?;
        } else {
            assert_eq!(r.status, RoundStatus::Clear);
            w.edit_actor(0x100, ActorEdit::Remove)?;
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_boss_pause_on_finishing_hit() {
    use tenchu_kurenai::{
        input::{CIRCLE, START},
        pause::Pause,
        results::RoundResult,
    };

    for (coop, delay, tenths) in [(false, 1, 2), (true, 5, 3)] {
        let mut w = arena_players(21, Hero::Ayame, coop);
        // Place the hit one field before rounding up to the next tenth.
        for _ in 0..delay {
            w.tick(&Port::default(), Control::default(), &mut || 7)
                .unwrap();
        }
        let mut port = finishing_blow(&mut w);
        let clock = &w.mission.game.mode_timer;
        assert_eq!((clock.tenths, clock.frames), (tenths, 5));

        // GameCtrlTaskEx can finish the fight on this paused field.
        let mut pause = Pause::default();
        for buttons in [START, CIRCLE, 0] {
            port.update(Pad {
                buttons,
                ..Default::default()
            });
            assert_eq!(pause.tick(&mut w, &port, true), None);
            w.tick(&port, Control::default(), &mut || 7).unwrap();
            assert_eq!(w.mission.game.paused, buttons != 0);
            assert_eq!(w.round.as_ref().unwrap().status, RoundStatus::Finishing);
            let clock = &w.mission.game.mode_timer;
            assert_eq!((clock.tenths, clock.frames), (tenths, 5));
        }
        for _ in 0..480 {
            w.tick(&Port::default(), Control::default(), &mut || 7)
                .unwrap();
            assert_eq!(w.mission.enemies.win_pose, None);
            assert!(victory::shots(&w, 42).is_empty());
            if w.round.as_ref().unwrap().record_ready() {
                break;
            }
        }
        let round = w.round.as_ref().unwrap();
        assert!(round.record_ready());
        let mut save = Save::default();
        let previous = save.game.bosses[0].times;
        let result = RoundResult::new(round, &w, &mut save).unwrap();
        assert_eq!(result.tenths, tenths);
        let times = save.game.bosses[0].times;
        if coop {
            assert_eq!(result.rank, None);
            assert_eq!(times, previous);
        } else {
            assert_eq!(result.rank, Some(0));
            assert_eq!(times[Hero::Ayame as usize][1][0], 12);
        }
    }
}
