use super::{
    Hit, Pad, Port, Vec3, World, active_guard, load, place_hero, position_for_carry, step,
};
use tenchu_kurenai::{
    input::{CIRCLE, R1, R3},
    world::ActorEdit,
};

fn attached(code: i16, sleep_before_item: bool) -> (World, usize, usize) {
    let mut w = load(0, false);
    for _ in 0..12 {
        step(&mut w, &Port::default());
    }
    w.player.actor.change_action(0x61);
    w.player.item.code = code;
    let projectile = if code == 0x271a { 0x271b } else { code };
    let mut shot = None;
    for _ in 0..100 {
        step(&mut w, &Port::default());
        if let Some(o) = w.mission.combat.targets.iter().find(|o| {
            o.category == projectile
                && o.owner == Some(w.player.actor.id)
                && (o.body != Hit::None || o.strike.hits[0] != Hit::None)
        }) {
            shot = Some(o.id);
            break;
        }
    }
    let shot = shot.unwrap();
    let pos = w.player.actor.position + Vec3::new(200., 0., -60.);
    let id = w
        .spawn_actor(active_guard(&w).0, pos, 0, &mut || 7)
        .unwrap();

    // Hand the projectile the contact left by the hit task, before its callback.
    let m = &mut w.mission;
    let point = m.combat.poses[&id].bones[9].w_axis.truncate();
    let object = m.combat.object_mut(Some(shot)).unwrap();
    if code == 0x2765 {
        object.strike.hit_object = Some(id);
    } else {
        object.last_hit = Some(id);
        object.hit_confirmed = 0;
    }
    m.items.item_mut(shot).unwrap().body.position = point;
    if sleep_before_item {
        // The enemy callback runs between the hit and item callbacks.
        let slot = id - 0x100;
        w.roster.get_mut(slot).unwrap().state.sleep = true;
        w.roster
            .tick_enemy(slot, &w.data, &w.stage, &mut w.player, m, &mut || 7)
            .unwrap();
        assert!(m.combat.object(Some(id)).is_none());
    }
    m.tick_items_with_roster(
        &w.stage,
        &w.data,
        &mut w.player,
        Some(&mut w.roster),
        &mut || 7,
    )
    .unwrap();
    let item = m.items.item(shot).unwrap();
    assert_eq!(item.hit_target, Some(id));
    (w, id, shot)
}

fn verify(w: &World, id: usize, shot: usize) {
    let item = w.mission.items.item(shot).unwrap();
    assert_eq!(item.body.flags & 8, 0);
    assert_eq!(item.hit_target, Some(id));
    let point = w.mission.combat.poses[&id].bones[item.attached_bone]
        .w_axis
        .truncate();
    assert!(
        item.body.position.distance(point) < 0.001,
        "{:?} != {:?}",
        item.body.position,
        point
    );
}

// Shoot at the other hero and wait for contact and damage reactions.
fn shoot(code: i16, scene: bool, hit_partner: bool) -> (World, usize, usize) {
    let mut w = load(0, scene);
    let idle = Port::default();
    for _ in 0..12 {
        step(&mut w, &idle);
    }
    shoot_partner(w, code, hit_partner)
}

