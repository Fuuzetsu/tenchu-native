use super::{BLOCK, Entry};
use crate::{ReadAt, Result, check_span, slice, u16_le, u32_le};
use std::collections::BTreeSet;

const SIGNATURE: &[u8; 20] = b"MICROSOFT*XBOX*MEDIA";
const DESCRIPTOR: u64 = 32 * BLOCK;
// A full original Xbox DVD (XGD1) has a video partition before the game.
const XGD1_START: u64 = 0x30600;

pub(super) fn partition_sector(source: &impl ReadAt) -> Option<u64> {
    [0, XGD1_START].into_iter().find(|sector| {
        let offset = sector * BLOCK + DESCRIPTOR;
        let mut bytes = [0; 20];
        offset + bytes.len() as u64 <= source.byte_len()
            && source.read_exact_at(offset, &mut bytes).is_ok()
            && &bytes == SIGNATURE
    })
}

pub(super) fn root(source: &impl ReadAt) -> Result<Entry> {
    let bytes = source.read(DESCRIPTOR, BLOCK as usize)?;
    if !bytes.starts_with(SIGNATURE) || !bytes.ends_with(SIGNATURE) {
        return Err("Incomplete Xbox volume descriptor".into());
    }
    let sector = u32_le(&bytes, 20)?;
    let size = u32_le(&bytes, 24)?;
    check_span(u64::from(sector) * BLOCK, size.into(), source.byte_len())?;
    if !(14..=0x40000).contains(&size) {
        return Err("Invalid Xbox root directory".into());
    }
    Ok(Entry {
        name: "/".into(),
        sector,
        size,
        directory: true,
    })
}

pub(super) fn entries(data: &[u8], length: u64) -> Result<Vec<Entry>> {
    if data.is_empty() {
        return Ok(Vec::new());
    }
    let mut pending = vec![0];
    let mut seen = BTreeSet::new();
    let mut entries = Vec::new();
    while let Some(at) = pending.pop() {
        if !seen.insert(at) {
            return Err("Repeated Xbox directory link".into());
        }
        let row = slice(data, at, 14)?;
        let name = slice(data, at + 14, usize::from(row[13]))?;
        if name.is_empty() || name.iter().any(|b| matches!(b, 0 | b'/' | b'\\')) {
            return Err("Invalid Xbox disc filename".into());
        }
        let sector = u32_le(row, 4)?;
        let size = u32_le(row, 8)?;
        check_span(u64::from(sector) * BLOCK, u64::from(size), length)?;
        entries.push(Entry {
            name: String::from_utf8_lossy(name).to_ascii_uppercase(),
            sector,
            size,
            directory: row[12] & 0x10 != 0,
        });
        for link in [u16_le(row, 0)?, u16_le(row, 2)?] {
            if link != 0 {
                pending.push(usize::from(link) * 4);
            }
        }
    }
    Ok(entries)
}

#[test]
fn xbox_links_use_words_and_reject_cycles_and_bad_extents() {
    let mut data = [0u8; 40];
    data[2] = 5;
    data[13..15].copy_from_slice(&[1, b'a']);
    data[33..35].copy_from_slice(&[1, b'b']);
    assert_eq!(entries(&data, BLOCK).unwrap()[1].name, "B");
    data[20] = 5;
    assert!(entries(&data, BLOCK).is_err());
    data[20] = 0;
    data[24] = 1;
    data[28] = 1;
    assert!(entries(&data, BLOCK).is_err());
    assert!(entries(&data[..33], BLOCK * 2).is_err());
}
