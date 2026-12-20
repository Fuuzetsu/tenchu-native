//! Direct mission fixtures checked against the decomp-backed engine at ae3ef3b7.
//! See SOURCES.md for the reference build. Each pair is the first 64 bits
//! of SHA-256 over 360 frame hashes, at spawn and near an actor respectively.
use super::*;
use campaign::{Hero, Mission};
use sha2::{Digest, Sha256};

fn exercise(hero: Hero, stage: u8, layout: u8, approach: bool) -> Result<u64> {
    let mut game = direct_mission(Mission {
        hero,
        stage,
        layout,
        difficulty: layout,
    })?;
    let mut hash = Sha256::new();
    for tick in 0..360 {
        if tick == 90 && approach {
            let origin = game.state().players[0].position;
            let distance = |p: [f32; 3]| (p[0] - origin[0]).abs() + (p[2] - origin[2]).abs();
            let [x, y, z] = game
                .actors()
                .iter()
                .filter(|a| a.health > 0. && (1000..10000).contains(&a.category))
                .min_by(|a, b| distance(a.position).total_cmp(&distance(b.position)))
                .expect("live actor in reference encounter")
                .position;
            let yaw = game.state().players[0].heading;
            game.move_player(0, [x + yaw.sin() * 230., y, z + yaw.cos() * 230.])?;
        }
        let buttons = match tick {
            22 => Pad::A,
            115 | 129 | 143 | 157 | 240 | 253 | 266 => Pad::X,
            190..222 => Pad::RIGHT_TRIGGER,
            _ => 0,
        };
        let left = match tick {
            0..46 => [0, 30000],
            46..75 => [-28000, 0],
            280..330 => [22000, -12000],
            _ => [0; 2],
        };
        game.tick([
            Some(Pad {
                buttons,
                left,
                ..Default::default()
            }),
            None,
            None,
            None,
        ])?;
        let mut frame = Sha256::new();
        frame.update(bytemuck::bytes_of(game.state()));
        frame.update(bytemuck::cast_slice(game.actors()));
        frame.update(bytemuck::cast_slice(game.samples()));
        for clip in std::iter::once(game.player_animation(0))
            .chain(game.actors().iter().map(|a| game.actor_animation(a.slot)))
        {
            if let Some(clip) = clip {
                frame.update(clip.frame.to_le_bytes());
                frame.update(clip.event_index.to_le_bytes());
                frame.update([clip.blending as u8, clip.ended as u8, clip.shared as u8]);
            } else {
                frame.update([255]);
            }
        }
        for actor in game.actors() {
            if let Some(check) = game.sighting(actor.slot) {
                frame.update([check.result as u8]);
                frame.update(check.distance.to_le_bytes());
            }
        }
        hash.update(frame.finalize());
    }
    Ok(u64::from_be_bytes(hash.finalize()[..8].try_into().unwrap()))
}

