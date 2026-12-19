//! Scripted defeat responses and returning a fallen enemy to play.
use crate::{
    actors::{actions, flags, visibility},
    host::{Host, Memory, op},
    model::{channels, motion},
};
use bytemuck::bytes_of;
use tenchu_assets::Result;

const MODEL: u32 = 160;
const MOTION: u32 = MODEL + 80;
const FLAGS: u32 = 796;
const ALERT: u32 = 1224;
const COMBAT: u32 = 1228;
const PHASE: u32 = 1276;
const TIMER: u32 = 1280;

pub(super) fn request_action(ram: &mut Memory<'_>, actor: u32, request: u16) -> Result<()> {
    if actor != 0 {
        let value = ram.read::<u16>(actor + 760)?;
        ram.write(actor + 760, bytes_of(&(value | request)))?;
    }
    Ok(())
}

impl<S> Host<S> {
    pub(super) fn defeat(
        &mut self,
        ram: &mut Memory<'_>,
        service: u32,
        [actor, b, c, resume]: [u32; 4],
    ) -> Result<u32> {
        match service {
            op::ResetDefeatSource => {
                flags(ram, actor + MOTION, 32, 0)?;
                ram.write(actor + ALERT, bytes_of(&8u16))?;
                motion::play_action(ram, &self.files.rig, [b, c], actor, 0, 0)?;
                actions::set(ram, actor, 0)?;
                flags(ram, actor + MOTION, 1, 0)?;
            }
            op::ReviveEnemy if resume == 0 => {
                flags(ram, actor + MOTION, 32, 0)?;
                let max = ram.read::<f32>(actor + 80)?;
                ram.write(actor + 72, bytes_of(&max))?;
                ram.write(actor + ALERT, &[0; 2])?;
                flags(ram, actor + COMBAT, 0x8000, 0)?;
                self.fallen.unregister(actor);
            }
            op::ReviveEnemy => {
                ram.write(actor + 134, &[0, 0, 2])?;
                motion::play_action(ram, &self.files.rig, [b, c], actor, 12, 0)?;
                actions::set(ram, actor, 3)?;
                flags(ram, actor + MOTION, 1, 0)?;
                visibility(ram, actor + MODEL, false, false)?;
                flags(ram, actor + COMBAT, 0x40, 0)?;
                flags(ram, actor + FLAGS, 0x2000, 0)?;
                ram.write(actor + 1352, bytes_of(&100.0f32))?;
                ram.write(actor + 1374, &[0])?;
                flags(ram, actor + MODEL + 212, 0x80000000, 0)?;
            }
            op::DefeatResponse => return self.response(ram, actor, b, c as i32),
            _ => unreachable!(),
        }
        Ok(0)
    }

    fn response(&self, ram: &mut Memory<'_>, actor: u32, context: u32, delay: i32) -> Result<u32> {
        let [resources, files, projection, player, pending] = ram.read::<[u32; 5]>(context)?;
        let bank = [resources, files];
        match ram.read::<u16>(actor + PHASE)? {
            0 => {
                actions::anchor(ram, actor, projection)?;
                actions::set(ram, actor, 0)?;
                motion::play_action(ram, &self.files.rig, bank, actor, 11, 10)?;
                flags(ram, actor + COMBAT, 0, 0x30000)?;
                flags(ram, actor + FLAGS, 0, 0x2000)?;
                channels::request(ram, op::PlayChannel, [actor + MODEL, 1, 4, 1])?;
                flags(ram, actor + MOTION, 0, 1)?;
                ram.write(actor + TIMER, &[0; 4])?;
                ram.write(actor + 900, &[0; 2])?;
                ram.write(actor + PHASE, bytes_of(&1u16))?;
                return Ok(1);
            }
            1 if ram.read::<u32>(actor + FLAGS)? & 8 != 0 => {
                flags(ram, actor + MOTION, 1, 0)?;
                motion::play_action(ram, &self.files.rig, bank, actor, 0, 8)?;
                ram.write(actor + PHASE, bytes_of(&2u16))?;
            }
            2 => {}
            _ => return Ok(0),
        }
        // The final frame of the reaction also counts toward the delay.
        let timer = ram.read::<i32>(actor + TIMER)?;
        ram.write(actor + TIMER, bytes_of(&timer.wrapping_add(1)))?;
        if timer >= delay {
            request_action(ram, player, 1)?;
            ram.write(pending, &[0; 4])?;
            ram.write(actor + PHASE, bytes_of(&3u16))?;
        }
        Ok(0)
    }
}
