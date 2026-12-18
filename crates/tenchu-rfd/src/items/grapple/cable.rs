//! The curved cable ends on the hook model. The taut cable includes the
//! last full step even if it is already beyond the hook.
use super::*;
use crate::{effects::Frame, host::op, math::wrap};
use std::f32::consts::{FRAC_PI_2, PI};

fn pulse(frame: i32) -> f32 {
    ((frame % 30) * 12) as f32 / 180. * PI
}

pub(super) fn bend(p: &mut Vec3, yaw: f32, side: f32, sag: f32) {
    let angle = wrap(yaw + FRAC_PI_2);
    p.x -= angle.sin() * side;
    p.z -= angle.cos() * side;
    p.y += sag;
}

impl Cable {
    fn curved(
        &self,
        mut base: Vec3,
        step: Vec3,
        head: Vec3,
        yaw: f32,
        ripple: Option<u8>,
    ) -> Vec<Vec3> {
        let mut path = vec![base];
        let mut side_step = self.duration / 2. * self.side_decay;
        let mut vertical_step = self.duration / 2. * self.vertical_decay;
        let (mut side, mut sag) = (0., 0.);
        for i in 0..self.points - 2 {
            base += step;
            side_step -= self.side_decay;
            side -= side_step;
            vertical_step -= self.vertical_decay;
            sag -= vertical_step;
            if let Some(phase) = ripple {
                let frame = i32::from(self.wave_frame) + i32::from(i);
                side -= pulse(frame).sin() * self.side_ripple;
                sag -= pulse(frame + i32::from(phase)).cos() * self.vertical_ripple;
            }
            let mut p = base;
            bend(&mut p, yaw, side, sag);
            path.push(p);
        }
        path.push(head);
        path
    }

    fn loose(&self, start_y: f32, mut base: Vec3, step: Vec3, yaw: f32) -> Result<Vec<Vec3>> {
        let mut path = Vec::new();
        let mut p = base;
        while start_y >= base.y {
            path.push(p);
            let y = base.y;
            base -= step;
            if base.y <= y {
                return Err("RFD loose grapple cannot reach its origin".into());
            }
            p = base;
            let phase = pulse(i32::from(self.wave_frame) + path.len() as i32 - 1);
            bend(
                &mut p,
                yaw,
                phase.sin() * self.side_decay,
                phase.cos() * self.vertical_decay,
            );
        }
        Ok(path)
    }

    fn tight(&self, mut start: Vec3, head: Vec3) -> Vec<Vec3> {
        let diff = head - start;
        let step = normalize(diff) * self.speed;
        let length = if step.y != 0. {
            diff.y / step.y
        } else if step.x != 0. {
            diff.x / step.x
        } else if step.z != 0. {
            diff.z / step.z
        } else {
            return Vec::new();
        };
        let mut path = Vec::new();
        for _ in 0..=(length as i32).wrapping_add(1) {
            path.push(start);
            start += step;
        }
        path
    }
}

pub(crate) fn draw(ram: &mut Memory<'_>, op: u32, [item, hook, frame, _]: [u32; 4]) -> Result<()> {
    let frame: Frame = ram.read(frame)?;
    let cable: Cable = ram.read(hook + CABLE)?;
    let path = if op == op::TightGrapple {
        let owner = ram.read::<u32>(item + OWNER)?;
        let start = model::joint_point(ram, owner + 160, 9)?;
        ram.write(hook + LAUNCH, bytes_of(&start))?;
        let head = Vec3::from_array(ram.read(hook + HEAD)?);
        let path = cable.tight(Vec3::from_slice(&start), head);
        if path.is_empty() {
            return Ok(());
        }
        path
    } else {
        if cable.points <= 1 {
            return Ok(());
        }
        let start = Vec3::from_array(ram.read(hook + LAUNCH)?);
        let head = Vec3::from_array(ram.read(item + HEAD)?);
        let yaw = ram.read(item + ROTATION + 4)?;
        let step = Vec3::from_array(ram.read(item + STEP)?);
        let curved = op == op::CurvedGrapple;
        let path = if curved {
            let ripple = if ram.read::<i8>(hook + MODE)? == 1 {
                Some(ram.read(hook + MODE + 1)?)
            } else {
                None
            };
            cable.curved(start, step, head, yaw, ripple)
        } else {
            cable.loose(start.y, head, step, yaw)?
        };
        let wave = cable.wave_frame.wrapping_add(if curved { 1 } else { -3 });
        ram.write(hook + CABLE + 46, bytes_of(&wave))?;
        path
    };
    // The loose variant counts only the final vertex after the loop.
    let count = if op == op::LooseGrapple {
        1
    } else {
        path.len() as u32
    };
    frame.draw_views(ram, |view| view.trail(&path, count))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tight_cable_extends_a_step_past_an_exact_multiple() {
        let cable = Cable {
            speed: 30.,
            ..Default::default()
        };
        let start = Vec3::new(10., 5., 0.);
        let end = start + 60. * Vec3::Z;
        assert_eq!(
            cable.tight(start, end),
            [start, start + 30. * Vec3::Z, end, end + 30. * Vec3::Z]
        );
        assert!(cable.tight(start, start).is_empty());
    }
}
