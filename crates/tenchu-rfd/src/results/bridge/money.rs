use super::*;
use crate::{items::room::funds, save::Stock};

#[derive(Default)]
pub(super) struct Money {
    phase: u8,
    next: u8,
    delay: i16,
    step: usize,
    items: usize,
    count: usize,
    score: i32,
    equipment: i32,
    picked_up: i32,
    time: i32,
    total: i32,
}

fn time_pay(ticks: i32) -> i32 {
    for (minutes, pay) in [(21, 220), (23, 160), (26, 120), (29, 80), (30, 30)] {
        if ticks < minutes * 3600 {
            return pay;
        }
    }
    0
}

impl Money {
    fn wait(&mut self, delay: i16, next: u8) {
        self.delay = delay;
        self.next = next;
        self.phase = 100;
    }

    pub(super) fn update(&mut self, menu: &mut Screen, host: &mut Host<impl ReadAt>) {
        let carried = &menu.rows[39..];
        match self.phase {
            0 => {
                self.count = carried.iter().take_while(|r| r.item != 0).count();
                self.score = menu.score.total.max(0) * 2;
                self.picked_up = menu.stats.funds as i32;
                self.time = time_pay(menu.score.time);
                host.audio.stereo(52, Some(1), false, [0x3fff; 2]);
                self.wait(30, 1);
            }
            1 => {
                self.total += self.score;
                self.step += 1;
                self.wait(30, 2);
            }
            2 => {
                self.step += 1;
                if self.count > 0 {
                    self.wait(20, 3);
                } else {
                    self.wait(30, 4);
                }
            }
            3 => {
                let value = carried[self.items].value();
                self.equipment += value;
                self.total += value;
                self.items += 1;
                if self.items < self.count {
                    self.wait(10, 3);
                } else {
                    self.wait(30, 4);
                }
            }
            4 => {
                self.total = self.total.wrapping_add(self.picked_up);
                self.step += 1;
                self.wait(30, 5);
            }
            5 => {
                self.total = self.total.wrapping_add(self.time);
                self.step += 1;
                self.wait(30, if menu.master != 0 { 6 } else { 7 });
            }
            6 => {
                self.step += 1;
                self.wait(30, 7);
            }
            7 => {
                menu.ready = true;
                self.phase = 10;
            }
            100 => {
                self.delay -= 1;
                if self.delay <= 0 {
                    self.phase = self.next;
                }
            }
            _ => {}
        }
        if self.phase != 10 && menu.skip {
            self.phase = 7;
            self.step = if menu.master != 0 { 5 } else { 4 };
            self.items = self.count;
            self.equipment = carried[..self.count].iter().map(|v| v.value()).sum();
            self.total = (self.score + self.equipment)
                .wrapping_add(self.picked_up)
                .wrapping_add(self.time);
        }
    }

    pub(super) fn credit(&self, ram: &mut Memory<'_>, address: u32) -> Result<()> {
        let mut stock: Stock = ram.read(address)?;
        stock.funds = stock.funds.wrapping_add(self.total).min(99_999_999);
        ram.write(address, bytes_of(&stock))
    }

    pub(super) fn draw(&self, menu: &Screen, art: &Results, q: &mut Queue) -> Result<()> {
        let label = |q: &mut Queue, i: usize| {
            let i = if i == 5 && menu.region == 3 { 14 } else { i };
            draw::show(q, &Sprite::from_layout(&art.money[i]))
        };
        label(q, 0)?;
        if self.step >= 1 {
            label(q, 6)?;
            funds(q, [473, 98, 12, 24, self.total])?;
        }
        if self.step >= 2 {
            label(q, 1)?;
            if self.count != 0 {
                q.select(3)?;
                for i in 0..self.items {
                    draw::item(i, 156, menu.rows[39 + i], |t| q.sprite(&t));
                }
            } else {
                label(q, 8)?;
            }
            label(q, 7)?;
            funds(q, [473, 124, 12, 24, self.equipment])?;
        }
        if self.step >= 3 {
            label(q, 9)?;
            if self.picked_up != 0 {
                funds(q, [473, 198, 12, 24, self.picked_up])?;
            } else {
                label(q, 10)?;
            }
        }
        if self.step >= 4 {
            label(q, 11)?;
            funds(q, [473, 224, 12, 24, self.time])?;
        }
        if self.step == 5 {
            for i in [12, 13, 2] {
                label(q, i)?;
            }
            for tile in menu.master_item(art) {
                draw::show(q, &tile)?;
            }
        }
        if menu.ready {
            for i in 3..=5 {
                label(q, i)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tesshu_time_pay_drops_on_the_first_tick_of_each_cutoff() {
        for (minute, prior, next) in [
            (21, 220, 160),
            (23, 160, 120),
            (26, 120, 80),
            (29, 80, 30),
            (30, 30, 0),
        ] {
            assert_eq!(time_pay(3600 * minute - 1), prior);
            assert_eq!(time_pay(3600 * minute), next);
        }
    }
}
