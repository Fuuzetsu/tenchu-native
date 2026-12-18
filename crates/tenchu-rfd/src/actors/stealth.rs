//! The victim borrows the attacker's clip bank. Its event list depends
//! on the attacker's body category, including in split-screen play.
use super::{
    actions,
    strikes::{anchors, flags},
};
use crate::host::{Memory, op};
use bytemuck::bytes_of;
use tenchu_assets::{Result, darkness::motions::frame_events};

const VICTIMS: [[u32; 6]; 3] = [
    [0x4a3be8, 0x4a3ca0, 0x4a3d60, 0x4a3e20, 0x4a3f10, 0x4a54f8],
    [0x4a4010, 0x4a40d0, 0x4a4190, 0x4a4280, 0x4a4370, 0x4a5760],
    [0x4a4428, 0x4a44e0, 0x4a45b8, 0x4a4690, 0x4a4730, 0x4a55e8],
];
const CLIPS: [u32; 6] = [86, 88, 90, 92, 95, 97];
const STRIDE: usize = 20 * 12;

pub(crate) struct Victims {
    scripts: Vec<u8>,
    base: Option<u32>,
}

impl Victims {
    pub fn read(exe: &[u8]) -> Result<Self> {
        let mut scripts = vec![0; VICTIMS.len() * CLIPS.len() * STRIDE];
        for (address, row) in VICTIMS
            .into_iter()
            .flatten()
            .zip(scripts.chunks_exact_mut(STRIDE))
        {
            let script = frame_events(exe, address, STRIDE / 12)?;
            row[..script.len()].copy_from_slice(script);
        }
        Ok(Self {
            scripts,
            base: None,
        })
    }

    pub fn threshold(&self, events: u32, chances: Option<[u16; 6]>) -> Option<u32> {
        let chances = chances?;
        let offset = events.checked_sub(self.base?)? as usize;
        if !offset.is_multiple_of(STRIDE) {
            return None;
        }
        let index = offset / STRIDE;
        let hero = index / CLIPS.len();
        let side = match index % CLIPS.len() {
            0 => 0,
            2 => 1,
            3 => 2,
            _ => return None,
        };
        let chance = chances.get(hero * 3 + side)?;
        Some(100u32.saturating_sub(u32::from(*chance)))
    }

    pub fn select(
        &mut self,
        ram: &mut Memory<'_>,
        [actor, direction, base, size]: [u32; 4],
    ) -> Result<u32> {
        if ram.read::<i16>(actor + 762)? != 0 {
            return Ok(0);
        }
        let direction = direction as usize;
        let &clip = CLIPS.get(direction).ok_or("Invalid RFD attack direction")?;
        if self.base != Some(base) {
            if size as usize != self.scripts.len() {
                return Err("Invalid RFD victim table size".into());
            }
            ram.write(base, &self.scripts)?;
            self.base = Some(base);
        }
        let other = ram.read::<u32>(actor + 1760)?;
        let character = match ram.read::<i16>(other + 132)? {
            3 => 1,
            4 => 2,
            _ => 0,
        };
        let index = character * CLIPS.len() + direction;
        let events = base + (index * STRIDE) as u32;
        ram.write(actor + 1216, bytes_of(&events))?;
        Ok(clip)
    }
}

pub(crate) fn step(ram: &mut Memory<'_>, actor: u32, pal: bool) -> Result<u32> {
    let phase = ram.read::<i16>(actor + 762)?;
    let model = actor + 160;
    match phase {
        0 => {
            ram.write(actor + 800, bytes_of(&0x80000u32))?;
            flags(ram, actor + 1228, 0, 0x30040)?;
            ram.write(actor + 1224, bytes_of(&16u16))?;
            ram.write(actor + 1264, bytes_of(&10000000f32))?;
            ram.write(model + 96, &[0; 4])?;
            flags(ram, model + 80, 0, 1)?;
            flags(ram, actor + 796, 0, 0x10)?;
            actions::release(ram, actor, false)?;
            anchors(ram, actor)?;
            actions::start(ram, actor)?;
            ram.write(actor + 762, bytes_of(&1i16))?;
            return Ok(0);
        }
        1 => {
            if actions::step(ram, actor, op::ActorDrop, 5., 0.2, pal)? == 0 {
                return Ok(0);
            }
            actions::finish(ram, actor)?;
            ram.write(actor + 1224, bytes_of(&16u16))?;
            ram.write(model + 380, &[1; 2])?;
        }
        2 => {}
        _ => return Ok(0),
    }
    actions::set(ram, actor, 24)?;
    Ok(1)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires a user-supplied Xbox disc"]
    fn each_partner_uses_the_matching_bank_and_only_six_scripts_allow_overrides() -> Result<()> {
        let mut scripts = crate::tests::files_from_disc()?.victims;
        let mut data = vec![0; 10000];
        let mut ram = Memory(&mut data);
        let actor = 32;
        let other = 2100;
        let base = 4352;
        ram.write(actor + 1760, bytes_of(&other))?;
        let chances = Some([0, 1, 2, 3, 4, 100]);
        let mut outcomes = Vec::new();
        for category in [2i16, 3, 4] {
            ram.write(other + 132, bytes_of(&category))?;
            for (i, clip) in [86, 88, 90, 92, 95, 97].into_iter().enumerate() {
                assert_eq!(
                    scripts.select(&mut ram, [actor, i as u32, base, 4320])?,
                    clip
                );
                let table = ram.read::<u32>(actor + 1216)?;
                let chance = scripts.threshold(table, chances);
                assert_eq!(scripts.threshold(table, None), None);
                let source = ram.bytes(table, STRIDE)?;
                let cue = source
                    .chunks_exact(12)
                    .take_while(|e| e[..2] != [255, 255])
                    .find(|e| e[2..4] == [21, 0]);
                assert_eq!(cue.is_some(), chance.is_some());
                if let Some(event) = cue {
                    outcomes.push((event[0], event[4], chance.unwrap()));
                }
            }
        }
        assert_eq!(
            outcomes,
            [
                (98, 85, 100),
                (121, 85, 99),
                (163, 85, 98),
                (114, 80, 97),
                (64, 70, 96),
                (115, 70, 0)
            ]
        );
        assert_eq!(scripts.threshold(base - 1, chances), None);
        assert_eq!(scripts.threshold(base + 12, chances), None);
        Ok(())
    }
}
