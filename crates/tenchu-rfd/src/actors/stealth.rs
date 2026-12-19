//! The victim borrows the attacker's clip bank. Its event list depends
//! on the attacker's body category, including in split-screen play.
pub(crate) mod attempt;
mod entries;
pub(crate) mod joint;
pub(crate) mod monitor;
pub(crate) mod recover;
pub(crate) mod selection;
use super::{
    actions,
    strikes::{anchors, flags},
};
use crate::host::{Memory, op};
use bytemuck::bytes_of;
use tenchu_assets::{Result, darkness::motions::frame_events};

const PARTNER: u32 = 1180;
const OTHER: u32 = 1760;
const PHASE: u32 = 762;
const FLAGS: u32 = 796;
const VIEW: u32 = 1188;
const HEADING: u32 = 160 + 132;

pub(super) fn unpair(ram: &mut Memory<'_>, actor: u32) -> Result<()> {
    let partner = ram.read::<u32>(actor + PARTNER)?;
    if partner != 0 {
        ram.write(partner + PARTNER, &[0; 4])?;
        ram.write(actor + PARTNER, &[0; 4])?;
    }
    Ok(())
}

fn pair(ram: &mut Memory<'_>, actor: u32, victim: u32) -> Result<()> {
    unpair(ram, actor)?;
    for (who, partner) in [(actor, victim), (victim, actor)] {
        let action = ram.read::<u32>(who + 808)?;
        ram.write(who + PARTNER, bytes_of(&[partner, action]))?;
        ram.write(who + 1160, bytes_of(&[victim, actor]))?;
        let change = ram.read::<u16>(who + 1408)? | 16;
        ram.write(who + 1408, bytes_of(&change))?;
    }
    Ok(())
}

pub(crate) fn link(ram: &mut Memory<'_>, actor: u32, victim: u32) -> Result<()> {
    if victim != 0 {
        pair(ram, actor, victim)
    } else {
        unpair(ram, actor)
    }
}

const VICTIMS: [[u32; 6]; 3] = [
    [0x4a3be8, 0x4a3ca0, 0x4a3d60, 0x4a3e20, 0x4a3f10, 0x4a54f8],
    [0x4a4010, 0x4a40d0, 0x4a4190, 0x4a4280, 0x4a4370, 0x4a5760],
    [0x4a4428, 0x4a44e0, 0x4a45b8, 0x4a4690, 0x4a4730, 0x4a55e8],
];
const CLIPS: [u32; 6] = [86, 88, 90, 92, 95, 97];
const STRIDE: usize = 20 * 12;

pub(crate) struct Scripts {
    scripts: Vec<u8>,
    pub(crate) base: Option<u32>,
}

impl Scripts {
    pub fn read(exe: &[u8]) -> Result<Self> {
        let mut scripts = vec![0; (VICTIMS.len() + entries::ATTACKS.len()) * CLIPS.len() * STRIDE];
        for (address, row) in VICTIMS
            .into_iter()
            .chain(entries::ATTACKS)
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

    fn bind(&mut self, ram: &mut Memory<'_>, base: u32) -> Result<()> {
        if self.base != Some(base) {
            ram.write(base, &self.scripts)?;
            self.base = Some(base);
        }
        Ok(())
    }

    pub(crate) fn execution_victim(
        &self,
        ram: &Memory<'_>,
        actor: u32,
        events: u32,
    ) -> Result<bool> {
        let Some(offset) = self.base.and_then(|base| events.checked_sub(base)) else {
            return Ok(false);
        };
        if offset as usize >= VICTIMS.len() * CLIPS.len() * STRIDE
            || !super::target::player(ram, actor)?
        {
            return Ok(false);
        }
        let other = ram.read::<u32>(actor + OTHER)?;
        Ok(other != 0 && attempt::execution_hero(ram, other)?.is_some())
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
        if ram.read::<i16>(actor + PHASE)? != 0 {
            return Ok(0);
        }
        let direction = direction as usize;
        let &clip = CLIPS.get(direction).ok_or("Invalid RFD attack direction")?;
        if size as usize != self.scripts.len() {
            return Err("Invalid RFD stealth table size".into());
        }
        self.bind(ram, base)?;
        let other = ram.read::<u32>(actor + OTHER)?;
        let character =
            attempt::execution_hero(ram, other)?.unwrap_or(match ram.read::<i16>(other + 132)? {
                3 => 1,
                4 => 2,
                _ => 0,
            });
        let index = character * CLIPS.len() + direction;
        let events = base + (index * STRIDE) as u32;
        ram.write(actor + 1216, bytes_of(&events))?;
        Ok(clip)
    }
}

pub(crate) fn step(ram: &mut Memory<'_>, actor: u32, pal: bool) -> Result<u32> {
    let phase = ram.read::<i16>(actor + PHASE)?;
    let model = actor + 160;
    match phase {
        0 => {
            ram.write(actor + 800, bytes_of(&0x80000u32))?;
            flags(ram, actor + 1228, 0, 0x30040)?;
            ram.write(actor + 1224, bytes_of(&16u16))?;
            ram.write(actor + 1264, bytes_of(&10000000f32))?;
            ram.write(model + 96, &[0; 4])?;
            flags(ram, model + 80, 0, 1)?;
            flags(ram, actor + FLAGS, 0, 0x10)?;
            actions::release(ram, actor, false)?;
            anchors(ram, actor)?;
            actions::start(ram, actor)?;
            ram.write(actor + PHASE, bytes_of(&1i16))?;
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
    fn changing_partners_keeps_the_previous_camera_subject_until_the_next_pair() -> Result<()> {
        let mut ram = Memory(&mut [0; 7000]);
        let (hero, first, second) = (80, 2200, 4400);
        ram.write(hero + 808, bytes_of(&42u32))?;
        ram.write(first + 808, bytes_of(&43u32))?;
        pair(&mut ram, hero, first)?;
        assert_eq!(ram.read::<[u32; 2]>(first + PARTNER)?, [hero, 43]);
        pair(&mut ram, hero, second)?;
        assert_eq!(ram.read::<u32>(first + PARTNER)?, 0);
        assert_eq!(ram.read::<[u32; 2]>(first + 1160)?, [first, hero]);
        assert_eq!(ram.read::<[u32; 2]>(hero + PARTNER)?, [second, 42]);
        unpair(&mut ram, second)?;
        assert_eq!(ram.read::<u32>(hero + PARTNER)?, 0);
        assert_eq!(ram.read::<[u32; 2]>(hero + 1160)?, [second, hero]);
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc"]
    fn each_partner_uses_the_matching_bank_and_only_six_scripts_allow_overrides() -> Result<()> {
        let mut scripts = crate::tests::files_from_disc()?.stealth;
        let mut data = vec![0; 16000];
        let mut ram = Memory(&mut data);
        let actor = 32;
        let other = 2100;
        let base = 4352;
        ram.write(actor + OTHER, bytes_of(&other))?;
        let chances = Some([0, 1, 2, 3, 4, 100]);
        let mut outcomes = Vec::new();
        for category in [2i16, 3, 4] {
            ram.write(other + 132, bytes_of(&category))?;
            for (i, clip) in [86, 88, 90, 92, 95, 97].into_iter().enumerate() {
                assert_eq!(
                    scripts.select(&mut ram, [actor, i as u32, base, 8640])?,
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
