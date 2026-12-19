use super::*;
use crate::math::wrap;
use std::f32::consts::PI;

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Piece {
    position: [f32; 2],
    velocity: [f32; 2],
    angle: f32,
    spin: f32,
    size: f32,
    alpha: u8,
    tile: i16,
    life: i16,
    active: bool,
}

impl Piece {
    fn step(&mut self, [x, y]: [f32; 2], remaining: i16, rng: &mut Random) {
        if !self.active {
            let dx = (rng.unit() - 0.5) * 2.;
            let dy = rng.unit() - 0.7;
            self.velocity = [dx, dy];
            self.position = [x + dx * 4., y + dy * 4.];
            self.angle = (rng.unit() - 0.5) * PI;
            self.spin = (rng.unit() - 0.5) * 0.5;
            self.life = rng.below(30) as i16;
            self.size = 20.;
            self.alpha = (self.life * 8) as u8;
            self.tile = rng.below(4) as i16;
            self.active = true;
            return;
        }
        self.velocity[0] *= 0.95;
        self.velocity[1] *= 0.95;
        self.velocity[1] -= 0.1;
        self.position[0] += self.velocity[0];
        self.position[1] += self.velocity[1];
        self.angle = wrap(self.angle + self.spin);
        if self.life != 0 {
            self.life -= 1;
        } else if remaining >= 30 {
            self.active = false;
        }
        self.size -= 0.4;
        if self.alpha >= 8 {
            self.alpha -= 8;
        }
        if self.life % 6 == 0 {
            self.tile = (self.tile + 1) & 3;
        }
    }

    fn packet(&self, scale: f32) -> TexturedPacket {
        let x = fixed(self.position[0]) + 0x6c00;
        let y = fixed(self.position[1] * scale) + 0x7900;
        let c = fixed(self.angle.cos() * self.size);
        let s = fixed(self.angle.sin() * self.size);
        // Vertical offsets are truncated again after the field scale.
        let cy = (c as f32 * scale) as i32;
        let sy = (s as f32 * scale) as i32;
        let u = self.tile * 512 + 8;
        let mut packet = TexturedPacket::rectangle(
            [0; 4],
            [u, 1544, u + 496, 2040],
            0xffffff,
            (u32::from(self.alpha) << 24) | 0x808080,
        );
        packet.position = [
            [x - c, y - sy],
            [x + s, y - cy],
            [x - s, y + cy],
            [x + c, y + sy],
        ]
        .map(|[px, py]| [px, py, 0xffffff, 0]);
        packet
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Fragments([Piece; 30]);

impl Fragments {
    pub(super) fn step(&mut self, origin: [f32; 2], remaining: i16, rng: &mut Random) {
        for piece in &mut self.0 {
            piece.step(origin, remaining, rng);
        }
    }

    pub(super) fn draw(&self, queue: &mut Queue, scale: f32) -> Result<()> {
        queue.select(6)?;
        queue.blend = Blend::Translucent;
        for (index, piece) in self.0.iter().enumerate() {
            if index == 15 {
                queue.blend = Blend::Additive;
            }
            queue.textured(&piece.packet(scale), false);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zero_life_respawns_only_at_the_start_of_the_drop() {
        let mut rng = Random(7);
        let mut piece = Piece {
            active: true,
            life: 1,
            tile: 3,
            ..Piece::default()
        };
        piece.step([0.; 2], 32, &mut rng);
        assert!(piece.active);
        assert_eq!(piece.tile, 0);
        piece.step([0.; 2], 31, &mut rng);
        assert!(!piece.active);
        assert_eq!(rng.0, 7);
        piece.step([0.; 2], 30, &mut rng);
        assert!(piece.active);
        assert_ne!(rng.0, 7);
        piece.life = 0;
        piece.step([0.; 2], 29, &mut rng);
        assert!(piece.active);
    }
}
