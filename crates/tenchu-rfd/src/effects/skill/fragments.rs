use super::*;
use crate::effects::flare::Camera;

const BATCH: usize = 150;

#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Piece {
    position: Vec3,
    velocity: Vec3,
    angle: f32,
    spin: f32,
    radius: f32,
    tile: i16,
    alpha: u8,
    life: i16,
    active: bool,
}

impl Piece {
    fn start(&mut self, center: Vec3, bright: bool, rng: &mut Random) {
        self.position = center;
        self.position.x += (rng.unit() - 0.5) * 120.;
        self.position.y += rng.unit() * 10. + 35.;
        self.velocity = Vec3::new(
            (rng.unit() - 0.5) * 0.2,
            (rng.unit() - 1.) * 2.,
            (rng.unit() - 0.5) * 0.2,
        );
        if rng.below(50) == 0 {
            self.velocity *= 3.;
        }
        self.angle = (rng.unit() - 0.5) * TAU;
        self.spin = (rng.unit() - 0.5) * 0.05;
        self.life = rng.below(30) as i16;
        self.radius = rng.unit() * 5. + 20.;
        self.tile = rng.below(4) as i16;
        self.alpha = (30 + self.life as u8) * if bright { 2 } else { 1 };
        self.active = true;
    }

    fn step(&mut self, frame: i16, bright: bool, rng: &mut Random) {
        self.velocity.y -= 0.03;
        self.velocity.x += (rng.unit() - 0.5) * 0.1;
        self.velocity.z += (rng.unit() - 0.5) * 0.1;
        self.position += self.velocity;
        self.angle = wrap(self.angle + self.spin);
        if self.life != 0 {
            self.life -= 1;
        }
        self.radius -= 0.5;
        if self.life % 5 == 0 {
            self.tile = (self.tile + 1) % 4;
        }
        self.alpha = if frame < 15 {
            (frame * 30 / 15) as u8
        } else {
            self.alpha.saturating_sub(if bright { 2 } else { 1 })
        };
        self.active = self.life != 0 || frame < 15;
    }

    fn quad(&self) -> [Point; 4] {
        let c = self.angle.cos() * self.radius;
        let s = self.angle.sin() * self.radius;
        let [x, y, z] = self.position.to_array();
        let u = (f32::from(self.tile) * 32. + 0.5) / 256.;
        let right = u + 31. / 256.;
        let top = 160.5 / 256.;
        let bottom = 191.5 / 256.;
        [
            (x - c, -y - s, u, top),
            (x + s, -y - c, right, top),
            (x + c, -y + s, right, bottom),
            (x - s, -y + c, u, bottom),
        ]
        .map(|(x, y, u, v)| Point {
            position: [x, y, z],
            color: (u32::from(self.alpha / 3 * 2) << 24) | 0x73390b,
            uv: [u, v],
        })
    }
}

pub(super) fn update(pieces: &mut [Piece], camera: Camera, frame: i16, rng: &mut Random) {
    let center = crate::terrain::normalize(camera.target - camera.eye) * 100. + camera.eye;
    for (i, piece) in pieces.iter_mut().enumerate() {
        let bright = i < 2 * BATCH;
        if piece.active {
            piece.step(frame, bright, rng);
        } else {
            piece.start(center, bright, rng);
        }
    }
}

pub(super) fn draw(pieces: &[Piece], view: &mut View) {
    view.screen_quad(0, 0xff000000, false);
    // The two middle quarters advance the random sequence but never draw.
    // The batch count includes missing quads, even in an empty packet.
    for (first, tag) in [(0, tag::QUADS), (3 * BATCH, tag::QUADS_ADD)] {
        let start = view.header(0., tag, Some(6), IDENTITY);
        for piece in &pieces[first..first + BATCH] {
            if piece.active && piece.life != 0 {
                view.words
                    .extend_from_slice(bytemuck::cast_slice(&piece.quad()));
            }
        }
        view.words.push(BATCH as u32);
        view.words[start] = (view.words.len() - start) as u32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn omitted_pieces_consume_random_numbers_and_short_batches_keep_their_counts() {
        let camera = Camera {
            eye: Vec3::ZERO,
            target: Vec3::Z,
        };
        let mut rng = Random(1);
        let mut pieces = vec![Piece::default(); 600];
        update(&mut pieces, camera, 795, &mut rng);
        assert_eq!(rng.0, 0x58dda329);
        assert_eq!(pieces[60].life, 0);
        assert!(pieces[60].active);
        let mut view = View::new(IDENTITY, IDENTITY);
        draw(&pieces, &mut view);
        let [_, first, last] = view.offsets[..] else {
            panic!("Expected the screen cover and two fragment batches");
        };
        for (start, emitted) in [(first, 146), (last, 147)] {
            let len = view.words[start as usize];
            assert_eq!(len, 23 + emitted * 24);
            assert_eq!(view.words[(start + len - 1) as usize], 150);
        }
        update(&mut pieces, camera, 794, &mut rng);
        assert!(!pieces[60].active);
        assert_eq!(rng.0, 0x76656519);
    }
}
