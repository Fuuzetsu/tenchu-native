//! The retrieving hook and iron spike share a reel. The active return
//! traces back along the throw. Its redraw uses two fresh sine waves.
use super::*;
use crate::{
    effects::{Frame as Views, flare::angles},
    items::retrieve,
    model::joint_point,
};
use std::f32::consts::TAU;

const ANCHOR: u32 = 696;
const FRAMES: u32 = 712;
const WAVE: u32 = 720;
const SWAY: u32 = 728;
const FREQUENCY: u32 = 736;

fn speed(pal: bool) -> f32 {
    if pal { 57.6 } else { 48. }
}

fn displacement(direction: Vec3, speed: f32, yaw: f32, pal: bool, sway: &mut [f32; 2]) -> Vec3 {
    let mut step = direction * speed;
    let angle = wrap(yaw + FRAC_PI_2);
    let decay = 0.1 * if pal { 1.2 } else { 1. };
    sway[0] -= decay;
    step.x += angle.sin() * sway[0];
    step.z += angle.cos() * sway[0];
    sway[1] -= decay;
    step.y -= sway[1];
    step
}

fn duration(distance: Vec3, step: Vec3) -> f32 {
    // Compare signed components, including ties and zero divisors.
    let axis = if distance.x > distance.z { 0 } else { 2 };
    let axis = if distance.y > distance[axis] { 1 } else { axis };
    distance[axis] / step[axis]
}

impl Flight<'_, '_> {
    fn launch_hook(&mut self, collect: bool) -> Result<()> {
        self.damage_body(4)?;
        self.write(76, 10f32)?;
        self.write(64, [30f32, -50.])?;
        self.register()?;
        let dir = if self.read::<i8>(MODE)? == 6 {
            let owner = self.read::<u32>(OWNER)?;
            let yaw = wrap(self.ram.read(owner + 52)?);
            let dy = if collect && self.ram.read::<i16>(owner + CATEGORY)? == 3 {
                -0.1
            } else {
                0.
            };
            normalize(Vec3::new(-yaw.sin(), dy, -yaw.cos()))
        } else {
            let target = aim::sight(
                self.ram,
                self.motion.stage,
                self.motion.terrain,
                self.item,
                2000.,
                self.frame.spacing,
            )?;
            normalize(Vec3::from_slice(&target) - Vec3::from_array(self.read(POSITION)?))
        };
        self.write(VELOCITY, dir.extend(0.).to_array())?;
        let speed = speed(self.pal());
        let frames = 800. / speed;
        self.write(FRAMES, frames)?;
        self.write(SPEED, speed)?;
        let a = angles(-dir);
        self.write(ROTATION, [a.x, a.y, 0., 0.])?;
        self.write(52, a.y)?;
        self.write(FREQUENCY, TAU / frames)?;
        self.write(WAVE, 0f32)?;
        self.write(SWAY, [2f32, 2.])?;
        self.write(4, self.frame.outgoing)?;
        self.write(PHASE, 1i16)
    }

    fn start_return(&mut self) -> Result<()> {
        let owner = self.read::<u32>(OWNER)?;
        let mut joint = Vec3::from_slice(&joint_point(self.ram, owner + 160, 17)?);
        joint.y = self.read(ANCHOR + 4)?;
        let distance = joint - Vec3::from_array(self.read(HEAD)?);
        let step = normalize(distance) * self.read::<f32>(SPEED)?;
        self.write(STEP, step.extend(0.).to_array())?;
        self.write(FRAMES, duration(distance, step))?;
        self.write(ANCHOR, self.read::<[f32; 4]>(POSITION)?)?;
        if lifetime::register(self.ram, self.actors, self.item, false)? {
            self.effects |= UNREGISTER;
        }
        self.write(4, self.frame.returning)?;
        self.write(PHASE, 1i16)
    }

    fn recall(&mut self) -> Result<()> {
        self.flags(0, BOUNCE)?;
        self.schedule(self.frame.return_hook)
    }

