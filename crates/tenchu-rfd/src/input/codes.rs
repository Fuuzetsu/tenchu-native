//! Input code slots from system/input_codes.cpp. The gaps in the table
//! require all 32 bits held on a 16-button pad and cannot be entered.
use crate::Pad;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Codes([usize; 31]);

enum Context {
    Paused,
    Solo,
    Split,
    Title,
    Items,
    Missions,
}
use Context::*;

struct Sequence {
    slot: usize,
    context: Context,
    player: usize,
    keys: &'static [u16],
    // A modifier changes at the indicated step and stays down until the
    // next change. Zero at the end releases all modifiers.
    modifiers: &'static [(usize, u16)],
}

impl Sequence {
    const fn new(slot: usize, context: Context, keys: &'static [u16]) -> Self {
        Self {
            slot,
            context,
            player: 0,
            keys,
            modifiers: &[],
        }
    }
    const fn second(mut self) -> Self {
        self.player = 1;
        self
    }
    const fn held(mut self, modifiers: &'static [(usize, u16)]) -> Self {
        self.modifiers = modifiers;
        self
    }
    fn enabled(&self, mode: u32, flags: u32) -> bool {
        let paused = flags & (1 << 31) != 0;
        let split = flags & (1 << 26) != 0;
        match self.context {
            Paused => paused && mode == 3,
            Solo => paused && mode == 3 && !split,
            Split => paused && mode == 3 && split,
            Title => !paused && mode == 1,
            Items => !paused && mode == 8,
            Missions => !paused && mode == 9,
        }
    }
}

const UP: u16 = Pad::UP;
const DOWN: u16 = Pad::DOWN;
const LEFT: u16 = Pad::LEFT;
const RIGHT: u16 = Pad::RIGHT;
const LT: u16 = Pad::LEFT_TRIGGER;
const RT: u16 = Pad::RIGHT_TRIGGER;
const LS: u16 = Pad::LEFT_THUMB;
const RS: u16 = Pad::RIGHT_THUMB;
const X: u16 = Pad::X;
const BLACK: u16 = Pad::BLACK;
const WHITE: u16 = Pad::WHITE;

const HEAL: &[u16] = &[UP, DOWN, UP, DOWN, X, X, X];
const GAUGE: &[u16] = &[LEFT, LEFT, LEFT, RIGHT, X];
const SKILL: &[u16] = &[UP, UP, DOWN, DOWN, X, X, LT, RT];
const SCORE: &[u16] = &[RIGHT, RIGHT, RIGHT, LEFT];
const TRIGGERS: &[(usize, u16)] = &[(0, LT | RT)];
const BOTH: &[(usize, u16)] = &[(0, BLACK | WHITE)];
const MENU: &[(usize, u16)] = &[(0, BLACK | RT), (4, 0)];
const MULTIPLIER: &[(usize, u16)] = &[(0, WHITE | RT), (4, 0)];

