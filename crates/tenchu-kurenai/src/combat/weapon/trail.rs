//! weaponTask priority 9300. Keep the eight transformed pairs in the
//! task even when the model is out of view or a host frame is skipped.
use super::{Mount, Segment, Weapon};
use glam::Vec3;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(super) struct Trail {
    points: [Segment; 8],
    index: u8,
    count: i16,
    // weaponSplineTaskPause sees the old strip and the incremented count.
    drawn: Option<i16>,
    alpha: f32,
    frames: i16,
}

impl Trail {
    pub(super) fn new(definition: &Weapon) -> Self {
        Self {
            points: [Segment {
                start: Vec3::from(definition.start),
                end: Vec3::from(definition.end),
            }; 8],
            index: 0,
            count: 0,
            drawn: None,
            alpha: 0.,
            frames: 0,
        }
    }

    pub(super) fn tick(&mut self, segment: Segment, on: bool, total_count: u32) {
        self.points[usize::from(self.index & 7)] = segment;
        self.index = self.index.wrapping_add(1) & 7;
        if on {
            self.alpha = 220.;
            if total_count & 1 != 0 {
                self.frames = self.frames.wrapping_add(1);
            }
        } else {
            self.alpha *= 0.85;
            if self.alpha == 0. {
                self.frames = 0;
            }
        }
        self.drawn = None;
        if self.alpha == 0. || !on && self.count <= 0 {
            return;
        }
        if !on {
            // A count of one goes to -1 for the attempted draw, then
            // back to zero. Two goes to zero, then back to one.
            self.count -= 2;
        }
        if on || self.count > 0 {
            self.drawn = Some(self.count);
        }
        if self.count < 7 {
            self.count += 1;
        }
    }

    fn sample(&self, paused: bool) -> Option<(i16, [Segment; 8])> {
        let count = self.drawn?;
        let points = std::array::from_fn(|i| {
            let n = i.min(count as usize);
            self.points[(usize::from(self.index) + 15 - n) & 7]
        });
        Some((if paused { self.count } else { count }, points))
    }
}

impl Mount {
    pub(super) fn tracing(&self, flags: u16) -> bool {
        match self.hand {
            1 => flags & 2 != 0,
            2 => flags & 4 != 0,
            _ => false,
        }
    }

    pub(crate) fn trail(&self, resource: u16, paused: bool) -> Option<(i16, [Segment; 8])> {
        if paused && !self.visible {
            return None;
        }
        let (count, mut points) = self.trail.as_ref()?.sample(paused)?;
        for p in &mut points {
            let width = p.end - p.start;
            match resource {
                0..=4 => p.end = p.start + width * 1.2,
                5..=9 => p.end = p.start + width * 1.6,
                _ if matches!(self.kind, 2 | 4 | 23) => p.start += width * 0.5,
                _ => (),
            }
        }
        Some((count, points))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blade_wraps_holds_and_tapers_on_signed_history() {
        let mut t = Trail::new(&Weapon::default());
        let step = |x: i16| Segment {
            start: Vec3::X * f32::from(x),
            end: Vec3::Y,
        };
        for x in 0..12 {
            t.tick(step(x), true, x as u32);
            let count = x.min(7);
            assert_eq!(t.sample(false).unwrap().0, count);
            assert_eq!(t.sample(true).unwrap().0, (count + 1).min(7));
        }
        let strip = t.sample(false).unwrap().1;
        assert_eq!(strip.map(|s| s.start.x), [11., 10., 9., 8., 7., 6., 5., 4.]);
        assert_eq!(t.frames, 6);
        t.tick(step(12), false, 12);
        assert_eq!(
            t.sample(false).unwrap().1.map(|s| s.start.x),
            [12., 11., 10., 9., 8., 7., 7., 7.]
        );
        assert_eq!(t.alpha, 187.);
        for x in 13..19 {
            t.tick(step(x), false, x as u32);
        }
        assert!(t.sample(false).is_none());
        assert_eq!(t.count, 0);
    }
}
