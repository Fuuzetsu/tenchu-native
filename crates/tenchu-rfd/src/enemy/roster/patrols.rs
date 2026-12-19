//! Bind the two possible patrol scripts for each placement before
//! starting the roster. The archive always reads whole sectors.
use crate::host::{Host, Memory};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{
    ReadAt, Result,
    darkness::layout::{
        self,
        mission::{Guard, Patrols},
    },
};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Bank {
    buffer: u32,
    header: u32,
    scripts: u32,
    bindings: u32,
    placements: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Reader {
    offset: u32,
    bytes: u32,
    phase: i16,
    step: i16,
    complete: u8,
    pad: [u8; 3],
}

fn fixed(ram: &mut Memory<'_>, base: u32, guards: &[Guard]) -> Result<u32> {
    if guards.is_empty() {
        return Ok(0);
    }
    let mut entries = vec![0; 64 * guards.len()];
    for (i, guard) in guards.iter().enumerate() {
        let start = i * 64;
        entries[start..start + 64].copy_from_slice(&guard.record);
        if let Some(scripts) = &guard.scripts {
            let pair = entries.len();
            entries[start + 52..start + 56].copy_from_slice(&(base + pair as u32).to_le_bytes());
            entries.extend([0; 8]);
            for (slot, script) in scripts.iter().enumerate() {
                if !script.is_empty() {
                    let offset = pair + 4 * slot;
                    let address = base + entries.len() as u32;
                    entries[offset..offset + 4].copy_from_slice(&address.to_le_bytes());
                    entries.extend_from_slice(bytemuck::cast_slice(script));
                }
            }
        }
    }
    if entries.len() > 4096 {
        return Err("RFD fixed patrol storage exceeded".into());
    }
    ram.write(base, &entries)?;
    Ok(base)
}

impl<S: ReadAt> Host<S> {
    fn bind_patrols(&mut self, ram: &mut Memory<'_>, bank: &mut Bank, size: u32) -> Result<()> {
        let data = ram.bytes(bank.buffer, size as usize)?;
        let table = Patrols::read(&data)?;
        let routes = (0..table.count)
            .map(|i| table.routes(&data, i))
            .collect::<Result<Vec<_>>>()?;
        drop(data);
        bank.header = bank.buffer;
        bank.scripts = bank.buffer + 4;
        bank.bindings = bank.buffer + table.bindings as u32;
        bank.placements = bank.buffer + table.placements as u32;
        for (index, offsets) in routes.into_iter().enumerate() {
            let pair = self.pool.buffer(ram, 8)?;
            ram.write(bank.placements + 64 * index as u32 + 52, bytes_of(&pair))?;
            let addresses = offsets.map(|p| if p == 0 { 0 } else { bank.buffer + p });
            ram.write(pair, bytes_of(&addresses))?;
        }
        Ok(())
    }

    pub(crate) fn release_patrols(&mut self, ram: &mut Memory<'_>, address: u32) -> Result<()> {
        let bank = ram.read::<Bank>(address)?;
        if bank.buffer != 0 {
            let count = ram.read::<i16>(bank.header)?;
            for i in 0..count {
                self.pool.free(ram, bank.placements + 64 * i as u32 + 52)?;
            }
            self.pool.release(bank.buffer);
            // The placements pointer survives release until the next load.
            ram.write(address, &[0; 16])?;
        }
        Ok(())
    }
    pub(crate) fn load_patrols(
        &mut self,
        ram: &mut Memory<'_>,
        address: u32,
        reader: u32,
        [stage, hero, variant]: [u32; 3],
        scratch: u32,
    ) -> Result<bool> {
        let mut bank = ram.read::<Bank>(address)?;
        let mut load = ram.read::<Reader>(reader)?;
        if !layout::story(stage as u8) {
            bank.placements = fixed(ram, scratch, self.files.missions.guards(stage, hero)?)?;
            ram.write(address, bytes_of(&bank))?;
            return Ok(true);
        }
        let Some(block) = self.files.missions.block(stage, hero, variant)? else {
            return Ok(true);
        };
        match load.phase {
            0 => {
                load.offset = block.offset;
                load.bytes = block.bytes.next_multiple_of(2048);
                bank.buffer = self.pool.buffer(ram, load.bytes)?;
                load.phase = 1;
            }
            1 => {
                self.files
                    .read_enemies(ram, load.offset, bank.buffer, load.bytes, reader + 12)?;
                load.complete = 0;
                load.phase = 2;
            }
            2 if load.complete != 0 => {
                load.complete = 0;
                load.phase = 0;
                load.step = 0;
                self.bind_patrols(ram, &mut bank, block.bytes)?;
            }
            _ => return Ok(false),
        }
        ram.write(address, bytes_of(&bank))?;
        ram.write(reader, bytes_of(&load))?;
        Ok(load.phase == 0)
    }
}
