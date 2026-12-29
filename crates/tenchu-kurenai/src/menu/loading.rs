use super::{Art, Blend, Hero, Quad, sprite};

#[derive(Default)]
pub struct Loading {
    alpha: i16,
    letters: [i16; 8],
    active: usize,
    delta: i16,
    pulse: i16,
    frame: u8,
    fading: bool,
}

impl Loading {
    /// game/direct.c starts the fade only after a fully lit frame.
    pub fn tick(&mut self, player_created: bool) {
        if self.fading {
            self.alpha = (self.alpha - 4).max(0);
            for a in &mut self.letters {
                *a = (*a - 13).max(0);
            }
        } else if self.alpha < 128 {
            self.alpha += 2;
            self.frame = 0;
            self.delta = 13;
            self.pulse = 5;
        } else {
            let last = &mut self.letters[7];
            *last += self.pulse;
            if !(0..=128).contains(last) {
                *last = (*last).clamp(0, 128);
                self.pulse = -self.pulse;
            }
            let letter = &mut self.letters[self.active];
            *letter += self.delta;
            if *letter > 128 {
                *letter = 128;
                self.delta = -13;
            } else if *letter < 0 {
                *letter = 0;
                self.delta = 13;
                self.active = (self.active + 1) % 7;
            }
            self.fading = player_created;
        }
        self.frame = (self.frame + 1) % 48;
    }

    pub fn draw(&self, art: &Art, hero: Hero) -> Vec<Quad> {
        let color = |alpha: i16| [128, 128, 128, alpha as u8];
        let mut out = Vec::with_capacity(12);
        out.push(Quad::rect(
            art.page(8),
            [0., 0., 512., 224.],
            [0., 0., 511., 447.],
            color(self.alpha),
            Blend::Alpha,
        ));
        let page = art.page(12);
        let mut layer = |i: usize, alpha| {
            let s = art.selector[i];
            out.push(sprite(page, s, s.pos, color(alpha)));
        };
        layer(0, self.alpha);
        layer(1, self.alpha);
        for (i, alpha) in self.letters.into_iter().enumerate() {
            layer(2 + i, alpha);
        }
        layer(
            10 + 12 * hero as usize + usize::from(self.frame / 4),
            self.alpha,
        );
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runner_waits_for_full_alpha_then_letters_pulse_independently() {
        let mut screen = Loading::default();
        for _ in 0..64 {
            screen.tick(false);
        }
        assert_eq!(
            (screen.alpha, screen.frame, screen.letters),
            (128, 1, [0; 8])
        );
        for _ in 0..20 {
            screen.tick(false);
        }
        assert_eq!(
            (screen.frame, screen.letters),
            (21, [0, 0, 0, 0, 0, 0, 0, 100])
        );
        screen.tick(true);
        assert_eq!((screen.letters[1], screen.letters[7]), (13, 105));
        screen.tick(true);
        assert_eq!(
            (screen.alpha, screen.letters[1], screen.letters[7]),
            (124, 0, 92)
        );
    }
}