fn shoot_partner(mut w: World, code: i16, hit_partner: bool) -> (World, usize, usize) {
    use std::f32::consts::PI;
    let idle = Port::default();
    let start = w.player.actor.position;
    place_hero(&mut w, 1, start - 120. * Vec3::Z, PI);
    let (shooter, host) = if hit_partner {
        place_hero(&mut w, 0, start, 0.);
        (&mut w.player, w.partner.as_ref().unwrap().player.actor.id)
    } else {
        (&mut w.partner.as_mut().unwrap().player, w.player.actor.id)
    };
    shooter.actor.change_action(0x61);
    shooter.item.code = code;
    for _ in 0..120 {
        step(&mut w, &idle);
    }
    let shot = w
        .mission
        .items
        .items
        .iter()
        .find(|s| s.hit_target == Some(host))
        .unwrap()
        .id;
    (w, host, shot)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_remote_charge_in_pit() -> tenchu_assets::Result<()> {
    use crate::kurenai::checkpoint_tests::world_state;
    use tenchu_kurenai::checkpoint::WorldSnapshot;

    for hit_partner in [true, false] {
        let mut w = load(5, false);
        for _ in 0..12 {
            step(&mut w, &Port::default());
        }
        w.mission.game.flags = 0;
        w.mission.practice.stealth = true;
        place_hero(&mut w, 0, Vec3::new(7260., -1600., -3880.), 0.);
        let (mut w, host, shot) = shoot_partner(w, 0x272f, hit_partner);
        let mut pads = [Port::default(), Port::default()];
        let mut fall = None;
        let mut blast = None;
        let mut struck = false;
        for t in 0..150 {
            // Walk the struck hero over the edge, then press R3 on the other pad.
            let camera = if host == 0 {
                &w.camera
            } else {
                &w.partner.as_ref().unwrap().camera
            };
            let (x, z) = camera.view().yaw.sin_cos();
            pads[host].update(Pad {
                left: [(127. + 127. * x) as u8, (127. + 127. * z) as u8],
                ..Default::default()
            });
            pads[1 - host].update(Pad {
                buttons: if fall.is_some_and(|start| t == start + 20) {
                    R3
                } else {
                    0
                },
                ..Default::default()
            });
            w.tick_coop([&pads[0], &pads[1]], [Default::default(); 2], &mut || 7)?;
            let target = [&w.player, &w.partner.as_ref().unwrap().player][host];
            if !target.actor.pitfall {
                continue;
            }
            let age = t - *fall.get_or_insert(t);
            assert!(w.mission.combat.players[host].is_none());
            let item = w.mission.items.item(shot).unwrap();
            let bone = target.model.bone_position(item.attached_bone);
            if age == 10 {
                let viewer = target.actor.position;
                let mount = w
                    .item_models(viewer, viewer)
                    .find(|o| o.id == shot)
                    .unwrap();
                assert!(mount.mounted && mount.matrix.w_axis.truncate().distance(bone) < 7.);
                let saved = world_state(&w)?;
                w.restore(saved.decode::<WorldSnapshot>()?)?;
            } else if age == 21 {
                assert_eq!(item.body.position, bone);
                blast = Some(bone);
            }
            if let Some(Hit::Sphere { center, radius }) = w
                .mission
                .combat
                .object(Some(shot))
                .map(|o| o.strike.hits[0])
            {
                assert_eq!(Some(center), blast);
                assert_eq!(radius, 120.);
                struck = true;
                break;
            }
        }
        assert!(struck);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_attachments_in_cast() -> tenchu_assets::Result<()> {
    use crate::kurenai::checkpoint_tests::world_state;
    use tenchu_kurenai::checkpoint::WorldSnapshot;

    for hit_partner in [false, true] {
        let (mut w, host, shot) = shoot(0x272f, true, hit_partner);
        let fan = w
            .mission
            .items
            .items
            .iter()
            .find(|s| s.owner == Some(shot) && s.code == 0x272e)
            .unwrap()
            .id;
        place_hero(&mut w, 0, Vec3::new(8200., -1400., -6750.), 0.);
        if hit_partner {
            place_hero(&mut w, 1, Vec3::new(8310., -1400., -6750.), 0.);
        }
        let idle = Port::default();
        for t in 0..=3300 {
            step(&mut w, &idle);
            if t == 2400 {
                w.restore(world_state(&w)?.decode::<WorldSnapshot>()?)?;
            }
        }
        let story = w.story.as_ref().unwrap();
        let view = story.projection().unwrap();
        assert!(story.cast.player.visible);
        let draws = || w.item_models(view.eye, w.player.actor.position);
        let bomb = w.mission.items.item(shot).unwrap();
        assert_eq!(bomb.hit_target, Some(host));
        if hit_partner {
            assert!(!w.partner.as_ref().unwrap().visible);
            assert!(!bomb.visible);
            assert!(!draws().any(|d| d.id == shot || d.id == fan));
        } else {
            // The thrower's camera is still at the start of the level.
            // NinguDispCheck uses camera 7 and the moving cast's position.
            let live = w
                .player
                .model
                .mount_matrix(bomb.attached_bone)
                .transform_point3(bomb.local_position);
            assert!(bomb.visible);
            assert!(live.distance(bomb.body.position) < 0.002);
            assert!(draws().any(|d| d.id == shot
                && d.mounted
                && live.distance(d.matrix.w_axis.truncate()) < 0.002));
        }
        for _ in 3301..=4481 {
            step(&mut w, &idle);
        }
        assert!(w.story.as_ref().unwrap().cast.player.active);
        step(&mut w, &idle);
        assert!(!w.story.as_ref().unwrap().cast.player.active);
        assert_eq!(w.mission.game.episode_step, 3);
        let model = if hit_partner {
            &w.partner.as_ref().unwrap().player.model
        } else {
            &w.player.model
        };
        let bomb = w.mission.items.item(shot).unwrap();
        let live = model
            .mount_matrix(bomb.attached_bone)
            .transform_point3(bomb.local_position);
        assert_eq!(bomb.hit_target, Some(host));
        assert!(bomb.visible && live.distance(bomb.body.position) < 0.002);
        assert!(w.mission.items.item(fan).unwrap().visible);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_attached_weapons_after_warp() {
    use std::f32::consts::FRAC_PI_4;
    use tenchu_kurenai::{input::START, player::Control};

    for (code, scene) in [
        (0x2765, true),
        (0x271a, true),
        (0x272f, true),
        (0x272f, false),
    ] {
        let (mut w, host, shot) = shoot(code, scene, false);
        let idle = Port::default();
        if scene {
            place_hero(&mut w, 0, Vec3::new(8200., -1400., -6750.), 0.);
            let mut port = Port::default();
            for t in 0..=38 {
                port.update(Pad {
                    buttons: if t < 29 { 0 } else { START },
                    ..Default::default()
                });
                w.tick_coop([&port, &idle], [Control::default(); 2], &mut || 7)
                    .unwrap();
                if t == 37 {
                    assert!(w.story.as_ref().unwrap().cast.player.active);
                }
            }
            assert_eq!(w.mission.game.episode_step, 3);
        } else {
            for yaw in [FRAC_PI_4, -FRAC_PI_4] {
                place_hero(&mut w, 0, Vec3::new(5750., -500., -11250.), yaw);
                step(&mut w, &idle);
            }
            for _ in 0..19 {
                step(&mut w, &idle);
            }
            assert_eq!(w.mission.game.stage_read_status, 0x4000);
            assert_eq!(w.player.actor.position, Vec3::new(6150., -1802., -11320.));
        }
        let model = &w.player.model;
        let s = w.mission.items.item(shot).unwrap();
        let pose = &w.mission.combat.poses[&host];
        assert_eq!(pose.translation, model.translation);
        assert_eq!(pose.bones[s.attached_bone], model.bone(s.attached_bone));
        if scene {
            assert!(s.visible);
            let live = model
                .mount_matrix(s.attached_bone)
                .transform_point3(s.local_position);
            assert!(s.body.position.distance(live) < 0.002);
        }
    }
}

pub(super) fn throw_top(victim: usize, other_yaw: f32) -> (World, usize) {
    let mut w = load(9, false);
    for _ in 0..12 {
        step(&mut w, &Port::default());
    }
    let slot = 10;
    let pos = w.roster.get(slot).unwrap().unit.actor.position;
    let target = pos - Vec3::Z * 500.;
    place_hero(&mut w, victim, target, 0.);
    place_hero(&mut w, 1 - victim, target + Vec3::X * 330., other_yaw);
    let unit = &mut w.roster.get_mut(slot).unwrap().unit;
    let id = unit.actor.id;
    assert_eq!(unit.actor.definition, 27);
    unit.actor.rotation.y = 0.;
    unit.model.set_direction(unit.actor.rotation);
    unit.actor.target = Some(victim);
    unit.actor.behavior_state = 17;
    unit.actor.change_action(0x38);
    unit.actor.update_contact(&mut w.mission.combat, false);
    w.mission.game.flags = 0;
    w.mission.master.precaution = 17;
    w.mission.pending_precaution = 17;
    (w, id)
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_top_drop_direction() {
    for when in [30, 45] {
        let drop = |remove: bool| {
            // P1 and the thrower face different directions. Retire the
            // thrower before contact or during the hold.
            let (mut w, id) = throw_top(1, 1.);
            for t in 0..=280 {
                if t == when {
                    if remove {
                        w.edit_actor(id, ActorEdit::Remove).unwrap();
                    } else {
                        w.roster.get_mut(id - 0x100).unwrap().state.sleep = true;
                    }
                }
                step(&mut w, &Port::default());
            }
            let top = w
                .mission
                .items
                .items
                .iter()
                .find(|i| i.code == 0x2768 && i.owner == Some(id))
                .unwrap();
            assert_eq!(top.hit_target, Some(1));
            assert!(top.body.velocity.y < 0.);
            (top.body.position, top.body.velocity, w.mission.random)
        };
        assert_eq!(drop(false), drop(true));
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_top_after_thrower_leaves() -> tenchu_assets::Result<()> {
    use tenchu_kurenai::{input::Pulse, mission::HitEvent};

    for (victim, remove, escape) in [
        (0, false, false),
        (1, true, false),
        (0, true, true),
        (1, false, true),
    ] {
        let (mut w, id) = throw_top(victim, 0.);
        let slot = id - 0x100;

        let mut pads = [Port::default(), Port::default()];
        let hit = 41 - victim;
        for t in 0..=hit + 181 {
            if t == 45 {
                if remove {
                    w.edit_actor(id, ActorEdit::Remove)?;
                } else {
                    w.roster.get_mut(slot).unwrap().state.sleep = true;
                }
            }
            let press = escape && (46..=106).contains(&t) && t % 2 == 0;
            pads[victim].update(Pad {
                buttons: if press { R1 } else { 0 },
                ..Default::default()
            });
            w.tick_coop([&pads[0], &pads[1]], [Default::default(); 2], &mut || 7)?;
            let other = w.partner.as_ref().unwrap();
            let heroes = [&w.player.actor, &other.player.actor];
            let c = heroes[victim];
            if t == hit {
                let top = w.mission.items.item(c.damage.source.unwrap()).unwrap();
                assert_eq!(
                    (c.action, top.code, top.hit_target),
                    (0x6a, 0x2768, Some(victim))
                );
            }
            if t == hit + 180 {
                assert!(!w.mission.combat.poses.contains_key(&id));
                assert_eq!(w.roster.get(slot).is_none(), remove);
                assert_eq!((c.life, c.action), (100., if escape { 1 } else { 0x6a }));
            }
            if t == hit + 181 {
                let gauges = [w.mission.player_life.current, other.player_life.current];
                assert_eq!((heroes[1 - victim].life, gauges[1 - victim]), (100., 100.));
                if escape {
                    assert_eq!((c.action, c.life, gauges[victim]), (1, 100., 100.));
                } else {
                    assert_eq!((c.action, c.life, gauges[victim]), (0x21, 0., 0.));
                    assert_eq!(c.damage.last_source, Some(id));
                    assert!(w.mission.hit_events.iter().any(|e| matches!(e,
                        HitEvent::Rumble { port, pulse: Pulse::Grab, .. } if *port as usize == victim)));
                }
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_pending_attachment() {
    for code in [0x2765, 0x271a, 0x272f] {
        let (mut w, id, shot) = attached(code, true);
        step(&mut w, &Port::default());
        assert!(w.mission.combat.object(Some(id)).is_none());
        verify(&w, id, shot);
        w.roster.get_mut(id - 0x100).unwrap().state.sleep = false;
        step(&mut w, &Port::default());
        assert!(w.mission.combat.object(Some(id)).is_some());
        verify(&w, id, shot);
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_remote_charge_during_sleep() {
    let (mut w, id, shot) = attached(0x272f, false);
    let guard = w.roster.get_mut(id - 0x100).unwrap();
    let pos = guard.unit.actor.position;
    let life = guard.unit.actor.life;
    let point = guard
        .unit
        .model
        .bone_position(w.mission.items.item(shot).unwrap().attached_bone);
    guard.state.sleep = true;
    let mut lead = Port::default();
    let idle = Port::default();
    for t in 0..=85 {
        if t == 78 {
            place_hero(&mut w, 1, pos + Vec3::X * 45., 0.);
        }
        lead.update(Pad {
            buttons: if t == 80 { R3 } else { 0 },
            ..Default::default()
        });
        w.tick_coop([&lead, &idle], [Default::default(); 2], &mut || 7)
            .unwrap();
        assert!(w.mission.combat.object(Some(id)).is_none());
        if t == 0 {
            verify(&w, id, shot);
            assert!(w.item_models(pos, pos).any(|o| o.id == shot && o.mounted));
        }
        if t == 84 {
            let hit = w.mission.combat.object(Some(shot)).unwrap().strike.hits[0];
            assert_eq!(
                hit,
                Hit::Sphere {
                    center: point,
                    radius: 120.
                }
            );
        }
    }
    // The bomb is mounted on the sleeping guard. The guard itself
    // has no hit entry, but the nearby hero is in range of the blast.
    assert_eq!(w.roster.get(id - 0x100).unwrap().unit.actor.life, life);
    // Both cameras are inside the STG00 room. Their projection changes
    // the particle and attachment draws leading into this damage roll.
    let partner = w.partner.as_ref().unwrap();
    assert!(w.camera.indoor && partner.camera.indoor);
    assert_eq!(partner.player.actor.damage.source, Some(shot));
    assert!((partner.player.actor.life - 60.814175).abs() < 0.001);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_attached_projectiles() {
    for code in [0x2765, 0x271a, 0x272f] {
        let (mut w, id, shot) = attached(code, false);
        let slot = id - 0x100;
        let neutral = Port::default();
        step(&mut w, &neutral);
        verify(&w, id, shot);

        // An inactive enemy leaves collision but keeps the same task and model.
        w.roster.get_mut(slot).unwrap().state.sleep = true;
        for _ in 0..4 {
            step(&mut w, &neutral);
            assert!(w.mission.combat.object(Some(id)).is_none());
            assert_eq!(w.mission.items.item(shot).unwrap().body.flags & 8, 0);
        }
        w.roster.get_mut(slot).unwrap().state.sleep = false;
        step(&mut w, &neutral);
        verify(&w, id, shot);

        w.edit_actor(id, ActorEdit::Defeat).unwrap();
        for _ in 0..360 {
            step(&mut w, &neutral);
            if w.roster.get(slot).unwrap().unit.actor.action_flags2 & 0x40000000 != 0 {
                break;
            }
        }
        assert!(w.mission.combat.object(Some(id)).is_none());
        assert!(w.mission.combat.corpses.ids().any(|i| i == id));
        verify(&w, id, shot);

        position_for_carry(&mut w, slot, 1);
        let mut partner = Port::default();
        for t in 0..196 {
            partner.update(Pad {
                buttons: if t < 87 { R1 | CIRCLE } else { R1 },
                ..Default::default()
            });
            step(&mut w, &partner);
            if t == 66 {
                assert_eq!(
                    w.roster.get(slot).unwrap().unit.actor.offset_partner,
                    Some(1)
                );
            }
            verify(&w, id, shot);
        }
        assert!(w.mission.combat.corpses.ids().any(|i| i == id));
        w.edit_actor(id, ActorEdit::Remove).unwrap();
        step(&mut w, &neutral);
        assert_ne!(w.mission.items.item(shot).unwrap().body.flags & 8, 0);
        for _ in 0..2 {
            step(&mut w, &neutral);
        }
        assert!(w.mission.items.item(shot).is_none());
    }
}
