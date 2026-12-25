use super::*;

#[test]
#[ignore = "requires TENCHU_RFD_DISC; optional source-task arena validation"]
fn arena_players_load_and_consume_independent_source_controls() -> Result<()> {
    for count in [3, 9] {
        let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
        let mut config = crate::arena::Arena::default();
        config.fighters.truncate(count);
        game.start_arena(config)?;
        for _ in 0..180 {
            game.tick_arena(&vec![Pad::default(); count])?;
        }
        let before = game.arena_players().unwrap().to_vec();
        assert_eq!(before.len(), count);
        assert!(before.iter().all(|p| p.maximum == 100. && p.health > 0.));
        let mut pads = vec![Pad::default(); count];
        for (i, pad) in pads.iter_mut().enumerate() {
            pad.left = if i % 2 == 0 { [0, 30000] } else { [30000, 0] };
        }
        for _ in 0..30 {
            game.tick_arena(&pads)?;
        }
        let after = game.arena_players().unwrap();
        for (slot, (a, b)) in before.iter().zip(after).enumerate() {
            assert_eq!(b.stick_speed, 2, "player {slot}: {b:?}");
            assert_ne!(a.position, b.position, "player {slot}: {b:?}");
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC; optional arena combat fixture"]
fn extra_players_exchange_real_hits_with_original_and_extra_slots() -> Result<()> {
    use bytemuck::bytes_of;
    for (attacker, victim) in [(0, 2), (2, 0), (7, 8)] {
        let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
        game.start_arena(crate::arena::Arena::default())?;
        let mut pads = vec![Pad::default(); 9];
        for _ in 0..180 {
            game.tick_arena(&pads)?;
        }
        let origin = game.arena_players().unwrap()[0].position;
        let actors: Vec<u32> = (0..9)
            .map(|slot| {
                game.runtime
                    .memory()
                    .read::<u32>(game.host.layout.players + crate::arena::id(slot) as u32 * 4)
            })
            .collect::<Result<_>>()?;
        {
            let mut ram = game.runtime.memory();
            for (slot, &actor) in actors.iter().enumerate() {
                let position = if slot == attacker {
                    [origin[0], origin[1], origin[2], 1.]
                } else if slot == victim {
                    [origin[0], origin[1], origin[2] - 70., 1.]
                } else {
                    [
                        origin[0] + 1000. + slot as f32 * 100.,
                        origin[1],
                        origin[2] + 1000.,
                        1.,
                    ]
                };
                for offset in [272, 32, 600, 616, 304] {
                    ram.write(actor + offset, bytes_of(&position))?;
                }
                ram.write(actor + 632, &[0; 16])?;
                ram.write(actor + 292, bytes_of(&0f32))?;
            }
        }
        let mut hurt = false;
        for tick in 0..240 {
            pads[attacker].buttons = if tick % 24 == 0 { Pad::X } else { 0 };
            game.tick_arena(&pads)?;
            if game.arena_players().unwrap()[victim].health < 100. {
                hurt = true;
                break;
            }
        }
        assert!(
            hurt,
            "{attacker} could not hit {victim}: {:?}",
            game.arena_players().unwrap()
        );
        assert_eq!(game.arena_outcome(), Some(crate::arena::Outcome::Playing));
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC; arena roster and elimination fixtures"]
fn arena_roster_and_last_survivor_finish_without_native_two_player_results() -> Result<()> {
    for roster in 0..crate::arena::FIGHTERS.len().div_ceil(7) {
        let stage = 13;
        let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
        let config = crate::arena::Arena {
            fighters: crate::arena::FIGHTERS
                .iter()
                .cycle()
                .skip(roster * 7)
                .take(9)
                .map(|f| f.id)
                .collect(),
            ..Default::default()
        };
        game.start_arena(config)?;
        for tick in 0..240 {
            if tick == 180 {
                assert!(
                    game.arena_players()
                        .unwrap()
                        .iter()
                        .all(|p| p.health == p.maximum),
                    "spawn damage on stage {stage}: {:?}",
                    game.arena_players().unwrap()
                );
            }
            let pads = vec![
                Pad {
                    buttons: if tick > 180 && tick % 24 == 0 {
                        Pad::X
                    } else {
                        0
                    },
                    ..Default::default()
                };
                9
            ];
            game.tick_arena(&pads)?;
        }
        assert!(
            game.arena_players().unwrap().iter().all(|p| p.health > 0.),
            "stage {stage}: {:?}",
            game.arena_players().unwrap()
        );
        assert_eq!(game.state().mode, 3);
    }
    let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
    game.start_arena(crate::arena::Arena {
        fighters: vec![0, 1, 0],
        ..Default::default()
    })?;
    let mut pads = vec![Pad::default(); 3];
    for _ in 0..180 {
        game.tick_arena(&pads)?;
    }
    let origin = game.arena_players().unwrap()[0].position;
    let actors: Vec<u32> = (0..3)
        .map(|slot| {
            game.runtime
                .memory()
                .read::<u32>(game.host.layout.players + crate::arena::id(slot) as u32 * 4)
        })
        .collect::<Result<_>>()?;
    for victim in [0, 1] {
        {
            use bytemuck::bytes_of;
            let mut ram = game.runtime.memory();
            for (slot, &actor) in actors.iter().enumerate() {
                let z = if slot == 2 {
                    origin[2]
                } else if slot == victim {
                    origin[2] - 70.
                } else {
                    origin[2] + 1000.
                };
                let position = [origin[0], origin[1], z, 1.];
                for offset in [272, 32, 600, 616, 304] {
                    ram.write(actor + offset, bytes_of(&position))?;
                }
                ram.write(actor + 632, &[0; 16])?;
                ram.write(actor + 292, bytes_of(&0f32))?;
            }
            ram.write(actors[victim] + 72, bytes_of(&1f32))?;
        }
        for tick in 0..360 {
            pads[2].buttons = if tick % 24 == 0 { Pad::X } else { 0 };
            game.tick_arena(&pads)?;
            if game.arena_players().unwrap()[victim].health < 1. {
                break;
            }
        }
        assert!(game.arena_players().unwrap()[victim].health < 1.);
        pads[2] = Pad::default();
        for _ in 0..180 {
            game.tick_arena(&pads)?;
        }
    }
    assert_eq!(game.arena_outcome(), Some(crate::arena::Outcome::Winner(2)));
    pads[2].left = [0, 30000];
    for _ in 0..180 {
        game.tick_arena(&pads)?;
    }
    assert_eq!(game.arena_players().unwrap()[2].stick_speed, 0);
    assert_eq!(game.state().mode, 3);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC; cooperative story-room source tasks"]
fn story_room_players_load_and_move_with_native_patrols() -> Result<()> {
    use crate::campaign::{Hero, Mission};
    for (hero, stage) in [(Hero::Rikimaru, 3), (Hero::Ayame, 1), (Hero::Tesshu, 0)] {
        for count in [2, 3, 9] {
            let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
            let mut config = crate::arena::Arena {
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
            let mut pads = vec![Pad::default(); count];
            for _ in 0..120 {
                game.tick_arena(&pads)?;
            }
            let before = game.arena_players().unwrap().to_vec();
            assert_eq!(before.len(), count);
            assert!(before.iter().all(|p| p.maximum == 100. && p.health > 0.));
            assert!(game.actors().iter().any(|a| a.health > 0.));
            assert_eq!(
                game.state.flags & 0x4000000,
                0,
                "Must use the story stage, not native split mode"
            );
            for slot in 0..count {
                assert!(game.arena_camera(slot).is_some(), "Missing camera {slot}");
            }
            for (slot, pad) in pads.iter_mut().enumerate() {
                pad.left = if slot % 2 == 0 {
                    [0, 30000]
                } else {
                    [30000, 0]
                };
            }
            for _ in 0..30 {
                game.tick_arena(&pads)?;
            }
            let after = game.arena_players().unwrap().to_vec();
            for (slot, (a, b)) in before.iter().zip(&after).enumerate() {
                assert_ne!(a.position, b.position, "Unresponsive story player {slot}");
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC; full story-room stage/hero opening matrix"]
fn story_room_all_campaign_starts_have_safe_full_rosters() -> Result<()> {
    use crate::campaign::{Hero, Mission};
    for hero in Hero::ALL {
        for (index, &stage) in hero.story().iter().enumerate() {
            let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
            let mut config = crate::arena::Arena {
                mission: Some(Mission {
                    hero,
                    stage,
                    layout: (index % 3) as u8,
                    difficulty: (index % 3) as u8,
                }),
                ..Default::default()
            };
            config.fighters[0] = hero as u8;
            for (slot, fighter) in config.fighters.iter_mut().enumerate().skip(1) {
                *fighter = crate::arena::FIGHTERS
                    [(index * 8 + slot - 1) % crate::arena::FIGHTERS.len()]
                .id;
            }
            eprintln!("Story opening: {hero:?} {stage}");
            game.start_arena(config)?;
            for _ in 0..30 {
                game.tick_arena(&[Pad::default(); 9])?;
            }
            assert_eq!(game.state().mode, 3);
            for (slot, player) in game.arena_players().unwrap().iter().enumerate() {
                assert!(
                    player.health > 0.,
                    "Dead spawn: {hero:?}/{stage}/{slot}: {player:?}"
                );
                assert!(game.arena_camera(slot).is_some());
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC; source guard sight and combat with extra story players"]
fn story_room_guards_detect_and_damage_extra_players() -> Result<()> {
    use crate::campaign::{Hero, Mission};
    for slot in [0, 1, 2, 8] {
        let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
        let mut fighters = vec![0; 9];
        fighters[0] = 1;
        game.start_arena(crate::arena::Arena {
            mission: Some(Mission {
                hero: Hero::Ayame,
                stage: 1,
                ..Default::default()
            }),
            fighters,
            ..Default::default()
        })?;
        let guard = *game.actors().iter().find(|a| a.id == 23).unwrap();
        let guard_address = game
            .runtime
            .memory()
            .read::<u32>(game.host.layout.actors + guard.slot as u32 * 4)?;
        let player = game
            .runtime
            .memory()
            .read::<u32>(game.host.layout.players + crate::arena::id(slot) as u32 * 4)?;
        {
            let mut ram = game.runtime.memory();
            let point = [
                guard.position[0] - guard.heading.sin() * 100.,
                guard.position[1],
                guard.position[2] - guard.heading.cos() * 100.,
                1.,
            ];
            for offset in [272, 32, 600, 616, 304] {
                ram.write(player + offset, bytemuck::bytes_of(&point))?;
            }
            ram.write(player + 632, &[0; 16])?;
        }
        let mut targeted = false;
        let mut hurt = false;
        for _ in 0..1200 {
            game.tick_arena(&[Pad::default(); 9])?;
            let ram = game.runtime.memory();
            targeted |= ram.read::<u32>(guard_address + 1268)? == player
                && ram.read::<u32>(guard_address + 1228)? & 0x80000000 != 0;
            if game.arena_players().unwrap()[slot].health < 100. {
                hurt = true;
                break;
            }
        }
        if !hurt {
            eprintln!(
                "Guard: {:?}; player: {:?}",
                game.actors().iter().find(|a| a.id == 23),
                game.arena_players().unwrap()[slot]
            );
            let ram = game.runtime.memory();
            eprintln!(
                "Guard state {} {} {}, rank {:?}",
                ram.read::<u32>(guard_address + 1200)?,
                ram.read::<u32>(guard_address + 1228)?,
                ram.read::<u32>(guard_address + 1268)?,
                ram.bytes(
                    crate::runtime::arena_attackers(crate::arena::id(slot) as u32),
                    12
                )?
            );
        }
        assert!(
            targeted && hurt,
            "Story guard ignored slot {slot}: targeted={targeted}, hurt={hurt}"
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC; leader-owned mission outcome requests"]
fn story_room_only_leader_requests_end_the_shared_attempt() -> Result<()> {
    for request in [1u16, 2] {
        let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
        game.start_arena(crate::arena::Arena {
            mission: Some(Default::default()),
            ..Default::default()
        })?;
        let actors: Vec<u32> = (0..9)
            .map(|slot| {
                game.runtime
                    .memory()
                    .read(game.host.layout.players + crate::arena::id(slot) as u32 * 4)
            })
            .collect::<Result<_>>()?;
        {
            let mut ram = game.runtime.memory();
            ram.write(actors[8] + 760, &request.to_le_bytes())?;
        }
        game.tick_arena(&[Pad::default(); 9])?;
        assert_eq!(game.arena_outcome(), Some(crate::arena::Outcome::Playing));
        game.runtime
            .memory()
            .write(actors[0] + 760, &request.to_le_bytes())?;
        game.tick_arena(&[Pad::default(); 9])?;
        assert_eq!(
            game.arena_outcome(),
            Some(if request == 1 {
                crate::arena::Outcome::Failed
            } else {
                crate::arena::Outcome::Complete
            })
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC; extra players inflict native melee damage"]
fn story_room_extra_players_damage_native_guards() -> Result<()> {
    use crate::campaign::{Hero, Mission};
    for slot in [1, 8] {
        let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
        let mut fighters = vec![0; 9];
        fighters[0] = 1;
        game.start_arena(crate::arena::Arena {
            mission: Some(Mission {
                hero: Hero::Ayame,
                stage: 1,
                ..Default::default()
            }),
            fighters,
            ..Default::default()
        })?;
        let guard = *game.actors().iter().find(|a| a.id == 23).unwrap();
        let actor = game
            .runtime
            .memory()
            .read::<u32>(game.host.layout.players + crate::arena::id(slot) as u32 * 4)?;
        {
            let mut ram = game.runtime.memory();
            let point = [
                guard.position[0] - 80.,
                guard.position[1],
                guard.position[2],
                1.,
            ];
            for offset in [272, 32, 600, 616, 304] {
                ram.write(actor + offset, bytemuck::bytes_of(&point))?;
            }
            ram.write(actor + 632, &[0; 16])?;
            ram.write(
                actor + 292,
                bytemuck::bytes_of(&(-std::f32::consts::FRAC_PI_2)),
            )?;
        }
        let mut hurt = false;
        for tick in 0..360 {
            let mut pads = [Pad::default(); 9];
            pads[slot].buttons = if tick % 20 == 0 { Pad::X } else { 0 };
            game.tick_arena(&pads)?;
            if game
                .actors()
                .iter()
                .find(|a| a.id == 23)
                .is_none_or(|a| a.health < guard.health)
            {
                hurt = true;
                break;
            }
        }
        assert!(hurt, "Player {slot} could not hit the story guard");
    }
    Ok(())
}
