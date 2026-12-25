//! Stage and menu model requests. The slot owns the animation bank,
//! even when another character supplies the mesh.
mod scenes;
use super::*;
use crate::{
    host::{Host, op},
    items,
};
pub(crate) use scenes::request;
use tenchu_assets::{
    ReadAt,
    darkness::layout::resources::{BORROWED_MOTION, Models},
};

// A shared filename retains a single address for the legacy prop cache.
pub(crate) fn bind_paths(
    ram: &mut Memory<'_>,
    models: &Models,
    [characters, props, base, capacity]: [u32; 4],
) -> Result<u32> {
    let paths = &models.names;
    if paths.strings.len() > capacity as usize || base.checked_add(capacity).is_none() {
        return Err("RFD model path table exceeds its storage".into());
    }
    ram.write(base, &paths.strings)?;
    for (start, table) in [(characters, &paths.characters), (props, &paths.props)] {
        for (i, &offset) in table.iter().enumerate() {
            let address = if offset == 0 { 0 } else { base + offset };
            ram.write(start + 4 * i as u32, bytes_of(&address))?;
        }
    }
    Ok(0)
}

const OMIT_MESH: u32 = 1;
const OMIT_MOTION: u32 = 2;
const LEGACY: u32 = 4;
const EXTRA_MESH: u32 = 8;
const EXTRA_BOTH: u32 = 16;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Loading {
    model: u32,
    item: u32,
    equipment: u32,
    merged: Vec<[u16; 2]>,
    pub(crate) movesets: [Option<Swap>; crate::arena::SLOTS],
    pub(crate) unarmed: bool,
    pub(crate) execution: Option<crate::campaign::Hero>,
    props_ready: bool,
    pub(super) cloth_file: u32,
}

impl Loading {
    fn add_fighter(&mut self, slots: &[[u16; 2]]) {
        for &[slot, flags] in slots {
            if let Some(entry) = self.merged.iter_mut().find(|v| v[0] == slot) {
                // A cutscene-only mesh (e.g. BS03 in Bamboo Forest) has
                // no motion bank in the extra archive. Keep the slot, but
                // satisfy the player's request from the full gameplay list.
                let parts = BORROWED_MOTION | (OMIT_MOTION | EXTRA_MESH | EXTRA_BOTH) as u16;
                entry[1] &= flags | !parts;
            } else {
                self.merged.push([slot, flags]);
            }
        }
    }
    fn add_fists(&mut self) {
        self.add_fighter(&[[9, 0]]);
    }
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub(crate) struct Swap {
    pub original: u8,
    pub fighter: u8,
}

impl Swap {
    fn new(original: u32, selection: Option<u32>) -> Option<Self> {
        use tenchu_assets::darkness::arena;
        let fighter = arena::fighter(selection?)?.id;
        let original = arena::fighter(original)?.id;
        (original != fighter).then_some(Self { original, fighter })
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Scene {
    cache: cache::Scene,
    slots: u32,
    files: u32,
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
        legacy::open(host, ram, [addr, self.cache.device, path, mode])?;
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

    fn sizes(&self, catalog: &Models, source: u32, flags: u32) -> Result<(bool, bool)> {
        let extra = flags & (EXTRA_MESH | EXTRA_BOTH) != 0;
        let rows = if extra {
            &catalog.extra
        } else {
            &catalog.locations
        };
        let &[mesh, alt, motion] = rows
            .get(source as usize)
            .ok_or("Invalid RFD model location")?;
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
        part: &mut u16,
        [source, id, flags]: [u32; 3],
    ) -> Result<bool> {
        if id >= slots::COUNT || source >= slots::COUNT {
            return Err("Invalid RFD requested model slot".into());
        }
        if flags & LEGACY != 0 {
            return self.legacy(host, ram, source);
        }
        let (mesh, motion) = self.sizes(&host.files.resources.catalog, source, flags)?;
        let phase = *part;
        let slot = self.slots + slots::SIZE * id;
        let pool = host.models.pool;
        if phase == 0 && mesh {
            let existing = ram.read::<u32>(slot)?;
            if existing != 0 && ram.read::<u32>(existing + 0x18d8)? != source {
                host.drop_character(ram, self.slots, id)?;
                host.loading.model = 0;
            }
            let [file, _, alt, texture] = ram.read::<[u32; 4]>(self.files + 16 * source)?;
            let current = ram.read::<u32>(slot)?;
            if file != 0 && (current == 0 || !slots::ready(ram, self.slots, id)?) {
                // A later scene can add a mesh to a borrowed motion bank.
                if current != 0 {
                    host.loading.model = current;
                }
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
                if !host.open_character(ram, model, file, self.cache, false)? {
                    return Ok(false);
                }
                ram.write(model + 0x18d8, bytes_of(&[source, id]))?;
                ram.write(slot, bytes_of(&model))?;
                host.loading.model = 0;
            }
        }
        if phase <= 2 {
            *part = 2;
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
                    && host.files.resources.catalog.locations[id as usize][1] != 0
                    && self.online == 0;
                let file = if use_alt { alternate } else { file };
                if !host.open_character(ram, model, file, self.cache, true)? {
                    return Ok(false);
                }
                ram.write(model + 0x18d8, bytes_of(&[source, id]))?;
                let animation = ram.read::<u32>(model + 0x930)?;
                ram.write(slot + 8, bytes_of(&animation))?;
                ram.write(slot, bytes_of(&model))?;
                host.loading.model = 0;
            }
        }
        *part = 0;
        // Only the scene or an actual player model may enable spawning.
        // Ayame's final stage defers BS02 and PL00 to its second load.
        if flags == u32::from(BORROWED_MOTION) {
            return Ok(true);
        }
        let flags = ram.read::<u32>(slot + 12)?;
        ram.write(
            slot + 12,
            bytes_of(&((flags | 0x100000 | slots::READY) & !slots::UNAVAILABLE)),
        )?;
        Ok(true)
    }
}

fn merge(mut left: &[[u16; 2]], mut right: &[[u16; 2]]) -> Vec<[u16; 2]> {
    // Entry 23 in the Xbox buffer is overwritten by the sentinel.
    let mut result = Vec::new();
    while result.len() < 22 {
        let next = match (left.split_first(), right.split_first()) {
            (Some((a, l)), Some((b, r))) if a[0] == b[0] => {
                left = l;
                right = r;
                [a[0], a[1] & b[1]]
            }
            (Some((a, l)), Some((b, _))) if a[0] < b[0] => {
                left = l;
                *a
            }
            (_, Some((b, r))) => {
                right = r;
                *b
            }
            (Some((a, l)), None) => {
                left = l;
                *a
            }
            _ => break,
        };
        result.push(next);
    }
    result
}

#[test]
fn combined_requests_keep_both_kinds_of_data_and_reserve_the_sentinel() {
    let left: Vec<_> = (0..24).step_by(2).map(|i| [i, 1]).collect();
    let right: Vec<_> = (1..24).map(|i| [i, 2]).collect();
    let result = merge(&left, &right);
    assert_eq!(&result[..3], &[[0, 1], [1, 2], [2, 0]]);
    assert_eq!(result.len(), 22);
    assert_eq!(result[21], [21, 2]);
}
