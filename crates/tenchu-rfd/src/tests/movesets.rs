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
fn guest_shots_use_versus_gunfire_in_bamboo_forest() -> Result<()> {
    for (fighter, animation, sounds) in [
        (92, 122, &[(3124, 2), (3129, 1)][..]),
        (29, 124, &[(3203, 4), (3204, 14)]),
        (89, 124, &[(3203, 4), (3204, 14)]),
    ] {
        check_volley(fighter, animation, sounds)?;
    }
    Ok(())
}

fn check_volley(fighter: u8, animation: i32, sounds: &[(u16, u64)]) -> Result<()> {
    let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
    game.set_tweaks(Tweaks {
        movesets: [Some(fighter.into()), None],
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
    game.set_extra_voices(false);
    library.lock().unwrap().recent.clear();
    let mut fired = false;
    for tick in 0..160 {
        let angle = tick as f32 * std::f32::consts::FRAC_PI_4;
        let pad = Pad {
            buttons: Pad::RIGHT_TRIGGER
                | if matches!(tick, 8 | 60 | 75 | 90 | 105 | 120) {
                    Pad::X
                } else {
                    0
                },
            // The player profile selects its volley with a held direction.
            // A full turn on that profile selects the spinning melee attack.
            left: if fighter == 89 {
                if (4..=16).contains(&tick) {
                    [32767, 0]
                } else {
                    [0; 2]
                }
            } else if tick <= 8 {
                [(angle.sin() * 32767.) as i16, (angle.cos() * 32767.) as i16]
            } else {
                [0; 2]
            },
            ..Default::default()
        };
        game.tick([Some(pad), None, None, None])?;
        fired |= game.state().players[0].animation == animation;
    }
    assert!(fired, "fighter {fighter}");
    let mut versus = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
    versus.start_arena(crate::arena::Arena {
        fighters: vec![fighter, 1],
        ..Default::default()
    })?;
    for _ in 0..90 {
        versus.tick_arena(&[Pad::default(); 2])?;
    }
    for &(id, count) in sounds {
        let shot = game.sound_clip(id)?;
        assert!(shot.frames.iter().any(|&v| v != [0; 2]));
        let key = tenchu_audio::library::stream_id(&shot);
        assert_eq!(
            key,
            tenchu_audio::library::stream_id(&versus.sound_clip(id)?)
        );
        let library = library.lock().unwrap();
        assert_eq!(
            library.recent.iter().find(|s| s.id == key).map(|s| s.count),
            Some(count),
            "fighter {fighter}, sound {id}"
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
        (42, Rikimaru, 9),
        (43, Rikimaru, 9),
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

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn kagura_uses_her_own_player_bank_or_borrowed_campaign_voice() -> Result<()> {
    let open = |fighter| -> Result<_> {
        let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
        game.set_tweaks(Tweaks {
            movesets: [Some(fighter), None],
            ..Default::default()
        });
        fixtures::enter_mission(&mut game, campaign::Mission::default())?;
        Ok(game)
    };
    let mut versus = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
    versus.start_arena(crate::arena::Arena {
        fighters: vec![91, 1],
        ..Default::default()
    })?;
    let player = open(91)?;
    assert_eq!(
        player.sound_clip(1007)?.frames,
        versus.sound_clip(1007)?.frames
    );
    assert!(player.sound_clip(3369).is_err());

    let mut audible = open(31)?;
    let mut muted = open(31)?;
    muted.set_extra_voices(false);
    let library = tenchu_audio::library::Shared::default();
    audible.set_sound_library(library.clone());
    let mut changed = false;
    for tick in 0..120 {
        let pad = Pad {
            buttons: if tick % 10 == 6 { Pad::X } else { 0 },
            ..Default::default()
        };
        for game in [&mut audible, &mut muted] {
            game.tick([Some(pad), None, None, None])?;
        }
        assert_eq!(audible.state(), muted.state());
        changed |= audible.samples() != muted.samples();
    }
    assert!(changed);
    let attacks = (3369..=3372)
        .map(|id| {
            audible
                .sound_clip(id)
                .map(|clip| tenchu_audio::library::stream_id(&clip))
        })
        .collect::<Result<Vec<_>>>()?;
    assert!(
        library
            .lock()
            .unwrap()
            .recent
            .iter()
            .any(|s| attacks.contains(&s.id))
    );
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC"]
fn guests_can_switch_back_from_polearms_and_fire_a_bow() -> Result<()> {
    // The Versus profiles have player item controls, except for Chibot.
    for f in crate::arena::FIGHTERS
        .iter()
        .filter(|f| (86..=105).contains(&f.id) && f.id != 100)
    {
        let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
        game.set_tweaks(Tweaks {
            movesets: [Some(f.id.into()), None],
            ..Default::default()
        });
        fixtures::enter_mission(&mut game, campaign::Mission::default())?;
        let ram = game.runtime.memory();
        let actor = ram.read::<u32>(game.host.layout.mission(&ram)?.unwrap() + 60)?;
        let initial = ram.read::<[u32; 2]>(actor + 1172)?;
        for item in [32, 47, 33] {
            // Start with the pickup in hand on the item wheel. Use Y for
            // both directions of the exchange, including the return clip.
            let mut counts = [0; 60];
            counts[item] = 1;
            items::edit_bag(&mut game.runtime.memory(), actor, &counts)?;
            for use_index in 0..if item == 33 { 1 } else { 2 } {
                let mut played = false;
                let mut released = false;
                for tick in 0..120 {
                    let pad = Pad {
                        buttons: if tick == 3 { Pad::Y } else { 0 },
                        ..Default::default()
                    };
                    game.tick([Some(pad), None, None, None])?;
                    let p = game.state().players[0];
                    played |= p.action == 84 && p.animation == if item == 33 { 132 } else { 158 };
                    released |= p.action == 84 && p.animation == 133 && p.phase == 6;
                }
                let p = game.state().players[0];
                assert!(
                    played && p.action == 0,
                    "{} item {item}, use {use_index}: {p:?}",
                    f.name
                );
                if item == 33 {
                    assert!(released, "{} did not release an arrow", f.name);
                } else if use_index == 0 {
                    assert_eq!(
                        p.selected, 34,
                        "{} did not retain the original weapon",
                        f.name
                    );
                }
            }
            assert_eq!(
                game.runtime.memory().read::<[u32; 2]>(actor + 1172)?,
                initial,
                "{} item {item}",
                f.name
            );
        }
        let start = game.state().players[0].position;
        for _ in 0..45 {
            game.tick([
                Some(Pad {
                    left: [0, 25000],
                    ..Default::default()
                }),
                None,
                None,
                None,
            ])?;
        }
        assert_ne!(game.state().players[0].position, start, "{}", f.name);
    }
    Ok(())
}
