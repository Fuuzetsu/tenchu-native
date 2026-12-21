//! A fatal combat hit can show either of the other two standing death
//! clips. The event track, root motion and original pose stay on the
//! original clock, including while waiting for the player to retry.
use super::*;
use crate::random::Random;

#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Choice {
    actor: u32,
    offset: u32,
}
pub(in crate::model) struct SavedPose {
    bones: Vec<u8>,
    palette: Vec<u8>,
}
impl SavedPose {
    pub(in crate::model) fn restore(self, ram: &mut Memory<'_>, mesh: u32) -> Result<()> {
        ram.write(mesh + 0x940, &self.bones)?;
        ram.write(mesh + 0x330, &self.palette)
    }
}

impl Choice {
    pub(crate) fn roll(&mut self, chance: u16, seed: u32, actor: u32) {
        let mut visual = Random(seed.rotate_left(13) ^ 0x746f726f);
        self.actor = actor;
        self.offset = if visual.below(100) < i32::from(chance) {
            1 + visual.below(2) as u32
        } else {
            0
        };
    }

    pub(in crate::model) fn apply(
        &self,
        ram: &mut Memory<'_>,
        model: u32,
        mesh: u32,
    ) -> Result<Option<SavedPose>> {
        let a = self.actor;
        if self.offset == 0
            || model != a + 160
            || ram.read::<f32>(a + 72)? >= 1.
            || ram.read::<u32>(a + 808)? != 23
        {
            return Ok(None);
        }
        let current = ram.read::<u32>(a + 792)?;
        if !(47..=49).contains(&current) {
            return Ok(None);
        }
        let other = 47 + (current - 47 + self.offset) % 3;
        let [playing, id, _] = actor::clip(ram, a, false, current)?;
        let [index, source, _] = actor::clip(ram, a, false, other)?;
        let bank = ram.read::<u32>(mesh + 0x930)?;
        let mut state: Playback = ram.read(mesh + 0x1890)?;
        if bank == 0
            || source != id
            || index < 2
            || state.bank_id as u16 != id
            || state.external != 0
            || i32::from(state.clip) + 2 != i32::from(playing)
            || state.length <= 1
            || u32::from(index - 2) >= ram.read::<u32>(bank + 4)?
        {
            return Ok(None);
        }
        let clip = Clip::read(ram, bank, i32::from(index) - 2)?;
        if clip.frames <= 1 {
            return Ok(None);
        }
        let last = f32::from(clip.frames - 1) * 0.5;
        let progress = if state.ended != 0 {
            1.
        } else {
            (state.time * 2. / f32::from(state.length - 1)).clamp(0., 1.)
        };
        state.time = progress * last;
        state.frame = state.time as i16;
        state.length = clip.frames;
        state.repeat = 0;
        state.speed = 0.5;
        let mut storage: [Bone; 35] = ram.read(mesh + 0x940)?;
        let bones = storage
            .get_mut(..state.bones as usize)
            .ok_or("Invalid RFD death rig")?;
        let saved = SavedPose {
            bones: bytemuck::cast_slice(bones).to_vec(),
            palette: ram.bytes(mesh + 0x330, 24 * 64)?.into_owned(),
        };
        evaluate(ram, mesh, &mut state, bones, Some(&clip), None)?;
        Ok(Some(saved))
    }
}
