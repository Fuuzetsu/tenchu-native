//! Imported styles change the pose used by the live weapon joints as well
//! as the rendered skeleton. RFD retains its event clock and actions.
use super::*;
use crate::{Game, campaign::Hero};
use std::sync::Arc;
use tenchu_assets::ReadAt;

/// Joint rotations in V2 units at the host motion's sample times.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct PlayerMotion {
    pub action: u16,
    pub power: Option<u16>,
    pub rotations: Vec<[[i16; 4]; 31]>,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct FightingStyle {
    pub hero: Hero,
    pub motions: Vec<PlayerMotion>,
}

#[derive(Default, serde::Deserialize)]
pub(crate) struct PlayerStyle {
    actor: u32,
    active: Arc<FightingStyle>,
    next: Arc<FightingStyle>,
}

impl PlayerStyle {
    pub(crate) fn capture<C: tenchu_assets::checkpoint::Capture>(
        &self,
        out: &mut C,
    ) -> std::result::Result<(), C::Error> {
        out.value(&self.actor)?;
        out.shared_arc(&self.active, true)?;
        out.shared_arc(&self.next, true)
    }

    pub(crate) fn prepare(&mut self, selection: Option<u32>) {
        self.actor = 0;
        self.active = if selection == Some(self.next.hero as u32) {
            self.next.clone()
        } else {
            Arc::default()
        };
    }

    pub(crate) fn start(&mut self, actor: u32) {
        if !self.active.motions.is_empty() {
            self.actor = actor;
        }
    }

    pub(crate) fn stop(&mut self) {
        self.actor = 0;
        self.active = Arc::default();
    }
}

impl<S: ReadAt> Game<S> {
    pub fn select_fighting_style(
        &mut self,
        player: usize,
        style: Option<Arc<FightingStyle>>,
    ) -> Result<()> {
        let slot = self
            .host
            .files
            .rig
            .styles
            .get_mut(player)
            .ok_or("Invalid RFD player")?;
        slot.next = style.unwrap_or_default();
        Ok(())
    }
}

impl Rig {
    pub(crate) fn player_motion(
        &self,
        ram: &Memory<'_>,
        actor: u32,
    ) -> Result<Option<&PlayerMotion>> {
        let Some(slot) = self
            .styles
            .iter()
            .find(|s| s.actor != 0 && s.actor == actor)
        else {
            return Ok(None);
        };
        let [action, flags] = ram.read::<[u32; 2]>(actor + 792)?;
        if flags & actor::SHARED != 0 {
            return Ok(None);
        }
        Ok(slot
            .active
            .motions
            .iter()
            .find(|m| u32::from(m.action) == action))
    }
}

impl PlayerMotion {
    pub(super) fn rotation(&self, state: &Playback, joint: i8) -> Option<Quaternion> {
        // Joint zero owns the host's root path and stays source-controlled.
        let part = usize::try_from(joint)
            .ok()
            .filter(|&j| (1..31).contains(&j))?;
        let index = usize::try_from(state.frame).ok()?;
        let current = unpack(self.rotations.get(index)?[part]);
        if state.blending == 0 && state.interpolate() {
            let next = if state.next_inside() {
                index + 1
            } else if state.repeat != 0 {
                0
            } else {
                index
            };
            let t = state.time - f32::from(state.frame);
            return Some(rotation::slerp(
                current,
                unpack(self.rotations.get(next)?[part]),
                t,
            ));
        }
        Some(current)
    }
}
