//! BS02 capture checks for a floor on the far side of the victim. A
//! failed height or contact check starts a separate, shorter reaction.
use super::*;
use crate::{collision::Stage, terrain::Terrain};
use glam::Vec3;

pub(super) const SHAKE: u32 = 138;
const CUT: u32 = 144;
const SHORT_HIT: u32 = 145;

pub(in crate::actors::player) fn after<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    actor: u32,
    scene: &Scene,
    next: u32,
) -> Result<u32> {
    if next == SHORT_HIT {
        drain(host, ram, actor, scene, 40., false)?;
        ram.write(actor + PHASE, bytes_of(&3i16))?;
        return Ok(0);
    }
    if next == SOUND && ram.read::<i16>(actor + PHASE)? == 5 {
        drain(host, ram, actor, scene, 50., false)?;
    }
    Ok(next)
}

impl Player<'_, '_> {
    fn bs02_floor(&mut self, stage: &mut Stage, terrain: &Terrain) -> Result<bool> {
        let target = self.read::<u32>(SUBJECT)?;
        if self.ram.read::<u32>(target + STATE)? == 0x200 {
            return Ok(false);
        }
        let [x, y, z, _] = self.ram.read::<[f32; 4]>(target + 600)?;
        let dy = self.read::<f32>(604)? - y;
        if !(-250. ..-30.).contains(&dy) {
            return Ok(false);
        }
        let r = self.read::<f32>(64)? + self.ram.read::<f32>(target + 64)? + 5.;
        let yaw = self.ram.read::<f32>(target + HEADING)?;
        let start = Vec3::new(yaw.sin() * r + x, y - 10., yaw.cos() * r + z);
        let floor = if let Some((height, index)) = stage.capture_floor(start) {
            let context: Context = self.ram.read(self.scene.args[1])?;
            self.ram.write(context.index, bytes_of(&index))?;
            height
        } else {
            let height = terrain.height(start + Vec3::Y * 15., false).0;
            if (height - y).abs() < 10. {
                height
            } else {
                return Ok(false);
            }
        };
        self.write(36, floor)?;
        Ok(true)
    }

    fn bs02_start(&mut self, stage: &mut Stage, terrain: &Terrain) -> Result<()> {
        actions::behavior(self.ram, self.actor, 6)?;
        self.write(MODEL + 380, 0u16)?;
        self.write(STATE, 0x240u32)?;
        self.change(COMBAT, 0, 64)?;
        self.change(FLAGS, 0, 0xa0)?;
        self.change(MOTION, 0, 1)?;
        self.write(CAMERA, [49i32, 30])?;
        if !self.bs02_floor(stage, terrain)? {
            return self.phase(6);
        }
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        self.play(87, 0)?;
        strikes::end(self.ram, self.actor)?;
        self.phase(1)
    }

    pub(in crate::actors::player) fn bs02_capture(
        &mut self,
        resume: u32,
        stage: &mut Stage,
        terrain: &Terrain,
    ) -> Result<u32> {
        let mut phase = self.read::<i16>(PHASE)?;
        if phase == 0 {
            self.bs02_start(stage, terrain)?;
            return Ok(0);
        }
        if !(1..=6).contains(&phase) {
            return Ok(0);
        }
        let frame = self.read::<i32>(FRAME)?;
        let arg = self.scene.args[0];
        if phase == 1 && frame >= 14 {
            if resume == 0 {
                return self.call_out(SHAKE, 0);
            }
            if resume == SHAKE {
                return self.call_out(SOUND, 3);
            }
            self.phase(2)?;
            phase = 2;
        }
        if phase == 2 && frame >= 95 {
            if resume == 0 || resume == SOUND && arg == 3 {
                let target = self.read::<u32>(SUBJECT)?;
                let a = self.read::<[f32; 4]>(32)?;
                let b = self.ram.read::<[f32; 4]>(target + 32)?;
                let delta: [f32; 4] = std::array::from_fn(|i| b[i] - a[i]);
                self.ram.write(
                    self.world + std::mem::offset_of!(Scene, point) as u32,
                    bytes_of(&delta),
                )?;
                return Ok(CUT);
            }
            if resume == CUT {
                return self.call_out(SOUND, 1);
            }
            self.phase(3)?;
            phase = 3;
        }
        for (step, start, voice) in [(3, 105, 21), (4, 250, 24)] {
            if phase == step && frame >= start {
                if resume != VOICE || arg != voice {
                    return self.call_out(VOICE, voice);
                }
                phase += 1;
                self.phase(phase)?;
            }
        }
        if phase == 5 {
            if frame == 261 {
                strikes::effect(self.ram, self.actor + MODEL, true, false)?;
            }
            if frame >= 264 {
                if resume == SOUND && arg == 5 {
                    return self.call_out(SHAKE, 0);
                }
                if resume != SHAKE {
                    stealth::unpair(self.ram, self.actor)?;
                    return self.call_out(SOUND, 5);
                }
                self.phase(6)?;
            }
        }
        if frame == 267 {
            strikes::effect(self.ram, self.actor + MODEL, false, false)?;
        }
        if self.has(FLAGS, ENDED)? {
            self.change(COMBAT, 64, 0)?;
            actions::release(self.ram, self.actor, false)?;
            let [x, _, z, _] = self.read::<[f32; 4]>(MODEL + 144)?;
            self.write(POSITION, x)?;
            self.write(POSITION + 8, z)?;
            self.change(MOTION, 1, 0)?;
            self.finish(12)?;
        }
        Ok(0)
    }

    pub(in crate::actors::player) fn bs02_victim(&mut self) -> Result<u32> {
        let holder = self.read::<u32>(TARGET)?;
        self.write(MODEL + 380, 0u16)?;
        match self.read::<i16>(PHASE)? {
            0 => self.phase(1)?,
            1 => {
                actions::behavior(self.ram, self.actor, 6)?;
                self.write(STATE, 0x80200u32)?;
                self.write(784, self.scene.idle)?;
                self.write(776, self.scene.idle)?;
                self.change(COMBAT, 0, 64)?;
                self.change(FLAGS, 0, 32)?;
                self.change(MOTION, 0, 1)?;
                let yaw = self.ram.read::<f32>(holder + HEADING)?;
                if self.ram.read::<i16>(holder + PHASE)? > 2 {
                    if wrap((self.read::<f32>(HEADING)? - yaw).abs()) > FRAC_PI_2 {
                        self.write(HEADING, yaw)?;
                    }
                    actions::anchor(self.ram, self.actor, self.scene.projection)?;
                    return Ok(SHORT_HIT);
                }
                self.write(CAMERA, [49i32, 30])?;
                strikes::visibility(self.ram, self.actor + MODEL, true, false)?;
                strikes::end(self.ram, self.actor)?;
                stealth::link(self.ram, holder, self.actor)?;
                self.write(HEADING, yaw)?;
                self.match_carrier(holder)?;
                self.change(FLAGS, LANDED, 0x100)?;
                self.write(1188, wrap(yaw + PI))?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.shared(88, 0)?;
                self.phase(2)?;
            }
            2 | 3 => {
                if self.read::<i16>(PHASE)? == 2 {
                    if !self.has(FLAGS, ENDED)? {
                        return Ok(0);
                    }
                    self.phase(3)?;
                }
                self.change(COMBAT, 64, 0)?;
                actions::release(self.ram, self.actor, false)?;
                self.write(636, self.read::<f32>(636)? - 10.)?;
                self.bs02_launch(Some(holder))?;
            }
            4 => return Ok(32),
            _ => {}
        }
        Ok(0)
    }
}
