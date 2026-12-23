//! S4 stores bones in tree order. The first loaded skeleton establishes
//! the joint lookup used by subsequent characters.
use super::*;

#[derive(Default)]
pub(crate) struct Rig {
    pub tables: tenchu_assets::darkness::motions::Proportions,
    pub(crate) joints: [u8; 31],
    pub(crate) mapped: bool,
    pub(crate) styles: [styles::PlayerStyle; crate::arena::SLOTS],
}

fn digits(a: u8, b: u8) -> Option<u8> {
    if a.is_ascii_digit() && b.is_ascii_digit() {
        Some((a - b'0') * 10 + (b - b'0'))
    } else {
        None
    }
}

fn joint(name: &[u8]) -> i8 {
    match name {
        b"root" => 0,
        [b'E', b'X', b'-', b'0', n @ b'0'..=b'6'] => 1 + (n - b'0') as i8,
        &[a, b, b'-', b'j', b'n', b't'] => {
            digits(a, b).filter(|&n| n < 23).map_or(-1, |n| 8 + n as i8)
        }
        _ => -1,
    }
}

fn slot(name: &[u8]) -> i8 {
    match name {
        [b'E', b'X', b'-', b'0', b'6', ..] => 23,
        &[a, b, b'-', b'j', b'n', b't', ..] => {
            digits(a, b).filter(|&n| n < 23).map_or(-1, |n| n as i8)
        }
        _ => -1,
    }
}

fn name(bytes: &[u8]) -> &[u8] {
    &bytes[..bytes.iter().position(|&n| n == 0).unwrap_or(bytes.len())]
}

impl Rig {
    pub fn new(tables: tenchu_assets::darkness::motions::Proportions) -> Self {
        Self {
            tables,
            ..Default::default()
        }
    }

    pub fn bone(&self, joint: u32) -> u32 {
        self.joints.get(joint as usize).copied().unwrap_or(0).into()
    }

    pub fn load(&mut self, ram: &mut Memory<'_>, mesh: u32, data: u32) -> Result<()> {
        let count = ram.read::<u8>(mesh + 0x1890)?;
        if count > 35 {
            return Err("Invalid RFD skeleton length".into());
        }
        let skeleton = ram.read::<u32>(mesh + 0x938)?;
        let mut palette = ram.read::<u8>(mesh + 0x32a)?;
        for i in 0..u32::from(count) {
            let file = data + i * 272;
            let mut d = Description::zeroed();
            for (index, out) in d.names.chunks_exact_mut(32).enumerate() {
                let raw = ram.read::<[u8; 32]>(file + index as u32 * 32)?;
                let label = name(&raw);
                out[..label.len()].copy_from_slice(label);
            }
            d.inverse_bind = ram.read(file + 64)?;
            d.bind = ram.read(file + 128)?;
            d.external_position = ram.read(file + 240)?;
            let [parent, child, sibling] = ram.read::<[i32; 3]>(file + 256)?.map(|n| n as i8);
            d.parent = parent;
            d.child = child;
            d.sibling = sibling;
            let label = name(&d.names[..32]);
            d.palette = slot(label);
            d.joint = joint(label);
            if d.palette >= 0 {
                palette = palette.wrapping_add(1);
            }
            ram.write(skeleton + i * 224, bytes_of(&d))?;
            let bone = Bone {
                blend: 1,
                ..Bone::zeroed()
            };
            ram.write(mesh + 0x940 + i * 112, bytes_of(&bone))?;
        }
        ram.write(mesh + 0x32a, &[palette])?;
        if !self.mapped {
            // The original iterates all 103 slots, even for a shorter rig.
            for i in 0..103 {
                let raw = ram.read::<[u8; 32]>(skeleton + i * 224)?;
                if let Some(out) = self.joints.get_mut(joint(name(&raw)) as usize) {
                    *out = i as u8;
                }
            }
            self.mapped = true;
        }
        Ok(())
    }
}

fn lower(a: f32, b: f32) -> f32 {
    if a > b { b } else { a }
}

