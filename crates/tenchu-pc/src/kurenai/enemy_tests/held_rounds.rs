use super::*;
use tenchu_kurenai::{items::Rack, world::World};

fn firing_range(assets: &Assets<impl ReadAt>) -> World {
    World::load(
        assets,
        Hero::Ayame,
        0,
        Mission::new(0, 1),
        0,
        &Rack::from_save([-1; 100]),
    )
    .unwrap()
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_enemy_bow_restore() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let stage = assets.stage(0)?;
    for hero in [Hero::Rin, Hero::Ayame] {
        let mut data = Resources::load(&assets, hero)?;
        for (selector, weapon) in [(2, 15), (15, 18), (17, 19)] {
            for interrupt in [false, true] {
                let (mut p, mut m, mut roster) =
                    attacking_guard(&assets, &stage, &mut data, selector, 0x61, 500.);
                let e = &mut roster.get_mut(1).unwrap().unit;
                e.actor.think(6);
                e.item.code = 0x2765;
                assert_eq!(e.weapons.primary.kind, weapon);
                for tick in 0..240 {
                    if interrupt && tick == 1 {
                        roster.get_mut(1).unwrap().unit.actor.change_action(1);
                    }
                    roster.tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)?;
                    m.tick_items_with_roster(&stage, &data, &mut p, Some(&mut roster), &mut || 0)?;
                    let e = &roster.get(1).unwrap().unit;
                    if e.actor.action != 0x61 {
                        assert_eq!(
                            e.weapons.primary.kind, weapon,
                            "{hero:?} selector={selector} interrupt={interrupt}"
                        );
                        break;
                    }
                    assert_eq!(e.weapons.primary.kind, 20);
                    assert!(tick < 239, "bow action never ended");
                    m.total_count += 1;
                }
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_guard_secret_item() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap())?;
    let stage = assets.stage(0)?;
    let mut data = Resources::load(&assets, Hero::Ayame)?;
    let (mut p, mut m, mut roster) = attacking_guard(&assets, &stage, &mut data, 15, 1, 535.);
    let guard = roster.get_mut(1).unwrap();
    guard.state.behavior_time = 50;
    guard.state.movement_buttons = 0x10;
    guard.state.selected_item = 0x276b;
    let c = &mut guard.unit.actor;
    c.step = 4;
    c.think = 0;
    c.behavior_step = 60;
    c.flags &= !0x30000;
    c.target_distance = 535.;
    assert_eq!(c.inventory.count(0x276b), 1);
    for field in 0..=34 {
        roster.tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)?;
        m.tick_items_with_roster(&stage, &data, &mut p, Some(&mut roster), &mut || 0)?;
        let guard = &roster.get(1).unwrap().unit;
        assert_eq!(guard.actor.inventory.count(0x276b), 0);
        assert_eq!(guard.item.held.is_some(), field < 34);
        if field == 0 {
            assert_eq!(
                (guard.actor.action, guard.actor.step, guard.actor.motion),
                (0x61, 1, 0x78)
            );
            let item = m.items.item(guard.item.held.unwrap()).unwrap();
            assert_eq!((item.owner, item.code), (Some(guard.actor.id), 0x276b));
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_held_arrow_while_inactive() -> Result<()> {
    use glam::Vec3;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut w = firing_range(&assets);
    (w.player, w.mission, w.roster) =
        attacking_guard(&assets, &w.stage, &mut w.data, 16, 0x34, 500.);
    w.player.tick(
        &w.data,
        &w.stage,
        &Default::default(),
        Default::default(),
        &mut w.mission,
        &mut || 0,
    )?;
    let mut shot = None;
    for t in 0..=96 {
        let inactive = (1..=10).contains(&t);
        w.roster.get_mut(1).unwrap().state.sleep = inactive;
        w.roster.tick_enemy(
            1,
            &w.data,
            &w.stage,
            &mut w.player,
            &mut w.mission,
            &mut || 0,
        )?;
        w.mission.tick_items_with_roster(
            &w.stage,
            &w.data,
            &mut w.player,
            Some(&mut w.roster),
            &mut || 0,
        )?;
        let archer = &w.roster.get(1).unwrap().unit;
        let id = *shot.get_or_insert_with(|| archer.item.held.unwrap());
        let item = w.mission.items.item(id).unwrap();
        assert_eq!(
            w.mission.combat.object(Some(archer.actor.id)).is_none(),
            inactive
        );
        if inactive {
            let pos = w.player.actor.position;
            let displayed = w.item_models(pos, pos).find(|m| m.id == id).unwrap();
            assert!(displayed.mounted);
            let world = archer
                .model
                .mount_matrix(item.attached_bone)
                .transform_point3(item.body.position);
            assert!(displayed.matrix.w_axis.truncate().distance(world) < 0.001);
            assert!(!w.item_models(Vec3::ZERO, Vec3::ZERO).any(|m| m.id == id));
        } else if t == 96 {
            assert_eq!(item.owner, Some(archer.actor.id));
            assert!(item.body.velocity.z < -19.);
        } else if t > 10 {
            assert_ne!(item.body.flags & 0x1000, 0);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_held_round_pause() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut w = firing_range(&assets);
    for (selector, action, code) in [(36, 0x61, 0x276b), (37, 0x34, 0x2770)] {
        (w.player, w.mission, w.roster) =
            attacking_guard(&assets, &w.stage, &mut w.data, selector, action, 500.);
        if action == 0x61 {
            w.roster.get_mut(1).unwrap().unit.item.code = code;
        }
        let pos = w.roster.get(1).unwrap().unit.actor.position;
        let far = pos - glam::Vec3::Y * 3000.;
        let mut shot = None;
        for tick in 0..160 {
            w.roster
                .tick_enemy(
                    1,
                    &w.data,
                    &w.stage,
                    &mut w.player,
                    &mut w.mission,
                    &mut || 0,
                )
                .unwrap();
            w.mission
                .tick_items_with_roster(
                    &w.stage,
                    &w.data,
                    &mut w.player,
                    Some(&mut w.roster),
                    &mut || 0,
                )
                .unwrap();
            let id = *shot.get_or_insert_with(|| w.roster.get(1).unwrap().unit.item.held.unwrap());
            if tick == 2 {
                assert!(!w.item_models(pos, pos).any(|m| m.id == id));
                w.mission.game.paused = true;
                assert_eq!(
                    w.item_models(pos, pos).any(|m| m.id == id && m.mounted),
                    code == 0x276b
                );
                assert!(!w.item_models(far, pos).any(|m| m.id == id));
                w.mission.game.paused = false;
                assert!(!w.item_models(pos, pos).any(|m| m.id == id));
            }
            if w.mission.items.item(id).unwrap().body.flags & 0x100 != 0 {
                // The in-flight FukiyaPause bypasses NinguDispCheck.
                w.mission.game.paused = true;
                assert!(w.item_models(far, pos).any(|m| m.id == id && !m.mounted));
                break;
            }
            assert!(tick < 159, "round never fired");
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_held_ammunition_retirement() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    for (selector, action, created, code, visible) in [
        (37, 0x34, 0, 0x2770, false),
        (36, 0x61, 0, 0x276b, true),
        (7, 0x38, 0, 0x276d, false),
        (4, 0x35, 62, 0x2771, false),
    ] {
        for retire in [false, true] {
            let (mut p, mut m, mut roster) =
                attacking_guard(&assets, &stage, &mut data, selector, action, 500.);
            if action == 0x61 {
                roster.get_mut(1).unwrap().unit.item.code = code;
            }
            p.tick(
                &data,
                &stage,
                &Default::default(),
                Default::default(),
                &mut m,
                &mut || 0,
            )
            .unwrap();
            for _ in 0..=created {
                roster
                    .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                    .unwrap();
                m.tick_items_with_roster(&stage, &data, &mut p, Some(&mut roster), &mut || 0)
                    .unwrap();
            }
            let id = roster.get(1).unwrap().unit.item.held.unwrap();
            assert_eq!(m.items.item(id).unwrap().code, code);
            // BS02 has already released its first shot and reloaded the second.
            let airborne = m
                .items
                .items
                .iter()
                .find(|i| i.id != id && i.code == code)
                .map(|i| (i.id, i.body.position.z, i.body.velocity.z));
            assert_eq!(airborne.is_some(), selector == 4);
            if retire {
                assert!(roster.kill_enemy(1));
            } else {
                roster.get_mut(1).unwrap().state.sleep = true;
            }
            for field in 1..=4 {
                if roster.get(1).is_some() {
                    roster
                        .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                        .unwrap();
                }
                m.tick_items_with_roster(&stage, &data, &mut p, Some(&mut roster), &mut || 0)
                    .unwrap();
                if let Some((shot, start, speed)) = airborne {
                    let bullet = m.items.item(shot).unwrap();
                    assert_eq!(bullet.owner, Some(0x101));
                    assert!(speed < -20.);
                    assert!((bullet.body.position.z - start - speed * field as f32).abs() < 0.003);
                }
                assert_eq!(roster.get(1).is_none(), retire && field >= 3);
                let held = m.items.item(id);
                if retire && field == 4 {
                    assert!(held.is_none());
                    continue;
                }
                // NinguShake sets up the hand, requests deletion on the next field,
                // then NinguKill removes collision before returning the pool slot.
                let held = held.unwrap();
                assert_eq!(
                    held.visible,
                    visible && field == 1,
                    "code={code:#x} field={field} retire={retire}"
                );
                let flags = held.body.flags;
                assert_ne!(flags & 0x1000, 0);
                assert_eq!(flags & 0x8000 == 0, visible);
                assert_eq!(flags & 8 != 0, retire && field >= 2);
                assert_eq!(flags & 0x200000 != 0, retire && field == 3);
            }
        }
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_enemy_shot_after_cleanup() -> tenchu_assets::Result<()> {
    use tenchu_kurenai::input::{Pad, Port, TRIANGLE};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let stage = assets.stage(0)?;
    let mut data = Resources::load(&assets, Hero::Ayame)?;
    for (id, action, fired) in [
        (37, 0x34, 58),
        (16, 0x34, 86),
        (4, 0x35, 62),
        (27, 0x38, 27),
        (7, 0x38, 24),
    ] {
        for reuse in [false, true] {
            let (mut p, mut m, mut roster) =
                attacking_guard(&assets, &stage, &mut data, id, action, 500.);
            m.items.delete_timer = 6;
            let mut input = Port::default();
            let mut shot = None;
            for t in 0..=fired {
                if t == 0 || reuse && t >= 6 {
                    if t == 6 {
                        p.item.code = 0x2710;
                        p.actor.change_action(0x61);
                    }
                    input.update(Pad {
                        buttons: if t >= 6 { TRIANGLE } else { 0 },
                        ..Default::default()
                    });
                    p.tick(&data, &stage, &input, Default::default(), &mut m, &mut || 0)?;
                }
                roster.tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)?;
                if t == 0 {
                    shot = roster.get(1).unwrap().unit.item.held;
                }
                m.tick_items_with_roster(&stage, &data, &mut p, Some(&mut roster), &mut || 0)?;
                if t == 5 {
                    assert!(m.items.item(shot.unwrap()).is_none());
                }
            }
            if reuse {
                assert_eq!(p.item.held, shot);
                let hook = m.items.item(shot.unwrap()).unwrap();
                assert_eq!((hook.owner, hook.code), (Some(0), 0x2710));
                assert_eq!(hook.body.flags & 0x1008, 0x1000);
            }
            let guard = &roster.get(1).unwrap().unit;
            if id == 4 {
                let reload = m.items.item(guard.item.held.unwrap()).unwrap();
                assert_eq!((reload.owner, reload.code), (Some(guard.actor.id), 0x2771));
            } else {
                assert!(
                    m.items
                        .items
                        .iter()
                        .all(|i| i.owner != Some(guard.actor.id))
                );
            }
        }
    }
    Ok(())
}
