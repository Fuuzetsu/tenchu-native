use super::{Blend, HitEvent, HudData, Mission, Quad, fire::Fire, number, sprite};

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Sensor {
    previous: i16,
    status: i16,
    proximity: f32,
    life: i32,
    life_alpha: u8,
    proximity_alpha: u8,
    pulse: bool,
    radius: f32,
    pulse_radius: f32,
    remaining: u8,
    alpha: u8,
    fires: Vec<Fire>,
}

impl Default for Sensor {
    fn default() -> Self {
        Self {
            previous: 2,
            status: 0,
            proximity: 0.,
            life: 0,
            life_alpha: 128,
            proximity_alpha: 128,
            pulse: false,
            radius: 0.,
            pulse_radius: 0.,
            remaining: 0,
            alpha: 0,
            fires: Vec::new(),
        }
    }
}

impl Sensor {
    pub(super) fn tick(&mut self, m: &mut Mission, visible: bool, timer: &mut impl FnMut() -> u16) {
        // Fire has priority 12, so it sees the last priority-13 sensor status.
        self.fires
            .retain_mut(|fire| fire.tick(self.status, &mut m.random, timer));
        let distance = m.master.distance;
        let state = m.master.status;
        let mut scale = 0.;
        let status = if distance < 2000. {
            let value = 100. - 0.05 * distance;
            scale = (value / 100.).max(0.2);
            self.proximity = value.max(1.);
            state
        } else {
            1
        };
        if state & 16 != self.previous & 16 {
            if state & 16 != 0 {
                m.score
                    .start_detection(m.stage_ticks as i32, m.game.cutscene_status);
            } else {
                m.score.end_detection(m.stage_ticks as i32);
            }
        }
        self.previous = state;
        if status != self.status {
            if self.status & 0x14 == 0 && status & 0x14 != 0 {
                self.fires.insert(0, Fire::new());
            }
            self.status = status;
            self.pulse = false;
        }
        if !visible {
            return;
        }
        if status & 1 == 0 {
            if self.pulse {
                self.advance();
            } else {
                if status == 8 && m.game.stage_read_status & 4 == 0 {
                    m.hit_events.push(HitEvent::Rumble {
                        pulse: crate::input::Pulse::Alert,
                        port: 0,
                        small: 120,
                        large: 120,
                        frames: 5,
                    });
                }
                self.start(scale);
            }
        }
        self.numbers(m);
    }

    pub(super) fn pause(&mut self, m: &Mission) {
        for fire in &mut self.fires {
            fire.status = self.status;
        }
        self.numbers(m);
    }

    fn numbers(&mut self, m: &Mission) {
        self.life = m.player_life.current as i32;
        // CockpitNumDisp still fades during a player-only pause.
        if m.game.paused {
            return;
        }
        self.life_alpha = if m.player_life.current > 0. {
            128
        } else {
            self.life_alpha.saturating_sub(8)
        };
        self.proximity_alpha = if self.status & 2 != 0 {
            128
        } else {
            self.proximity_alpha.saturating_sub(16)
        };
    }

    fn start(&mut self, scale: f32) {
        (self.radius, self.pulse_radius, self.remaining, self.alpha) = match self.status {
            2 => (scale * 24., scale * 24., 50, 100),
            4 => (24., 24. * 1.9, 25, 100),
            8 => (24. * 1.3, 24. * 1.3, 25, 100),
            _ => (24. * 1.3, 24. * 1.3 * 2., 16, 128),
        };
        self.pulse = true;
    }

    fn advance(&mut self) {
        match self.status {
            2 => {
                self.pulse_radius += 0.7;
                self.alpha = self.remaining << 1;
            }
            4 => self.alpha = self.remaining << 2,
            8 => {
                self.pulse_radius += 1.2;
                self.alpha = self.remaining << 2;
            }
            _ => {
                self.pulse_radius += match self.remaining {
                    10.. => -5.4,
                    5.. => 0.5,
                    _ => -0.5,
                };
                self.alpha = if self.remaining > 5 {
                    128
                } else {
                    self.remaining * 20
                };
            }
        }
        if self.remaining != 0 {
            self.remaining -= 1;
        } else if self.status & 0x14 == 0 {
            self.pulse = false;
        }
    }

