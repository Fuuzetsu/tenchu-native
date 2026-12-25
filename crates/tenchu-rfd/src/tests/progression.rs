use super::*;
use campaign::{Hero, Mission};

// Exercise the original exit callbacks for Tesshu's Caverns and Cemetery.
// Move to disc positions and let the game pick up the key and issue the clear.
fn reach_exit(game: &mut Game<Source>, stage: u8) -> Result<()> {
    let zone = &game.host.files.objectives.zones[usize::from(stage) - 2];
    let bounds: [f32; 6] = bytemuck::pod_read_unaligned(&zone[..24]);
    let exit = [0, 2, 4].map(|i| (bounds[i] + bounds[i + 1]) * 0.5);
    game.move_player(0, exit)?;
    if stage == 4 {
        let idle = [Some(Pad::default()), None, None, None];
        for _ in 0..100 {
            game.tick(idle)?;
        }
        assert!(game.state().playing());
        assert_eq!(game.state().players[0].items[49], 0);
        assert!(!game.take_save_change());

        let layout = items::placements::list(stage.into(), Hero::Tesshu as u32, 0);
        let key = game.host.files.missions.items[layout as usize]
            .pickups
            .iter()
            .find(|entry| entry.code == 10049)
            .ok_or("Missing Caverns key")?;
        let [x, y, z, _] = key.position;
        game.move_player(0, [x, y, z])?;
        // Entering from Buddha Temple takes one more tick than a direct launch.
        for _ in 0..30 {
            game.tick(idle)?;
        }
        assert_eq!(game.state().players[0].items[49], 0);
        game.tick(idle)?;
        assert_eq!(game.state().players[0].items[49], 1);
        game.move_player(0, exit)?;
    }
    Ok(())
}

fn finish(game: &mut Game<Source>, hero: Hero, index: usize) -> Result<()> {
    let stage = hero.story()[index];
    let last = index + 1 == hero.story().len();
    let state = game.state();
    assert!(state.playing());
    assert_eq!((state.hero, state.stage), (hero as i32, i32::from(stage)));
    if hero == Hero::Tesshu && matches!(stage, 4 | 5) {
        reach_exit(game, stage)?;
    } else {
        let mut ram = game.runtime.memory();
        let actor = ram.read::<u32>(game.host.layout.players)?;
        assert_ne!(actor, 0);
        ram.write(actor + 760, &2u16.to_le_bytes())?;
    }

    let mut saved = false;
    for tick in 0..6500 {
        let s = game.state();
        if saved {
            if last && s.mode == 1 {
                return Ok(());
            }
            if !last && s.playing() && s.mission_time >= 45 && s.stage != i32::from(stage) {
                return Ok(());
            }
        }
        let buttons = if tick % 25 != 0 {
            0
        } else if s.save_phase >= 0 || s.mission_flags & 0x20 != 0 || matches!(s.mode, 7 | 9 | 11) {
            Pad::A
        } else if matches!(s.mode, 2 | 5 | 8 | 10 | 14) {
            Pad::START
        } else {
            0
        };
        game.tick([
            Some(Pad {
                buttons,
                ..Pad::default()
            }),
            None,
            None,
            None,
        ])?;
        if game.take_save_change() {
            let save = save::SaveData::decode(game.save().unwrap()).unwrap();
            let records = &save.progress.missions[hero as usize];
            let record = records[index];
            assert_eq!(record.cleared, 1);
            assert_eq!(
                (record.rank, record.score),
                ([5, 0, -1], 450),
                "{hero:?} {stage}"
            );
            if !last {
                assert_eq!(records[index + 1].rank[0], 0);
            }
            saved = true;
        }
    }
    Err(format!(
        "Stalled after {hero:?} stage {stage}, saved={saved}: {:?}",
        game.state()
    ))
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn consecutive_results_and_unlocks_survive_reloading_each_story() -> Result<()> {
    let mut save = None;
    for hero in Hero::ALL {
        let mut game = Game::open(disc()?, save, Box::new(fixtures::EndMovies))?;
        fixtures::enter_mission(
            &mut game,
            Mission {
                hero,
                stage: hero.story()[0],
                layout: 0,
                difficulty: 1,
            },
        )?;
        for index in 0..hero.story().len() {
            finish(&mut game, hero, index)?;
        }
        let bytes = game.save().unwrap();
        let data = save::SaveData::decode(bytes).unwrap();
        for &h in &Hero::ALL[..=hero as usize] {
            assert!(
                data.progress.missions[h as usize][..h.story().len()]
                    .iter()
                    .all(|r| r.cleared == 1 && r.rank[0] == 5)
            );
        }
        assert_eq!(data.progress.unlocks & 4 != 0, hero != Hero::Rikimaru);
        assert_eq!(
            data.progress.missions[0][12].rank[0] == 0,
            hero == Hero::Tesshu
        );
        assert_eq!(data.flags & 1 != 0, hero == Hero::Tesshu);
        save = Some(bytes.to_vec());
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn borrowed_versus_moves_keep_story_results_and_next_mission() -> Result<()> {
    let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
    game.set_tweaks(Tweaks {
        movesets: [Some(87), None], // Onikage
        ..Default::default()
    });
    let hero = Hero::Tesshu;
    fixtures::enter_mission(
        &mut game,
        Mission {
            hero,
            ..Default::default()
        },
    )?;
    assert!(!game.allows_extra(0, 26));
    finish(&mut game, hero, 0)?;
    let state = game.state();
    assert_eq!(
        (state.hero, state.stage),
        (hero as i32, hero.story()[1] as i32)
    );
    assert_eq!(state.players[0].model, 17);
    Ok(())
}
