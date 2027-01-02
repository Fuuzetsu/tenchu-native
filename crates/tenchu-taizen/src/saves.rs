//! The UMD stores one profile and three groups of sixteen editor stages.
//! The host owns the file and the slot picker. Tasks see the original result codes.
#![allow(non_snake_case)]
use crate::{Game, data, retail::field};
use tenchu_assets::Result;

const PROFILE: usize = 0x4fb8;
const STAGE: usize = 0x15920;
const SLOTS: usize = 16;
#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct Saves {
    profile: Option<Vec<u8>>,
    stages: [[Option<Vec<u8>>; SLOTS]; 3],
}
impl Saves {
    pub fn validate(&self) -> Result<()> {
        if self.profile.as_ref().is_some_and(|p| p.len() != PROFILE)
            || self
                .stages
                .iter()
                .flatten()
                .flatten()
                .any(|p| p.len() != STAGE)
        {
            return Err("Invalid Shinobi Taizen save size".into());
        }
        Ok(())
    }
    pub fn occupied(&self, slot: usize) -> bool {
        self.get(slot).is_some()
    }
    fn get(&self, slot: usize) -> Option<&[u8]> {
        if slot == 0 {
            self.profile.as_deref()
        } else {
            self.stages.get((slot - 1) / SLOTS)?[(slot - 1) % SLOTS].as_deref()
        }
    }
    fn set(&mut self, slot: usize, v: Option<Vec<u8>>) {
        if slot == 0 {
            self.profile = v
        } else {
            self.stages[(slot - 1) / SLOTS][(slot - 1) % SLOTS] = v
        }
    }
}
#[derive(Clone, Copy)]
pub struct SaveRequest {
    operation: i32,
    group: usize,
    result: i32,
}
impl SaveRequest {
    pub fn saving(self) -> bool {
        matches!(self.operation, 2 | 4 | 6)
    }
    pub fn deleting(self) -> bool {
        matches!(self.operation, 7 | 8)
    }
    pub fn slots(self) -> std::ops::Range<usize> {
        match self.operation {
            5 | 6 => {
                let offset = 1 + self.group * SLOTS;
                offset..offset + SLOTS
            }
            7 | 8 => 0..1 + 3 * SLOTS,
            _ => 0..1,
        }
    }
}
impl Game {
    pub fn load_saves(&mut self, saves: Saves) -> Result<()> {
        saves.validate()?;
        *self.saves.get_mut() = saves;
        Ok(())
    }
    pub fn saves(&self) -> std::cell::Ref<'_, Saves> {
        self.saves.borrow()
    }
    pub fn save_request(&self) -> Option<SaveRequest> {
        self.dialog.get()
    }
    pub fn saves_changed(&self) -> bool {
        self.dirty.get()
    }
    pub fn saved(&mut self) {
        self.dirty.set(false)
    }
    pub(crate) fn saveDialogActive(&self) -> i32 {
        i32::from(self.dialog.get().is_some())
    }
    pub(crate) fn savingGame(&self) -> i32 {
        self.saveDialogActive()
    }
    pub(crate) fn startSaveTask(&self, operation: i32, group: i32, result: i32) {
        let group = if operation == 6 {
            self.i8(data::currentStage + field::MissionStage_gameMode) as i32
        } else {
            group
        };
        self.put_i32(result, 0);
        self.dialog.set(Some(SaveRequest {
            operation,
            group: group.clamp(0, 2) as usize,
            result,
        }));
        if operation == 1
            || (operation == 2 && self.i8(data::profileData + field::SaveProfile_autoSave) != 0)
        {
            self.select_save(Some(0));
        }
    }
    pub fn select_save(&self, slot: Option<usize>) {
        let Some(req) = self.dialog.take() else {
            return;
        };
        let Some(slot) = slot.filter(|slot| req.slots().contains(slot)) else {
            self.put_i32(req.result, 2);
            return;
        };
        let range = if slot == 0 {
            data::profileData as usize..data::profileData as usize + PROFILE
        } else {
            data::currentStage as usize..data::currentStage as usize + STAGE
        };
        if req.deleting() || req.saving() {
            let bytes = req.saving().then(|| self.memory.borrow()[range].to_vec());
            self.saves.borrow_mut().set(slot, bytes);
            self.dirty.set(true);
        } else if let Some(bytes) = self.saves.borrow().get(slot) {
            self.memory.borrow_mut()[range].copy_from_slice(bytes);
            if slot != 0 {
                self.prepareNetworkMap();
            }
        } else {
            self.put_i32(req.result, 2);
            return;
        }
        self.put_i32(req.result, 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn corrupt_records_and_cross_group_slots() {
        let mut saves = Saves::default();
        saves.set(0, Some(vec![0; PROFILE - 1]));
        assert!(saves.validate().is_err());
        saves.set(0, None);
        saves.set(48, Some(vec![0; STAGE + 1]));
        assert!(saves.validate().is_err());
        assert!(!saves.occupied(49));
        let req = SaveRequest {
            operation: 6,
            group: 2,
            result: 0,
        };
        assert!(req.slots().contains(&48));
        assert!(!req.slots().contains(&32));
    }
}
