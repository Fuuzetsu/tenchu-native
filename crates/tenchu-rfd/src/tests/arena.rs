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
    for roster in 0..3 {
        let stage = 13;
        let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
        let config = crate::arena::Arena {
            fighters: crate::arena::FIGHTERS
                .iter()
                .cycle()
                .skip(roster * 7)
                .take(9)
                .map(|&(id, _)| id)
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