impl Rig {
    pub fn fit(&self, ram: &mut Memory<'_>, [saved, model, id, resources]: [u32; 4]) -> Result<()> {
        if u32::from(ram.read::<u16>(model + 216)?) == id {
            return Ok(());
        }
        let mesh = ram.read::<u32>(model + 384)?;
        let donor = slots::mesh(ram, resources, id)?;
        let source = if donor != 0 && ram.read::<u32>(donor + 0x88)? != 0 {
            donor
        } else {
            mesh
        };
        let skeleton = ram.read::<u32>(source + 0x938)?;
        let profile = self.tables.reference(id as u16);
        let count = usize::from(ram.read::<u8>(mesh + 0x1890)?);
        if count > 35 {
            return Err("Invalid RFD bone count for fitting".into());
        }
        let mut temporary = [math::IDENTITY; 35];
        let temporary = &mut temporary[..count];
        for (i, matrix) in temporary.iter_mut().enumerate() {
            *matrix = ram.read(mesh + 0x940 + i as u32 * 112)?;
        }
        let mut previous_height = 0.;
        let mut feet = [None; 2];
        for i in 0..count {
            let d: Description = ram.read(skeleton + i as u32 * 224)?;
            let mut bind = d.bind[3];
            if let Some(table) = profile {
                let &[x, y, z] = table
                    .get(d.joint as usize)
                    .ok_or("Invalid RFD fitting joint")?;
                bind = [x, 0. - y, z, 1.];
            } else {
                bind[3] = 1.;
            }
            let mut current = temporary[i];
            if d.joint > 1 && d.parent >= 0 {
                let parent = temporary
                    .get(d.parent as usize)
                    .ok_or("Invalid RFD fitting parent")?;
                current[3][..3].copy_from_slice(&math::transform(parent, bind)[..3]);
            } else if d.joint == 1 && i != 0 {
                current[3][1] -= temporary[i - 1][3][1];
                current[3][1] += previous_height;
            }
            if matches!(d.joint, 2 | 3) {
                feet[d.joint as usize - 2] = Some(current[3][1]);
            }
            previous_height = bind[1];
            temporary[i] = current;
        }
        let [Some(a), Some(b)] = feet else {
            return Err("RFD fitting skeleton has no foot pair".into());
        };
        let live = |joint| ram.read::<f32>(mesh + 0x940 + self.bone(joint) * 112 + 52);
        let shift = lower(a, b) - lower(live(2)?, live(3)?);
        for (base, stride, n) in [
            (mesh + 0x940, 112, count),
            (mesh + 0x330, 64, usize::from(ram.read::<u8>(mesh + 0x32a)?)),
        ] {
            for index in 0..n as u32 {
                let y = base + index * stride + 52;
                let value = ram.read::<f32>(y)? + shift;
                ram.write(y, bytes_of(&value))?;
            }
        }
        if ram.read::<u16>(model + 362)? != 0 {
            for i in 0..joint_count(ram, model)? {
                let joint = pose(ram, model, i)?;
                for address in [joint, saved + i * size_of::<Pose>() as u32] {
                    let flags = ram.read::<u16>(address)? & !WORLD_READY;
                    ram.write(address, bytes_of(&flags))?;
                }
                let y = joint + 80 + 52;
                let value = ram.read::<f32>(y)? - shift;
                ram.write(y, bytes_of(&value))?;
            }
        }
        crate::model::bounds(ram, model)
    }
}

#[test]
fn exact_joint_names_and_palette_prefixes_are_distinct() {
    assert_eq!((joint(b"EX-06"), slot(b"EX-06")), (7, 23));
    assert_eq!((joint(b"22-jnt"), slot(b"22-jnt")), (30, 22));
    assert_eq!((joint(b"00-jnt-alt"), slot(b"00-jnt-alt")), (-1, 0));
    assert_eq!(joint(b"23-jnt"), -1);
    assert_eq!(joint(b"root"), 0);
}
