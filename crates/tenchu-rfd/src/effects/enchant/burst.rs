use super::*;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(super) struct Burst {
    center: Vector,
    time: i16,
    pad: i16,
    flash: Flash,
    dust: Dust,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Flash {
    angle: f32,
    speed: f32,
    radius: f32,
    alpha: u8,
    gap: u8,
    life: i16,
    phase: i16,
    tail: i16,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Dust {
    position: [Vector; 30],
    velocity: [Vector; 30],
    radius: [f32; 30],
    alpha: [u8; 30],
    life: [i16; 30],
    phase: [i16; 30],
    tail: i16,
}

impl Flash {
    fn advance(&mut self, rng: &mut Random) {
        if self.phase == 0 {
            self.speed = (rng.unit() - 0.5) * 0.6;
            self.life = 40;
            self.phase = 1;
        } else {
            self.angle = wrap(self.angle + self.speed);
            self.radius += 2.;
            self.alpha = (self.life * 2) as u8;
            if self.life != 0 {
                self.life -= 1;
            }
        }
    }
    fn draw(&self, view: &mut View, center: Vector) {
        if self.alpha == 0 || self.phase == 0 || self.life == 0 {
            return;
        }
        let x = self.angle.cos() * self.radius;
        let y = self.angle.sin() * self.radius;
        let vertices = std::array::from_fn(|i| Vertex {
            x: [-x, y, -y, x][i],
            y: [-y, -x, x, y][i],
            u: [128.5, 191.5][i % 2] / 256.,
            v: [128.5, 191.5][i / 2] / 256.,
        });
        view.billboard(
            Vec3::from_slice(&center),
            vertices,
            (u32::from(self.alpha) << 24) | 0x804040,
            Material::Add(2),
        );
    }
}

impl Dust {
    fn advance(&mut self, rng: &mut Random, center: Vector) {
        for i in 0..30 {
            match self.phase[i] {
                0 => {
                    let mut delta = scatter(rng, 20.);
                    delta[3] = 1.;
                    self.position[i] = add(center, delta);
                    self.velocity[i] = scale(delta, 0.5);
                    self.radius[i] = rng.unit() * 5. + 2.;
                    self.life[i] = (rng.below(30) + 30) as i16;
                    self.phase[i] = 1;
                }
                1 => {
                    self.velocity[i] = scale(self.velocity[i], 0.95);
                    self.position[i] = add(self.position[i], self.velocity[i]);
                    self.alpha[i] = (self.life[i] * 2) as u8;
                    if self.life[i] != 0 {
                        self.life[i] -= 1;
                    } else {
                        self.phase[i] = 2;
                    }
                }
                _ => {}
            }
        }
    }

    fn draw(&self, view: &mut View) {
        // The game tests the addresses of the phase and life arrays.
        // Expired particles still enter the queue with zero alpha.
        for i in 0..30 {
            let r = self.radius[i];
            let vertices = std::array::from_fn(|j| Vertex {
                x: [-r, r][j % 2],
                y: [-r, r][j / 2],
                u: [224.5, 255.5][j % 2] / 256.,
                v: [64.5, 95.5][j / 2] / 256.,
            });
            view.billboard(
                Vec3::from_slice(&self.position[i]),
                vertices,
                (u32::from(self.alpha[i]) << 24) | 0x804040,
                Material::Add(6),
            );
        }
    }
}

pub(super) fn start(ram: &mut Memory<'_>, id: u32, center: Vector) -> Result<()> {
    ram.write(
        id + HEADER,
        bytes_of(&Burst {
            center,
            time: 60,
            ..Burst::zeroed()
        }),
    )
}

pub(super) fn frame(
    ram: &mut Memory<'_>,
    rng: &mut Random,
    id: u32,
    frame: Frame,
    flags: u32,
) -> Result<()> {
    let mut burst: Burst = ram.read(id + HEADER)?;
    if flags & UPDATE != 0 {
        if flags & END != 0 || burst.time == 0 {
            return Tasks::destroy(ram, id);
        }
        burst.time -= 1;
        burst.flash.advance(rng);
        burst.dust.advance(rng, burst.center);
        ram.write(id + HEADER, bytes_of(&burst))?;
    }
    frame.draw_views(ram, |view| {
        burst.flash.draw(view, burst.center);
        burst.dust.draw(view);
    })
}
