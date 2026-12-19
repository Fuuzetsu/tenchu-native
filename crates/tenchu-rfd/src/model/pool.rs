//! The free marker belongs to the first record in each slot. Slots can
//! retain data beyond that record after a release.
use super::*;

pub(super) const MODEL: u32 = 0x18f0;
const SKELETONS: u32 = 80 * MODEL;
const BONES: u32 = 35 * 224;
const GROUPS: u32 = SKELETONS + 20 * BONES;
const BATCH: u32 = 5 * material::GROUP_SIZE;
const ATTACHMENTS: u32 = GROUPS + 20 * BATCH;

#[derive(Clone, Copy)]
pub(super) struct Pool(pub u32);

impl Pool {
    pub fn skeleton(self, ram: &Memory<'_>) -> Result<u32> {
        for i in 0..20 {
            let addr = self.0 + SKELETONS + i * BONES;
            if ram.read::<u8>(addr)? == 0 {
                return Ok(addr);
            }
        }
        Err("RFD skeleton pool exhausted".into())
    }

    pub fn groups(self, ram: &Memory<'_>) -> Result<u32> {
        for i in 0..20 {
            let addr = self.0 + GROUPS + i * BATCH;
            if ram.read::<i32>(addr + 4)? == 0 {
                return Ok(addr);
            }
        }
        Err("RFD model group pool exhausted".into())
    }

    pub fn attachment(self, ram: &Memory<'_>) -> Result<u32> {
        for i in 0..80 {
            let addr = self.0 + ATTACHMENTS + i * 0x32c0;
            if ram.read::<i32>(addr + 0x3200)? == 0 {
                return Ok(addr);
            }
        }
        Err("RFD cloth pool exhausted".into())
    }
}
