use super::Rolls;

impl Rolls<'_> {
    fn bowgun_side(&mut self) -> u32 {
        if self.random.draw((self.timer)()) & 1 != 0 {
            0x2040
        } else {
            0x8040
        }
    }

    fn break_direction(&mut self, left: i32, right: i32) -> u32 {
        let roll = self.roll();
        if roll < left {
            0x8080
        } else if roll < right {
            0x2080
        } else {
            0x4080
        }
    }

    pub(super) fn paired(
        &mut self,
        i: usize,
        hits: i16,
        message: u8,
        movement: &mut i16,
    ) -> Option<u32> {
        if matches!(i, 0..=2 | 8) {
            match message {
                3 | 6 => {
                    *movement = 1;
                    return Some(self.break_direction(10, 20));
                }
                1 | 2 | 4 | 5 => {
                    *movement = 0;
                    return Some(self.break_direction(30, 60));
                }
                _ => (),
            }
        }
        Some(match i {
            0 => self.chance(80, 0x80),
            1 => match self.roll() {
                ..60 => 0x80,
                60..80 => 0x4040,
                _ => self.bowgun_side(),
            },
            2 | 8 if hits & 2 != 0 => 0x80,
            2 => match self.roll() {
                ..40 => 0x80,
                40..70 => 0x4040,
                _ => self.bowgun_side(),
            },
            5 | 10 | 11 => self.chance(70, 0x80),
            6 | 7 => 0x80,
            8 => {
                if self.roll() < 60 {
                    0x80
                } else {
                    self.step()
                }
            }
            _ => return None,
        })
    }

    pub(super) fn solo(&mut self, phase: i16, i: usize, hits: i16, motion: i32) -> Option<u32> {
        Some(match (phase, i) {
            (_, 0) => 0x80,
            (3, 1) => match self.roll() {
                ..50 => 0x80,
                50..80 => 0x4080,
                _ => self.bowgun_side(),
            },
            (3, 2) if hits & 6 == 0 && self.roll() < 70 => 0x4040,
            (3, 2) => match self.roll() {
                ..50 => 0x80,
                50..70 => 0x4080,
                _ => 0x4040,
            },
            (3, 5) => {
                if self.roll() < 50 {
                    0x80
                } else {
                    0x4080
                }
            }
            (3, 6) => self.chance(80, 0x80),
            (3, 15) => self.chance(50, 0x4080),
            (13, 1) => {
                if self.roll() < 50 {
                    0x80
                } else {
                    self.bowgun_side()
                }
            }
            (13, 2) => {
                if self.roll() < 70 {
                    self.bowgun_side()
                } else {
                    0x4040
                }
            }
            (13, 7) => self.chance(70, 0x80),
            (13 | 23, 8) => self.chance(60, 0x80),
            (13, 9) | (23, 13) => {
                if self.roll() < 70 {
                    0x80
                } else {
                    0x4080
                }
            }
            (13, 10) => match self.roll() {
                ..40 => 0x80,
                40..80 => 0x4040,
                _ => 0,
            },
            (13, 11) => match self.roll() {
                ..50 => 0x80,
                50..90 => 0x4080,
                _ => 0,
            },
            (13, 15) if motion == 0x66 => self.chance(80, 0x4080),
            (13, 15) => self.chance(60, 0x80),
            (23, 1) => {
                if self.roll() < 60 {
                    0x80
                } else {
                    self.bowgun_side()
                }
            }
            (23, 2) => self.bowgun_side(),
            (23, 10) => match self.roll() {
                ..20 => 0x80,
                20..40 => 0x4040,
                _ => self.bowgun_side(),
            },
            (23, 11) if motion == 0x66 => match self.roll() {
                ..40 => 0x80,
                40..80 => 0x4080,
                _ => 0,
            },
            (23, 9 | 11 | 12 | 15) => 0x80,
            (23, 14) => {
                if self.roll() < 40 {
                    0x80
                } else {
                    0x4080
                }
            }
            _ => return None,
        })
    }
}
