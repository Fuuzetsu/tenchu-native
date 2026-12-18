//! Projectile and trap trails share an eight-frame history. The first
//! draw advances the clock without recording a pair of vertices.
use super::{Frame, View, tag};
use crate::{
    host::Memory,
    math::{self, Matrix},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

type Pair = [[f32; 4]; 2];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Trail {
    edge: Pair,
    history: [Pair; 8],
    colors: Pair,
    frame: i32,
    unused: [u32; 3],
}
pub(crate) const SIZE: u32 = size_of::<Trail>() as u32;

pub(crate) fn start(ram: &mut Memory<'_>, at: u32, edge: Pair, colors: Pair) -> Result<()> {
    ram.write(at + std::mem::offset_of!(Trail, frame) as u32, &[0; 4])?;
    ram.write(at, bytes_of(&edge))?;
    ram.write(
        at + std::mem::offset_of!(Trail, colors) as u32,
        bytes_of(&colors),
    )
}

pub(crate) fn initialize(ram: &mut Memory<'_>, at: u32, addresses: u32) -> Result<()> {
    let [from, to, a, b] = ram.read::<[u32; 4]>(addresses)?;
    start(
        ram,
        at,
        [ram.read(from)?, ram.read(to)?],
        [ram.read(a)?, ram.read(b)?],
    )
}

impl Trail {
    fn color(&self, t: f32) -> u32 {
        let [start, end] = self.colors;
        let [r, g, b, a] = std::array::from_fn::<_, 4, _>(|i| {
            let c = if t <= 0. {
                start[i]
            } else {
                start[i] * (1. - t) + end[i] * t
            };
            c as i32 as u32
        });
        (a << 24) | (b << 16) | (g << 8) | r
    }

    fn draw(&self, view: &mut View) {
        let depth = math::transform(&view.camera, [0., 0., 0., 1.])[2];
        let start = view.solid_header(tag::SOLID_STRIP, depth);
        let count = self.frame.min(8);
        let step = 1. / count as f32;
        let mut t = 0.;
        for i in 0..count {
            let color = self.color(t);
            t += step;
            for [x, y, z, _] in self.history[((self.frame - i) & 7) as usize] {
                view.words
                    .extend([x.to_bits(), (-y).to_bits(), z.to_bits(), color]);
            }
        }
        view.words.push((count + count) as u32);
        view.words[start] = (view.words.len() - start) as u32;
    }
}

pub(crate) fn draw(
    ram: &mut Memory<'_>,
    [address, transform, context, projection]: [u32; 4],
) -> Result<()> {
    let (frame, paused) = {
        let frame: Frame = ram.read(context)?;
        let paused = ram.read::<u32>(context + size_of::<Frame>() as u32)? != 0;
        (frame, paused)
    };
    let mut trail: Trail = ram.read(address)?;
    if trail.frame != 0 {
        let matrix: Matrix = ram.read(transform)?;
        ram.write(projection, bytes_of(&matrix))?;
        trail.history[(trail.frame & 7) as usize] = trail.edge.map(|p| math::transform(&matrix, p));
        frame.draw_views(ram, |view| trail.draw(view))?;
    }
    if !paused {
        trail.frame = trail.frame.wrapping_add(1);
    }
    ram.write(address, bytes_of(&trail))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn newest_pair_precedes_the_previous_ring_and_the_tail_never_reaches_zero() {
        let mut trail = Trail {
            frame: 8,
            colors: [[32., 32., 32., 128.], [32., 32., 32., 0.]],
            ..Trail::zeroed()
        };
        trail.history[0][0][0] = 25.;
        trail.history[7][0][0] = 15.;
        let mut view = View::new(math::IDENTITY, math::IDENTITY);
        trail.draw(&mut view);
        assert_eq!(view.words[21], 25f32.to_bits());
        assert_eq!(view.words[29], 15f32.to_bits());
        assert_eq!(view.words[24], 0x80202020);
        assert_eq!(view.words[84], 0x10202020);
        assert_eq!(view.words[85], 16);
    }
}
