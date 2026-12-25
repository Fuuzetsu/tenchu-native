use super::super::{data_offset, xbox_address};
use crate::{Result, text, u32_le};

/// The indices in the stage table include alternate banks for the same layout.
/// Unused cutscene slots are null in the executable.
pub struct Catalog {
    pub(super) stages: Vec<String>,
    indices: Vec<[u8; 93]>,
    scenes: Vec<Option<String>>,
    players: Vec<String>,
}

impl Catalog {
    pub fn read(exe: &[u8]) -> Result<Self> {
        let name = |slot: u32| -> Result<Option<String>> {
            let address = u32_le(exe, data_offset(slot)?)? as usize;
            if address == 0 {
                return Ok(None);
            }
            let data = xbox_address(exe, address, 32)?;
            let name = text(data)?;
            if !data.contains(&0)
                || name.is_empty()
                || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            {
                return Err(format!("Invalid RFD audio bank at {slot:#x}"));
            }
            Ok(Some(name))
        };
        let table = |start: u32, count: u32| {
            (0..count)
                .map(|i| {
                    name(start + i * 4)?
                        .ok_or_else(|| format!("Missing RFD bank at {start:#x}, index {i}"))
                })
                .collect::<Result<_>>()
        };
        let indices = (0..3)
            .map(|i| {
                let pointer = u32_le(exe, data_offset(0x455424 + i * 4)?)?;
                Ok(xbox_address(exe, pointer as usize, 93)?.try_into().unwrap())
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            stages: table(0x455310, 69)?,
            indices,
            scenes: (0..3 * 31 * 7)
                .map(|i| name(0x455430 + i * 4))
                .collect::<Result<_>>()?,
            players: table(0x455e60, 18)?,
        })
    }

    pub fn stage(&self, character: usize, stage: usize, variant: usize) -> Result<&str> {
        let index = self
            .indices
            .get(character)
            .and_then(|v| v.get(stage.checked_mul(3)?.checked_add(variant)?))
            .ok_or("Invalid RFD stage bank")?;
        Ok(self
            .stages
            .get(usize::from(*index))
            .unwrap_or(&self.stages[0]))
    }

    pub fn scene(&self, character: usize, stage: usize, cut: usize) -> Result<&str> {
        let limit = |v, max| if v < max { v } else { 0 };
        let i = (limit(character, 3) * 31 + limit(stage, 31)) * 7 + limit(cut, 7);
        self.scenes[i]
            .as_deref()
            .ok_or_else(|| format!("Missing RFD scene bank {character}/{stage}/{cut}"))
    }

    pub fn player(&self, index: usize) -> &str {
        self.players.get(index).unwrap_or(&self.players[0])
    }
}
