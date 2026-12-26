//! Mesh and motion tables from DEFAULT.XBE. Filename identity matters:
//! the prop lookup returns the first slot sharing the same string.
use crate::{
    Result,
    darkness::{data_offset, motions::MODEL_SLOTS},
    slice, u32_le,
};
use std::collections::BTreeMap;

pub struct Models {
    pub names: Names,
    pub locations: Vec<[i32; 3]>,
    pub extra: Vec<[i32; 3]>,
    pub stages: Vec<Vec<u32>>,
    pub normals: [u32; 7],
}

pub struct Names {
    pub strings: Vec<u8>,
    pub characters: Vec<u32>,
    pub props: Vec<u32>,
}

impl Names {
    pub fn prop(&self, id: usize) -> Result<&str> {
        let offset = *self.props.get(id).ok_or("Invalid RFD prop ID")? as usize;
        let data = self
            .strings
            .get(offset..)
            .ok_or("Invalid RFD prop path offset")?;
        let end = data
            .iter()
            .position(|&b| b == 0)
            .ok_or("Unterminated RFD prop path")?;
        std::str::from_utf8(&data[..end]).map_err(|_| "Invalid RFD prop path".into())
    }
}

fn names(exe: &[u8]) -> Result<Names> {
    let mut strings = vec![0];
    let mut seen = BTreeMap::new();
    let mut read = |base, count| -> Result<Vec<u32>> {
        let start = data_offset(base)?;
        (0..count)
            .map(|index| {
                let address = u32_le(exe, start + index * 4)?;
                if address == 0 {
                    return Ok(0);
                }
                if let Some(&offset) = seen.get(&address) {
                    return Ok(offset);
                }
                if !(0x402496..=0x406720).contains(&address) {
                    return Err("Invalid RFD model path address".into());
                }
                let bytes = slice(exe, (address - 0xff60) as usize, 32)?;
                let end = bytes
                    .iter()
                    .position(|&v| v == 0)
                    .ok_or("Unterminated RFD model path")?;
                let path = &bytes[..end];
                if !path.is_ascii()
                    || path.contains(&b':')
                    || path.windows(2).any(|part| part == b"..")
                {
                    return Err("Invalid RFD model path".into());
                }
                let offset = strings.len() as u32;
                strings.extend_from_slice(&bytes[..=end]);
                seen.insert(address, offset);
                Ok(offset)
            })
            .collect()
    };
    let characters = read(0x458018, MODEL_SLOTS * 4)?;
    let props = read(0x458c70, 543)?;
    if props[..71] != read(0x458ac0, 71)? || props[71..107] != read(0x458be0, 36)? {
        return Err("Unexpected RFD item and equipment paths".into());
    }
    Ok(Names {
        strings,
        characters,
        props,
    })
}

fn sizes(exe: &[u8], address: u32, count: usize) -> Result<Vec<[i32; 3]>> {
    let at = data_offset(address)?;
    (0..count)
        .map(|i| {
            let row = at + i * 24;
            Ok([
                u32_le(exe, row + 4)? as i32,
                u32_le(exe, row + 12)? as i32,
                u32_le(exe, row + 20)? as i32,
            ])
        })
        .collect()
}

fn stage(exe: &[u8], address: u32) -> Result<Vec<u32>> {
    if address == 0 {
        return Ok(Vec::new());
    }
    let start = data_offset(address)?;
    let mut props = Vec::new();
    for i in 0..=90 {
        let id = u32_le(exe, start + 4 * i)?;
        if id == u32::MAX {
            return Ok(props);
        }
        if id >= 543 {
            return Err("Invalid RFD stage prop".into());
        }
        props.push(id);
    }
    Err("Unterminated RFD stage props".into())
}

impl Models {
    pub(crate) fn read(exe: &[u8]) -> Result<Self> {
        let mut normals = [0; 7];
        let at = data_offset(0x4594ec)?;
        for (i, v) in normals.iter_mut().enumerate() {
            *v = u32_le(exe, at + 4 * i)?;
        }
        let lists = data_offset(0x459c10)?;
        let stages = (0..35)
            .map(|i| stage(exe, u32_le(exe, lists + 4 * i)?))
            .collect::<Result<_>>()?;
        Ok(Self {
            names: names(exe)?,
            locations: sizes(exe, 0x4ee520, MODEL_SLOTS)?,
            extra: sizes(exe, 0x4eef28, 104)?,
            stages,
            normals,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prop_lists_allow_duplicates_and_require_the_terminator_after_ninety() -> Result<()> {
        let address = 0x459508;
        let start = data_offset(address)?;
        let mut exe = vec![0; start + 91 * 4];
        assert!(stage(&exe, address).is_err());
        exe[start + 90 * 4..].fill(0xff);
        assert_eq!(stage(&exe, address)?, vec![0; 90]);
        exe[start..start + 4].copy_from_slice(&543u32.to_le_bytes());
        assert!(stage(&exe, address).is_err());
        assert!(stage(&exe, 0)?.is_empty());
        Ok(())
    }

    #[test]
    fn a_missing_path_differs_from_a_shared_empty_string() -> Result<()> {
        let start = data_offset(0x458018)?;
        let mut exe = vec![0; data_offset(0x4594ec)?];
        exe[start..start + 4].copy_from_slice(&0x4034bcu32.to_le_bytes());
        exe[start + 4..start + 8].copy_from_slice(&0x4034bcu32.to_le_bytes());
        let parsed = names(&exe)?;
        assert_ne!(parsed.characters[0], 0);
        assert_eq!(parsed.characters[1], parsed.characters[0]);
        assert_eq!(parsed.characters[2], 0);
        let at = 0x4034bc - 0xff60;
        exe[at..at + 32].fill(b'A');
        assert!(names(&exe).is_err());
        Ok(())
    }
}
