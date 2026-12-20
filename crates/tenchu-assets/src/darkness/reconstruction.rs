//! Disc-backed high resolution text, maps and effects. These atlases can
//! contain colour keys and independent alpha masks, even where RGB is black.
use super::artwork::valid_id;
use crate::Result;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Filter {
    Ink,
    Smooth,
}

pub fn validate(rules: &BTreeMap<String, Filter>, occupied: impl Fn(&str) -> bool) -> Result<()> {
    for id in rules.keys() {
        if !valid_id(id) || occupied(id) {
            return Err(format!("Invalid or repeated RFD reconstruction {id}"));
        }
    }
    Ok(())
}

impl Filter {
    /// Quarter-texel Catmull-Rom interpolation, bounded by the two endpoints
    /// so adjacent letters cannot ring into a blank area. Bias ink towards
    /// the nearer texel to keep one-pixel strokes legible after filtering.
    fn quarter(self, outer: u8, near: u8, far: u8, other: u8) -> u8 {
        let bias = match self {
            Self::Ink => 8,
            Self::Smooth => 0,
        };
        let [a, b, c, d] = [outer, near, far, other].map(i32::from);
        let value = (-9 * a + (111 + bias) * b + (29 - bias) * c - 3 * d + 64) >> 7;
        value.clamp(b.min(c), b.max(c)) as u8
    }

    /// Double one axis, with the first and last samples extended at the
    /// border. The second pass treats an entire RGBA row as one sample.
    fn expand(self, input: &[u8], stride: usize, out: &mut [u8]) {
        let end = input.len() - stride;
        for (i, pair) in out.chunks_exact_mut(stride * 2).enumerate() {
            let b = i * stride;
            let a = b.saturating_sub(stride);
            let c = (b + stride).min(end);
            let prev = a.saturating_sub(stride);
            let next = (c + stride).min(end);
            let (left, right) = pair.split_at_mut(stride);
            for j in 0..stride {
                left[j] = self.quarter(input[c + j], input[b + j], input[a + j], input[prev + j]);
                right[j] = self.quarter(input[a + j], input[b + j], input[c + j], input[next + j]);
            }
        }
    }

    pub fn upscale(self, [width, height]: [u32; 2], pixels: &[u8]) -> Option<Vec<u8>> {
        if !(1..=2048).contains(&width)
            || !(1..=2048).contains(&height)
            || pixels.len() != width as usize * height as usize * 4
        {
            return None;
        }
        let stride = width as usize * 4;
        let mut rows = vec![0; pixels.len() * 2];
        for (line, dest) in pixels
            .chunks_exact(stride)
            .zip(rows.chunks_exact_mut(stride * 2))
        {
            self.expand(line, 4, dest);
        }
        let mut result = vec![0; rows.len() * 2];
        self.expand(&rows, stride * 2, &mut result);
        Some(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ink_keeps_narrow_strokes_and_cannot_bleed_into_the_next_sprite() {
        let src = [0, 0, 255, 0, 0].map(|a| [45, 55, 65, a]).concat();
        let ink = Filter::Ink.upscale([5, 1], &src).unwrap();
        let soft = Filter::Smooth.upscale([5, 1], &src).unwrap();
        let stroke = |rgba: &[u8]| rgba.chunks_exact(4).map(|p| p[3]).collect::<Vec<_>>();
        assert_eq!(&stroke(&soft)[..10], &[0, 0, 0, 58, 221, 221, 58, 0, 0, 0]);
        assert_eq!(&stroke(&ink)[..10], &[0, 0, 0, 42, 237, 237, 42, 0, 0, 0]);
        assert_eq!(&ink[..40], &ink[40..]);
        assert!(ink.chunks_exact(4).all(|p| p[..3] == [45, 55, 65]));
    }

    #[test]
    fn soft_light_preserves_uniform_partial_coverage_and_gradient_direction() {
        let src = [0, 64, 128, 192, 255]
            .map(|v| [v, 255 - v, 0, 123])
            .concat();
        let light = Filter::Smooth.upscale([1, 5], &src).unwrap();
        assert!(light.chunks_exact(4).all(|p| p[2..] == [0, 123]));
        let reds: Vec<_> = light.chunks_exact(8).map(|row| row[0]).collect();
        assert_eq!(&reds[3..7], &[80, 112, 144, 176]);
        assert!(reds.windows(2).all(|w| w[0] <= w[1]));
        assert!(Filter::Smooth.upscale([1, 6], &src).is_none());
    }
}
