use super::{Assets, ReadAt, Result, u16_le, u32_le};

#[derive(Debug, Clone, Copy)]
pub struct Member {
    pub model: u16,
    pub selector: Option<u16>,
    pub weapon: Option<u16>,
}

impl Member {
    /// Costume choices are in player ID order, Rin then Ayame.
    pub fn archive(self, costumes: [u8; 2]) -> u16 {
        match self.model {
            0 | 16 => u16::from(costumes[0] == 1),
            5 | 19 => match costumes[1] {
                0 => 5,
                1 => 6,
                2 => 8,
                3 => 9,
                _ => self.model,
            },
            _ => self.model,
        }
    }
}

#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct PropDefinition {
    pub model: u32,
    pub stage: bool,
}

impl<S: ReadAt> Assets<S> {
    pub(super) fn cast_member(&self, episode: u8, track: usize, model: u16) -> Result<Member> {
        let mut member = Member {
            model,
            selector: None,
            weapon: None,
        };
        for row in self.object(0x34a9c0, 6)? {
            if u16_le(row, 0)? == model {
                let mut selector = u16_le(row, 2)?;
                if selector == 25 && episode == 17 && track == 6 {
                    selector = 26;
                }
                member.selector = Some(selector);
                if u16_le(row, 4)? != 0 {
                    member.weapon = Some(self.character(selector)?.weapon);
                }
                break;
            }
        }
        Ok(member)
    }

    pub(super) fn scene_props(&self, episode: u8) -> Result<Vec<PropDefinition>> {
        let address = self.pointer(0x34a970 + usize::from(episode) * 4)?;
        if address == 0 {
            return Ok(Vec::new());
        }
        self.object(address, 12)?
            .map(|row| {
                Ok(PropDefinition {
                    model: u32_le(row, 4)?,
                    stage: u32_le(row, 8)? != 0,
                })
            })
            .collect()
    }
}
