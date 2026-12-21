use crate::math::Position;

#[derive(Clone, Debug, Default)]
pub struct Exposure {
    pub daylight: u16,
    pub penalty: u16,
    pub lit: u16,
    pub lights: Vec<(Position, i32)>,
}

impl Exposure {
    pub fn adjust(&self, base: u16, observer: Position, player: Position) -> u16 {
        if base == 0 || self.daylight == 0 && self.lit == 0 && self.penalty == 0 {
            return base;
        }
        let illuminated = self.lit > self.daylight
            && self.lights.iter().any(|&(light, radius)| {
                [observer, player].into_iter().any(|p| {
                    let d = |i: usize| i64::from(p[i]) - i64::from(light[i]);
                    (0..3).map(|i| d(i) * d(i)).sum::<i64>() <= i64::from(radius).pow(2)
                })
            });
        let bonus = if illuminated { self.lit } else { self.daylight };
        let scale = (100 + u32::from(bonus)).saturating_sub(u32::from(self.penalty));
        ((u32::from(base) * scale + 50) / 100).min(u32::from(u16::MAX)) as u16
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn either_end_in_lamp_range_gets_one_bonus_and_preserves_blindness() {
        let lamp = Exposure {
            lit: 10,
            lights: vec![(Position::default(), 500)],
            ..Default::default()
        };
        let inside = Position::new(300, 400, 0);
        let outside = Position::new(300, 400, 1);
        assert_eq!(lamp.adjust(100, outside, outside), 100);
        assert_eq!(lamp.adjust(100, inside, outside), 110);
        assert_eq!(lamp.adjust(100, outside, inside), 110);
        assert_eq!(lamp.adjust(100, inside, inside), 110);
        assert_eq!(lamp.adjust(0, inside, inside), 0);
    }
}
