//! Room light sets group source lists in the order the camera considers them.
use super::{Light, data_offset, xyz};
use crate::{Result, slice, u32_le};

#[derive(Default)]
pub struct Room {
    pub groups: Vec<Vec<Light>>,
    pub sets: Vec<Set>,
    pub ambient: Option<[f32; 4]>,
    pub indoor: Option<[f32; 4]>,
    pub fixed: Vec<Light>,
    pub flames: Vec<Vec<[f32; 3]>>,
    pub campfire: Option<[f32; 3]>,
}

pub struct Set {
    pub count: usize,
    pub groups: [u8; 4],
}

fn group(exe: &[u8], address: u32, n: usize) -> Result<Vec<Light>> {
    if n == 0 {
        return Ok(Vec::new());
    }
    let base = data_offset(address)?;
    if n > 256 {
        return Err("Invalid RFD room light count".into());
    }
    (0..n).map(|i| Light::read(exe, base + 32 * i)).collect()
}

fn ambient(exe: &[u8], address: u32) -> Result<[f32; 4]> {
    let at = data_offset(address)?;
    let [x, y, z] = xyz(exe, at)?;
    Ok([x, y, z, super::float(exe, at + 12)?])
}

impl Room {
    pub fn all(exe: &[u8]) -> Result<Vec<Self>> {
        let mut rooms: Vec<_> = (0..31).map(|_| Room::default()).collect();
        for (stage, groups, n, sets, m) in [
            (0, 0x4b5bb8, 1, 0x4b5bc0, 1),
            (1, 0x4b6530, 3, 0x4b6548, 2),
            (2, 0x4b7f60, 12, 0x4b7fc0, 24),
            (3, 0x4b98e0, 15, 0x4b9958, 28),
            (4, 0x4b9fd8, 6, 0x4ba008, 16),
            (5, 0x4bbd70, 11, 0x4bbce0, 18),
            (6, 0x4bcf40, 11, 0x4bcf98, 21),
            (7, 0x4bd9b8, 14, 0x4bda28, 22),
            (8, 0x4beb10, 9, 0x4beb58, 12),
            (9, 0x4bf0d8, 9, 0x4bf120, 10),
            (16, 0x4b5c38, 1, 0, 0),
            (17, 0x4bf4e0, 4, 0x4bf500, 2),
            (29, 0x4bfe28, 2, 0x4bfe38, 2),
            (30, 0x4c04c0, 3, 0x4c04d8, 3),
        ] {
            let room = &mut rooms[stage];
            for i in 0..n {
                let at = data_offset(groups)? + 8 * i;
                let count = u32_le(exe, at)? as usize;
                room.groups.push(group(exe, u32_le(exe, at + 4)?, count)?);
            }
            for i in 0..m {
                let at = data_offset(sets)? + 8 * i;
                let count = u32_le(exe, at)? as usize;
                let mut groups = [0; 4];
                groups.copy_from_slice(slice(exe, at + 4, 4)?);
                if count > 4 || groups[..count].iter().any(|&id| usize::from(id) >= n) {
                    return Err("Invalid RFD light group selector".into());
                }
                room.sets.push(Set { count, groups });
            }
        }
        for (stage, address) in [
            (0, 0x4a96d8),
            (1, 0x4a9ee8),
            (2, 0x4aa2f8),
            (3, 0x4aae88),
            (4, 0x4ac350),
            (5, 0x4ad550),
            (6, 0x4aec30),
            (7, 0x4af9a0),
            (17, 0x4b32d0),
            (26, 0x4b3c00),
            (29, 0x4b3c90),
            (30, 0x4b4640),
        ] {
            rooms[stage].ambient = Some(ambient(exe, address)?);
        }
        rooms[4].indoor = Some(ambient(exe, 0x4ad440)?);
        rooms[5].indoor = Some(ambient(exe, 0x4ad5e0)?);
        rooms[0].fixed = group(exe, 0x4a96e8, 19)?;
        rooms[0].fixed.extend(group(exe, 0x4a9948, 19)?);
        rooms[2].fixed = group(exe, 0x4aa308, 1)?;
        rooms[5].fixed = group(exe, 0x4ad560, 4)?;
        rooms[9].fixed = group(exe, 0x4bf170, 1)?;
        // Arrays in task creation order. Stages 5, 7, 12 and 17 have a
        // different physical order in the data section.
        for (stage, address, counts) in [
            (2, 0x4b8080, &[17, 6, 8][..]),
            (3, 0x4b8388, &[4, 3, 6, 1]),
            (5, 0x4bac60, &[86, 82]),
            (5, 0x4ba350, &[34, 7, 15, 13, 9, 22, 32, 13]),
            (5, 0x4bb6e0, &[2, 21, 3]),
            (6, 0x4bc5b8, &[25, 33, 4, 22, 2]),
            (7, 0x4bd218, &[11]),
            (7, 0x4bd428, &[22]),
            (7, 0x4bd2c8, &[22]),
            (7, 0x4bd588, &[7, 13]),
            (8, 0x4be640, &[14, 9, 6, 9, 14]),
            (9, 0x4bebf8, &[11, 14, 14, 9, 5]),
            (10, 0x4b56e4, &[3]),
            (12, 0x4b58b8, &[6]),
            (12, 0x4b57c8, &[15]),
            (17, 0x4bf210, &[16]),
            (17, 0x4bf190, &[4, 4]),
            (29, 0x4bfa10, &[17, 7]),
            (30, 0x4bff08, &[13, 15, 1]),
        ] {
            let mut base = data_offset(address)?;
            for &count in counts {
                let positions = (0..count)
                    .map(|i| xyz(exe, base + 16 * i))
                    .collect::<Result<_>>()?;
                rooms[stage].flames.push(positions);
                base += 16 * count;
            }
        }
        rooms[6].campfire = Some(xyz(exe, data_offset(0x4bd204)?)?);
        Ok(rooms)
    }
}
