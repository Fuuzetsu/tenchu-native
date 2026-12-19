//! Item and light reactions can exit into the same contact and
//! alert paths as a search, with different flag masks.
use super::*;
use crate::{actors::actions, items::manager, model::motion};

impl<S> Host<S> {
    pub(in crate::enemy) fn interruption(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        reason: u32,
        context: u32,
    ) -> Result<u32> {
        let [level, pal, items, resources, files] = ram.read::<[u32; 5]>(context)?;
        let mut state = Search::read(ram, actor, reason, pal)?;
        let mut buttons = 0;
        if reason == ITEM {
            let bank = [resources, files];
            if state.phase == 0 {
                actions::set(ram, actor, 3)?;
                motion::play_action(ram, &self.files.rig, bank, actor, 221, 8)?;
                state.combat |= 0x30000;
                state.blocked = 0;
                state.phase = 1;
            }
            if state.phase == 1
                && !manager::effect_active(ram, items)?
                && ram.read::<u32>(actor + 796)? & 8 != 0
            {
                motion::play_action(ram, &self.files.rig, bank, actor, 222, 8)?;
                state.phase = 2;
            }
            if state.phase == 2 && ram.read::<u32>(actor + 796)? & 8 != 0 {
                let [clip, blend, next] = actions::rest(ram, actor, 8, 8)?;
                motion::play_action(ram, &self.files.rig, bank, actor, clip, blend)?;
                actions::set(ram, actor, next)?;
                state.combat &= !0x30000;
                state.abandon();
            }
        } else if state.combat & 0x10000 == 0 {
            if state.phase == 0 {
                buttons = 0x8000000;
                state.blocked = 0;
                state.phase = 1;
            }
            if state.phase == 1 && ram.read::<u32>(actor + 796)? & 8 != 0 {
                state.abandon();
            }
        }
        buttons = state.respond(ram, actor, level, buttons)?;
        state.save(ram, actor)?;
        Ok(buttons)
    }
}
