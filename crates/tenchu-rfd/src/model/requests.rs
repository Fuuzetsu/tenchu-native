//! Stage and menu model requests. The slot owns the animation bank,
//! even when another character supplies the mesh.
use super::*;
use crate::{
    host::{Host, op},
    items,
};
use tenchu_assets::ReadAt;

const OMIT_MESH: u32 = 1;
const OMIT_MOTION: u32 = 2;
const LEGACY: u32 = 4;
const EXTRA_MESH: u32 = 8;
const EXTRA_BOTH: u32 = 16;
const END: u16 = u16::MAX;
const PHASE: u32 = 0x32;
const REQUEST: u32 = 0x34;

#[derive(Default)]
pub(crate) struct Loading {
    model: u32,
    item: u32,
    equipment: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Scene {
    models: cache::Scene,
    slots: u32,
    files: u32,
    base: u32,
    extra: u32,
    items: u32,
    equipment: u32,
    item_paths: u32,
    equipment_paths: u32,
    bags: u32,
    layout: u32,
    flags: u32,
    split: u32,
    language: u32,
    online: u32,
}

impl Scene {
    fn source(&self, ram: &Memory<'_>, slot: u32) -> Result<u32> {
        let single = self.split == 0;
        let japanese = self.language == 0;
        let early = self.flags & 1 == 0;
        let hero = [2, 6, 9].get(self.layout as usize).copied();
        Ok(match slot {
            2 if single && hero == Some(2) => {
                if items::has_item(ram, self.bags, 21)? {
                    0
                } else if early {
                    1
                } else {
                    2
                }
            }
            2 if !single && early => 1,
            6 if single && hero == Some(6) && items::has_item(ram, self.bags, 21)? => 5,
            9 | 39 | 52 if japanese => slot - 1,
            11 if single && japanese => 10,
            3 if single && hero == Some(2) => 2,
            3 if single && hero == Some(9) => 4,
            _ => slot,
        })
    }

    fn legacy<S: ReadAt>(
        &self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        source: u32,
    ) -> Result<bool> {
        let pending = &host.loading;
        let (index, models, files, mode, last) = match source {
            93 => (pending.item, self.items, self.item_paths, 0, 70),
            94 => (
                pending.equipment,
                self.equipment,
                self.equipment_paths,
                2,
                35,
            ),
            _ => return Ok(false),
        };
        let path = ram.read(files + 4 * index)?;
        let addr = models + legacy::STRIDE * index;
        legacy::open(host, ram, [addr, self.models.device, path, mode])?;
        if index == last {
            return Ok(true);
        }
        if source == 93 {
            host.loading.item += 1;
        } else {
            host.loading.equipment += 1;
        }
        Ok(false)
    }

    fn sizes(&self, ram: &Memory<'_>, source: u32, flags: u32) -> Result<(bool, bool)> {
        let extra = flags & (EXTRA_MESH | EXTRA_BOTH) != 0;
        if extra && source >= 104 {
            return Err("Invalid RFD extra model".into());
        }
        let base = if extra { self.extra } else { self.base };
        let [_, mesh, _, alt, _, motion] = ram.read::<[i32; 6]>(base + 24 * source)?;
        let (mesh, motion) = if extra {
            (mesh, if flags & EXTRA_MESH != 0 { 0 } else { motion })
        } else {
            let motion = if self.language == 0 && alt != 0 {
                alt
            } else {
                motion
            };
            (
                if flags & OMIT_MESH != 0 { 0 } else { mesh },
                if flags & OMIT_MOTION != 0 { 0 } else { motion },
            )
        };
        Ok((mesh != 0, motion != 0 && motion != -1))
    }

