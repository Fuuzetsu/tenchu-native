//! The item and corpse lists use the same full-array shift on removal.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Registry<const N: usize> {
    #[serde(with = "serde_big_array::BigArray")]
    slots: [Option<usize>; N],
    count: i16,
}

impl<const N: usize> Default for Registry<N> {
    fn default() -> Self {
        Self {
            slots: [None; N],
            count: 0,
        }
    }
}

impl<const N: usize> Registry<N> {
    pub fn ids(&self) -> impl Iterator<Item = usize> + '_ {
        self.slots
            .iter()
            .take(self.count.max(0) as usize)
            .flatten()
            .copied()
    }

    pub fn enter(&mut self, id: usize) -> bool {
        let Some(slot) = self.slots.get_mut(self.count as usize) else {
            return false;
        };
        *slot = Some(id);
        self.count += 1;
        true
    }

    pub fn delete(&mut self, id: usize) {
        // The final slot is only cleared if the scan itself finds a match there.
        for i in 0..self.slots.len() {
            if self.slots[i] == Some(id) {
                self.slots[i] = None;
                self.count -= 1;
                self.slots.copy_within(i + 1.., i);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rice_capacity_and_stale_final_slot() {
        let mut list = Registry::<30>::default();
        for id in 0..30 {
            assert!(list.enter(id));
        }
        assert!(!list.enter(30));
        list.delete(3);
        assert_eq!(list.slots[3], Some(4));
        assert_eq!(list.slots[28..], [Some(29), Some(29)]);
        list.delete(29);
        assert_eq!(list.count, 27);
        assert_eq!(list.slots[29], None);
    }
}
