//! BS11 starts processing the opening and closing clips immediately.
//! The middle clip has no events. The spray and its contacts use
//! different intervals and only the spray waits for blending to end.
use super::{standing::SOUND, *};

const BLOCKED: u32 = 1330;
const FRAME: u32 = MODEL + 96;
const SPRAY: u32 = 136;
const PULSE: u32 = 137;

impl Player<'_, '_> {
    fn bs11_finish(&mut self) -> Result<u32> {
        if self.has(FLAGS, ENDED)? {
            actions::release(self.ram, self.actor, false)?;
            self.finish(69)?;
            self.change(1228, 0x10000, 0)?;
            self.change(FLAGS, 32, 0)?;
        }
        Ok(0)
    }

    fn bs11_blood(&mut self, phase: i16, resume: u32) -> Result<u32> {
        if phase == 0 {
            if resume == 0 {
                return self.call_out(SOUND, 0xd0b);
            }
            self.write(BLOCKED, 0i16)?;
            self.phase(1)?;
        } else if phase != 1 {
            return Ok(0);
        }
        let frame = self.read::<i32>(FRAME)?;
        if matches!(resume, 0 | SOUND) && !self.has(FLAGS, BLENDING)? && frame % 16 == 0 {
            return Ok(SPRAY);
        }
        if resume != PULSE && frame > 20 && frame % 8 == 0 {
            return Ok(PULSE);
        }
        target::turn_toward(self.ram, self.actor, self.scene.pal != 0)?;
        self.bs11_finish()
    }

    pub(super) fn bs11_attack(&mut self, service: u32, resume: u32) -> Result<u32> {
        let (first, list) = match service {
            op::Bs11Combo => (116, 8),
            op::Bs11DirectionalAttack => (119, 10),
            op::Bs11Attack58 => (123, 12),
            _ => (122, 0),
        };
        let mut phase = self.read::<i16>(PHASE)?;
        if phase == 0 && resume == 0 {
            self.set_attack_state(32)?;
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            self.play(first, 6)?;
        }
        if service == op::Bs11BloodAttack {
            return self.bs11_blood(phase, resume);
        }
        if phase == 0 {
            self.phase(1)?;
            phase = 1;
        }
        if service == op::Bs11Attack58 && phase != 1 {
            return Ok(0);
        }
        if phase == 1 {
            if resume == 0 {
                return self.motion_events(list);
            }
            if service == op::Bs11Attack58 {
                return self.bs11_finish();
            }
            if !self.has(FLAGS, ENDED)? {
                return Ok(0);
            }
            self.play(first + 1, 8)?;
            self.phase(2)?;
            phase = 2;
        }
        if phase == 2 && self.has(FLAGS, ENDED)? {
            self.play(first + 2, 8)?;
            self.phase(3)?;
            return self.motion_events(list + 1);
        }
        if phase == 3 {
            if resume == 0 {
                return self.motion_events(list + 1);
            }
            return self.bs11_finish();
        }
        Ok(0)
    }
}
