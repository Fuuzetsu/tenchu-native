use tenchu_assets::{ReadAt, Result, disc::Disc};
use tenchu_kurenai::{Assets, ground::Ground};

pub fn audit(disc: Disc<impl ReadAt>) -> Result<()> {
    let assets = Assets::open(disc)?;
    println!("Tenchu Kurenai SLPS-25384 (Japan) — verified executable");
    let input = assets.input_tables()?;
    let jumps = assets.jumps()?;
    println!(
        "{} pad codes, {} command rules, {} jumps",
        input.cheats.len(),
        input.commands.iter().map(Vec::len).sum::<usize>(),
        jumps.len()
    );
    for hero in [
        tenchu_assets::kurenai::player::Hero::Ayame,
        tenchu_assets::kurenai::player::Hero::Rin,
    ] {
        let data = assets.player(hero)?;
        println!(
            "{hero:?}  model {}, weapon {}, {} motions",
            data.model,
            data.weapon,
            data.motions.iter().flatten().count()
        );
    }
    for episode in (0..=17).chain(19..=39) {
        let stage = assets
            .stage(episode)
            .map_err(|error| format!("Episode {episode}: {error}"))?;
        let start = stage.start.position;
        let height = Ground::new(&stage).height(start.into());
        let events: Vec<_> = stage.events.iter().map(|grid| grid.raw(start)).collect();
        println!(
            "Episode {episode:02}  {}  {} initial blocks, {} ground banks, start {start:?}, floor {}, events {events:?}",
            stage.background,
            stage.initial.len(),
            stage.ground.len(),
            height.y
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;
    use tenchu_kurenai::ground::{Diagonal, Trace};

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_stages() {
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
        let mut maps = std::collections::BTreeSet::new();
        for episode in 0..=39 {
            let result = assets.stage(episode);
            if episode == 18 {
                assert!(matches!(result,Err(message) if message.contains("No stage")));
                continue;
            }
            let stage = result.unwrap();
            assert!(!stage.initial.is_empty());
            let ground = Ground::new(&stage);
            let start = Vec3::from(stage.start.position);
            let height = ground.height(start);
            if episode == 19 {
                assert_eq!(height.attribute, None);
            } else if episode == 32 {
                assert_eq!(start, Vec3::ZERO);
                assert_eq!(height.attribute, Some(0));
            } else {
                assert!(
                    (height.y - start.y).abs() <= 25.0,
                    "episode {episode}: {height:?}"
                );
                let Trace::Hit { position, normal } = ground.trace(
                    start - Vec3::Y * 50.0,
                    start + Vec3::Y * 50.0,
                    Diagonal::Adaptive,
                ) else {
                    panic!("No ground hit at start of episode {episode}");
                };
                assert!((position.y - height.y).abs() < 1.0 && normal.y < 0.0);
            }
            if episode == 0 {
                assert_eq!(stage.start.position, [2730.0, -1509.0, -7698.0]);
                assert_eq!(height.y, -1508.0);
                assert_eq!(height.attribute, Some(1));
            }
            if episode == 16 {
                assert_eq!(height.attribute, Some(5));
                assert_eq!(stage.events[1].raw(start.into()), 70);
                assert_eq!(stage.ground.len(), 3);
            }
            maps.insert(stage.background);
        }
        assert_eq!(maps.len(), 17);
        assert_eq!(assets.start(99).unwrap(), assets.start(19).unwrap());
    }
    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_controls() {
        use tenchu_assets::kurenai::player::Hero;
        use tenchu_kurenai::input::{
            CommandHistory, Context, DOWN, Pad, Pads, PlayerInput, SQUARE, START, UP,
        };
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
        let tables = assets.input_tables().unwrap();
        for hero in [Hero::Ayame, Hero::Rin] {
            let definition = assets.player(hero).unwrap();
            assert!(definition.actions[0x35]);
            let run = definition.motions[1].unwrap();
            assert_eq!(
                (run.id, run.resource),
                match hero {
                    Hero::Ayame => (61, 70),
                    Hero::Rin => (2, 65),
                }
            );
            assert!(definition.motions[2].is_none());
            assert!(definition.run > definition.walk);
            assert_eq!(definition.life, 100.0);
        }
        let jumps = assets.jumps().unwrap();
        assert_eq!(jumps[1].horizontal_speed, 6.0);
        assert_eq!(jumps[6].flight, jumps[2].flight);

        let mut pads = Pads::default();
        let mut player = PlayerInput::default();
        let mut history = CommandHistory::default();
        let mut sample = |y, buttons| {
            let pad = Pad {
                left: [127, y],
                buttons,
                ..Pad::default()
            };
            pads.read([Some(pad), None], Some(Context::Gameplay), &tables);
            let port = &pads.ports[0];
            player.update(port, Default::default(), Default::default());
            history.recognize(&tables, &player, port.angle, 0.0, 0.0, false)
        };
        for _ in 0..58 {
            sample(127, 0);
        }
        sample(0, 0);
        sample(127, 0);
        // The second direction lands on the history wrap. Recognition looks
        // back from the next tick while Square is still buffered.
        assert_eq!(sample(0, SQUARE), 0);
        assert_eq!(sample(0, 0), 4);
        let mut pads = Pads::default();
        let mut code = 0;
        for buttons in [SQUARE, SQUARE, DOWN, DOWN, UP, UP] {
            let first = Some(Pad::default());
            pads.read([first, first], Some(Context::Paused), &tables);
            code = pads.read(
                [
                    first,
                    Some(Pad {
                        buttons,
                        ..Pad::default()
                    }),
                ],
                Some(Context::Paused),
                &tables,
            );
        }
        assert_eq!(code, 0x10);
        assert!(pads.show_score);
        assert_eq!(pads.ports[0].digital.pressed, START);
        assert_eq!(pads.ports[0].digital.buffered, 0);
    }
}
