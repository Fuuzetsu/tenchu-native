use std::f32::consts::FRAC_PI_2;
use tenchu_assets::kurenai::ui::{Blend, Quad, TECHNIQUE};

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Name {
    frames: u8,
    row: i16,
    segments: u8,
    threshold: [i16; 5],
}

impl Name {
    pub(super) fn new(technique: u16, definition: u16) -> Self {
        const ROWS: [i16; 12] = [128, 32, 64, 0, 160, 96, -1, -1, -1, -1, 224, 192];
        const SEGMENTS: [[u8; 8]; 2] = [[4, 3, 4, 3, 5, 3, 3, 4], [3, 3, 2, 3, 2, 3, 3, 4]];
        let row = ROWS.get(usize::from(technique)).copied().unwrap_or(0);
        let segments = if row == -1 {
            3
        } else {
            SEGMENTS[usize::from(definition & 1)][(row / 32) as usize]
        };
        Self {
            frames: 150,
            row,
            segments,
            threshold: [128; 5],
        }
    }

    pub(super) fn tick(&mut self, held: bool) -> bool {
        if self.frames == 0 || held {
            return false;
        }
        self.frames -= 1;
        // A negative value survives until draw. Only one segment changes per tick.
        if let Some(t) = self.threshold.iter_mut().find(|t| **t > 0) {
            *t -= i16::from(self.segments);
        } else {
            self.threshold[4] = 0;
        }
        true
    }

    pub(super) fn draw(&self, index: usize, out: &mut Vec<Quad>) {
        if self.frames == 150 || self.row == -1 {
            return;
        }
        let edges: &[i16] = match self.segments {
            3 => &[-128, -32, 32, 128],
            4 => &[-128, -48, 0, 48, 128],
            5 => &[-128, -58, -18, 22, 62, 128],
            _ => &[-128, 0, 128],
        };
        let vertical = self.row > 160;
        let (s, c) = if vertical {
            FRAC_PI_2.sin_cos()
        } else {
            (0., 1.)
        };
        let [cx, cy] = if vertical { [436., 112.] } else { [256., 168.] };
        let fixed = |v: f32| (v * 16.) as i32 as f32 / 16.;
        for (i, edge) in edges.windows(2).enumerate() {
            let [l, r] = [f32::from(edge[0]), f32::from(edge[1])];
            // The five-part row has a 66-pixel final segment sampling 64 texels.
            let span = if self.segments == 5 {
                [69., 40., 40., 40., 64.][i]
            } else {
                r - l - 1.
            };
            let u = l + 128.5;
            let v = f32::from(self.row) + 0.5;
            let mut q = Quad::rect(
                TECHNIQUE[index],
                [l, -16., r, 16.],
                [u, v, u + span, v + 31.],
                [128; 4],
                Blend::AlphaTest(self.threshold[i].max(0) as u8),
            );
            q.xy = q.xy.map(|[x, y]| {
                [
                    fixed(1792. + (c * x - s * y) + cx) - 1792.,
                    fixed(1936. + (s * x + c * y) / 2. + cy) - 1936.,
                ]
            });
            out.push(q);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plaque_reveals_unequal_segments_then_waits_for_the_last_tick() {
        let mut n = Name::new(0, 0);
        let mut out = Vec::new();
        n.draw(0, &mut out);
        assert!(out.is_empty());
        for _ in 0..26 {
            assert!(n.tick(false));
        }
        n.draw(0, &mut out);
        assert_eq!(out.len(), 5);
        assert_eq!(n.threshold, [-2, 128, 128, 128, 128]);
        assert_eq!(out[0].blend, Blend::AlphaTest(0));
        assert!(out[1].blend.cutoff() > 1.);
        assert_eq!(out[4].xy[0], [318., 160.]);
        assert_eq!(out[4].xy[3], [384., 176.]);
        assert_eq!(out[4].uv[3], [254.5, 159.5]);
        assert!(n.tick(false));
        assert_eq!(n.threshold[1], 123);
        for _ in 27..150 {
            assert!(n.tick(false));
        }
        assert!(!n.tick(false));
    }

    #[test]
    fn vertical_double_kill_uses_partner_page_and_rotates_before_field_halving() {
        let mut n = Name::new(10, 1);
        let mut out = Vec::new();
        assert!(n.tick(false));
        n.draw(1, &mut out);
        assert_eq!(out.len(), 4);
        assert_eq!(out[0].slot(), Some(202));
        assert_eq!(out[0].xy[0], [452., 48.]);
        assert_eq!(out[3].xy[3], [420., 176.]);
        assert_eq!(out[0].uv[0], [0.5, 224.5]);
        assert!(!n.tick(true));
    }
}
