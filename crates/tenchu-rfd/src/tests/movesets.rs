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
