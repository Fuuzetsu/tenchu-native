//! Caltrops and the dog whistle share the normal sweep. Only the initial
//! whistle toss applies rate-adjusted drag. The bounces use 0.06 at both rates.
use super::*;
use std::f32::consts::{FRAC_PI_3, FRAC_PI_4, PI};

const SETTLED: u32 = 720;
const PART: u32 = 724;
const SCATTER: u32 = 726;

fn launch(mode: i16, part: i16, yaw: f32, spread: f32) -> (f32, f32) {
    let heading = match mode {
        9 => return (0., 0.),
        8 => yaw,
        1 => wrap(yaw + (2. * FRAC_PI_3 + spread)),
        2 => wrap(yaw + (-2. * FRAC_PI_3 + spread)),
        _ => wrap(yaw + (PI + spread)),
    };
    match part {
        0 => (heading, 1.5),
        1 => (wrap(heading + FRAC_PI_4), 5.),
        2 => (heading, 5.),
        _ => (wrap(heading - FRAC_PI_4), 5.),
    }
}

impl Flight<'_, '_> {
    fn scatter(&mut self, phase: i16) -> Result<()> {
        if phase == 0 {
            let owner = self.read::<u32>(OWNER)?;
            let yaw = self.ram.read::<f32>(owner + 160 + 132)?;
            let mode = self.read::<i16>(SCATTER)?;
            let (heading, speed) = launch(mode, self.read(PART)?, yaw, self.read(HIT_BODY)?);
            if matches!(mode, 1 | 2) {
                let side = wrap(yaw + FRAC_PI_2);
                let distance = if mode == 1 { -20. } else { 20. };
                self.write(
                    POSITION,
                    self.read::<f32>(POSITION)? + side.sin() * distance,
                )?;
                self.write(
                    POSITION + 8,
                    self.read::<f32>(POSITION + 8)? + side.cos() * distance,
                )?;
                self.flags(0, IN_FLIGHT)?;
            }
            let dy = if mode == 5 {
                -10. - self.rng.unit()
            } else {
                0.
            };
            self.start(aim::heading(heading), speed, dy)?;
            self.write(REBOUND, -1f32)?;
            self.write(TIMER, [0i16; 2])?;
        } else if phase == 1 {
            if self.read::<i16>(PART)? == 0 {
                let time = self.read::<i16>(TIME)?;
                self.write(TIME, time.wrapping_add(1))?;
                if time > 10 {
                    self.effects |= CALTROP_SOUND;
                    self.write(PHASE, 2i16)?;
                }
            } else {
                self.write(PHASE, 2i16)?;
            }
        }
        Ok(())
    }

    fn toss_whistle(&mut self) -> Result<()> {
        let owner = self.read::<u32>(OWNER)?;
        let heading = wrap(self.ram.read::<f32>(owner + 52)? + 0.05235988);
        self.write(ROTATION, [0., wrap(heading + FRAC_PI_2)])?;
        self.start(
            aim::heading(heading),
            if self.pal() { 7.2 } else { 6. },
            -9.,
        )?;
        self.write(POST, self.frame.whistle)?;
        self.write(TIMER, [0i16, if self.pal() { 16 } else { 20 }])
    }

    fn small_bounce(&mut self, spike: bool) -> Result<bool> {
        let bouncing = if spike {
            self.rebound(3, 4., -3., 0.4)?
        } else {
            self.rebound(2, if self.pal() { 2.4 } else { 2. }, -2., 0.6)?
        };
        if !bouncing {
            if spike {
                self.write(POSITION, self.read::<[f32; 4]>(HEAD)?)?;
                self.damage_body(0x50000)?;
                self.write(76, 3f32)?;
                self.write(SETTLED, self.read::<i32>(SETTLED)?.wrapping_add(1))?;
            }
            self.write(PHASE, 2i16)?;
        }
        Ok(bouncing)
    }

    pub(super) fn small_item(&mut self, service: u32, phase: i16) -> Result<()> {
        self.effects |= DRAW;
        match service {
            op::ScatterCaltrop => {
                self.scatter(phase)?;
                if self.effects & CALTROP_SOUND != 0 {
                    return Ok(());
                }
            }
            op::BounceCaltrop => {
                if phase == 0 {
                    self.reflect()?;
                }
                self.effects |= PROJECT;
            }
            op::TossWhistle if phase == 0 => self.toss_whistle()?,
            op::LandCaltrop | op::LandWhistle => {
                let spike = service == op::LandCaltrop;
                if phase == 0 && !self.small_bounce(spike)? {
                    return Ok(());
                }
                if matches!(phase, 2 | 3) {
                    if spike {
                        let scatter = action_slot(self.ram, self.item, self.frame.definitions, 1)?;
                        self.check_support(scatter)?;
                    } else {
                        if phase == 2 {
                            self.write(POST, self.frame.empty)?;
                            self.write(TIME, 0i16)?;
                            self.activate(true)?;
                            self.write(PHASE, 3i16)?;
                        }
                        self.stagger(2, 0)?;
                    }
                    return Ok(());
                }
            }
            _ => {}
        }
        self.horizontal(matches!(service, op::TossWhistle | op::ScatterCaltrop))?;
        self.arc(service == op::TossWhistle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lost_support_cancels_spread_and_side_speed() {
        for part in 0..4 {
            assert_eq!(launch(9, part, 1., -0.6), (0., 0.));
        }
    }

    #[test]
    fn mode_eight_keeps_the_part_offset_but_ignores_cluster_yaw() {
        assert_eq!(launch(8, 2, 0., 0.4), (0., 5.));
        assert_eq!(launch(8, 1, PI, -0.2), (wrap(PI + FRAC_PI_4), 5.));
        assert_eq!(launch(8, 3, 0., -0.2), (-FRAC_PI_4, 5.));
    }
}
