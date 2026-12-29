use super::{HudData, Projection, Quad, Roster, number, sprite};
use crate::{character::Character, mission::Health, motion::product, player::LockGauge};
use glam::Vec4;

const FLASH: [u8; 4] = [255, 169, 39, 128];
const DARK: [u8; 4] = [0, 0, 0, 128];

fn fade(color: &mut [u8; 4], poison: bool) {
    let minimum = if poison { [0, 80, 0] } else { [32, 0, 0] };
    for (channel, low) in color.iter_mut().zip(minimum) {
        *channel = channel.saturating_sub(12).max(low);
    }
}

fn health_color(poison: bool, alpha: u8) -> [u8; 4] {
    if poison {
        [0, 240, 0, alpha]
    } else {
        [240, 0, 0, alpha]
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct PlayerLife {
    life: f32,
    current: f32,
    maximum: f32,
    last: f32,
    trail: f32,
    trailing: bool,
    delay: u8,
    flash: u8,
    fade_frames: u8,
    blink: u8,
    damage_color: [u8; 4],
    fade_color: [u8; 4],
    color: [u8; 4],
}

impl PlayerLife {
    pub(super) fn new(maximum: f32) -> Self {
        Self {
            life: maximum,
            current: maximum,
            maximum,
            last: maximum,
            trail: maximum,
            trailing: false,
            delay: 0,
            flash: 0,
            fade_frames: 0,
            blink: 0,
            damage_color: DARK,
            fade_color: DARK,
            color: health_color(false, 128),
        }
    }

    pub(super) fn tick(&mut self, health: &Health) {
        let Health {
            current,
            previous,
            maximum,
            status,
        } = *health;
        self.current = current;
        self.maximum = maximum;
        if self.trail < current {
            self.trail = current;
            self.trailing = false;
        } else if self.last != current {
            self.last = current;
            self.trailing = false;
        }
        if !self.trailing && self.trail > current {
            self.delay = 40;
            self.flash = 0;
            self.trailing = true;
        }
        if self.trailing {
            if self.delay != 0 {
                self.delay -= 1;
            } else {
                self.trail -= 1.;
                if self.trail <= current {
                    self.trailing = false;
                }
            }
            self.damage_color = match self.flash {
                0..3 => {
                    self.flash += 1;
                    DARK
                }
                3..19 => {
                    self.flash += 1;
                    self.fade_frames = 255;
                    self.fade_color = FLASH;
                    FLASH
                }
                _ => {
                    let result = self.fade_color;
                    if self.fade_frames != 0 {
                        fade(&mut self.fade_color, status & 0x20 != 0);
                        self.fade_frames -= 1;
                    }
                    result
                }
            };
        }
        if self.trailing && self.trail < 0. {
            self.trail = 0.;
        }
        self.life = if self.life < current {
            if previous != current {
                current
            } else {
                self.life + 1.
            }
        } else if self.life > maximum {
            maximum
        } else {
            current
        };
        if current > 0. {
            let alpha = if current <= 20. {
                if self.blink > 4 {
                    self.blink = 0;
                }
                self.blink += 1;
                if self.blink <= 2 { 128 } else { 80 }
            } else {
                128
            };
            self.color = health_color(status & 0x30 == 0x20, alpha);
        }
    }

    pub(super) fn draw(&self, output: &mut Vec<Quad>) {
        if self.maximum <= 0. {
            return;
        }
        let width = |v| (70.4 / self.maximum * v) as i32 as f32;
        if self.trailing {
            output.push(sprite(
                2,
                [
                    75. + width(self.current).max(0.),
                    193.5,
                    75. + width(self.trail),
                    199.,
                ],
                [154., 22., 154., 22.],
                self.damage_color,
            ));
        }
        if self.current > 0. {
            let w = width(self.life).max(1.);
            output.push(sprite(
                2,
                [75., 193., 75. + w, 199.],
                [4., 98., 4. + w, 109.],
                self.color,
            ));
        }
    }
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Bar {
    id: u16,
    current: u16,
    previous: u16,
    maximum: u16,
    poison: bool,
    duration: u16,
    delay: u8,
    alpha: u8,
    damage_color: [u8; 4],
    fade_color: [u8; 4],
}

impl Bar {
    fn tick(&mut self) {
        if self.duration < 8 {
            self.alpha = (self.duration << 4) as u8;
        }
        self.duration -= 1;
        if self.current >= self.previous {
            self.previous = self.current;
            return;
        }
        if self.delay >= 37 {
            self.damage_color = DARK;
            self.delay -= 1;
        } else if self.delay >= 21 {
            self.damage_color = FLASH;
            self.fade_color = FLASH;
            self.delay -= 1;
        } else {
            if self.delay != 0 {
                self.delay -= 1;
            } else {
                self.previous -= 1;
            }
            self.damage_color = self.fade_color;
            self.damage_color[3] = self.alpha;
            fade(&mut self.fade_color, self.poison);
        }
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Enemies {
    requested: Vec<Bar>,
    visible: Vec<Bar>,
}

impl Enemies {
    pub(super) fn request(&mut self, id: u16, actor: &Character, reset: bool) {
        if self.requested.len() >= 10 {
            return;
        }
        let alive = actor.life >= 1.;
        let bar = Bar {
            id,
            current: if alive { actor.life as i32 as u16 } else { 0 },
            previous: if reset {
                actor.life
            } else {
                actor.previous_life
            } as i32 as u16,
            maximum: actor.maximum_life as i32 as u16,
            poison: actor.poison_flags & 3 != 0,
            duration: if alive { 360 } else { 180 },
            delay: 40,
            alpha: 128,
            damage_color: [0; 4],
            fade_color: [0; 4],
        };
        if let Some(slot) = self.requested.iter_mut().find(|slot| slot.id == id) {
            *slot = bar;
        } else {
            self.requested.push(bar);
        }
    }

    pub(super) fn tick(&mut self, show: bool) {
        let mut next: Vec<_> = self.requested.drain(..).rev().take(5).collect();
        let new_count = next.len();
        for &old in &self.visible {
            if next.len() >= 5 {
                break;
            }
            if old.duration == 0 {
                continue;
            }
            if let Some(slot) = next[..new_count].iter_mut().find(|slot| slot.id == old.id) {
                if slot.previous != 0 {
                    slot.previous = old.previous;
                }
            } else {
                next.push(old);
            }
        }
        self.visible = next;
        if show {
            for bar in &mut self.visible {
                bar.tick();
            }
        }
    }

    pub(super) fn draw(&self, data: &HudData, output: &mut Vec<Quad>) {
        for (i, bar) in self.visible.iter().enumerate() {
            let x = 8. + 100. * i as f32;
            output.push(sprite(
                2,
                [x + 10., 21., x + 82., 26.],
                [22.; 4],
                [0, 0, 0, bar.alpha],
            ));
            output.push(sprite(
                2,
                [x, 13., x + 89., 29.],
                [0., 128., 111., 159.],
                [128, 128, 128, bar.alpha],
            ));
        }
        for (i, bar) in self.visible.iter().enumerate() {
            let x = 8. + 100. * i as f32;
            let width =
                |n: u16| ((71. / f32::from(bar.maximum) * f32::from(n)) as i32).max(1) as f32;
            if bar.current != bar.previous {
                output.push(sprite(
                    2,
                    [x + 11., 22., x + 11. + width(bar.previous), 26.],
                    [22.; 4],
                    bar.damage_color,
                ));
            }
            if bar.current > 0 {
                let w = width(bar.current);
                output.push(sprite(
                    2,
                    [x + 10., 21., x + 10. + w, 26.],
                    [6., 116., 6. + w, 125.],
                    health_color(bar.poison, bar.alpha),
                ));
            }
            number(
                output,
                data,
                [x as i32 + 64, 24],
                i32::from(bar.current),
                false,
                [255, 255, 255, 128],
            );
        }
    }
}

pub(super) fn lock(
    data: &HudData,
    gauge: &LockGauge,
    roster: &Roster,
    projection: &Projection,
    layout: super::Layout,
    output: &mut Vec<Quad>,
) {
    let Some(enemy) = gauge
        .target
        .and_then(|id| roster.get(id.checked_sub(0x100)?))
    else {
        return;
    };
    if gauge.alpha == 0 || gauge.maximum_life <= 0. {
        return;
    }
    let projection = Projection {
        matrix: product(projection.matrix, gauge.matrix),
        ..*projection
    };
    let Some(p) = projection.project(Vec4::from(data.lock_point).truncate()) else {
        return;
    };
    let first = output.len();
    let x = (p.x * 16.) as i32 - 0x7000;
    let y = (p.y * 16.) as i32 - 0x7900;
    output.push(sprite(
        2,
        [x - 300, y - 20, x + 330, y + 60].map(|n| n as f32 / 16.),
        [32., 64., 111., 79.],
        [128, 128, 128, gauge.alpha],
    ));
    let width = (546. / gauge.maximum_life * gauge.life) as i32;
    let color = if enemy.unit.actor.poison_flags & 3 != 0 {
        [0, 32, 0, gauge.alpha]
    } else {
        [96, 0, 0, gauge.alpha]
    };
    output.push(sprite(
        2,
        [x - 254, y, x - 254 + width, y + 44].map(|n| n as f32 / 16.),
        [154., 22., 154., 22.],
        color,
    ));
    layout.place(&mut output[first..], [x as f32 / 16., y as f32 / 16.], 0.);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poison_flash_keeps_the_old_width_for_forty_ticks() {
        let mut bar = PlayerLife::new(100.);
        let health = Health {
            current: 20.,
            previous: 100.,
            maximum: 100.,
            status: 0x20,
        };
        let mut output = Vec::new();
        for tick in 1..=41 {
            bar.tick(&health);
            output.clear();
            bar.draw(&mut output);
            assert_eq!(output[0].xy[0], [89., 193.5]);
            assert_eq!(output[0].xy[1][0], if tick <= 40 { 145. } else { 144. });
            if tick <= 3 {
                assert_eq!(output[0].color[0], DARK);
            }
            if (4..=20).contains(&tick) {
                assert_eq!(output[0].color[0], FLASH);
            }
            if tick == 41 {
                assert_eq!(output[0].color[0], [3, 80, 0, 128]);
            }
            let alpha = if (tick - 1) % 5 < 2 { 128 } else { 80 };
            assert_eq!(output[1].color[0], [0, 240, 0, alpha]);
        }
    }

    #[test]
    fn enemy_bars_preserve_an_old_trail_but_only_look_at_five_requests() {
        let mut bars = Enemies::default();
        let mut enemy = Character {
            life: 52.,
            maximum_life: 100.,
            previous_life: 80.,
            ..Default::default()
        };
        bars.request(8, &enemy, false);
        bars.tick(true);
        enemy.previous_life = 52.;
        enemy.life = 27.;
        bars.request(8, &enemy, false);
        bars.tick(false);
        assert_eq!(bars.visible[0].previous, 80);
        assert_eq!(bars.visible[0].duration, 360);
        for id in (3..=8).rev() {
            bars.request(id, &enemy, false);
        }
        bars.tick(true);
        assert_eq!(
            bars.visible.iter().map(|b| b.id).collect::<Vec<_>>(),
            [3, 4, 5, 6, 7]
        );
        enemy.life = 0.9;
        bars.request(4, &enemy, true);
        bars.tick(true);
        assert_eq!(bars.visible[0].previous, 0);
        assert_eq!(bars.visible[0].duration, 179);
    }
}
