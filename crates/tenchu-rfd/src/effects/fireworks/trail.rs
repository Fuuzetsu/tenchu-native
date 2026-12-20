use super::*;
use draw::{color, glow, streak};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Puff {
    position: Vector,
    angle: f32,
    size: f32,
    alpha: f32,
    life: f32,
    phase: i32,
    unused: i32,
    delay: i32,
    reserved: i32,
}

pub(crate) fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    position: Vector,
    duration: i32,
) -> Result<u32> {
    let mut effect = Firework {
        position,
        end: position,
        duration,
        count: ((duration >> 2) + 1) as u16,
        alpha: 220.,
        size: 300.,
        scale: 0.8,
        angle: host.rng.unit() * PI,
        ..Firework::zeroed()
    };
    let id = effect.schedule(host, ram, op::StepTrailPuffs, op::DrawTrailPuffs)?;
    for (i, addr) in effect.slots().enumerate() {
        let p = Puff {
            delay: (i as i32) << 2,
            angle: host.rng.unit() * PI,
            size: 10.,
            alpha: 48.,
            life: 90.,
            ..Puff::zeroed()
        };
        ram.write(addr, bytes_of(&p))?;
    }
    Ok(id)
}

impl Firework {
    fn launch(&mut self, ram: &mut Memory<'_>) -> Result<()> {
        if self.phase == 0 {
            self.start = [128.; 4];
            self.mid[1] = -50.;
            self.phase = 1;
        }
        if self.phase == 1 {
            for addr in self.slots() {
                let mut p = ram.read::<Puff>(addr)?;
                if p.phase == 0 {
                    p.delay -= 1;
                    if p.delay < 0 {
                        p.phase = 1;
                        p.position = self.position;
                    }
                    ram.write(addr, bytes_of(&p))?;
                }
            }
            self.duration -= 1;
            if self.duration < -1 {
                self.duration = 0;
                self.phase = 2;
            }
        }
        Ok(())
    }
    fn rise(&mut self) {
        self.angle = wrap(self.angle + 0.13962634);
        self.position[1] += self.mid[1];
        self.age += 1;
        if self.age > 16 {
            self.end[1] += self.mid[1];
        } else {
            self.size *= self.scale;
        }
        self.mid[1] += 0.2383;
        self.start[3] *= 0.99999;
    }

    pub(super) fn puffs<S>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        views: &mut [View],
        selected: usize,
        update: bool,
    ) -> Result<bool> {
        if update {
            self.launch(ram)?;
        }
        let mut live = false;
        let mut cursor = self.particles;
        // Once the rocket stops, the source leaves the tint unset. Adjacent
        // burst and trail callbacks share the previous spark tail in the portable build.
        let mut tint = std::mem::take(&mut host.spark_tail);
        let camera = views[selected].camera;
        let inverse = views[selected].inverse_camera();
        for screen in 0..views.len() {
            let advance = update && screen == 0;
            views[screen].camera = camera;
            views[screen].world = inverse;
            if self.duration != 0 {
                if advance {
                    self.rise();
                }
                glow(
                    &mut views[screen],
                    self.position,
                    self.size * 3.,
                    self.angle,
                    color(self.start),
                    false,
                );
                let mut ends = [self.position, self.end];
                ends[0][3] = 20.;
                ends[1][3] = 1.;
                tint = self.start;
                let mut tail = tint;
                tail[3] = 0.;
                streak(&mut views[selected], ends, [tint, tail]);
            }
            // The cursor spans both views. A rejected puff retries the
            // same record on the next iteration, even on the same screen.
            for _ in 0..self.count {
                let mut puff = ram.read::<Puff>(cursor)?;
                match puff.phase {
                    0 => live = true,
                    1 => {
                        if advance {
                            puff.angle = wrap(puff.angle + host.rng.unit() * 4.5 * 0.017453292);
                            puff.position[1] -= 0.217;
                            puff.size *= 1.0459;
                            puff.alpha *= 0.9767;
                            puff.life -= 1.;
                            ram.write(cursor, bytes_of(&puff))?;
                        }
                        let shade = (puff.alpha as u32 & 0xfe) << 23 | 0x707070;
                        if !glow(
                            &mut views[screen],
                            puff.position,
                            puff.size * 2.,
                            puff.angle,
                            shade,
                            true,
                        ) {
                            continue;
                        }
                        if puff.life > 1. {
                            live = true;
                        } else {
                            puff.phase += 1;
                            ram.write(cursor, bytes_of(&puff))?;
                        }
                    }
                    _ => {}
                }
                cursor += 48;
            }
            tint = self.light(&mut host.lights, tint, 0.3, 1000.);
        }
        Ok(live)
    }
}
