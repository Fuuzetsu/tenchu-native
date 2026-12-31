use super::*;
use crate::{game::Request, input::SQUARE};

fn tick(m: &mut Mission, held: u16) {
    let mut port = Port::default();
    port.digital.held = held;
    let mapping = Mapping::new([1, 0, 2, 3, 4, 5, 6, 7]).unwrap();
    m.stealth.tick_early(&mut m.game, &port, mapping);
    m.stealth.tick_cuts(&mut m.game, &port, mapping);
}

fn draw(m: &Mission) -> Vec<Quad> {
    let mut out = Vec::new();
    m.stealth.draw_stealth(m.episode, 0, false, &mut out);
    m.stealth.draw_cuts(m.episode, 0, true, true, &mut out);
    out
}

#[test]
fn pauses_release_individually_and_hsync_is_a_single_bit() {
    let mut m = Mission::new(0, 1);
    m.stealth_pause(1, true);
    m.stealth_pause(9, false);
    assert_eq!(m.game.player_pauses, 2);
    assert!(!m.stealth.letterbox());
    tick(&mut m, CIRCLE);
    assert!(m.stealth.letterbox());
    tick(&mut m, 0);
    assert!(!m.stealth.letterbox());
    assert_eq!(m.game.player_pauses, 1);
    assert!(!m.game.timer_stopped);
    tick(&mut m, SQUARE);
    assert_eq!(m.game.player_pauses, 0);
    m.mode = GameMode::Survival;
    m.stealth_pause(0, false);
    assert_eq!(m.game.player_pauses, 0);
    assert!(m.game.timer_stopped);
    tick(&mut m, 0);
    assert_eq!(m.game.player_pauses, 0);
    assert!(!m.game.timer_stopped);
}

#[test]
fn enemy_tile_consumes_three_rolls_and_honors_held_skip() {
    let mut m = Mission::new(0, 1);
    let mut draws = [0, 0, u16::MAX].into_iter();
    m.cut_enemy(3, 3, &mut || unreachable!());
    m.cut_enemy(2, 3, &mut || draws.next().unwrap());
    assert_eq!(draws.len(), 0);
    tick(&mut m, CIRCLE);
    let sprite = draw(&m)[1];
    assert_eq!(sprite.xy[0], [128., 0.]);
    assert_eq!(sprite.xy[3], [447., 159.]);
    assert_eq!(sprite.uv[3], [63.5, 63.5]);
    assert!(m.stealth.hide_hud());
    tick(&mut m, SQUARE);
    assert!(draw(&m).is_empty());
    assert!(!m.stealth.hide_hud());
}

#[test]
fn vertical_sword_cut_trims_after_the_art_only_when_bars_are_visible() {
    let mut m = Mission::new(33, 1);
    m.sword_slash(1);
    for _ in 0..32 {
        tick(&mut m, 0);
        let mut open = Vec::new();
        m.stealth.draw_cuts(m.episode, 0, true, false, &mut open);
        assert_eq!(open[0].page, SOLID);
        assert_eq!(open[1].slot(), Some(2));
        assert!(open[1..].iter().all(|q| q.page != SOLID));
        open.extend(crate::messages::trim());
        assert_eq!(draw(&m), open);
    }
    tick(&mut m, 0);
    assert!(draw(&m).is_empty());
}

#[test]
fn sword_strike_and_columns_have_distinct_priorities_and_pause_ownership() {
    let mut m = Mission::new(33, 1);
    m.sword_slash(0);
    m.sword_slash(2);
    assert_eq!(m.game.player_pauses, 1);
    for _ in 0..8 {
        tick(&mut m, SQUARE);
    }
    assert_eq!(
        m.game.requests,
        [
            Request::Audio(Sound::Sound(0xc02)),
            Request::Audio(Sound::Sound(0x1f))
        ]
    );
    let quads = draw(&m);
    assert_eq!(quads[0].slot(), Some(2));
    assert_eq!(quads[0].color[0][3], 16);
    assert_eq!(quads[2].slot(), Some(4));
    assert_eq!(quads[2].uv[0], [0.5, 128.5]);
    for _ in 8..28 {
        tick(&mut m, SQUARE);
    }
    assert_eq!(m.game.player_pauses, 0);
    assert!(draw(&m).iter().all(|q| q.slot() == Some(2)));
    for _ in 28..164 {
        tick(&mut m, 0);
    }
    assert_eq!(draw(&m).len(), 16);
    tick(&mut m, 0);
    assert!(draw(&m).is_empty());
}

#[test]
fn xray_cues_delays_masks_and_release() {
    use tenchu_assets::kurenai::stealth::{Base, Tables};
    let tables = Tables {
        tiles: [Default::default(); 44],
        sequences: [[-1; 4]; 25],
        enemies: [[0; 9]; 14],
        xray: [Base {
            size: [64., 64.],
            origin: [0.5, 192.5],
            rate: 5.,
        }; 8],
    };
    for (id, lifetime, cue) in [
        (0, 50, Some((22, 0x1e))),
        (1, 40, Some((7, 0x20))),
        (2, 30, Some((15, 0x10))),
        (3, 20, Some((2, 0x1f))),
        (4, 20, Some((7, 0x10))),
        (5, 40, None),
        (6, 30, Some((12, 0x24))),
        (7, 30, Some((15, 0x11))),
        (14, 50, Some((22, 0x1e))),
    ] {
        let mut game = GameControl::default();
        let mut effect = xray::Xray::new(&tables, id);
        for frame in 1..=lifetime {
            assert!(effect.tick(&mut game, false));
            let mut out = Vec::new();
            effect.draw(&mut out);
            if let Some((_, sound)) = cue.filter(|&(at, _)| frame == at) {
                assert_eq!(game.requests, [Request::Audio(Sound::Sound(sound))]);
                game.requests.clear();
            }
            assert!(game.requests.is_empty(), "{id} at {frame}");
            match id {
                3 => assert_eq!(out[0].color[0], [64, 0, 0, 128]),
                5 => {
                    assert_eq!(out.len(), 6);
                    assert_eq!(out[0].uv[0], [63.5, 192.5]);
                    assert_eq!(out[3].slot(), Some(7));
                    assert_eq!(out[5].xy[0], [0., 208.]);
                }
                7 => assert_eq!(out.len(), if frame > 15 { 2 } else { 1 }),
                _ => (),
            }
        }
        assert!(!effect.tick(&mut game, false));
        assert!(!xray::Xray::new(&tables, id).tick(&mut game, true));
    }
}
