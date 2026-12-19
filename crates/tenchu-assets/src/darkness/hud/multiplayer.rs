use super::*;

#[derive(Clone, Copy, Default)]
pub struct RosterEntry {
    pub character: i16,
    pub delay: i16,
    pub speed: i16,
}
pub struct Multiplayer {
    pub versus: [SpriteLayout; 32],
    pub coop: [SpriteLayout; 15],
    pub alternate: [SpriteLayout; 2],
    pub grid: [i8; 24],
    pub characters: [RosterEntry; 20],
    pub partners: [RosterEntry; 3],
    pub stage: [SpriteLayout; 22],
    pub headers: [SpriteLayout; 2],
    pub times: [SpriteLayout; 4],
    pub descriptions: [SpriteLayout; 6],
    pub slide: [u8; 20],
    pub stages: [[i16; 6]; 2],
    pub backdrop: SpriteLayout,
    pub missing: SpriteLayout,
}

fn roster<const N: usize>(exe: &[u8], address: u32) -> Result<[RosterEntry; N]> {
    let base = data_offset(address)?;
    let mut entries = [RosterEntry::default(); N];
    for (i, e) in entries.iter_mut().enumerate() {
        let at = base + i * 6;
        e.character = i16_le(exe, at)?;
        e.delay = i16_le(exe, at + 2)?;
        e.speed = i16_le(exe, at + 4)?;
    }
    Ok(entries)
}
impl Multiplayer {
    pub(super) fn read(exe: &[u8]) -> Result<Self> {
        let grid = slice(exe, data_offset(0x4c3368)?, 24)?;
        let grid = std::array::from_fn(|i| grid[i] as i8);
        // Both axes must have a target even with the two hidden dogs.
        if grid.iter().any(|&x| !(-1..20).contains(&x))
            || grid.chunks_exact(4).any(|r| r[1] < 0 || r[2] < 0)
            || [0, 3].iter().any(|&c| (1..4).all(|r| grid[4 * r + c] < 0))
        {
            return Err("Invalid RFD versus grid".into());
        }
        let mut stages = [[0; 6]; 2];
        for (i, id) in stages.iter_mut().flatten().enumerate() {
            *id = i16_le(exe, data_offset(0x4c3a64)? + 2 * i)?;
        }
        Ok(Self {
            versus: layouts(exe, 0x4c2f48)?,
            coop: layouts(exe, 0x4c33f8)?,
            alternate: [
                layouts::<1>(exe, 0x4c35d8)?[0],
                layouts::<1>(exe, 0x4c3348)?[0],
            ],
            grid,
            characters: roster(exe, 0x4c3380)?,
            partners: roster(exe, 0x4c35f8)?,
            stage: layouts(exe, 0x4c3610)?,
            times: layouts(exe, 0x4c38d0)?,
            headers: layouts(exe, 0x4c3950)?,
            descriptions: layouts(exe, 0x4c3990)?,
            slide: slice(exe, data_offset(0x4c3a50)?, 20)?.try_into().unwrap(),
            stages,
            backdrop: layouts::<1>(exe, 0x4c3a7c)?[0],
            missing: layouts::<1>(exe, 0x4c2f28)?[0],
        })
    }
}
