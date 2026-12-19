//! The light selector, cutscene commands and equipment room share three
//! mutable lists. Fixed emitters use independent, immutable site arrays.
use super::fixed::Batch;
use glam::Vec3;
use tenchu_assets::Result;

pub(super) const CANDLES: usize = 2;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct List {
    pub positions: [Vec3; 32],
    pub lights: [i16; 32],
    pub count: usize,
    pub capacity: usize,
}

impl List {
    pub fn set(&mut self, points: &[[f32; 4]]) {
        self.count = points.len();
        for (dst, point) in self.positions.iter_mut().zip(points) {
            *dst = Vec3::from_slice(point);
        }
    }

    pub fn add(&mut self, position: Vec3, light: i16) -> Result<()> {
        *self
            .positions
            .get_mut(self.count)
            .ok_or("RFD event flame list overflow")? = position;
        self.lights[self.count] = light;
        self.count += 1;
        Ok(())
    }

    fn reserve(&mut self, count: usize) -> Result<()> {
        if count > self.positions.len() {
            return Err("Invalid RFD flame list size".into());
        }
        self.capacity = count;
        self.count = 0;
        self.positions[..count].fill(Vec3::ZERO);
        Ok(())
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Lists {
    pub groups: [List; 3],
    pub contacts: List,
}

impl Lists {
    pub fn clear(&mut self, mask: u32) {
        for (i, group) in self.groups.iter_mut().enumerate() {
            if mask & (1 << i) != 0 {
                group.count = 0;
            }
        }
    }

    pub(super) fn clear_lights(&mut self) {
        for group in &mut self.groups[..2] {
            group.lights.fill(0);
        }
    }

    pub(super) fn reserve_contacts(&mut self, count: usize) -> Result<()> {
        self.contacts.reserve(count)
    }

    pub(super) fn contact_capacity(&self) -> Option<usize> {
        let list = &self.contacts;
        (list.capacity < 32 && list.capacity >= list.count).then_some(list.capacity)
    }

    pub(super) fn setup(
        &mut self,
        [group, count, style, contact, flags]: [i16; 5],
    ) -> Result<Batch> {
        let list = self
            .groups
            .get_mut(group as usize)
            .ok_or("Invalid RFD flame group")?;
        list.reserve(count as usize)?;
        list.count = list.capacity;
        if contact == 1 {
            self.contacts.count += list.count;
        }
        let kind = if group as usize == CANDLES {
            0
        } else {
            1 + (style & 1)
        };
        Ok(Batch::dynamic(
            group as u8,
            count,
            kind,
            flags,
            style < 2 && group as usize != CANDLES,
        ))
    }

    pub(super) fn equipment(&mut self) -> [Batch; 2] {
        self.groups[0].positions[0] = Vec3::new(0., -2., 150.);
        self.groups[0].lights[0] = 2;
        self.groups[0].count = 1;
        self.groups[CANDLES].positions[0] = Vec3::new(-134., -235., 264.);
        self.groups[CANDLES].positions[1] = Vec3::new(-273., -135., 254.);
        self.groups[CANDLES].count = 2;
        [
            Batch::dynamic(0, 1, 1, 21, true),
            Batch::dynamic(CANDLES as u8, 2, 0, 21, false),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contact_bodies_cycle_reserved_points_including_unused_ones() {
        let mut lists = Lists::default();
        lists.reserve_contacts(26).unwrap();
        lists.setup([0, 2, 0, 1, 0x105]).unwrap();
        lists.setup([1, 24, 1, 0, 0x104]).unwrap();
        assert_eq!(lists.contacts.count, 2);
        assert_eq!(lists.contact_capacity(), Some(26));
        lists.reserve_contacts(32).unwrap();
        assert_eq!(lists.contact_capacity(), None);
    }
}