// Zero marks layouts still in a scripted event when the encounter would start.
fn verify(hero: Hero, cases: &[(u8, [[u64; 2]; 3])]) -> Result<()> {
    assert_eq!(cases.len(), hero.story().len());
    for (&stage, &(id, layouts)) in hero.story().iter().zip(cases) {
        assert_eq!(stage, id);
        for (layout, [spawn, encounter]) in (0..).zip(layouts) {
            for (approach, expected) in [(false, spawn), (true, encounter)] {
                if expected != 0 {
                    let actual = exercise(hero, stage, layout, approach)?;
                    assert_eq!(
                        actual, expected,
                        "{hero:?} stage {stage}, layout {layout}, approach {approach}"
                    );
                }
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn rikimaru_story_layouts() -> Result<()> {
    #[rustfmt::skip]
    let cases = [
        (3, [
            [0x2ceb30abaf5ba0bf, 0x7bb0e61def607cdd],
            [0x2b6ead427b3e93a4, 0x759d963fc40612fc],
            [0x1832efe1f1cec5a1, 0x29a2ed3391cfd0d7],
        ]),
        (2, [
            [0x54143b18c7a22a63, 0x867b863a3f218424],
            [0xe42dd5ad4fc70f56, 0xa13ac5d5fd6868d1],
            [0x8dde57c0aff9913e, 0x9c5a802ed7393646],
        ]),
        (4, [
            [0x15df4030ad468b9e, 0xaf9f2cf408aa5e56],
            [0xa1e0767b01269869, 0x989c1abef0ceff96],
            [0x1160cd616fe8bc9b, 0x8f1b16490d42d1d7],
        ]),
        (30, [
            [0xb2d6b686bd53bea6, 0x5d73ed426f0c4ffe],
            [0xd136036617f7b976, 0xaff325abae7cfbe6],
            [0x3402efc8c0323fcf, 0xcda1588e5638ea52],
        ]),
        (0, [
            [0x04f0f30df0124dd5, 0x9d506e4134c2e18a],
            [0x34652a168388f04a, 0x75ae14b20a737baa],
            [0x0b11e402d51ce0a5, 0xe6f42abdb3b18d2f],
        ]),
        (7, [
            [0xf12434aefc8bfc49, 0x4dba0b1ffdfc00ab],
            [0x82f6fc14b417c14b, 0xa874b8a3348fbfff],
            [0x1502cbfa69f454e5, 0x1a2ff2d8cc40324f],
        ]),
        (5, [
            [0xc99dc4a38c834a56, 0x201880fc7a177209],
            [0xc338b7d59ef1145f, 0x21908a558a7ba0c4],
            [0x4a0fde3063388908, 0x2530223e1c85c9d7],
        ]),
        (29, [
            [0xea76aa3eeec67208, 0x3f0c8597cabb7a80],
            [0xb4c14ee82f89c46d, 0x4128e65c4bcb2c6a],
            [0xe0d1ebff2d4a9074, 0xdecdaaf83504237f],
        ]),
        (1, [
            [0x6c9e3c2cb931667e, 0x9961f7551dea8178],
            [0x3818879bf9691c93, 0xb541de5e4dc130b6],
            [0x0c64a04f7c3a2e42, 0x90244ca1ac5630a6],
        ]),
        (6, [
            [0x7af7280ca946643d, 0x0b40fc4caa5e6573],
            [0x7b04e24b4230685c, 0xb4e6c6542af015ea],
            [0xb2cabe90b80379ab, 0x40271835b63798af],
        ]),
        (8, [
            [0xac5be13633ebd96d, 0x7307e113be3a5475],
            [0x986d7472b16ddde4, 0x03d7953f7ebdc298],
            [0xf37e546bad4906a3, 0xb091ed2d06e5f2b9],
        ]),
        (9, [
            [0xe4398c02e06e2c83, 0xd932705418cdfa0b],
            [0x8bacf1a60d2ec71a, 0x14096070bb54c790],
            [0x0b70fe16746d9818, 0x4bab7fef63d2994f],
        ]),
    ];
    verify(Hero::Rikimaru, &cases)
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn ayame_story_layouts() -> Result<()> {
    #[rustfmt::skip]
    let cases = [
        (1, [
            [0xe7a4cccd5c98d142, 0x827a4444db1f7b01],
            [0x0e610dabd472ef96, 0xcc206e410300344a],
            [0x7066b878eb89e59f, 0x20899ba8fd5919b0],
        ]),
        (3, [
            [0xf5809e8928a2e9db, 0x15c010e9b39ab84d],
            [0x6e1a900740692d65, 0x0a6345a897135ca4],
            [0xa732a82b2fb0b3a3, 0x5f9f377d8642a4f3],
        ]),
        (2, [
            [0xd90a87b838dfc509, 0x65648a5e4c9316ae],
            [0xdfaedce9f85a0bcf, 0xc518ed03d3ec0b68],
            [0x9f6f300c3591d9d7, 0x36813ebf36ddb65a],
        ]),
        (5, [
            [0xf178d63ab0f693f1, 0x45cc705353011754],
            [0x0b6b4372b3fb88a5, 0x42906819c0be11b2],
            [0x0db2c14a1e10d2f0, 0x8cf02d4e27f240b2],
        ]),
        (29, [
            [0x66fd665b48dfb178, 0x5a06b3d30d45e2c2],
            [0xb82650d94cf1b589, 0x4273f93c35337537],
            [0xf31d9c13f5b30cb0, 0xc48f647bdf43564b],
        ]),
        (30, [
            [0xe67c2fbdb6c76d7f, 0xb593275136f54334],
            [0x05940500572893fa, 0x59179c25dd5f8d6b],
            [0x2f30c2cc291a2560, 0xae588e4999a3cf04],
        ]),
        (0, [
            [0x02afd4958fd3a42d, 0xbb125e6e07b0bc58],
            [0x8557fdcf92bf76e1, 0x5a7d990f1c0a387a],
            [0x4259cffacdd676c9, 0x0342723086db5f17],
        ]),
        (7, [
            [0xcd0b7291559d7bd5, 0xb0a04506214d945e],
            [0x2907ad86d45d5c28, 0x01ad6e86c4b1c26b],
            [0xf35daa65e47fc8dd, 0],
        ]),
        (6, [
            [0x1655edeca4c13e7b, 0x767644ff90bf2ea0],
            [0x4179807b43145b7d, 0x45eb528497682330],
            [0xaf19bc3d9d7a495d, 0xf1a811e8140bc07f],
        ]),
        (4, [
            [0xee496854aed97ca0, 0xf044e1670c67892a],
            [0x3f22657884de5493, 0xcfc3637a47d5a328],
            [0x1e883a72fe2ed933, 0xbde9d75609894572],
        ]),
        (8, [
            [0x14b3972d0f278ad0, 0xc3beb4787fcebe8f],
            [0x0d54ea2a03122ba0, 0xbdfec032684bd78c],
            [0x6a75bef28cb2a17c, 0x65ff3cacf3fd8052],
        ]),
        (9, [
            [0x97f4dda8deae39ee, 0xc0bc6bcb91ee8cb1],
            [0x6164eaa930497ee9, 0x6b0f74a594cc2a1b],
            [0x36cad41440f0326c, 0xc8f335efe07d676f],
        ]),
    ];
    verify(Hero::Ayame, &cases)
}

#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn tesshu_story_layouts() -> Result<()> {
    #[rustfmt::skip]
    let cases = [
        (3, [
            [0xd16c081ad7a90f75, 0x28e22f54a48f9dc0],
            [0xa78246c0195624c2, 0xb3203eb17540eeb0],
            [0x4311cb4a0a58817a, 0xb2576621a06b8440],
        ]),
        (2, [
            [0x1a584102ea06f2ad, 0],
            [0xf57c23c6ae830085, 0],
            [0xbe0f904735581a37, 0],
        ]),
        (29, [
            [0x44040b7185f9a239, 0x1411ed46342870c9],
            [0x15175826f59df1b1, 0xae050f7596d3aace],
            [0x3a1fb1466e3ff51b, 0xf48ad31aa02dceb3],
        ]),
        (30, [
            [0x8abcb51e99fb4086, 0xd2c8b9cf3241fe3e],
            [0x81beda66e15cf894, 0xa290d6f1991a604d],
            [0x6cc484abd47bb7f9, 0x4e8e80537233e11d],
        ]),
        (6, [
            [0x660680988fb1f5f3, 0x39c0b7c1b9d953db],
            [0x6ef7ec0be81a81bd, 0x31ccee373f155fb7],
            [0x5bbba6affbf1d5ee, 0x36f2a450a90639af],
        ]),
        (4, [
            [0x1e48e0f268c8e28a, 0x5dc275db93369553],
            [0xfe8d476bc90d3902, 0xbb4712c1f30a8407],
            [0xbc20d39c6ac1f68f, 0xf2acbb0d1033fd56],
        ]),
        (5, [
            [0x44fa6d022b3f3f01, 0x1046a84bd6cddfd1],
            [0x0e8be4e04e288842, 0x5191482d0e91f4e2],
            [0x630a31096980ae30, 0xfb99171593a87ab0],
        ]),
        (0, [
            [0x49f2597e516d8967, 0x53fa0ff595fec0a8],
            [0x6997c5c07adc96ed, 0xc06216582777e497],
            [0x346eaf3572a4b610, 0xfc7569646355bccb],
        ]),
    ];
    verify(Hero::Tesshu, &cases)
}

// Use the event boxes to start the encounters, then defeat the spawned boss.
// Let the mission script evaluate its own clear condition and play the ending.
#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn samurai_mansion_bosses_reach_results() -> Result<()> {
    use Hero::*;
    for (hero, defeat, results, seeds) in [
        (Rikimaru, 200, 437, [3484956666, 816200035, 1617960603]),
        (Ayame, 120, 207, [2311299604, 3100997222, 4227175661]),
        (Tesshu, 120, 357, [3496457749, 1004337565, 2637123354]),
    ] {
        for (layout, seed) in (0..).zip(seeds) {
            let mut game = direct_mission(Mission {
                hero,
                stage: 29,
                layout,
                difficulty: layout,
            })?;
            for tick in 0..results {
                let s = *game.state();
                assert_ne!(
                    (s.mode, s.phase),
                    (11, 500),
                    "{hero:?} layout {layout} tick {tick}"
                );
                if tick == 20 || (hero == Rikimaru && tick == 100) {
                    let index = game.event_state().unwrap().index;
                    let bounds = game
                        .event_regions()
                        .into_iter()
                        .find(|r| r.index == index)
                        .expect("Mansion event region")
                        .bounds;
                    let [x, z] = [0, 2].map(|i| (bounds.low[i] + bounds.high[i]) * 0.5);
                    game.move_player(0, [x, -1300., z])?;
                }
                if tick == defeat {
                    assert_ne!(s.mission_flags & 2, 0);
                    let model = if hero == Tesshu { 103 } else { 102 };
                    let boss = game
                        .actors()
                        .iter()
                        .find(|a| a.model == model && a.health > 0.)
                        .expect("Mansion boss");
                    game.kill_actor(boss.slot)?;
                }
                let buttons = if s.mode == 5 && tick % 20 == 0 {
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
            }
            let s = game.state();
            assert_eq!(
                (s.mode, s.phase, s.rng),
                (11, 500, seed),
                "{hero:?} layout {layout}"
            );
        }
    }
    Ok(())
}
