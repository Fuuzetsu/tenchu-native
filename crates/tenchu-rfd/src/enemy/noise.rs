//! The four most recent noises share a ring with the enemy master.
use crate::{
    collision::player_flags,
    host::{Host, Memory},
};
use bytemuck::bytes_of;
use tenchu_assets::{ReadAt, Result};

pub(crate) fn record(
    ram: &mut Memory<'_>,
    stage: u32,
    pal: bool,
    point: u32,
    squared: f32,
) -> Result<()> {
    let i = u32::from(ram.read::<u8>(stage + 0x2d8)?);
    ram.write(stage + 0x2a8 + 2 * i, bytes_of(&1i16))?;
    ram.write(stage + 0x2a0 + 2 * i, bytes_of(&if pal { 4i16 } else { 5 }))?;
    ram.write(stage + 0x280 + 4 * i, bytes_of(&squared))?;
    let p = ram.read::<[f32; 4]>(point)?;
    ram.write(stage + 0x240 + 16 * i, bytes_of(&p))?;
    ram.write(stage + 0x2d8, &[if i >= 3 { 0 } else { i as u8 + 1 }])
}

impl<S: ReadAt> Host<S> {
    pub(crate) fn footstep(
        &mut self,
        ram: &mut Memory<'_>,
        [actor, mut step, stage, mode]: [u32; 4],
    ) -> Result<u32> {
        let map = self.files.stage(mode & 255)?;
        let surface = ram.read::<u8>(actor + 912)?;
        let check = !matches!(step, 0 | 2);
        if matches!(step, 0 | 2 | 4) {
            let right = ram.read::<i8>(actor + 1369)? != 0;
            step += u32::from(right);
            ram.write(actor + 1369, &[u8::from(!right)])?;
        }
        let mut mask = 0;
        if check {
            mask = player_flags(
                map.material(surface).into(),
                ram.read::<u8>(actor + 915)?.into(),
                ram.read(actor + 800)?,
                ram.read::<u8>(actor + 914)?.into(),
            );
            if mask & 2 != 0 {
                record(ram, stage, mode & 256 != 0, actor + 600, 6250000.)?;
            }
        }
        let mut sound = u32::from(map.footstep(surface, step)?);
        if sound & 0x2000 != 0 {
            sound = if sound & 255 == 2 {
                if mask & 1 != 0 { 3255 } else { 3014 }
            } else {
                // The model 54 override is overwritten by the same draw.
                3175 + u32::from(self.rng.below(10) >= 5)
            };
        }
        playback(ram, actor, sound)
    }
}

pub(super) fn audible(ram: &Memory<'_>, stage: u32, actor: u32) -> Result<Option<[f32; 4]>> {
    let [x, _, z] = ram.read::<[f32; 3]>(actor + 32)?;
    for i in 0..4 {
        if ram.read::<i16>(stage + 0x2a8 + 2 * i)? == 0 {
            continue;
        }
        let origin = ram.read::<[f32; 4]>(stage + 0x240 + 16 * i)?;
        let dx = x - origin[0];
        let dz = z - origin[2];
        if (dx * dx + dz * dz).abs() <= ram.read::<f32>(stage + 0x280 + 4 * i)? {
            return Ok(Some(origin));
        }
    }
    Ok(None)
}

fn playback(ram: &Memory<'_>, actor: u32, sound: u32) -> Result<u32> {
    Ok(if (9000..=9200).contains(&ram.read::<i16>(actor + 132)?) {
        sound | 0x10000
    } else {
        sound
    })
}

impl<S> Host<S> {
    pub(crate) fn voice(
        &mut self,
        ram: &mut Memory<'_>,
        [actor, voice, cooldowns, _]: [u32; 4],
    ) -> Result<u32> {
        let kind = ram.read::<u32>(actor + 816)?;
        let voices = ram.read::<u32>(kind + 12)?;
        if voices == 0 {
            return Ok(0xffff);
        }
        if voice < 8 {
            let at = cooldowns + voice * 2;
            if ram.read::<i16>(at)? > 0 {
                return Ok(0xffff);
            }
            let delay = (self.rng.below(90) + 90) as i16;
            ram.write(at, bytes_of(&delay))?;
        }
        let category = || -> Result<i16> {
            let target = ram.read::<u32>(actor + 1268)?;
            if target == 0 {
                Ok(0)
            } else {
                ram.read(target + 132)
            }
        };
        let variant = match voice {
            0 | 1 if matches!(ram.read::<u8>(kind)?,46..=53|108..=110) => {
                if category()? == 4 {
                    (self.rng.next() & 1) + 1
                } else {
                    match self.rng.below(100) {
                        71.. => 0,
                        31.. => 1,
                        _ => 2,
                    }
                }
            }
            3 | 20 => (self.rng.next() & 1) + if category()? == 3 { 2 } else { 0 },
            _ => self.rng.next() & 3,
        };
        let index = voice.wrapping_mul(4).wrapping_add(variant as u32);
        let sound = self
            .audio
            .fighter_voice(
                &self.files.profiles,
                ram.read(kind)?,
                ram.read(actor + 915)?,
                index as usize,
            )
            .unwrap_or(ram.read::<u16>(voices.wrapping_add(index.wrapping_mul(2)))?);
        if sound == 0xffff {
            return Ok(0xffff);
        }
        playback(ram, actor, u32::from(sound))
    }
}
