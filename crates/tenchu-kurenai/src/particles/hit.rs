//! Character strikes, gun smoke, incendiaries and the flash task.
use super::{Animation, Effects, Particle, Step, Vec3};
use crate::{math::normalized, random::khaos};

impl Effects {
    pub(crate) fn hit(&mut self, kind: u16, actor: usize, position: Vec3, angles: Vec3) {
        let (owner, layers): (Option<usize>, &[u16]) = match kind {
            60 => (Some(actor), &[15, 16, 17]),
            61 | 62 => (Some(actor), &[18, 19]),
            64 => {
                self.ignite(actor);
                return;
            }
            65 => (Some(actor), &[57, 58, 56]),
            66 => (Some(actor), &[59]),
            67 => (Some(actor), &[60]),
            71 => (Some(actor), &[282, 283]),
            72 => (Some(actor), &[338, 339]),
            96 => (Some(actor), &[85]),
            89..=95 | 97 | 102 => return self.status(kind, actor, position, angles),
            109 => (None, &[84]),
            110 => (Some(actor), &[148]),
            111 => (Some(actor), &[149]),
            113..=115 | 117 => {
                self.blast(position, super::Blast::Create(actor));
                return;
            }
            116 => (None, &[155, 156, 157]),
            120 => (Some(actor), &[150, 151, 152, 153]),
            121 => (Some(actor), &[155, 156, 157]),
            122 => (Some(actor), &[158, 159, 160, 161]),
            123 => {
                self.arrow_explosion(position);
                return;
            }
            128 => (None, &[184, 183, 182, 181, 209]),
            129 => (None, &[185, 186, 206]),
            132 => (None, &[232, 232, 232, 193]),
            159 => (Some(actor), &[229, 230, 231]),
            165 => {
                self.kill_spark = false;
                self.create(237, Some(actor), position, Vec3::ZERO)
                    .bone_index = 18;
                return;
            }
            _ => return,
        };
        let direction = if matches!(kind, 72 | 116) {
            Vec3::ZERO
        } else {
            angles
        };
        for &layer in layers {
            let task = self.create(layer, owner, position, direction);
            if kind == 159 {
                task.bone_index = 6;
            }
        }
        if matches!(kind, 120 | 122) {
            let layer = if kind == 120 { 154 } else { 162 };
            for index in 0..10 {
                self.create(layer, owner, position, direction).argument = index;
            }
        }
    }

    // Each set of three tasks starts from the same seed, then follows
    // its own visibility-dependent path through Khaos.
    pub(crate) fn firecracker(
        &mut self,
        position: Vec3,
        angles: Vec3,
        mut seed: impl FnMut() -> u32,
    ) {
        for _ in 0..3 {
            let start = seed();
            for layer in [189, 190, 205] {
                let a = self.create(layer, None, position, angles);
                let mut state = start;
                a.velocity = Vec3::new(
                    (khaos(&mut state) - 0.5) * 10.,
                    0.,
                    (khaos(&mut state) - 0.5) * 10.,
                );
                a.firecracker = Some((position, state));
            }
        }
    }
}

impl Animation {
    pub(super) fn prepare_hit(&mut self, ctx: &mut Step, index: usize, particle: &mut Particle) {
        match self.kind {
            54 | 282 if index == 0 => ctx.light(self.position, [2.4, 2.4, 2.], 50.),
            56 | 185 => ctx.fade.start(
                ctx.recipes[self.kind as usize].duration[1],
                0x20000001,
                0xffffff,
            ),
            150 | 153 | 154 | 158 | 161 | 162 => {
                let speed = match self.kind {
                    150 | 158 => 3.,
                    153 | 161 => 5.,
                    _ => 80. * (f32::from(self.argument) + 1.),
                };
                self.direction = normalized(self.direction) * speed;
                self.rotation = super::rotation(self.direction);
                if matches!(self.kind, 154 | 162) {
                    particle.position += self.direction;
                } else {
                    particle.velocity += self.direction;
                }
            }
            254 | 255 => particle.color[3] = 0,
            232 => {
                particle.color[3] = 0;
                particle.acceleration.y *=
                    1. - index as f32 / ctx.recipes[self.kind as usize].count as f32;
            }
            _ => (),
        }
    }

    pub(super) fn drift(&mut self) {
        if let Some((home, seed)) = &mut self.firecracker {
            self.velocity.x += khaos(seed) - 0.5;
            self.velocity.z += khaos(seed) - 0.5;
            self.velocity += normalized(*home - self.position) * 0.1;
            self.velocity *= 0.98;
            self.position += self.velocity;
        }
    }
}