    fn outgoing(&mut self, phase: i16, collect: bool) -> Result<()> {
        match phase {
            0 => self.launch_hook(collect)?,
            1 => {
                self.write(ANCHOR, self.read::<[f32; 4]>(HEAD)?)?;
                self.write(PHASE, 2i16)?;
            }
            _ => {}
        }
        let mut sway = self.read::<[f32; 2]>(SWAY)?;
        let mut step = displacement(
            Vec3::from_array(self.read(VELOCITY)?),
            self.read(SPEED)?,
            self.read(ROTATION + 4)?,
            self.pal(),
            &mut sway,
        );
        self.write(SWAY, sway)?;
        // The 50 Hz launch speed already includes a multiplier.
        if self.pal() {
            step *= 1.2;
        }
        self.write(STEP, step.extend(0.).to_array())?;
        if self.move_by(step, 0.)? != 0 {
            self.recall()?;
        }
        Ok(())
    }

    fn returning(&mut self, phase: i16) -> Result<()> {
        if phase == 0 {
            self.start_return()?;
        }
        if phase == 0 || phase == 1 {
            let delta = self.read::<[f32; 4]>(STEP)?;
            let tip = Vec3::from_array(self.read(ANCHOR)?) + Vec3::from_slice(&delta);
            self.write(ANCHOR, tip.extend(delta[3]).to_array())?;
            let position = (tip + Vec3::ZERO).extend(1.).to_array();
            self.write(POSITION, position)?;
            self.write(HEAD, position)?;
        }
        Ok(())
    }

    pub(super) fn reel(&mut self, op: u32, phase: i16, drawn: bool) -> Result<()> {
        if op == op::StopHook {
            if phase == 0 {
                self.flags(0, BOUNCE)?;
                self.write(PHASE, 1i16)?;
            }
            return retire(self.ram, self.item);
        }
        let returning = op == op::ReturnHook;
        let collect = op == op::LaunchHook;
        if !drawn {
            if moved_on(self.ram, self.item)? {
                return retire(self.ram, self.item);
            }
            if returning {
                self.returning(phase)?;
            } else {
                self.outgoing(phase, collect)?;
            }
            self.effects |= DRAW | STEP_REEL;
            return Ok(());
        }
        let frames = self.read::<f32>(FRAMES)? - 1.;
        self.write(FRAMES, frames)?;
        if returning {
            if frames <= 0. {
                self.flags(0, CONSUMED)?;
                return retire(self.ram, self.item);
            }
            self.effects |= REEL_IN;
        } else {
            if frames <= 0. {
                self.recall()?;
            } else if collect {
                retrieve::catch(
                    self.ram,
                    self.item,
                    self.frame.manager,
                    self.frame.split != 0,
                    [self.frame.return_hook, self.frame.follow],
                )?;
            }
            self.effects |= REEL_OUT;
        }
        Ok(())
    }
}

pub(crate) fn strip(
    ram: &mut Memory<'_>,
    op: u32,
    [item, context, timing, _]: [u32; 4],
) -> Result<()> {
    let views: Views = ram.read(context)?;
    let pal = timing != 0;
    let outgoing = op == op::HookOut;
    let redraw = op == op::HookWave;
    let frames = ram.read::<f32>(item + FRAMES)?;
    if redraw && frames <= 0. {
        return Ok(());
    }
    let mut point = Vec3::from_array(ram.read(item + if redraw { HEAD } else { ANCHOR })?);
    let direction = Vec3::from_array(ram.read(item + VELOCITY)?);
    let velocity = ram.read::<f32>(item + SPEED)?;
    let yaw = ram.read(item + ROTATION + 4)?;
    let mut sway = [2., 2.];
    let mut phase = [0f32; 2];
    let (mut remaining, end) = if outgoing {
        (800. / speed(pal), frames)
    } else {
        (frames, 0.)
    };
    let mut path = Vec::new();
    while remaining > end {
        if remaining - 1. == remaining {
            return Err("Invalid RFD reel duration".into());
        }
        path.push(point);
        if redraw {
            point.x += phase[0].sin() * 20.;
            point.z += phase[1].sin() * 20.;
            phase[0] = wrap(phase[0] + 0.034906585);
            phase[1] = wrap(phase[1] + 0.06981317);
        } else {
            let offset = displacement(direction, velocity, yaw, pal, &mut sway);
            if outgoing {
                point += offset;
            } else {
                point -= offset;
            }
        }
        remaining -= 1.;
    }
    let draw = |view: &mut crate::effects::View| view.trail(&path, path.len() as u32);
    if redraw {
        views.primary(ram, draw)
    } else {
        views.draw_views(ram, draw)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zero_wins_over_two_negative_components_on_return() {
        let distance = Vec3::new(-20., 0., -60.);
        assert!(duration(distance, normalize(distance) * 48.).is_nan());
    }
}
