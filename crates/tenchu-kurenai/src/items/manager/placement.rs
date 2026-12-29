use super::{Item, Manager, State};
use crate::{
    items::{Rack, Selection},
    player::Resources,
    random::Random,
};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};
use std::sync::Arc;
use tenchu_assets::{
    Result,
    kurenai::{
        items::{BASE, ItemMap},
        player::Hero,
    },
};

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Loader {
    slot: super::FreeSlot,
    #[serde(skip)]
    map: Arc<ItemMap>,
    index: usize,
    rack: Rack,
}

impl Item {
    pub(crate) fn hero_variant(code: i16, hero: Hero) -> Option<i16> {
        use Hero::{Ayame, Rin};
        Some(match (hero, code) {
            (Rin, 0x2721) => 0x271c,
            (Rin, 0x2722) => 0x271f,
            (Rin, 0x2723) => 0x2720,
            (Rin, 0x274d) => 0x2746,
            (Rin, 0x274a | 0x274b | 0x274e | 0x2761) => return None,
            (Ayame, 0x271c) => 0x2721,
            (Ayame, 0x271f) => 0x2722,
            (Ayame, 0x2720) => 0x2723,
            (Ayame, 0x2746) => 0x274d,
            (Ayame, 0x2748 | 0x2749 | 0x2760) => return None,
            (Ayame, 0x274a) => 0x274b,
            _ => code,
        })
    }
}

fn remap(code: i16, hero: Hero, rack: &Rack, selection: &Selection) -> Option<i16> {
    let code = Item::hero_variant(code, hero)?;
    if matches!(code, 0x2760 | 0x2761)
        && (rack.acquired(code) || selection.chosen.iter().any(|s| s.item == code))
    {
        return None;
    }
    Some(code)
}

impl Manager {
    pub fn start_placements(&mut self, map: impl Into<Arc<ItemMap>>, rack: &Rack) -> Result<()> {
        let map = map.into();
        if self.loader.is_some() {
            return Err("Kurenai item placement already running".into());
        }
        if map
            .records
            .iter()
            .any(|p| p.facing >= 8 || !(BASE..BASE + 114).contains(&p.code))
        {
            return Err("Invalid Kurenai placement record".into());
        }
        let slot = self.free.pop().ok_or("Kurenai item pool full")?;
        self.loader = Some(Loader {
            slot,
            map,
            index: 0,
            rack: rack.clone(),
        });
        Ok(())
    }

    pub(crate) fn resume_placements(&mut self, map: &Arc<ItemMap>) -> Result<()> {
        if let Some(loader) = &mut self.loader {
            if loader.index > map.records.len() {
                return Err("Invalid Kurenai item placement cursor".into());
            }
            loader.map = Arc::clone(map);
        }
        Ok(())
    }

    pub fn placing(&self) -> bool {
        self.loader.is_some()
    }

    pub(super) fn place(
        &mut self,
        data: &Resources,
        selection: &Selection,
        random: &mut Random,
        timer: &mut impl FnMut() -> u16,
    ) {
        let Some(loader) = self.loader.as_mut() else {
            return;
        };
        let Some(&row) = loader.map.records.get(loader.index) else {
            self.free.push(loader.slot);
            self.loader = None;
            return;
        };
        loader.index += 1;
        let mut stored = row.stored;
        if row.code == 0x2774 && stored == 0x2774 {
            stored = loader.map.choices[random.integer(4, timer()) as usize];
        }
        let mut count = i32::from(row.minimum);
        if row.minimum < row.maximum {
            count += random.integer(i32::from(row.maximum) - count, timer());
        }
        let hero = data.definition.hero;
        let Some(code) = remap(row.code, hero, &loader.rack, selection) else {
            return;
        };
        if code == 0x2774 {
            let Some(mapped) = remap(stored, hero, &loader.rack, selection) else {
                return;
            };
            stored = mapped;
        }
        let Ok(id) = self.allocate(None, code) else {
            return;
        };
        let item = self.item_mut(id).unwrap();
        item.state = State::MapInit;
        item.body.position = row.position.into();
        item.body.offset = data.items.world[(code - BASE) as usize].body_offset;
        item.angles.y = [
            0.,
            -FRAC_PI_4,
            -FRAC_PI_2,
            -3. * FRAC_PI_4,
            PI,
            3. * FRAC_PI_4,
            FRAC_PI_2,
            FRAC_PI_4,
        ][usize::from(row.facing)];
        item.stored_code = stored;
        item.stored_count = count as i16;
    }
}
