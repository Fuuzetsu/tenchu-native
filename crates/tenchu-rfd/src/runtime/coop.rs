//! Disc-backed fixtures for the optional story room. Drive the same callbacks
//! as the PLAY tasks with the party deliberately split across different rooms.
use super::*;
use crate::{
    Game, Pad,
    actors::position,
    arena,
    campaign::{Hero, Mission},
    doors, fixtures, items,
    tests::{Source, disc},
};
use tenchu_assets::darkness::events::Bounds;

fn story(hero: Hero, stage: u8, count: usize) -> Result<Box<Game<Source>>> {
    let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
    let mut config = arena::Arena {
        mission: Some(Mission {
            hero,
            stage,
            ..Default::default()
        }),
        ..Default::default()
    };
    config.fighters[0] = hero as u8;
    config.fighters.truncate(count);
    game.start_arena(config)?;
    Ok(Box::new(game))
}

fn session(game: &mut Game<Source>) -> Session<'_, Source> {
    Session {
        ram: game.runtime.memory(),
        host: &mut game.host,
        top: data::HEAP,
    }
}

fn center(b: Bounds) -> [f32; 3] {
    std::array::from_fn(|i| (b.low[i] + b.high[i]) * 0.5)
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn estate_key_uses_the_carriers_room_and_position() -> Result<()> {
    for (hero, zone, area, count) in [(Hero::Rikimaru, 2, 93, 2), (Hero::Tesshu, 1, 78, 9)] {
        let mut game = story(hero, 3, count)?;
        let mut s = session(&mut game);
        let actor = s.host.story_partners(&s.ram)?.last().unwrap();
        let target = s.host.files.regions.keys[zone];
        let doors = s.ram.read::<u32>(data::KEY_DOORS)?;
        let mut lock = None;
        for i in 0..s.ram.read::<u8>(doors + 34)? {
            let door = doors + doors::BASE + u32::from(i) * doors::STRIDE;
            let def =
                s.host.files.regions.doors.for_stage(3)[usize::from(s.ram.read::<u8>(door + 1)?)];
            if def.area == area {
                lock = Some(door + 6);
                break;
            }
        }
        let lock = lock.expect("missing key door");
        let mut counts = [0; 60];
        counts[49] = 1;
        items::edit_bag(&mut s.ram, actor, &counts)?;
        assert_eq!(s.ram.read::<u8>(lock)?, 1);
        s.use_item(actor, 0, 0)?;
        assert_eq!(s.ram.read::<u8>(lock)?, 1);
        // The key volume crosses a room boundary. Use the side with the lock.
        let p = if zone == 2 {
            [6738., -470., -7400.]
        } else {
            center(target)
        };
        assert!(target.contains(p));
        position::place(&mut s.ram, actor, p)?;
        assert_eq!(s.host.story_area(&s.ram, actor)?, area as i8);
        assert_ne!(s.ram.read::<i8>(data::CURRENT_AREA)?, area as i8);
        s.use_item(actor, 0, 0)?;
        assert_eq!(s.ram.read::<u8>(lock)?, 0);
        assert_ne!(s.ram.read::<u8>(actor + items::BAG + 5)? & 0x40, 0);
        for n in 0..4 {
            s.put(actor + 292, n as f32 * std::f32::consts::FRAC_PI_2)?;
            s.door_call(op::UpdateDoors, doors, 0)?;
            if s.ram.read::<u8>(lock - 4)? == 1 {
                break;
            }
        }
        assert_eq!(
            s.ram.read::<u8>(lock - 4)?,
            1,
            "key door should open for the partner"
        );
        let wait = s.ram.read::<i32>(lock + 10)?;
        s.host.graphics.distant_doors.clear();
        s.door_call(op::UpdateDoors, doors, 0)?;
        assert_eq!(s.ram.read::<i32>(lock + 10)?, wait);
        let door = s.ram.read::<u8>(lock - 5)?;
        assert!(
            !s.host.graphics.distant_doors.iter().any(|p| p.door == door),
            "the door beside the key carrier was culled as distant"
        );
        position::place(&mut s.ram, actor, [1163., -451., -11419.])?;
        s.door_call(op::UpdateDoors, doors, 0)?;
        assert_eq!(s.ram.read::<i32>(lock + 10)?, wait - 1);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn estate_partner_crawl() -> Result<()> {
    let mut game = story(Hero::Rikimaru, 3, 9)?;
    let mut s = session(&mut game);
    let actor = s.host.story_partners(&s.ram)?.last().unwrap();
    let p1 = s.ram.read::<u32>(data::PLAYER_ACTORS)?;
    let b = s.host.files.regions.alignment[3][0];
    position::place(&mut s.ram, actor, center(b))?;
    assert_eq!(s.in_stage_box(actor)?, 4);
    assert_ne!(s.in_stage_box(p1)?, 4);
    s.put(actor + 292, std::f32::consts::PI)?;
    for _ in 0..6 {
        s.check_stage_alignment(actor)?;
    }
    assert_eq!(s.check_stage_alignment(actor)?, 2);
    position::place(&mut s.ram, actor, s.host.files.regions.keys[2].low)?;
    assert_eq!(s.in_stage_box(actor)?, 0);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn bonus_missions_keep_only_the_campaign_clock() -> Result<()> {
    for stage in [29, 30] {
        let mut game = story(Hero::Rikimaru, stage, 9)?;
        let frames = 60 * 60 * 60u32;
        game.runtime
            .memory()
            .write(data::FRAME_TIMERS + 8, bytes_of(&frames))?;
        for _ in 0..8 {
            game.tick_arena(&[Pad::default(); 9])?;
        }
        assert!(game.state().mission_time > frames);
        assert_eq!(game.state().flags & 0x4000000, 0);
        assert_eq!(game.state().mode, 3);
        assert_eq!(game.arena_outcome(), Some(arena::Outcome::Playing));
    }
    Ok(())
}
fn cemetery_gate(s: &Session<'_, Source>) -> u32 {
    s.host
        .tasks
        .ids()
        .find(|&t| {
            s.ram.read::<u32>(t) == Ok(call::SEALS_GATE) && s.ram.read::<u32>(t + 176) == Ok(2)
        })
        .unwrap()
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn cemetery_gate_brings_the_party_across_once() -> Result<()> {
    let mut game = story(Hero::Rikimaru, 5, 9)?;
    let mut s = session(&mut game);
    let actor = s.host.story_partners(&s.ram)?.last().unwrap();
    let leader = s.ram.read::<u32>(data::PLAYER_ACTORS)?;
    let gate = cemetery_gate(&s);
    let target = [5050., -1206., -12250.];
    position::pair(&mut s.ram, actor, [target[0], target[1], target[2], 0.])?;
    assert_eq!(s.host.story_area(&s.ram, actor)?, 30);
    assert_ne!(s.ram.read::<i8>(data::CURRENT_AREA)?, 30);
    assert_eq!(s.ram.read::<u16>(gate + 160)?, 0);
    s.call(3, gate, 0)?;
    assert_eq!(s.ram.read::<u16>(gate + 160)?, 1);
    for a in std::iter::once(leader).chain(s.host.story_partners(&s.ram)?) {
        let p = s.ram.read::<[f32; 3]>(a + 32)?;

        assert!(p[0] < 5336. && (p[0] - target[0]).abs() < 330. && (p[2] - target[2]).abs() < 330.);
    }
    let offset = [5000., -1206., -12250.];
    position::place(&mut s.ram, leader, offset)?;
    s.call(3, gate, 0)?;
    assert_eq!(s.ram.read::<[f32; 3]>(leader + 600)?, offset);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn cemetery_leader_crossing_excludes_defeated_players() -> Result<()> {
    let mut game = story(Hero::Rikimaru, 5, 3)?;
    let mut s = session(&mut game);
    let leader = s.ram.read::<u32>(data::PLAYER_ACTORS)?;
    let dead = s.host.story_partners(&s.ram)?.last().unwrap();
    let actor = s.host.story_partners(&s.ram)?.next().unwrap();
    let gate = cemetery_gate(&s);
    let start = s.ram.read::<[f32; 3]>(dead + 32)?;
    s.put(dead + 72, 0f32)?;
    position::pair(&mut s.ram, leader, [5050., -1206., -12250., 0.])?;
    s.put(data::CURRENT_AREA, 30i8)?;
    s.call(3, gate, 0)?;
    assert!(s.ram.read::<f32>(actor + 32)? < 5336.);
    assert!((s.ram.read::<f32>(actor + 40)? + 12250.).abs() < 330.);
    assert_eq!(s.ram.read::<[f32; 3]>(dead + 32)?, start);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn cemetery_partner_starts_the_event_only_while_alive() -> Result<()> {
    let mut game = story(Hero::Rikimaru, 5, 2)?;
    let mut s = session(&mut game);
    let actor = s.host.story_partners(&s.ram)?.next().unwrap();
    assert_eq!(s.evaluate()?, 0);
    position::pair(&mut s.ram, actor, [5700., -1206., -2500., 0.])?;
    assert_eq!(s.host.story_area(&s.ram, actor)?, 41);
    assert_eq!(s.evaluate()?, 2);
    s.put(actor + 72, 0f32)?;
    assert_eq!(s.evaluate()?, 0);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn estate_shared_passage() -> Result<()> {
    let mut game = story(Hero::Rikimaru, 3, 2)?;
    {
        let mut s = session(&mut game);
        let actor = s.host.story_partners(&s.ram)?.last().unwrap();
        position::pair(&mut s.ram, actor, [9500., -900., -4100., 0.])?;
        assert_eq!(s.host.story_area(&s.ram, actor)?, 42);
        s.put(actor + 800, s.ram.read::<u32>(actor + 800)? | 0x20000000)?;
        let leader = s.ram.read::<u32>(data::PLAYER_ACTORS)?;
        s.room(3, leader + 32)?;
        assert_eq!(s.ram.read::<u16>(data::STAGE_EVENT_FLAGS)? & 0x40, 0x40);
    }
    for _ in 0..240 {
        game.tick_arena(&[Pad::default(); 2])?;
    }
    assert_eq!(game.state().mission_flags & 0x8000, 0);
    let players = game.arena_players().unwrap();
    assert!(
        players
            .iter()
            .all(|p| p.health >= 1. && p.position[0] > 10500.)
    );
    let separation = glam::Vec3::from(players[0].position).distance(players[1].position.into());
    assert!(separation < 500.);
    Ok(())
}

fn caverns_key(game: &Game<Source>) -> [f32; 4] {
    let layout = items::placements::list(4, Hero::Tesshu as u32, 0);
    game.host.files.missions.items[layout as usize]
        .pickups
        .iter()
        .find(|entry| entry.code == 10049)
        .unwrap()
        .position
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn partner_reaches_caverns_exit_with_key() -> Result<()> {
    let mut game = story(Hero::Tesshu, 4, 2)?;
    let [x, y, z, _] = caverns_key(&game);
    let actor = game.runtime.memory().read::<u32>(data::PLAYER_ACTORS + 4)?;
    position::pair(&mut game.runtime.memory(), actor, [x, y, z, 0.])?;
    for _ in 0..50 {
        game.tick_arena(&[Pad::default(); 2])?;
    }
    assert_eq!(game.arena_players().unwrap()[1].items[49], 1);
    let zone = &game.host.files.objectives.zones[2];
    let bounds: [f32; 6] = bytemuck::pod_read_unaligned(&zone[..24]);
    let exit = [0, 2, 4].map(|i| (bounds[i] + bounds[i + 1]) * 0.5);
    position::pair(
        &mut game.runtime.memory(),
        actor,
        [exit[0], exit[1], exit[2], 0.],
    )?;
    for _ in 0..50 {
        game.tick_arena(&[Pad::default(); 2])?;
    }
    assert_eq!(game.arena_outcome(), Some(arena::Outcome::Complete));
    Ok(())
}

fn task(s: &Session<'_, Source>, callbacks: &[u32]) -> u32 {
    s.host
        .tasks
        .ids()
        .find(|&t| s.ram.read::<u32>(t).is_ok_and(|id| callbacks.contains(&id)))
        .expect("missing stage task")
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn bamboo_spring_times_each_living_player_independently() -> Result<()> {
    let mut game = story(Hero::Ayame, 1, 9)?;
    let mut s = session(&mut game);
    let spring = task(&s, &[call::UPDATE_HOT_SPRING]);
    let p1 = s.ram.read::<u32>(data::PLAYER_ACTORS)?;
    let p2 = s.host.story_partners(&s.ram)?.next().unwrap();
    let p9 = s.host.story_partners(&s.ram)?.last().unwrap();
    let enter = |s: &mut Session<'_, Source>, a| -> Result<()> {
        position::pair(&mut s.ram, a, [7500., -800., -23000., 0.])?;
        s.put(a + 800, 2u32)?;
        s.put(a + 72, 40f32)
    };
    enter(&mut s, p2)?;
    enter(&mut s, p9)?;
    s.put(p2 + 72, 0f32)?;
    let hp = s.ram.read::<f32>(p1 + 72)?;
    s.hazard(1, spring)?;
    assert!(s.ram.read::<f32>(p9 + 72)? > 40.);
    assert_eq!(s.ram.read::<f32>(p2 + 72)?, 0.);
    assert_eq!(s.ram.read::<f32>(p1 + 72)?, hp);
    for _ in 1..3599 {
        s.hazard(1, spring)?;
    }
    let before = s.ram.read::<f32>(p9 + 72)?;
    enter(&mut s, p1)?;
    s.hazard(1, spring)?;
    assert!(s.ram.read::<f32>(p9 + 72)? < before);
    assert!(s.ram.read::<f32>(p1 + 72)? > 40.);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn castle_partner_can_start_and_reset_the_lift() -> Result<()> {
    let mut game = story(Hero::Rikimaru, 7, 2)?;
    let mut s = session(&mut game);
    let lift = task(&s, &[call::UPDATE_STAGE7_LIFT]);
    let p2 = s.host.story_partners(&s.ram)?.next().unwrap();
    let b = s.host.terrain.room_map(1).unwrap().regions(|i| i == 32)[0];
    let [x, _, z] = center(b);
    s.put(p2 + 1348, 5i32)?;
    position::pair(&mut s.ram, p2, [x, -1600., z, 0.])?;
    assert_eq!(s.host.story_area(&s.ram, p2)?, 32);
    assert_ne!(s.ram.read::<i8>(data::CURRENT_AREA)?, 32);
    s.callback(call::UPDATE_STAGE7_LIFT, lift)?;
    assert_eq!(s.ram.read::<u16>(lift + 160)?, 1);
    for _ in 0..180 {
        s.callback(call::UPDATE_STAGE7_LIFT, lift)?;
        if s.ram.read::<u16>(lift + 160)? == 2 {
            break;
        }
    }
    assert_eq!(s.ram.read::<u16>(lift + 160)?, 2);
    s.put(lift + 168, 1u8)?;
    s.callback(call::UPDATE_STAGE7_LIFT, lift)?;
    assert_eq!(s.ram.read::<u16>(lift + 160)?, 3);
    let b = s.host.terrain.room_map(1).unwrap().regions(|i| i == 73)[0];
    let [x, _, z] = center(b);
    position::pair(&mut s.ram, p2, [x, -1600., z, 0.])?;
    assert_eq!(s.host.story_area(&s.ram, p2)?, 73);
    s.callback(call::UPDATE_STAGE7_LIFT, lift)?;
    assert_eq!(s.ram.read::<u16>(lift + 160)?, 4);
    for _ in 0..180 {
        s.callback(call::UPDATE_STAGE7_LIFT, lift)?;
        if s.ram.read::<u16>(lift + 160)? == 0 {
            break;
        }
    }
    assert_eq!(s.ram.read::<u16>(lift + 160)?, 0);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn estate_walls_follow_a_partner_when_the_lead_is_outside() -> Result<()> {
    let mut game = story(Hero::Rikimaru, 3, 9)?;
    let mut s = session(&mut game);
    let wall = task(&s, &[call::UPDATE_WALL_HAZARD]);
    let p9 = s.host.story_partners(&s.ram)?.last().unwrap();
    let along_z = s.ram.read::<u8>(wall + 168)? != 0;
    let [x0, x1, y0, y1, z0, z1, _, _, _, _, _, _] =
        s.host.files.regions.scenery.wall_strips[if along_z { 0 } else { 2 }];
    s.callback(call::UPDATE_WALL_HAZARD, wall)?;
    assert_eq!(s.ram.read::<u8>(wall + 137)?, 0);
    position::pair(
        &mut s.ram,
        p9,
        [(x0 + x1) / 2., (y0 + y1) / 2., (z0 + z1) / 2., 0.],
    )?;
    s.callback(call::UPDATE_WALL_HAZARD, wall)?;
    assert_eq!(s.ram.read::<u8>(wall + 137)?, 2);
    s.put(p9 + 72, 0f32)?;
    s.callback(call::UPDATE_WALL_HAZARD, wall)?;
    assert_eq!(s.ram.read::<u8>(wall + 137)?, 0);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn castle_traps_react_to_separated_players() -> Result<()> {
    let mut game = story(Hero::Rikimaru, 7, 2)?;
    let mut s = session(&mut game);
    let p1 = s.ram.read::<u32>(data::PLAYER_ACTORS)?;
    let p2 = s.host.story_partners(&s.ram)?.next().unwrap();
    let magma = task(&s, &[call::UPDATE_MAGMA_TRAP]);
    let bounds = s.ram.read::<u32>(magma + 164)?;
    let low = s.ram.read::<[f32; 3]>(bounds)?;
    let high = s.ram.read::<[f32; 3]>(bounds + 16)?;
    let [x, y, z] = std::array::from_fn(|i| (low[i] + high[i]) / 2.);
    position::pair(&mut s.ram, p1, [low[0] - 100., y, z, 0.])?;
    position::pair(&mut s.ram, p2, [x, y, z, 0.])?;
    s.put(magma + 172, 0u16)?;
    s.callback(call::UPDATE_MAGMA_TRAP, magma)?;
    assert_eq!(s.ram.read::<u16>(magma + 172)?, 1);
    let b = s.host.terrain.room_map(0).unwrap().regions(|i| i == 70)[0];
    let [x, _, z] = center(b);
    position::pair(&mut s.ram, p2, [x, -650., z, 0.])?;
    s.put(p2 + 1348, 4i32)?;
    s.put(data::STAGE7_AREA_FLAGS, 0u32)?;
    s.room(7, p1 + 32)?;
    assert_eq!(s.host.story_area(&s.ram, p2)?, 70);
    assert_ne!(s.ram.read::<u32>(data::STAGE_EFFECT_FLAGS)? & 0x400, 0);
    s.room(7, p1 + 32)?;
    assert_eq!(s.ram.read::<u32>(data::STAGE_EFFECT_FLAGS)? & 0x400, 0);
    Ok(())
}

fn castle_wall(s: &mut Session<'_, Source>, actor: u32, trap: bool) -> Result<(u32, i8)> {
    for wall in s.host.tasks.ids().collect::<Vec<_>>() {
        if s.ram.read::<u32>(wall)? != call::REVOLVING_RUN {
            continue;
        }
        let i = s.ram.read::<u16>(wall + crate::revolving::SLOT)?;
        let room = 60 + i as i8;
        if crate::revolving::trap_area(room.into()) != trap {
            continue;
        }
        let zone = s.host.files.regions.revolving[usize::from(i)].zone;
        let [x, y, z] = center(zone);
        position::pair(&mut s.ram, actor, [x, y, z, 0.])?;
        for level in 4..8 {
            s.put(actor + 1348, level)?;
            if s.host.story_area(&s.ram, actor)? == room {
                return Ok((wall, room));
            }
        }
    }
    panic!("missing castle wall")
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn castle_revolving_wall_carries_only_the_partner_who_entered() -> Result<()> {
    let mut game = story(Hero::Rikimaru, 7, 9)?;
    let mut s = session(&mut game);
    let lead = s.ram.read::<u32>(data::PLAYER_ACTORS)?;
    let partner = s.host.story_partners(&s.ram)?.last().unwrap();
    let (wall, _) = castle_wall(&mut s, partner, false)?;
    let second = s.host.story_partners(&s.ram)?.next().unwrap();
    castle_wall(&mut s, second, false)?;
    let original = s.ram.read::<[f32; 3]>(lead + 32)?;
    let yaw = s.ram.read::<f32>(lead + 292)?;
    s.put(data::STAGE_EFFECT_FLAGS, 0u32)?;
    assert_eq!(s.check_stage_zone(partner)?, 1);
    assert_eq!(s.check_stage_zone(second)?, 0);
    let flags = s.ram.read::<u32>(data::STAGE_EFFECT_FLAGS)?;
    s.put(data::STAGE_EFFECT_FLAGS, flags | 0x80000000)?;
    for _ in 0..35 {
        s.revolving_run(wall)?;
    }
    assert_eq!(s.ram.read::<[f32; 3]>(lead + 32)?, original);
    assert_eq!(s.ram.read::<f32>(lead + 292)?, yaw);
    assert_ne!(s.ram.read::<f32>(partner + 292)?, 0.);
    for _ in 35..92 {
        s.revolving_run(wall)?;
    }
    assert!((s.ram.read::<f32>(partner + 292)?.abs() - std::f32::consts::PI).abs() < 0.001);
    s.put(wall + 36, 1u8)?;
    s.revolving_run(wall)?;
    assert_eq!(s.ram.read::<u32>(data::STAGE_EFFECT_FLAGS)? & 0x800003ff, 0);
    assert_eq!(s.check_stage_zone(second)?, 1);
    s.revolving_run(wall)?;
    s.put(second + 72, 0f32)?;
    s.revolving_run(wall)?;
    assert_eq!(s.ram.read::<u32>(data::STAGE_EFFECT_FLAGS)? & 0x800003ff, 0);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn castle_ceiling_only_hits_players_inside_the_trap() -> Result<()> {
    let mut game = story(Hero::Rikimaru, 7, 2)?;
    let mut s = session(&mut game);
    let lead = s.ram.read::<u32>(data::PLAYER_ACTORS)?;
    let partner = s.host.story_partners(&s.ram)?.next().unwrap();
    let (_, room) = castle_wall(&mut s, partner, true)?;
    let outside = s.host.story_area(&s.ram, lead)?;
    assert!(!crate::revolving::trap_area(outside.into()));
    let effects = data::STAGE_EFFECT_FLAGS;
    let zones = data::STAGE7_ZONE_STATE;
    s.put(effects, 0x40000000u32)?;
    let hit = s
        .host
        .trap_response(&mut s.ram, [lead, outside as u32, zones, effects])?;
    assert_eq!(hit, 0);
    let hit = s
        .host
        .trap_response(&mut s.ram, [partner, outside as u32, zones, effects])?;
    assert_eq!(hit, crate::trapdoors::FORCE_ACTION);
    let hit = s
        .host
        .trap_response(&mut s.ram, [lead, room as u32, zones, effects])?;
    assert_eq!(hit, 0);
    s.put(partner + 72, 0f32)?;
    s.host
        .trap_response(&mut s.ram, [lead, room as u32, zones, effects])?;
    assert_eq!(s.ram.read::<u32>(effects)? & 0x40000000, 0);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn cemetery_hands_reach_for_and_release_the_correct_player() -> Result<()> {
    let mut game = story(Hero::Rikimaru, 5, 9)?;
    let mut s = session(&mut game);
    let trap = task(&s, &[call::UPDATE_HAND_TRAP, call::WAIT_FOR_HAND_TRAP]);
    let lead = s.ram.read::<u32>(data::PLAYER_ACTORS)?;
    let partner = s.host.story_partners(&s.ram)?.last().unwrap();
    let [x, y, z, _] = s.host.files.regions.scenery.hand_zones[0];
    position::pair(&mut s.ram, partner, [x, y, z, 0.])?;
    s.put(partner + 800, 0u32)?;
    for _ in 0..5 {
        s.callback(s.ram.read(trap)?, trap)?;
    }
    let hand = trap + 32;
    assert_eq!(s.ram.read::<u32>(hand)?, 2);
    let [hx, _, hz] = s.ram.read::<[f32; 3]>(hand + 32)?;
    assert!(((hx - x).hypot(hz - z) - 60.).abs() < 0.01);
    for _ in 0..90 {
        s.callback(s.ram.read(trap)?, trap)?;
        if s.ram.read::<u16>(hand + 570)? & 8 != 0 {
            break;
        }
    }
    assert_ne!(s.ram.read::<u16>(hand + 570)? & 8, 0);
    // P9 woke the hands, but P2 walks into the reach first.
    let victim = s.host.story_partners(&s.ram)?.next().unwrap();
    position::pair(&mut s.ram, victim, [hx, y, hz, 0.])?;
    for actor in [victim, partner] {
        s.put(actor + 138, 1u8)?;
        s.put(actor + 144, hand)?;
        s.put(actor + 948, -1i32)?;
        s.check_actor_damage(actor)?;
    }
    position::pair(&mut s.ram, victim, [x + 5000., y, z, 0.])?;
    assert_eq!(s.ram.read::<u32>(victim + 808)?, 89);
    assert_ne!(s.ram.read::<u32>(partner + 808)?, 89);
    assert_ne!(s.ram.read::<u32>(lead + 808)?, 89);
    for _ in 0..4 {
        s.callback(s.ram.read(trap)?, trap)?;
    }
    assert_eq!(s.ram.read::<u32>(hand)?, 2);
    s.put(victim + 808, 0u32)?;
    s.callback(s.ram.read(trap)?, trap)?;
    assert_eq!(s.ram.read::<u32>(hand)?, 5);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn estate_hive_wakes_and_targets_a_separated_partner() -> Result<()> {
    let mut game = story(Hero::Rikimaru, 3, 9)?;
    let mut s = session(&mut game);
    let hive = task(&s, &[call::UPDATE_HIVE, call::WAIT_FOR_HIVE]);
    let partner = s.host.story_partners(&s.ram)?.last().unwrap();
    let [x, y, z, _] = s.host.files.regions.scenery.hives[1];
    position::pair(&mut s.ram, partner, [x, y, z, 0.])?;
    for _ in 0..2 {
        s.callback(s.ram.read(hive)?, hive)?;
    }
    assert_eq!(s.ram.read::<u32>(hive)?, call::UPDATE_HIVE);
    s.put(hive + 138, 1u8)?;
    s.put(hive + 144, partner)?;
    s.callback(call::UPDATE_HIVE, hive)?;
    let target = hive + crate::scenery::hive::TARGET;
    assert_eq!(s.ram.read::<u32>(target)?, partner);
    s.put(hive + 138, 0u8)?;
    s.put(hive + 144, 0u32)?;
    let survivor = s.host.story_partners(&s.ram)?.next().unwrap();
    position::pair(&mut s.ram, survivor, [x, y, z, 0.])?;
    s.put(partner + 72, 0f32)?;
    s.callback(call::UPDATE_HIVE, hive)?;
    assert_eq!(s.ram.read::<u32>(target)?, survivor);
    s.put(survivor + 72, 0f32)?;
    s.callback(call::UPDATE_HIVE, hive)?;
    assert_eq!(s.ram.read::<u32>(hive)?, call::WAIT_FOR_HIVE);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn partner_sees_caverns_key() -> Result<()> {
    use items::world::*;
    let mut game = story(Hero::Tesshu, 4, 9)?;
    let mut s = session(&mut game);
    let manager = s.ram.read::<u32>(data::ITEM_MANAGER)?;
    let mut key = s.ram.read::<u32>(manager + 32)?;
    while key != 0 && s.ram.read::<i16>(key + 132)? != 10049 {
        key = s.ram.read(key + 16)?;
    }
    assert_ne!(key, 0);
    let [x, y, z] = s.ram.read::<[f32; 3]>(key + HEAD)?;
    let actor = s.host.story_partners(&s.ram)?.last().unwrap();
    let camera = crate::application::player_camera(&s.ram, actor)?.unwrap();
    assert_eq!(s.item_view(op::DrawWorldKey, key)? & 1, 0);
    position::pair(&mut s.ram, actor, [x - 500., y, z, 0.])?;
    s.put(camera, [x - 650., y - 100., z])?;
    assert_eq!(s.position_is_active(key + HEAD)?, 1);
    assert_eq!(s.world_item_visible(key)?, 1);
    assert_eq!(s.ram.read::<u32>(key + FLAGS)? & CULLED, 0);
    s.put(camera, [x - 2500., y, z])?;
    assert_eq!(s.world_item_visible(key)?, 0);
    s.put(camera, [x - 650., y - 1501., z])?;
    assert_eq!(s.item_view(op::DrawWorldKey, key)? & 1, 0);
    s.put(camera, [x - 650., y - 1500., z])?;
    assert_eq!(s.item_view(op::DrawWorldKey, key)? & 1, 1);
    s.put(actor + 72, 0f32)?;
    assert_eq!(s.item_view(op::DrawWorldKey, key)? & 1, 0);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn partner_triggers_pinwheel() -> Result<()> {
    use items::world::*;
    let mut game = story(Hero::Tesshu, 4, 2)?;
    let point = caverns_key(&game);
    let mut s = session(&mut game);
    let actor = s.host.story_partners(&s.ram)?.next().unwrap();
    s.with_frame(768, |s, item| {
        s.zero_memory(item, 768)?;
        s.put(item + POSITION, point)?;
        s.put(item + OWNER, actor)?;
        s.put(actor + 832, 128u32)?;
        s.put(actor + 800, 0u32)?;
        let lead = s.ram.read::<u32>(data::PLAYER_ACTORS)?;
        position::place(&mut s.ram, lead, [point[0] - 5000., point[1], point[2]])?;
        position::place(&mut s.ram, actor, [point[0] - 4800., point[1], point[2]])?;
        assert_eq!(s.position_is_active(item + POSITION)?, 0);
        s.check_pinwheel_trigger(item)?;
        assert_eq!(s.ram.read::<u32>(actor + 832)?, 128);
        position::pair(&mut s.ram, actor, point)?;
        assert_eq!(s.position_is_active(item + POSITION)?, 1);
        s.check_pinwheel_trigger(item)?;
        assert_eq!(s.ram.read::<u32>(item + ACTION)?, call::EXPLODE_PINWHEEL);
        assert_eq!(s.ram.read::<u32>(actor + 832)?, 0);
        Ok(())
    })
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn partner_startles_estate_cat() -> Result<()> {
    use tenchu_assets::darkness::animals::Command;
    let mut game = story(Hero::Rikimaru, 3, 9)?;
    let mut s = session(&mut game);
    let cats: Vec<_> = s
        .host
        .tasks
        .ids()
        .filter(|&t| s.ram.read::<u32>(t).is_ok_and(|a| a == call::UPDATE))
        .collect();
    let Command::Place(point) = s.host.files.animals.stage(3, false)[0].route[0] else {
        panic!("expected an initial cat position")
    };
    let [x, y, z] = point.map(|v| v as f32);
    assert_eq!(cats.len(), 2);
    let lead = s.ram.read::<u32>(data::PLAYER_ACTORS)?;
    let partner = s.host.story_partners(&s.ram)?.last().unwrap();
    position::place(&mut s.ram, lead, [x - 3000., y, z])?;
    position::place(&mut s.ram, partner, [x - 130., y, z])?;
    let index = data::STAGE_ACTORS + 0x2d8;
    let before = s.ram.read::<u8>(index)?;
    let tick = |s: &mut Session<'_, Source>| -> Result<u8> {
        for &cat in &cats {
            s.submit(cat, 1)?;
        }
        s.ram.read(index)
    };
    let health = s.ram.read::<f32>(partner + 72)?;
    s.put(partner + 72, 0f32)?;
    assert_eq!(tick(&mut s)?, before);
    s.put(partner + 72, health)?;
    s.put(partner + 800, 2u32)?;
    assert_eq!(tick(&mut s)?, before);
    s.put(partner + 800, 0u32)?;
    assert_eq!(tick(&mut s)?, (before + 1) % 4);
    // A closer player on the opposite side must not steal the turn target.
    position::place(&mut s.ram, lead, [x + 30., y, z])?;
    assert_eq!(tick(&mut s)?, (before + 1) % 4);
    let mut yaw = None;
    for cat in cats {
        let model = cat + 160;
        let [px, _, pz] = s.ram.read::<[f32; 3]>(model + 112)?;
        if (px, pz) == (x, z) {
            yaw = Some(s.ram.read::<f32>(model + 132)?);
        }
    }
    assert!(
        yaw.is_some_and(|yaw| yaw > 0.),
        "expected a turn toward player 9, got {yaw:?}"
    );
    Ok(())
}

mod matches;
mod solo;