    pub(super) fn draw(&self, data: &HudData, output: &mut Vec<Quad>) {
        for fire in &self.fires {
            fire.draw(output);
        }
        if self.pulse {
            self.draw_pulse(output);
        }
        if self.life_alpha != 0 {
            number(
                output,
                data,
                [122, 200],
                self.life,
                false,
                [128, 128, 128, self.life_alpha],
            );
        }
        if self.proximity_alpha != 0 {
            number(
                output,
                data,
                [43, 201],
                self.proximity as i32,
                true,
                [128, 128, 128, self.proximity_alpha],
            );
        }
    }

    fn draw_pulse(&self, output: &mut Vec<Quad>) {
        let rect = |half: f32, radius: f32| {
            let fixed = |v: f32| (v * 16.) as i32 as f32 / 16.;
            let x = fixed(half);
            let y = fixed(radius * 0.625);
            [42. - x, 196.25 - y, 42. + x, 196.25 + y]
        };
        let u = match self.status {
            2 => 0.5,
            4 => 48.5,
            8 => 96.5,
            16 => 144.5,
            _ => return,
        };
        let glyph = [u, 192.5, u + 47., 255.5];
        if self.status == 8 {
            output.push(sprite(
                2,
                [9., 176.25, 73., 216.25],
                [192.5, 192.5, 255.5, 255.5],
                [16, 16, 16, self.alpha],
            ));
        }
        let shape = match self.status {
            2 => Some((208.5, [64, 128, 64, self.alpha])),
            8 => Some((112.5, [128, 128, 0, self.alpha])),
            _ => None,
        };
        if let Some((u, color)) = shape {
            let xy = rect(self.radius, self.radius);
            let uv = [u, 64.5, u + 47., 111.5];
            output.push(sprite(2, xy, uv, [32, 32, 32, 128]));
            output.push(sprite(2, xy, uv, color));
        }
        output.push(sprite(
            2,
            rect(self.radius * 0.75, self.radius),
            glyph,
            [0, 0, 0, 128],
        ));
        let r = self.pulse_radius * 1.5;
        if let Some((u, mut color)) = shape {
            if self.status == 2 {
                color[3] >>= 1;
            }
            output.push(Quad::rect(
                2,
                rect(r, r),
                [u, 112.5, u + 47., 159.5],
                color,
                Blend::Add,
            ));
        }
        if self.status == 16 {
            output.push(sprite(
                2,
                rect(r * 0.75, r),
                glyph,
                [self.alpha >> 1, 0, 0, self.alpha],
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_sensor_still_scores_and_spawns_fire_on_the_following_tick() {
        let mut sensor = Sensor::default();
        let mut m = Mission::new(0, 0);
        m.master.distance = 1999.;
        m.master.status = 16;
        m.stage_ticks = 54;
        sensor.tick(&mut m, false, &mut || {
            panic!("the new fire task has lower priority")
        });
        assert!(!m.score.undetected);
        assert!(!sensor.pulse);
        assert_eq!(sensor.proximity, 1.);
        let mut count = 0;
        m.stage_ticks = 120;
        m.master.status = 2;
        sensor.tick(&mut m, true, &mut || {
            count += 1;
            0
        });
        assert_eq!(count, 240);
        assert_eq!(m.score.detected, 66);
        assert_eq!(sensor.radius, 4.8);
        m.master.distance = 2000.;
        sensor.tick(&mut m, true, &mut || panic!("first particle update"));
        assert_eq!(sensor.status, 1);
        assert_eq!(sensor.proximity_alpha, 112);
        assert_eq!(sensor.proximity, 1.);
    }
}
