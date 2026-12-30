//! Guard reactions and kill credit for items in the Story hit lists.
use super::{Control, Hero, Pad, Port, Vec3, World, party, place_hero, step};
use crate::kurenai::checkpoint_tests::world_state;
use tenchu_assets::Result;
use tenchu_kurenai::{
    character::Character, checkpoint::WorldSnapshot, input::TRIANGLE, particles::Task,
    world::ActorEdit,
};

const GUARD: usize = 0x101;

fn actor(w: &mut World, id: usize) -> &mut Character {
    match id {
        0 => &mut w.player.actor,
        1 => &mut w.partner.as_mut().unwrap().player.actor,
        GUARD => &mut w.roster.get_mut(1).unwrap().unit.actor,
        _ => unreachable!(),
    }
}

fn owner_tick(w: &mut World, owner: usize, port: &Port) -> Result<()> {
    if owner == 0 {
        w.tick(port, Control::default(), &mut || 7)?;
    } else {
        step(w, port);
    }
    Ok(())
}

pub(super) fn equip(w: &mut World, owner: usize, code: i16) {
    let inv = &mut actor(w, owner).inventory;
    assert!(inv.add(code, 1));
    inv.selected = inv.active().iter().position(|s| s.item == code).unwrap() as i8;
    inv.cursor = inv.selected;
}

