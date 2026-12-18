use crate::{Result, u32_le};

/// In order, the six story movies, 31 map previews and three sets of nine
/// tutorial slots. Empty strings in unused slots are part of the table.
pub fn paths(exe: &[u8]) -> Result<Vec<[u8; 64]>> {
    let mut paths = Vec::with_capacity(64);
    for (address, count) in [(0x45a490, 6), (0x4f5ff8, 31), (0x4fa8f0, 27)] {
        let start = super::data_offset(address)?;
        for i in 0..count {
            let pointer = u32_le(exe, start + 4 * i)?;
            let data = super::xbox_address(exe, pointer as usize, 64)?;
            let len = data
                .iter()
                .position(|&x| x == 0)
                .ok_or("Invalid RFD movie path")?;
            let mut path = [0; 64];
            path[..len].copy_from_slice(&data[..len]);
            paths.push(path);
        }
    }
    Ok(paths)
}
