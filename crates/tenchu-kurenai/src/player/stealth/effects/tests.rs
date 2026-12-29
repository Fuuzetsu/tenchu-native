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
    m.stealth.draw_cuts(m.episode, 0, true, &mut out);
    out
}

#[test]
fn pauses_release_individually_and_hsync_is_a_single_bit() {
    let mut m = Mission::new(0, 1);
    m.stealth_pause(1, true);
    m.stealth_pause(9, false);
    assert_eq!(m.game.player_pauses, 2);
    assert!(draw(&m).is_empty());
    tick(&mut m, CIRCLE);
    assert_eq!(draw(&m)[1].xy[0][1], 184.);
    tick(&mut m, 0);
    assert!(draw(&m).is_empty());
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
