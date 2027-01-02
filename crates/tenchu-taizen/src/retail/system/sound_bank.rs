use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn initSoundBanks(&self) {
        let mut i: i32 = 0;
        self.put_u32(data::sampleBytes, 0);
        self.initSoundMixer();
        self.put_u16(data::soundCounter, 0);
        self.memset(data::soundWork, 0, 4096);
        self.memset(data::banks, 0, 440);
        i = 0;
        'cycle1: while i < 22 {
            self.put_i32((data::banks + i * 20) + field::SoundBank_id, -1);
            i = i.wrapping_add(1);
        }
        self.clearVoiceParams();
    }
    pub(crate) fn startSound(&self, id: i32, voice: i32, left: u32, right: u32, pitch: i32) {
        let locals = self.locals(16);
        let sample = locals.at(0);
        self.lookupSound(id, sample);
        self.sceSasSetVoice(
            voice,
            self.u32(sample + field::Sample_offset),
            self.u32(sample + field::Sample_size),
            0,
        );
        self.sceSasSetVolume(
            voice,
            ((left as u32).wrapping_mul(self.u8(data::soundLevel) as u32) / 100) as i32,
            ((right as u32).wrapping_mul(self.u8(data::soundLevel) as u32) / 100) as i32,
            0,
            0,
        );
        self.sceSasSetPitch(voice, self.u32(data::soundPitch) as i32);
        self.sceSasSetKeyOn(voice);
    }
    pub(crate) fn startLoopingSound(&self, id: i32, voice: i32, left: u32, right: u32, pitch: i32) {
        let locals = self.locals(16);
        let sample = locals.at(0);
        self.lookupSound(id, sample);
        self.sceSasSetVoice(
            voice,
            self.u32(sample + field::Sample_offset),
            self.u32(sample + field::Sample_size),
            1,
        );
        self.sceSasSetKeyOn(voice);
        self.sceSasSetVolume(
            voice,
            ((left as u32).wrapping_mul(self.u8(data::soundLevel) as u32) / 100) as i32,
            ((right as u32).wrapping_mul(self.u8(data::soundLevel) as u32) / 100) as i32,
            0,
            0,
        );
        self.sceSasSetPitch(voice, pitch);
    }
    pub(crate) fn lookupSound(&self, id: i32, sample: i32) {
        let mut entry: i32 = 0;
        let bank: i32 = id / 1000;
        let index: i32 = (id % 1000) - 1;
        match bank {
            0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18
            | 19 | 20 | 21 => {
                entry = self.i32((data::banks + bank * 20) + field::SoundBank_samples) + index * 8;
                self.put_u32(
                    sample + field::Sample_offset,
                    (self.bankAddress(bank) + (self.u32(entry + field::Sample_offset) as i32) * 1)
                        as u32,
                );
                self.put_u32(
                    sample + field::Sample_size,
                    self.u32(entry + field::Sample_size),
                );
            }
            _ => {}
        }
    }
    pub(crate) fn bankAddress(&self, bank: i32) -> i32 {
        ((((data::sampleData + (self.u32(data::bankOffsets + bank * 4) as i32) * 1) as u32)
            & 0xfffffff)
            | 0x40000000) as i32
    }
    pub(crate) fn setBankOffset(&self, bank: i32) {
        self.put_u32(data::bankOffsets + bank * 4, self.u32(data::sampleBytes));
    }
    pub(crate) fn findSoundBank(&self, id: i32) -> i32 {
        let mut pair: i32 = data::banks + 40;
        let mut i: i32 = 0;
        'cycle1: while i < 10 {
            if self.i32((pair + 20) + field::SoundBank_id) == id {
                return (i * 2) + 2;
            }
            {
                pair = pair + 40;
                {
                    let prior_value = i;
                    i = prior_value.wrapping_add(1);
                }
            };
        }
        2
    }
    pub(crate) fn releaseMissionSounds(&self) {
        let mut bank: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < 22 {
            if (i == 0) || (i == 1) {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            bank = data::banks + i * 20;
            {
                let place = data::sampleBytes;
                self.put_u32(
                    place,
                    self.u32(place).wrapping_sub(
                        self.u32(bank + field::SoundBank_size).wrapping_add(63) & ((!63) as u32),
                    ),
                );
            };
            self.put_i32(bank + field::SoundBank_count, 0);
            self.put_i32(bank + field::SoundBank_samples, 0);
            self.put_i32(bank + field::SoundBank_data, 0);
            self.put_i32(bank + field::SoundBank_id, -1);
            self.put_u32(bank + field::SoundBank_size, 0);
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn clearVoiceParams(&self) {
        let mut i: i32 = 0;
        'cycle1: while i < 24 {
            self.put_i32(data::voiceParams + i * 4, 0);
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn selectSoundBank(&self, sound: i32, slot: i32, needsLoad: i32) {
        let mut i: i32 = 0;
        let mut pair: i32 = 0;
        let mut current: i32 = 0;
        let mut other: i32 = 0;
        let category: i32 = sound & 0xf000;
        let id: i32 = sound & !0xf000;
        if category == 8192 {
            current = 0;
            other = 1;
        } else {
            current = 1;
            other = 0;
        }
        pair = data::banks + 40;
        i = 0;
        'cycle1: while i < 10 {
            if id == self.i32((pair + other * 20) + field::SoundBank_id) {
                if id == self.i32((pair + current * 20) + field::SoundBank_id) {
                    self.put_i32(needsLoad, 0);
                    self.put_i32(slot, (2 * i) + 2);
                    return;
                }
                if self.i32((pair + current * 20) + field::SoundBank_id) == -1 {
                    self.put_i32(needsLoad, 1);
                    self.put_i32(slot, (2 * i) + 2);
                    return;
                }
            } else if id == self.i32((pair + current * 20) + field::SoundBank_id) {
                self.put_i32(needsLoad, 0);
                self.put_i32(slot, (2 * i) + 2);
                return;
            }
            {
                pair = pair + 40;
                {
                    let prior_value = i;
                    i = prior_value.wrapping_add(1);
                }
            };
        }
        pair = data::banks + 40;
        i = 0;
        'cycle2: while i < 10 {
            if (self.i32((pair + other * 20) + field::SoundBank_id) == -1)
                && (self.i32((pair + current * 20) + field::SoundBank_id) == -1)
            {
                self.put_i32(needsLoad, 1);
                self.put_i32(slot, (2 * i) + 2);
                return;
            }
            {
                pair = pair + 40;
                {
                    let prior_value = i;
                    i = prior_value.wrapping_add(1);
                }
            };
        }
        self.put_i32(needsLoad, -1);
    }
    pub(crate) fn bindSoundBank(&self, slot: i32, sound: i32) {
        let data: i32 = self.bankAddress(slot);
        let bank: i32 = data::banks + slot * 20;
        let category: i32 = sound & 0xf000;
        let id: i32 = sound & !0xf000;
        self.put_i32(
            bank + field::SoundBank_count,
            self.i32(
                (self.i32(data::bankCatalog + (category as i32).wrapping_shr(12) * 4) + id * 16)
                    + field::SoundBankInfo_count,
            ),
        );
        self.put_i32(
            bank + field::SoundBank_samples,
            self.i32(
                self.i32(data::sampleCatalog + (category as i32).wrapping_shr(12) * 4) + id * 4,
            ),
        );
        self.put_i32(bank + field::SoundBank_data, data);
        self.put_i32(bank + field::SoundBank_id, id);
        self.put_u32(
            bank + field::SoundBank_size,
            self.u32(
                (self.i32(data::bankCatalog + (category as i32).wrapping_shr(12) * 4) + id * 16)
                    + field::SoundBankInfo_size,
            ),
        );
        {
            let place = data::sampleBytes;
            self.put_u32(
                place,
                self.u32(place).wrapping_add(
                    self.u32(bank + field::SoundBank_size).wrapping_add(63) & ((!63) as u32),
                ),
            );
        };
    }
}
