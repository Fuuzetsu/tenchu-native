use super::*;

fn after_multiplayer() -> Result<Game<Source>> {
    let mut game = Game::open(disc()?, None, Box::new(fixtures::EndMovies))?;
    fixtures::split_screen(&mut game, true)?;
    for button in [Pad::START, Pad::DOWN, Pad::A, Pad::A] {
        for tick in 0..20 {
            game.tick([
                Some(Pad {
                    buttons: if tick == 0 { button } else { 0 },
                    ..Default::default()
                }),
                Some(Pad::default()),
                None,
                None,
            ])?;
        }
    }
    game.advance_to_title()?;
    Ok(game)
}

#[test]
#[ignore = "requires TENCHU_RFD_DISC; castle starts before and after multiplayer"]
fn castle_starts_survive_idle_and_jump() -> Result<()> {
    for prior_match in [false, true] {
        for (hero, stage) in [(campaign::Hero::Rikimaru, 7), (campaign::Hero::Ayame, 2)] {
            for layout in 0..3 {
                let mission = campaign::Mission {
                    hero,
                    stage,
                    layout,
                    difficulty: 1,
                };
                let mut game = if prior_match {
                    let mut game = after_multiplayer()?;
                    game.start_mission(mission)?;
                    fixtures::wait_for_mission(&mut game, mission)?;
                    game
                } else {
                    direct_mission(mission)?
                };
                let start = game.state().players[0].position;
                #[cfg(feature = "gpu")]
                let mut capture = std::env::var_os("TENCHU_RFD_FRAMES")
                    .filter(|_| !prior_match)
                    .map(|path| Capture::new(path.into(), hero == campaign::Hero::Ayame));
                #[cfg(feature = "gpu")]
                if let Some(capture) = &mut capture {
                    capture.render(&game)?;
                    capture.capture(&format!("castle-{stage}-layout-{layout}-start"));
                }
                for tick in 0..360 {
                    game.tick([
                        Some(Pad {
                            buttons: if tick == 60 { Pad::A } else { 0 },
                            ..Default::default()
                        }),
                        None,
                        None,
                        None,
                    ])?;
                    assert!(
                        game.state().players[0].health > 0.,
                        "{mission:?}, prior match {prior_match}, tick {tick}"
                    );
                }
                let player = game.state().players[0];
                assert!(
                    (player.position[1] - start[1]).abs() < 3.,
                    "{mission:?}: {start:?} -> {:?}",
                    player.position
                );
                assert_eq!(player.action, 0);
                eprintln!(
                    "{mission:?}, prior match {prior_match}: {:?}, HP {}",
                    player.position, player.health
                );
                #[cfg(feature = "gpu")]
                if let Some(capture) = &mut capture {
                    capture.render(&game)?;
                    capture.capture(&format!("castle-{stage}-layout-{layout}-jump"));
                }
            }
        }
    }
    Ok(())
}
