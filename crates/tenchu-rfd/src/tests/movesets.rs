use super::*;

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn campaign_moves_match_each_fighters_versus_attacks() -> Result<()> {
    for fighter in &crate::arena::FIGHTERS[3..] {
        let open = || Game::open(disc()?, None, Box::new(fixtures::EndMovies));
        let mut versus = open()?;
        versus.start_arena(crate::arena::Arena {
            fighters: vec![fighter.id, 1],
            ..Default::default()
        })?;
        for _ in 0..90 {
            versus.tick_arena(&[Pad::default(); 2])?;
        }

        let mut story = open()?;
        story.set_tweaks(Tweaks {
            movesets: [Some(fighter.id.into()), None],
            ..Default::default()
        });
        fixtures::enter_mission(&mut story, campaign::Mission::default())?;
        assert_eq!(story.state().hero, campaign::Hero::Rikimaru as i32);
        let mut attacked = false;
        for tick in 0..70 {
            let pad = Pad {
                buttons: if matches!(tick, 5 | 13 | 21 | 38 | 55) {
                    Pad::X
                } else {
                    0
                },
                ..Default::default()
            };
            versus.tick_arena(&[pad, Pad::default()])?;
            story.tick([Some(pad), None, None, None])?;
            let motion = |p: Player| (p.model, p.action, p.animation);
            let player = story.state().players[0];
            assert_eq!(
                motion(player),
                motion(versus.state().players[0]),
                "{} at tick {tick}",
                fighter.name
            );
            attacked |= player.action == 60 && player.animation != 0;
        }
        assert!(attacked, "{}", fighter.name);
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn tajima_spin_shot_uses_versus_gunfire_in_bamboo_forest() -> Result<()> {
    let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
    game.set_tweaks(Tweaks {
        movesets: [Some(92), None],
        ..Default::default()
    });
    let library = tenchu_audio::library::Shared::default();
    game.set_sound_library(library.clone());
    fixtures::enter_mission(
        &mut game,
        campaign::Mission {
            stage: 1,
            difficulty: 1,
            ..Default::default()
        },
    )?;
    let mut fired = false;
    for tick in 0..140 {
        let angle = tick as f32 * std::f32::consts::FRAC_PI_4;
        let pad = Pad {
            buttons: Pad::RIGHT_TRIGGER
                | if matches!(tick, 8 | 60 | 75 | 90 | 105 | 120) {
                    Pad::X
                } else {
                    0
                },
            left: if tick <= 8 {
                [(angle.sin() * 32767.) as i16, (angle.cos() * 32767.) as i16]
            } else {
                [0; 2]
            },
            ..Default::default()
        };
        game.tick([Some(pad), None, None, None])?;
        fired |= game.state().players[0].animation == 122;
    }
    assert!(fired);
    let shot = game.sound_clip(3124)?;
    assert!(shot.frames.iter().any(|&v| v != [0; 2]));
    let key = tenchu_audio::library::stream_id(&shot);
    assert!(
        library
            .lock()
            .unwrap()
            .recent
            .iter()
            .any(|sound| sound.id == key)
    );
    let mut versus = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
    versus.start_arena(crate::arena::Arena {
        fighters: vec![92, 1],
        ..Default::default()
    })?;
    for _ in 0..90 {
        versus.tick_arena(&[Pad::default(); 2])?;
    }
    for id in [3124, 3129] {
        assert_eq!(
            tenchu_audio::library::stream_id(&game.sound_clip(id)?),
            tenchu_audio::library::stream_id(&versus.sound_clip(id)?)
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn campaign_guests_attack_instead_of_preparing_an_unpaired_victim() -> Result<()> {
    for fighter in crate::arena::FIGHTERS {
        let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
        game.set_tweaks(Tweaks {
            movesets: [Some(fighter.id.into()), None],
            stealth: true,
            ..Default::default()
        });
        fixtures::enter_mission(
            &mut game,
            campaign::Mission {
                stage: 1,
                difficulty: 1,
                ..Default::default()
            },
        )?;
        let guard = *game
            .actors()
            .iter()
            .find(|a| a.health > 0. && (1000..2000).contains(&a.category))
            .unwrap();
        let [x, y, z] = guard.position;
        let angle = game.state().players[0].heading;
        game.move_player(0, [x + angle.sin() * 130., y, z + angle.cos() * 130.])?;
        // Semimaru needs to finish landing before accepting an attack.
        for tick in 0..40 {
            game.tick([Some(Pad::default()), None, None, None])?;
            if tick >= 2 && game.state().players[0].action == 0 {
                break;
            }
        }
        game.tick([
            Some(Pad {
                buttons: Pad::X,
                ..Default::default()
            }),
            None,
            None,
            None,
        ])?;
        game.tick([Some(Pad::default()), None, None, None])?;
        let victim = game.actors().iter().find(|a| a.slot == guard.slot).unwrap();
        let action = game.state().players[0].action;
        if fighter.id <= 2 {
            assert!((38..=48).contains(&action), "{}", fighter.name);
            assert_eq!(victim.health, 0.);
        } else {
            assert_eq!(victim.health, guard.health, "{} {action}", fighter.name);
            assert_eq!(action, 60, "{}", fighter.name);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn guests_animate_and_finish_defeat_with_cutscene_models_in_the_stage() -> Result<()> {
    use campaign::Hero::{Ayame, Rikimaru};
    // These stages request a second mesh for a cutscene without the
    // matching motions. A player sharing the slot still needs both.
    for (id, hero, stage) in [
        (23, Rikimaru, 1),
        (91, Rikimaru, 1),
        (88, Rikimaru, 1),
        (25, Ayame, 8),
        // BS02 and PL00 share a motion bank with a later scene here.
        (25, Ayame, 9),
    ] {
        let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
        game.set_tweaks(Tweaks {
            movesets: [Some(id), None],
            ..Default::default()
        });
        fixtures::enter_mission(
            &mut game,
            campaign::Mission {
                stage,
                hero,
                ..Default::default()
            },
        )?;
        game.defeat_player()?;
        for _ in 0..500 {
            game.tick([Some(Pad::default()), None, None, None])?;
            if game.death_waiting() || game.state().mode != 3 {
                break;
            }
        }
        assert!(
            game.death_waiting() || game.state().mode != 3,
            "stuck on {id} in {stage}"
        );
    }
    Ok(())
}