    fn load<S: ReadAt>(
        &self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        task: u32,
        [source, id, flags]: [u32; 3],
    ) -> Result<bool> {
        if id >= slots::COUNT || source >= slots::COUNT {
            return Err("Invalid RFD requested model slot".into());
        }
        if flags & LEGACY != 0 {
            return self.legacy(host, ram, source);
        }
        let (mesh, motion) = self.sizes(ram, source, flags)?;
        let phase = ram.read::<u16>(task + PHASE)?;
        let slot = self.slots + slots::SIZE * id;
        let pool = pool::Pool(self.models.pool);
        if phase == 0 && mesh {
            let existing = ram.read::<u32>(slot)?;
            if existing != 0 {
                if ram.read::<u32>(existing + 0x18d8)? != source {
                    host.drop_character(ram, self.slots, id)?;
                }
                host.loading.model = 0;
            }
            let [file, _, alt, texture] = ram.read::<[u32; 4]>(self.files + 16 * source)?;
            if ram.read::<u32>(slot)? == 0 && file != 0 {
                if host.loading.model == 0 {
                    let bank = ram.read(slot + 8)?;
                    host.loading.model = if bank == 0 { pool.acquire(ram)? } else { bank };
                }
                let model = host.loading.model;
                if model == 0 {
                    return Err("RFD model pool exhausted".into());
                }
                for (dir, offset) in [(alt, 0x309), (texture, 0x319)] {
                    if dir != 0 {
                        let name = ram.string(dir)?;
                        if name.len() >= 16 {
                            return Err("RFD texture folder too long".into());
                        }
                        ram.write(model + offset, name.as_bytes())?;
                        ram.write(model + offset + name.len() as u32, &[0])?;
                    }
                }
                if !host.open_character(ram, model, file, self.models, false)? {
                    return Ok(false);
                }
                ram.write(model + 0x18d8, bytes_of(&[source, id]))?;
                ram.write(slot, bytes_of(&model))?;
                host.loading.model = 0;
            }
        }
        if phase <= 2 {
            ram.write(task + PHASE, bytes_of(&2u16))?;
            let [_, file, alternate, _] = ram.read::<[u32; 4]>(self.files + 16 * id)?;
            if motion && ram.read::<u32>(slot + 8)? == 0 && file != 0 {
                if host.loading.model == 0 {
                    let mut model = ram.read(slot)?;
                    if model == 0 {
                        model = pool.acquire(ram)?;
                        if model == 0 {
                            return Err("RFD model pool exhausted".into());
                        }
                        ram.write(slot, bytes_of(&model))?;
                    }
                    host.loading.model = model;
                }
                let model = host.loading.model;
                let use_alt = self.language == 0
                    && ram.read::<i32>(self.base + 24 * id + 12)? != 0
                    && self.online == 0;
                let file = if use_alt { alternate } else { file };
                if !host.open_character(ram, model, file, self.models, true)? {
                    return Ok(false);
                }
                ram.write(model + 0x18d8, bytes_of(&[source, id]))?;
                let animation = ram.read::<u32>(model + 0x930)?;
                ram.write(slot + 8, bytes_of(&animation))?;
                ram.write(slot, bytes_of(&model))?;
                host.loading.model = 0;
            }
        }
        let flags = ram.read::<u32>(slot + 12)?;
        ram.write(
            slot + 12,
            bytes_of(&((flags | 0x100000 | slots::READY) & !slots::UNAVAILABLE)),
        )?;
        ram.write(task + PHASE, &[0; 2])?;
        Ok(true)
    }
}
fn merge(ram: &mut Memory<'_>, mut dest: u32, mut left: u32, mut right: u32) -> Result<()> {
    // The 23rd entry is overwritten by the sentinel.
    for _ in 0..22 {
        let a = ram.read::<[u16; 2]>(left)?;
        let b = ram.read::<[u16; 2]>(right)?;
        if a[0] == END && b[0] == END {
            break;
        }
        let entry = match a[0].cmp(&b[0]) {
            std::cmp::Ordering::Equal => {
                left += 4;
                right += 4;
                [a[0], a[1] & b[1]]
            }
            std::cmp::Ordering::Less => {
                left += 4;
                a
            }
            std::cmp::Ordering::Greater => {
                right += 4;
                b
            }
        };
        ram.write(dest, bytes_of(&entry))?;
        dest += 4;
    }
    ram.write(dest, bytes_of(&[END; 2]))
}

pub(crate) fn request<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    service: u32,
    [a, b, c, _]: [u32; 4],
) -> Result<u32> {
    match service {
        op::MergeModelLists => merge(ram, a, b, c)?,
        op::ReleaseModelList => {
            let mut cursor = b;
            loop {
                let id = ram.read::<u16>(cursor)?;
                if id == END {
                    break;
                }
                host.drop_character(ram, a, u32::from(id))?;
                cursor += 4;
            }
        }
        op::LoadModelSlot => {
            let scene: Scene = ram.read(a)?;
            let entry = ram.read(c)?;
            return Ok(u32::from(scene.load(host, ram, b, entry)?));
        }
        op::LoadModelList => {
            let scene: Scene = ram.read(a)?;
            let index = ram.read::<u16>(b + REQUEST)?;
            let [slot, flags] = ram.read::<[u16; 2]>(c + 4 * u32::from(index))?;
            if slot == END {
                ram.write(b + REQUEST, &[0; 2])?;
                return Ok(1);
            }
            let id = u32::from(slot);
            let source = scene.source(ram, id)?;
            if scene.load(host, ram, b, [source, id, u32::from(flags)])? {
                ram.write(b + REQUEST, bytes_of(&index.wrapping_add(1)))?;
            }
            return Ok(0);
        }
        _ => unreachable!(),
    }
    Ok(1)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    #[test]
    fn combined_requests_keep_both_kinds_of_data_and_reserve_the_sentinel() -> Result<()> {
        let mut bytes = vec![0xa5; 768];
        let mut ram = Memory(&mut bytes);
        let mut left: Vec<[u16; 2]> = (0..24).step_by(2).map(|i| [i, 1]).collect();
        left.push([END; 2]);
        let mut right: Vec<[u16; 2]> = (1..24).map(|i| [i, 2]).collect();
        right.push([END; 2]);
        ram.write(16, bytemuck::cast_slice(&left))?;
        ram.write(128, bytemuck::cast_slice(&right))?;
        merge(&mut ram, 384, 16, 128)?;
        assert_eq!(ram.read::<[[u16; 2]; 3]>(384)?, [[0, 1], [1, 2], [2, 0]]);
        assert_eq!(
            ram.read::<[[u16; 2]; 3]>(384 + 21 * 4)?,
            [[21, 2], [END; 2], [0xa5a5; 2]]
        );
        Ok(())
    }
}