const CODES: &[Sequence] = &[
    Sequence::new(0, Paused, HEAL),
    Sequence::new(1, Split, HEAL).second(),
    Sequence::new(4, Solo, GAUGE),
    Sequence::new(5, Solo, GAUGE).held(TRIGGERS),
    Sequence::new(6, Paused, SKILL).held(MENU),
    Sequence::new(7, Paused, SKILL).second().held(MENU),
    Sequence::new(8, Solo, SCORE),
    Sequence::new(9, Solo, SCORE).held(BOTH),
    Sequence::new(
        10,
        Items,
        &[
            UP, DOWN, UP, DOWN, X, X, X, LEFT, RIGHT, LEFT, RIGHT, X, X, X,
        ],
    )
    .held(TRIGGERS),
    Sequence::new(11, Items, &[UP, LEFT, DOWN, RIGHT, X, X, X]).held(TRIGGERS),
    Sequence::new(
        12,
        Items,
        &[UP, UP, DOWN, DOWN, LEFT, RIGHT, LEFT, RIGHT, X, X, X],
    )
    .held(&[(0, WHITE | LT | RT), (8, LT | RT)]),
    Sequence::new(13, Title, &[UP, RIGHT, LEFT, DOWN, LT, RT]).held(&[(0, BLACK | WHITE), (4, 0)]),
    Sequence::new(14, Missions, &[WHITE, WHITE, LT, RT, RIGHT, X, LS, RS]),
    Sequence::new(15, Missions, &[RS, LS, LT, RT, WHITE, BLACK]),
    Sequence::new(17, Paused, &[WHITE, WHITE, LT, RT, BLACK, LS, RS]),
    Sequence::new(20, Paused, HEAL).held(MULTIPLIER),
    Sequence::new(21, Paused, HEAL).second().held(MULTIPLIER),
    Sequence::new(23, Title, &[LEFT, RIGHT, LEFT, RIGHT, UP, DOWN, UP, DOWN]).held(BOTH),
    Sequence::new(
        24,
        Title,
        &[
            WHITE,
            UP,
            LEFT,
            DOWN,
            RIGHT,
            LS,
            BLACK,
            X,
            Pad::A,
            Pad::B,
            Pad::Y,
            RS,
            LT,
            RT,
        ],
    ),
    Sequence::new(28, Title, &[UP, DOWN, RIGHT, LEFT, Pad::A, Pad::A, Pad::A]),
    Sequence::new(29, Title, &[WHITE, UP, BLACK, DOWN, LT, RIGHT, RT, LEFT]),
    Sequence::new(30, Title, &[DOWN, X, X, UP, X, X, LEFT, X, X, RIGHT, X, X]).held(TRIGGERS),
];

impl Codes {
    pub(super) fn check(&mut self, mode: u32, flags: u32, inputs: [[u32; 2]; 3]) -> u32 {
        let mut result = 0;
        for code in CODES {
            let index = &mut self.0[code.slot];
            if !code.enabled(mode, flags) {
                *index = 0;
                continue;
            }
            // Title checks run before the shared pad is polled for this tick.
            let [held, pressed] = inputs[if mode == 1 { 2 } else { code.player }];
            if pressed == 0 {
                continue;
            }
            let required = code
                .modifiers
                .iter()
                .rev()
                .find(|(from, _)| *from <= *index)
                .map_or(0, |&(_, buttons)| u32::from(buttons));
            if pressed != u32::from(code.keys[*index])
                || held & required != required
                || held & !(required + pressed) != 0
            {
                *index = 0;
                continue;
            }
            *index += 1;
            if *index == code.keys.len() {
                result |= 1 << code.slot;
                *index = 0;
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn independent_paused_players_and_release_gaps() {
        let mut codes = Codes::default();
        let paused = (1 << 31) | (1 << 26);
        let mut result = 0;
        for &key in HEAL {
            let k = u32::from(key);
            result |= codes.check(3, paused, [[k, k], [k, k], [0, 0]]);
            result |= codes.check(3, paused, [[0; 2]; 3]);
        }
        assert_eq!(result, 3);
        for &key in HEAL {
            let k = u32::from(key);
            assert_eq!(codes.check(3, 1 << 31, [[0, 0], [k, k], [0, 0]]), 0);
        }
    }

    #[test]
    fn title_uses_shared_pad_and_exact_modifiers() {
        let mut codes = Codes::default();
        for extra in [Pad::START, 0] {
            let mut result = 0;
            for (i, k) in [UP, RIGHT, LEFT, DOWN, LT, RT].into_iter().enumerate() {
                let held = if i < 4 { k | BLACK | WHITE | extra } else { k };
                result |= codes.check(1, 0, [[0; 2], [0; 2], [held.into(), k.into()]]);
            }
            assert_eq!(result, if extra == 0 { 1 << 13 } else { 0 });
        }
    }
}
