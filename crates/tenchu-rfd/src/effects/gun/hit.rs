//! Gun impacts schedule smoke before the sparks and leave the flash until last.
use super::*;
use crate::effects::impact::{self, Style};

pub(crate) fn start<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    origin: Vector,
    body: bool,
) -> Result<()> {
    host.gunfire.push(crate::Gunfire::Impact {
        position: Vec3::from_slice(&origin),
        body,
    });
    let [smoke, sparks, flash] = [
        pair(op::StepGunHitSmoke, op::DrawGunHitSmoke),
        pair(op::StepGunHitSparks, op::DrawGunHitSparks),
        pair(op::StepGunHitFlash, op::DrawGunHitFlash),
    ];
    schedule(
        host,
        ram,
        *b"GunH",
        23000,
        smoke,
        &Cloud5 {
            origin,
            timer: 45,
            ..Cloud5::zeroed()
        },
    )?;
    impact::gun_sparks(host, ram, origin, sparks)?;
    schedule(
        host,
        ram,
        *b"GunH",
        23000,
        flash,
        &Cloud10 {
            origin,
            timer: 30,
            ..Cloud10::zeroed()
        },
    )
}

impl Cloud10 {
    fn advance_hit(&mut self, rng: &mut Random) {
        for i in 0..10 {
            match self.phase[i] {
                0 => {
                    self.point[i] = add(self.origin, scatter(rng, 6.));
                    self.velocity[i] = [
                        (rng.unit() - 0.5) * 0.5,
                        rng.unit() - 0.8,
                        (rng.unit() - 0.5) * 0.5,
                        0.,
                    ];
                    self.life[i] = rng.below(20) as i16;
                    self.tile[i] = rng.below(4) as i16;
                    self.alpha[i] = (self.life[i] * 10 + 40) as u8;
                    self.radius[i] = rng.unit() * 10. + f32::from(self.timer) / 2.;
                    self.phase[i] = 1;
                }
                1 => {
                    self.velocity[i][1] -= 0.1;
                    self.point[i] = add(self.point[i], self.velocity[i]);
                    if self.life[i] == 0 && self.timer > 20 {
                        self.phase[i] = 0;
                    }
                    age(&mut self.life[i], &mut self.tile[i], 5);
                    if self.alpha[i] >= 10 {
                        self.alpha[i] -= 10;
                    }
                    if self.radius[i] >= 2. {
                        self.radius[i] -= 1.;
                    }
                }
                _ => {}
            }
        }
    }
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    scene: &Scene,
    id: u32,
    kind: u32,
    update: bool,
) -> Result<bool> {
    let frame = scene.frame;
    let address = id
        + match kind {
            0 => 32 + offset_of!(Cloud5, timer) as u32,
            1 => impact::SPARK_TIMER,
            2 => 32 + offset_of!(Cloud10, timer) as u32,
            _ => unreachable!(),
        };
    let timer = ram.read::<i16>(address)?;
    if update && (scene.end || timer == 0) {
        Tasks::destroy(ram, id)?;
        return Ok(false);
    }
    match kind {
        0 => {
            let mut smoke: Cloud5 = ram.read(id + 32)?;
            if update {
                smoke.advance(&mut host.rng, true);
                ram.write(id + 32, bytes_of(&smoke))?;
            }
            frame.draw_views(ram, |view| smoke.draw(view, Style::HitSmoke))?;
        }
        1 => impact::step_gun_sparks(host, ram, id, frame, update.then_some(timer))?,
        2 => {
            let mut flash: Cloud10 = ram.read(id + 32)?;
            if update {
                flash.advance_hit(&mut host.rng);
                ram.write(id + 32, bytes_of(&flash))?;
            }
            frame.draw_views(ram, |view| flash.draw(view, Style::HitFlash))?;
        }
        _ => unreachable!(),
    }
    if update {
        ram.write(address, bytes_of(&timer.wrapping_sub(1)))?;
    }
    Ok(kind == 1)
}
