use super::*;
use crate::actors::chain;

use super::super::sequence::{
    AIM, BLEND, CLIP, CONTINUE, FOLLOWUP, NEXT_PHASE, NEXT_READER, READER,
};
const DELAY: u32 = WORK + 24;
const COUNTERS: u32 = WORK + 48;

impl Player<'_, '_> {
    pub(in crate::actors::player) fn seal_select(&mut self) -> Result<u32> {
        let hooks = self.seal_hooks()?;
        let action = if self.has(HELD, RIGHT)?
            && chain::directional(self.ram, self.actor, hooks.japanese != 0)?
        {
            hooks.delayed
        } else if matches!(equipment(self.ram, self.actor)?, 17 | 21) {
            hooks.alternate
        } else {
            hooks.combo
        };
        self.write(UPDATE, action)?;
        Ok(82)
    }

    pub(in crate::actors::player) fn seal_next(&mut self, guard: bool) -> Result<u32> {
        if !guard && chain::accept(self.ram, self.actor, op::ChainButtons, self.scene.idle)? {
            return Ok(0);
        }
        if self.has(PRESSED, X)? {
            let hooks = self.seal_hooks()?;
            self.write(CLIP, 117i32)?;
            if guard {
                self.write(NEXT_READER, self.scene.idle)?;
                self.write(NEXT_WINDOW, hooks.windows)?;
            } else {
                self.write(READER, [hooks.poll, hooks.next])?;
                self.write(NEXT_WINDOW, hooks.windows + 6)?;
            }
            self.write(NEXT_PHASE, 2u16)?;
            self.write(FOLLOWUP, CONTINUE)?;
            self.write(BLEND, 10i32)?;
            self.write(HIT_PLAYER, 0i16)?;
        }
        Ok(0)
    }

    pub(in crate::actors::player) fn seal_combo(&mut self, resume: u32) -> Result<u32> {
        let player = target::player(self.ram, self.actor)?;
        if resume != 0 {
            let hooks = self.seal_hooks()?;
            let service = if player {
                op::PlayerChain
            } else {
                op::GuardChain
            };
            return self.attack_chain(service, resume, [hooks.negative, hooks.positive]);
        }
        let index = match self.read::<i16>(PHASE)? {
            0 => {
                let hooks = self.seal_hooks()?;
                self.write(CLIP, 116i32)?;
                self.write(READER, if player { hooks.read } else { hooks.guard })?;
                self.write(NEXT_WINDOW, [hooks.windows; 2])?;
                self.write(COUNTERS, [0u32; 4])?;
                self.write(DELAY, 0u16)?;
                self.write(AIM, 1u16)?;
                self.write(HIT_PLAYER, 0i16)?;
                self.write(BLEND, 6i32)?;
                self.write(FOLLOWUP, CONTINUE)?;
                Some(8)
            }
            2 => match self.read::<i32>(ANIMATION)? {
                116 => Some(8),
                117 => Some(9),
                _ => None,
            },
            _ => None,
        };
        if let Some(index) = index {
            self.write(EVENTS, actions::handler(self.ram, self.actor, 32, index)?)?;
        }
        self.events(self.read(EVENTS)?)
    }
}
