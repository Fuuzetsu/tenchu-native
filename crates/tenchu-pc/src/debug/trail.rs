use super::{Debug, overlay::Builder};
use glam::Vec3;
use std::collections::VecDeque;

fn sample(trail: &mut VecDeque<Vec3>, position: Vec3) {
    if trail.len() == 1800 {
        trail.pop_front();
    }
    trail.push_back(position);
}

impl Debug {
    pub(crate) fn clear_trail(&mut self) {
        self.trail.clear();
        self.partner_trail.clear();
        self.last_tick = 0;
    }

    pub(crate) fn record_trail(&mut self, tick: u64, position: Vec3) {
        self.record_trails(tick, position, None);
    }

    pub(crate) fn record_trails(&mut self, tick: u64, position: Vec3, partner: Option<Vec3>) {
        if self.last_tick == tick {
            return;
        }
        if tick < self.last_tick {
            self.clear_trail();
        }
        self.last_tick = tick;
        sample(&mut self.trail, position);
        if let Some(second) = partner {
            sample(&mut self.partner_trail, second);
        } else {
            self.partner_trail.clear();
        }
    }

    pub(crate) fn draw_trail(&self, lines: &mut Builder) {
        if !self.show_trail {
            return;
        }
        for (path, color) in [
            (&self.trail, [1., 0.85, 0.2]),
            (&self.partner_trail, [0.8, 0.45, 1.]),
        ] {
            for (a, b) in path.iter().zip(path.iter().skip(1)) {
                if a.distance_squared(*b) < 4000.0f32.powi(2) {
                    lines.line(*a - Vec3::Y * 20.0, *b - Vec3::Y * 20.0, color);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_partner_rejoins_without_a_line_across_the_scene() {
        let mut d = Debug::default();
        for tick in 1..=2000 {
            d.record_trails(tick, Vec3::X, Some(Vec3::Y * tick as f32));
        }
        assert_eq!(d.partner_trail.front(), Some(&(Vec3::Y * 201.)));
        d.record_trails(2001, Vec3::X, None);
        d.record_trails(2002, Vec3::X, Some(Vec3::Z));
        assert_eq!(d.partner_trail, [Vec3::Z]);
        assert_eq!(d.trail.len(), 1800);
        d.record_trails(77, Vec3::Y, Some(Vec3::X));
        assert_eq!(d.partner_trail, [Vec3::X]);
        assert_eq!(d.trail, [Vec3::Y]);
    }

    #[test]
    fn trail_is_bounded_and_discards_the_future_after_rewinding() {
        let mut debug = Debug::default();
        for tick in 1..=3600 {
            let position = Vec3::X * tick as f32;
            debug.record_trail(tick, position);
            debug.record_trail(tick, position + Vec3::Z);
        }
        assert_eq!(debug.trail.len(), 1800);
        assert_eq!(debug.trail.front(), Some(&(Vec3::X * 1801.0)));
        assert_eq!(debug.trail.back(), Some(&(Vec3::X * 3600.0)));
        debug.record_trail(30, Vec3::Z);
        assert_eq!(debug.trail.iter().copied().collect::<Vec<_>>(), [Vec3::Z]);
        debug.clear_trail();
        assert!(debug.trail.is_empty());
        debug.record_trail(30, Vec3::X);
        assert_eq!(debug.trail.back(), Some(&Vec3::X));
    }
}
