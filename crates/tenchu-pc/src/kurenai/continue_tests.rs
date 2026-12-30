use super::*;
use tenchu_assets::kurenai::Start;
use tenchu_kurenai::{
    game::{Exit, Request, Screen},
    input::START,
    player::Warp,
};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_pitfall() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(5).unwrap();
    let pit = stage.pitfall([6750.0, -1599.0, -4650.0]).unwrap();
    assert_eq!(
        (pit.block, pit.limit, pit.rebirth.position),
        (50, -1600.0, [7288.0, -1800.0, -4860.0])
    );
    let other = assets.stage(13).unwrap();
    let alias = other.pitfall([4650.0, -1300.0, -5150.0]).unwrap();
    assert_eq!((alias.block, alias.limit), (6, -1750.0));
    assert!(alias.rebirth_limit > 0.0);
    for hero in [Hero::Rin, Hero::Ayame] {
        let data = Resources::load(&assets, hero).unwrap();
        let mut player = Player::new(
            &data,
            Start {
                position: [6625.0, -1000.0, -4525.0],
                yaw: 0.0,
            },
        )
        .unwrap();
        let mut m = Mission::new(5, 0);
        m.register_player(&mut player.actor);
        m.game.record_position(&stage, &player);
        assert_eq!(m.game.continue_block, 1);
        assert_eq!(m.game.stage_checkpoint.unwrap().position[1], -1433.3334);
        let mut begin = Start {
            position: [6750.0, pit.limit, -4650.0],
            yaw: 0.0,
        };
        player.warp(&data, &mut m, begin, Warp::Neutral).unwrap();
        player
            .tick(
                &data,
                &stage,
                &Port::default(),
                Control::default(),
                &mut m,
                &mut || 0,
            )
            .unwrap();
        assert!(!player.actor.pitfall);
        begin.position[1] += 1.0;
        player.warp(&data, &mut m, begin, Warp::Neutral).unwrap();
        player.actor.inventory.add(10036, 1);
        let mut port = Port::default();

        for tick in 0..=254 {
            port.update(Pad {
                buttons: if tick == 163 { CIRCLE } else { 0 },
                ..Pad::default()
            });
            let control = Control::default();
            player
                .tick(&data, &stage, &port, control, &mut m, &mut || 0)
                .unwrap();
            m.tick_story_control(&stage, &data, &mut player, &port)
                .unwrap();
            m.game.fade.tick(false);
            assert_eq!(m.combat.players[0].is_some(), tick >= 224);
            assert_eq!(
                player.actor.alive_check(),
                if (41..224).contains(&tick) { 3 } else { 1 }
            );
            assert_eq!(m.game.timer_stopped, (41..254).contains(&tick));
            if tick == 41 {
                assert_eq!(m.game.slots[0].point, pit.rebirth);
            }
            if tick == 102 {
                assert_eq!(m.game.screen, Screen::Continue);
            }
            assert_eq!(m.particles.keep_stains(), tick < 224);
            if tick == 224 {
                assert_eq!(player.actor.life, 100.0);
                assert_eq!(player.actor.position, Vec3::from(pit.rebirth.position));
                assert_eq!(player.actor.rotation.y, pit.rebirth.yaw);
                assert!(!player.actor.pitfall);
            }
        }
        assert_eq!(player.actor.inventory.count(10036), 1);
        assert_eq!((m.game.flags, m.enemy_control), (0, 0));
        assert_eq!(m.score.continues, 1);
        assert!(m.game.requests.contains(&Request::ResumeMusic));
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_game_over() {
    fixture(|stage, data, _, _| {
        for (level, chosen, exit) in [
            (1, START | CROSS, Exit::ItemSelect),
            (2, CROSS, Exit::GameOver),
            (0, CROSS, Exit::GameOver),
        ] {
            let mut m = Mission::new(0, level);
            let mut player = Player::new(data, stage.start).unwrap();
            player.actor.action_flags |= 0x20;
            player.actor.life = 0.0;
            let mut port = Port::default();
            let end = if level == 0 { 484 } else { 362 };
            for tick in 0..=end {
                port.update(Pad {
                    buttons: match m.game.step {
                        2 if m.game.prompt_alpha == 128.0 => CROSS,
                        106 => chosen,
                        _ => 0,
                    },
                    ..Pad::default()
                });
                m.tick_story_control(stage, data, &mut player, &port)
                    .unwrap();
                m.game.fade.tick(false);
                if tick < end {
                    assert!(!matches!(m.game.screen, Screen::Leaving(_)));
                }
                if tick == 61 {
                    assert_eq!(
                        m.game.screen,
                        if level == 0 {
                            Screen::Continue
                        } else {
                            Screen::GameOver
                        }
                    );
                }
            }
            assert_eq!(m.game.screen, Screen::Leaving(exit));
            assert_eq!(m.score.continues, 0);
            assert!(m.game.skip_exit_fade);
        }
    });
}
