//! Collision cylinders follow the animated model. World Y grows downward,
//! so heights are negative and the cylinder's origin is at the bottom.
use crate::{host::Memory, model};
use bytemuck::bytes_of;
use tenchu_assets::Result;

const MODEL: u32 = 160;
const POSITION: u32 = MODEL + 112;
const MIN: u32 = MODEL + 256;
const MAX: u32 = MODEL + 272;
const STAGE: u32 = 600;
const LOW: u32 = 0x20000000;
const CEILING: u32 = 0x08000000;

pub(crate) fn base(ram: &Memory<'_>, a: u32) -> Result<f32> {
    let y = ram.read::<f32>(a + POSITION + 4)?;
    let kind = ram.read::<u32>(a + 816)?;
    if ram.read::<u8>(kind)? == 103 {
        let bottom = ram.read::<f32>(a + MAX + 4)?;
        if bottom > y && ram.read::<u32>(a + 800)? & LOW == 0 {
            return Ok(bottom);
        }
    }
    Ok(y)
}

fn offset(ram: &Memory<'_>, a: u32, p: &mut [f32; 4]) -> Result<()> {
    let from = ram.read::<[f32; 3]>(a + 648)?;
    let to = ram.read::<[f32; 4]>(a + 664)?;
    for i in 0..3 {
        p[i] -= from[i];
        p[i] += to[i];
    }
    p[3] = to[3];
    Ok(())
}

struct Cylinder {
    state: u32,
    animation: u32,
    action: u32,
    radius: f32,
    height: f32,
    min: [f32; 3],
    max: [f32; 3],
}

impl Cylinder {
    fn position(&self, ram: &Memory<'_>, a: u32, anchored: bool) -> Result<[f32; 4]> {
        let mut p;
        if anchored && (self.state & 4 == 0 || self.animation == 60) {
            p = model::joint_point(ram, a + MODEL, 1)?;
            offset(ram, a, &mut p)?;
            p[1] = if self.state & CEILING != 0 {
                self.min[1] + 60.
            } else if self.state & 0x204 != 0 {
                self.max[1]
            } else {
                base(ram, a)?
            };
        } else {
            p = ram.read(a + POSITION)?;
            if self.state & 0x204 != 0 {
                p[1] = self.max[1];
            }
        }
        p[3] = if anchored {
            1.
        } else {
            ram.read(a + STAGE + 12)?
        };
        Ok(p)
    }

    fn height(&self, ram: &Memory<'_>, a: u32, y: f32) -> Result<f32> {
        let span = self.min[1] - y;
        Ok(if self.state & 4 != 0 {
            model::joint_point(ram, a + MODEL, 10)?[1] - y
        } else if self.state & CEILING != 0 {
            -60.
        } else if self.state & 0x80000000 != 0 {
            -90.
        } else if self.state & LOW != 0 {
            -50.
        } else if self.state & 0x2001020 != 0 {
            if span > -60. { -60. } else { span }
        } else if self.state & 0x200 == 0 {
            if ram.read::<u16>(a + MODEL + 216)? == 23
                && self.action == 18
                && (matches!(self.animation, 174 | 176)
                    || (self.animation == 175 && ram.read::<i32>(a + MODEL + 96)? < 120))
            {
                -90.
            } else {
                span
            }
        } else if ram.read::<i16>(a + 132)? == 5100 {
            -80.
        } else if matches!(self.animation, 63 | 69) {
            self.height
        } else if span > -110. {
            -110.
        } else {
            span
        })
    }

    fn radius(&self) -> f32 {
        if self.state & 4 != 0 {
            return if self.animation == 60 {
                self.radius
            } else {
                self.radius * 0.6
            };
        }
        if self.state & 32 != 0 || self.state & 0x888680 == 0 || matches!(self.action, 20 | 28) {
            return self.radius;
        }
        let x = (self.min[0] - self.max[0]).abs();
        let z = (self.min[2] - self.max[2]).abs();
        let radius = if x > z { x } else { z } * 0.5;
        if radius < self.radius {
            self.radius
        } else if radius > self.height * -0.5 {
            self.height * -0.5
        } else {
            radius
        }
    }
}

pub(crate) fn update(ram: &mut Memory<'_>, a: u32) -> Result<()> {
    let kind = ram.read::<u32>(a + 816)?;
    let anchored = ram.read::<u32>(a + 796)? & 16 != 0;
    if matches!(ram.read::<u8>(kind + 1)?, 41 | 55..=57) {
        let mut p = model::joint_point(ram, a + MODEL, 10)?;
        if anchored {
            let y = p[1];
            offset(ram, a, &mut p)?;
            p[1] = y;
        }
        return ram.write(a + STAGE, bytes_of(&p));
    }
    let [radius, height] = ram.read(kind + 36)?;
    let body = Cylinder {
        state: ram.read(a + 800)?,
        animation: ram.read(a + 792)?,
        action: ram.read(a + 808)?,
        radius,
        height,
        min: ram.read(a + MIN)?,
        max: ram.read(a + MAX)?,
    };
    let p = body.position(ram, a, anchored)?;
    ram.write(a + STAGE, bytes_of(&p))?;
    let height = body.height(ram, a, p[1])?;
    ram.write(a + 64, bytes_of(&[body.radius(), height]))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ceiling_shrink_and_animation_exceptions_override_bounds() -> Result<()> {
        let mut body = Cylinder {
            state: 0x80,
            animation: 175,
            action: 18,
            radius: 40.,
            height: -140.,
            min: [0., -120., 0.],
            max: [175., 0., 50.],
        };
        let mut ram = Memory(&mut [0; 1024]);
        let a = 64;
        ram.write(a + MODEL + 216, bytes_of(&23u16))?;
        ram.write(a + MODEL + 96, bytes_of(&119u32))?;
        assert_eq!(body.height(&ram, a, 0.)?, -90.);
        ram.write(a + MODEL + 96, bytes_of(&120u32))?;
        assert_eq!(body.height(&ram, a, 0.)?, -120.);
        assert_eq!(body.radius(), 70.);
        body.action = 28;
        assert_eq!(body.radius(), 40.);
        body.state = CEILING | LOW;
        assert_eq!(body.height(&ram, a, 0.)?, -60.);
        Ok(())
    }
}