fn lethal_item(w: &mut World, owner: usize, victim: usize, code: i16) -> Result<()> {
    let start = w.player.actor.stage_position;
    place_hero(w, owner, start, 0.);
    if victim == GUARD {
        place_hero(w, 1 - owner, start + Vec3::X * 250., 0.);
        w.edit_actor(GUARD, ActorEdit::Move(start - Vec3::Z * 200.))?;
        // Hold the guard on alert so the shot scores as an open combat kill.
        w.mission.master.precaution = 17;
        w.mission.master.frames = 600;
        w.mission.pending_precaution = 17;
    } else if w.partner.is_some() {
        let distance = if code == 10018 { 360. } else { 200. };
        place_hero(w, 1 - owner, start - Vec3::Z * distance, 0.);
    }
    equip(w, owner, code);
    actor(w, victim).life = 1.;
    let mut port = Port::default();
    for field in 0..130 {
        if field == 90 && code == 10018 {
            let mine = w
                .mission
                .items
                .items
                .iter()
                .find(|i| i.code == code && i.owner == Some(owner))
                .unwrap();
            place_hero(w, victim, mine.body.position, 0.);
        }
        port.update(Pad {
            buttons: if field == 10 { TRIANGLE } else { 0 },
            ..Default::default()
        });
        owner_tick(w, owner, &port)?;
        if actor(w, victim).life == 0. {
            break;
        }
    }
    let target = actor(w, victim);
    assert_eq!(target.life, 0., "item {code} from {owner} to {victim}");
    assert_eq!(
        (target.damage.owner, target.damage.last_category),
        (Some(owner), code)
    );
    let score = &w.mission.score;
    let result = score.result();
    if victim == GUARD {
        assert_eq!((score.combat_kills, score.enemy_accidents), (1, 0));
        assert_eq!(w.mission.evaluation.combat_kills, 1);
        assert_eq!(result.combat_points, 5);
    } else {
        assert_eq!((score.combat_kills, score.enemy_accidents), (0, 1));
        assert_eq!(w.mission.evaluation.combat_kills, 0);
        assert_eq!(result.combat_points, 0);
        assert_eq!(result.no_kill_or_detection_bonus, 100);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_item_kill_credit() -> Result<()> {
    for coop in [false, true] {
        let mut w = party(0, false, 0, Hero::Ayame, coop);
        for _ in 0..12 {
            w.tick(&Port::default(), Control::default(), &mut || 7)?;
        }
        w.mission.game.flags = 0;
        let initial = world_state(&w)?;
        for owner in 0..=usize::from(coop) {
            let mut check = |victim, code| {
                w.restore(initial.decode::<WorldSnapshot>()?)?;
                lethal_item(&mut w, owner, victim, code)
            };
            for code in [10005, 10018] {
                check(owner, code)?;
            }
            if coop {
                for code in [10003, 10005, 10018, 10040] {
                    check(1 - owner, code)?;
                }
                check(GUARD, 10003)?;
            }
        }
    }
    Ok(())
}

fn item_world(coop: bool, owner: usize) -> Result<World> {
    let mut w = party(0, false, 0, Hero::Ayame, coop);
    for _ in 0..12 {
        owner_tick(&mut w, owner, &Port::default())?;
    }
    w.mission.game.flags = 0;
    let start = w.player.actor.stage_position;
    place_hero(&mut w, owner, start, 0.);
    if coop {
        place_hero(&mut w, 1 - owner, start + Vec3::X * 250., 0.);
    }
    Ok(w)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_caltrop_blade_during_substitution() -> Result<()> {
    use tenchu_kurenai::input::SQUARE;

    for lead in [Hero::Ayame, Hero::Rin] {
        let mut w = party(3, false, 0, lead, true);
        for _ in 0..12 {
            step(&mut w, &Port::default());
        }
        w.mission.game.flags = 0;
        w.mission.game.judgment = 1;
        w.mission.enemy_control = 1;
        let start = w.roster.get(0).unwrap().unit.actor.stage_position - Vec3::X * 360.;
        place_hero(&mut w, 1, start, 0.);
        place_hero(&mut w, 0, start - Vec3::Z * 250., 0.);
        equip(&mut w, 1, 0x2714);
        assert!(actor(&mut w, 1).inventory.add(10036, 1));
        let mut port = Port::default();
        for field in 0..110 {
            if field == 80 {
                place_hero(&mut w, 1, start - Vec3::X * 300., 0.);
            }
            port.update(Pad {
                buttons: if field == 0 { TRIANGLE } else { 0 },
                ..Default::default()
            });
            step(&mut w, &port);
        }
        let armed = world_state(&w)?;
        let ayame = usize::from(lead == Hero::Rin);
        for substitute in [false, true] {
            if substitute {
                w.restore(armed.decode::<WorldSnapshot>()?)?;
                let c = actor(&mut w, 1);
                c.life = 0.;
                c.change_action(0x20);
            }
            let mut ports = [Port::default(), Port::default()];
            for field in 110..=209 {
                // The pursuit target follows P1, even on a hit by P2's trap.
                // Ayame swings out of reach so her right blade is active.
                if field == 208 {
                    let spike = w
                        .mission
                        .items
                        .items
                        .iter()
                        .find(|i| i.code == 0x2714 && i.visible)
                        .unwrap();
                    assert_eq!(spike.owner, Some(1));
                    w.edit_actor(0x100, ActorEdit::Move(spike.body.position))?;
                    w.roster.get_mut(0).unwrap().unit.actor.life = 100.;
                }
                ports[ayame].update(Pad {
                    buttons: if field == 199 { SQUARE } else { 0 },
                    ..Default::default()
                });
                w.tick_coop([&ports[0], &ports[1]], [Control::default(); 2], &mut || 7)?;
            }
            let c = &w.roster.get(0).unwrap().unit.actor;
            assert_eq!((c.guard.mode, c.target), (45, Some(0)));
            assert_eq!((c.damage.owner, c.damage.flags), (Some(1), 0x2000e));
            assert_eq!(w.mission.combat.players[1].is_none(), substitute);
            if !substitute || ayame == 0 {
                assert_eq!(w.mission.combat.poses[&ayame].weapon_flags & 6, 4);
            }
            let sprays = w
                .mission
                .particles
                .tasks
                .iter()
                .filter(|task| matches!(task,Task::Animation(a) if a.kind==294))
                .count();
            assert_eq!(sprays, usize::from(!substitute && ayame == 1));
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_mine_feedback_during_substitution() -> Result<()> {
    use tenchu_kurenai::{input::Pulse, mission::HitEvent};

    for (coop, owner) in [(false, 0), (true, 0), (true, 1)] {
        let mut w = item_world(coop, owner)?;
        w.mission.enemy_control = 1;
        equip(&mut w, owner, 0x2722);
        let start = actor(&mut w, owner).stage_position;
        let mut port = Port::default();
        for field in 0..110 {
            if field == 80 {
                place_hero(&mut w, owner, start - Vec3::X * 300., 0.);
            }
            port.update(Pad {
                buttons: if field == 0 { TRIANGLE } else { 0 },
                ..Default::default()
            });
            owner_tick(&mut w, owner, &port)?;
        }
        let planted = world_state(&w)?;
        for victim in [GUARD, 1 - owner].into_iter().take(1 + usize::from(coop)) {
            w.restore(planted.decode::<WorldSnapshot>()?)?;
            // On a guard hit both players can be absent. A partner hit runs
            // in the other hero's task, with the opposite controller selected.
            for id in 0..=usize::from(coop) {
                if id != victim {
                    let c = actor(&mut w, id);
                    assert!(c.inventory.add(10036, 1));
                    c.life = 0.;
                    c.change_action(0x20);
                }
            }
            for _ in 110..208 {
                owner_tick(&mut w, owner, &port)?;
            }
            let slots = &w.mission.combat.players;
            assert!(slots[owner].is_none());
            assert_eq!(slots[1 - owner].is_none(), victim == GUARD);
            let mine = w
                .mission
                .items
                .items
                .iter()
                .find(|i| i.code == 0x2722 && i.owner == Some(owner))
                .unwrap()
                .body
                .position;
            if victim == GUARD {
                w.edit_actor(GUARD, ActorEdit::Move(mine))?;
                actor(&mut w, GUARD).life = 100.;
            } else {
                place_hero(&mut w, victim, mine, 0.);
            }
            let mut pulses = Vec::new();
            for field in 208..=232 {
                owner_tick(&mut w, owner, &port)?;
                for &event in &w.mission.hit_events {
                    if let HitEvent::Rumble {
                        port,
                        pulse: Pulse::Hit,
                        small,
                        large,
                        frames,
                    } = event
                    {
                        pulses.push((field, port, small, large, frames));
                    }
                }
            }
            assert_eq!(actor(&mut w, victim).damage.owner, Some(owner));
            assert_eq!(pulses, [(214, owner as u8, 0, 100, 18)]);
            let burning_time = |w: &World| {
                w.mission
                    .particles
                    .tasks
                    .iter()
                    .find_map(|task| match task {
                        Task::Burning(b) if b.owner == victim => Some(b.remaining),
                        _ => None,
                    })
            };
            if victim == GUARD {
                // The mine lit this guard at field 214. Leaving the hit list
                // mid-burn does not stop the 120-field body task.
                for field in 233..=244 {
                    w.roster.get_mut(1).unwrap().state.sleep = field < 243;
                    owner_tick(&mut w, owner, &port)?;
                    assert_eq!(w.mission.combat.object(Some(GUARD)).is_none(), field < 243);
                    assert_eq!(burning_time(&w), Some((214 + 119 - field) as u8));
                }
            } else if victim == 1 {
                let remaining = burning_time(&w).unwrap();
                w.mission.game.cutscene_status = 1;
                for _ in 0..5 {
                    owner_tick(&mut w, owner, &port)?;
                    assert!(!w.partner.as_ref().unwrap().visible);
                    assert_eq!(burning_time(&w), Some(remaining));
                }
                w.mission.game.cutscene_status = 0;
                owner_tick(&mut w, owner, &port)?;
                assert_eq!(burning_time(&w), Some(remaining - 1));
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_partner_power_during_scene() -> Result<()> {
    use tenchu_kurenai::particles::render::{self, Blend, Primitive, Texture};

    let layers = |w: &World| {
        w.mission
            .particles
            .tasks
            .iter()
            .filter_map(|task| match task {
                Task::Animation(a) if matches!(a.kind, 34 | 35) => {
                    Some((a.kind, a.position, a.particles[0].position))
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let draws = |w: &World, projection| {
        let mut count = 0;
        let point = w.partner.as_ref().unwrap().player.actor.stage_position;
        render::draw_for(w, projection, point, 1, |texture, blend, primitive| {
            if let (Texture::Page(5), Blend::Add, Primitive::Quad(q)) = (texture, blend, primitive)
                && q[0].uv == [224.5, 64.5]
                && q[0].color == [108, 5, 0, 5]
            {
                count += 1;
            }
        });
        count
    };
    for lead in [Hero::Rin, Hero::Ayame] {
        let mut w = party(0, false, 0, lead, true);
        let mut port = Port::default();
        for _ in 0..12 {
            step(&mut w, &port);
        }
        w.mission.game.flags = 0;
        w.mission.enemy_control = 1;
        equip(&mut w, 1, 0x2712);
        for field in 0..220 {
            port.update(Pad {
                buttons: if field == 10 { TRIANGLE } else { 0 },
                ..Default::default()
            });
            step(&mut w, &port);
        }
        let visible = w.projection_for(1);
        let time = actor(&mut w, 1).power_time;
        let before = layers(&w);
        assert_eq!(before.len(), 10);
        assert!(draws(&w, visible) > 0);
        w.mission.game.cutscene_status = 1;
        for field in 0..10 {
            step(&mut w, &port);
            assert!(!w.partner.as_ref().unwrap().visible);
            assert_eq!(actor(&mut w, 1).power_time, time);
            assert_eq!(layers(&w), before);
            assert_eq!(draws(&w, visible), 0);
            if field == 4 {
                w.restore(world_state(&w)?.decode::<WorldSnapshot>()?)?;
            }
        }
        // A paused display uses the live samples. Keep the old camera facing
        // the hidden player while control returns from the authored cast.
        w.mission.game.cutscene_status = 0;
        w.mission.game.paused = true;
        assert_eq!(draws(&w, visible), 0);
        w.mission.game.paused = false;
        step(&mut w, &port);
        assert!(w.partner.as_ref().unwrap().visible);
        assert_eq!(actor(&mut w, 1).power_time, time - 1);
        assert_eq!(layers(&w).len(), 10);
        assert!(draws(&w, w.projection_for(1)) > 0);
    }
    Ok(())
}

fn dart_target(coop: bool, owner: usize) -> Result<World> {
    let mut w = item_world(coop, owner)?;
    let start = actor(&mut w, owner).stage_position;
    w.edit_actor(GUARD, ActorEdit::Move(start - Vec3::Z * 200.))?;
    equip(&mut w, owner, 0x2716);
    Ok(w)
}

fn fire_dart(w: &mut World, owner: usize, fields: usize) -> Result<Port> {
    let mut port = Port::default();
    for field in 0..fields {
        if field < 90 {
            actor(w, GUARD).flags |= 0x8000;
        }
        port.update(Pad {
            buttons: if field == 10 { TRIANGLE } else { 0 },
            ..Default::default()
        });
        owner_tick(w, owner, &port)?;
    }
    Ok(port)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_poison_on_inactive_guard() -> Result<()> {
    let smoke = |w: &World| {
        w.mission
            .particles
            .tasks
            .iter()
            .find_map(|task| match task {
                Task::Animation(a) if a.kind == 85 => Some(a.position),
                _ => None,
            })
    };
    for (coop, owner) in [(false, 0), (true, 1)] {
        let mut w = dart_target(coop, owner)?;
        w.mission.enemy_control = 1;
        let guard = actor(&mut w, GUARD);
        guard.rotation.y = std::f32::consts::PI;
        guard.life = 100.;
        let port = fire_dart(&mut w, owner, 87)?;
        let start = w.roster.get(1).unwrap().unit.model.bone_position(11);
        assert_eq!(smoke(&w), Some(start));

        w.roster.get_mut(1).unwrap().state.sleep = true;
        for field in 87..96 {
            owner_tick(&mut w, owner, &port)?;
            assert!(w.mission.combat.object(Some(GUARD)).is_none());
            assert!(!w.mission.combat.poses.contains_key(&GUARD));
            assert_eq!(smoke(&w), Some(start));
            if field == 90 {
                w.restore(world_state(&w)?.decode::<WorldSnapshot>()?)?;
            }
        }
        w.roster.get_mut(1).unwrap().state.sleep = false;
        owner_tick(&mut w, owner, &port)?;
        let resumed = w.roster.get(1).unwrap().unit.model.bone_position(11);
        assert_ne!(resumed, start);
        assert_eq!(smoke(&w), Some(resumed));

        // Retirement, unlike ordinary inactivity, sends the effect to Reset.
        w.roster.get_mut(1).unwrap().state.sleep = true;
        owner_tick(&mut w, owner, &port)?;
        assert!(w.roster.kill_enemy(1));
        owner_tick(&mut w, owner, &port)?;
        assert_eq!(smoke(&w), Some(resumed));
        owner_tick(&mut w, owner, &port)?;
        assert_eq!(smoke(&w), None);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_injury_alert() -> Result<()> {
    for (coop, owner) in [(false, 0), (true, 0), (true, 1)] {
        let mut w = dart_target(coop, owner)?;
        w.mission.enemy_control = 0;
        let guard = actor(&mut w, GUARD);
        guard.rotation.y = std::f32::consts::PI;
        guard.life = 100.;
        let port = fire_dart(&mut w, owner, 81 + owner)?;
        assert_eq!(w.mission.master.precaution, 1);
        owner_tick(&mut w, owner, &port)?;
        let master = &w.mission.master;
        assert_eq!(
            (master.precaution, master.level, master.frames),
            (12, 0, 360)
        );
        assert_eq!(master.sender, Some(GUARD));
        assert_eq!(w.mission.pending_precaution, 12);
        assert_eq!(actor(&mut w, GUARD).action, 0x24);
        // The other guards' search messages refresh the timer on the next tick.
        for frames in (320..=360).rev() {
            owner_tick(&mut w, owner, &port)?;
            assert_eq!(w.mission.master.frames, frames);
            for slot in 2..=4 {
                assert_eq!(w.roster.get(slot).unwrap().unit.actor.behavior_state, 9);
            }
        }
        // Returning to neutral sends a second status update.
        owner_tick(&mut w, owner, &port)?;
        assert_eq!(actor(&mut w, GUARD).action, 1);
        assert_eq!(w.mission.master.frames, 360);
    }
    for exempt in [false, true] {
        let mut w = dart_target(false, 0)?;
        w.mission.enemy_control = 0;
        let guard = actor(&mut w, GUARD);
        guard.rotation.y = std::f32::consts::PI;
        guard.chase_exempt = exempt;
        guard.life = if exempt { 100. } else { 1. };
        fire_dart(&mut w, 0, 82)?;
        assert_eq!(
            actor(&mut w, GUARD).action,
            if exempt { 0x24 } else { 0x20 }
        );
        assert_eq!(w.mission.master.precaution, 1);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_poison_credit_during_substitution() -> Result<()> {
    for (coop, owner) in [(false, 0), (true, 0), (true, 1)] {
        let mut w = dart_target(coop, owner)?;
        w.mission.enemy_control = 1;
        w.mission.master.precaution = 17;
        w.mission.master.frames = 600;
        w.mission.pending_precaution = 17;
        actor(&mut w, GUARD).life = 5.05;
        assert!(actor(&mut w, owner).inventory.add(10036, 1));

        // The dart and the first poison reaction leave the guard alive.
        let port = fire_dart(&mut w, owner, 130)?;
        assert_eq!(actor(&mut w, GUARD).poison_owner, Some(owner));
        assert_eq!(w.mission.score.enemy_hits, 2);
        let initial = world_state(&w)?;
        for substitute in [false, true] {
            if substitute {
                w.restore(initial.decode::<WorldSnapshot>()?)?;
                let c = actor(&mut w, owner);
                c.life = 0.;
                c.change_action(0x20);
            }
            for _ in 130..=344 + owner {
                owner_tick(&mut w, owner, &port)?;
            }
            let guard = actor(&mut w, GUARD);
            assert_eq!(
                (guard.action, guard.life, guard.damage.owner),
                (0x26, 0., Some(owner))
            );
            assert_eq!(w.mission.combat.players[owner].is_none(), substitute);
            // Substitution's flash is itself one zero-damage hit.
            let score = &w.mission.score;
            assert_eq!(score.enemy_hits, if substitute { 4 } else { 3 });
            assert_eq!((score.combat_kills, score.enemy_accidents), (1, 0));
            assert_eq!(w.mission.evaluation.combat_kills, 1);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_semimaru_credit_during_substitution() -> Result<()> {
    let mut w = party(0, false, 0, Hero::Ayame, false);
    let mut port = Port::default();
    for _ in 0..12 {
        owner_tick(&mut w, 0, &port)?;
    }
    let (slot, _, _) = super::active_guard(&w);
    let hero = &mut w.player.actor;
    assert!(hero.inventory.add(0x274b, 1));
    assert!(hero.inventory.add(10036, 1));
    let point = hero.position - Vec3::Z * 400.;
    let id = w.spawn_actor(slot, point, 0, &mut || 7)?;
    w.roster.get_mut(id - 0x100).unwrap().unit.actor.life = 1.;
    for field in 0..=178 {
        if field == 61 {
            w.player.actor.life = 0.;
            w.player.actor.change_action(0x20);
        }
        port.update(Pad {
            buttons: if field == 0 { TRIANGLE } else { 0 },
            ..Default::default()
        });
        owner_tick(&mut w, 0, &port)?;
    }
    let guard = &w.roster.get(id - 0x100).unwrap().unit.actor;
    assert_eq!(guard.life, 0.);
    assert_eq!(guard.damage.owner, w.mission.enemies.semimaru);
    assert!(w.mission.combat.players[0].is_none());
    let score = &w.mission.score;
    assert_eq!(
        (score.enemy_hits, score.stealth_kills, score.enemy_accidents),
        (1, 1, 0)
    );
    assert_eq!(w.mission.evaluation.stealth_kills, 1);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_semimaru_final_bite() -> Result<()> {
    for (owner, lead, coop) in [
        (0, Hero::Ayame, false),
        (0, Hero::Ayame, true),
        (1, Hero::Rin, true),
    ] {
        let mut w = party(0, false, 0, lead, coop);
        let mut port = Port::default();
        for _ in 0..12 {
            owner_tick(&mut w, owner, &port)?;
        }
        equip(&mut w, owner, 0x274b);
        for field in 0..100 {
            port.update(Pad {
                buttons: if field == 0 { TRIANGLE } else { 0 },
                ..Default::default()
            });
            owner_tick(&mut w, owner, &port)?;
        }
        let dog = w.mission.enemies.semimaru.unwrap();
        let summoned = world_state(&w)?;
        // Let Semimaru find and attack the patrol using the ordinary AI.
        let mut fields = 0;
        while actor(&mut w, GUARD).damage.owner != Some(dog) {
            owner_tick(&mut w, owner, &port)?;
            fields += 1;
            assert!(fields < 500);
        }
        let hp = actor(&mut w, GUARD).life;
        assert!(hp < 35.);
        // The master decrements the countdown after Semimaru's callback.
        for offset in [-1, 1, 0] {
            w.restore(summoned.decode::<WorldSnapshot>()?)?;
            w.mission.semimaru_frames = fields - 1 + offset;
            for _ in 0..fields {
                owner_tick(&mut w, owner, &port)?;
            }
            assert_eq!(w.mission.combat.object(Some(dog)).is_some(), offset > 0);
            let guard = actor(&mut w, GUARD);
            if offset < 0 {
                assert_eq!(
                    (guard.life, guard.last_hit, guard.damage.owner),
                    (35., None, None)
                );
                assert_eq!(w.mission.score.enemy_hits, 0);
            } else {
                assert_eq!(
                    (guard.life, guard.action, guard.hit_confirmed),
                    (hp, 0x24, 1)
                );
                assert_eq!((guard.last_hit, guard.damage.owner), (Some(dog), Some(dog)));
                assert_eq!(w.mission.score.enemy_hits, 1);
            }
        }
        // Calling him again reuses his task and hit-list ID. The first
        // bite must stay attributed to that dog without landing twice.
        w.restore(world_state(&w)?.decode::<WorldSnapshot>()?)?;
        equip(&mut w, owner, 0x274b);
        for field in 1..=90 {
            port.update(Pad {
                buttons: if field == 4 { TRIANGLE } else { 0 },
                ..Default::default()
            });
            owner_tick(&mut w, owner, &port)?;
            assert_eq!(w.mission.score.enemy_hits, 1);
        }
        assert_eq!(w.mission.combat.object(Some(dog)).unwrap().definition, 49);
        let guard = actor(&mut w, GUARD);
        assert_eq!((guard.life, guard.damage.last_source), (hp, Some(dog)));
    }
    Ok(())
}
