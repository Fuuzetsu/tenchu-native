//! Bind the disc tables once at boot. Two actors can share one action list
//! without sharing their animations, and equipment can point into either set.
use crate::host::Memory;
use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
use std::collections::BTreeMap;
use tenchu_assets::{
    Result,
    darkness::motions::{
        cues,
        profiles::{ALTERNATES, Profiles},
    },
};

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Destinations {
    records: u32,
    capacity: u32,
    directory: u32,
    equipment: [u32; 4],
    players: [[[u32; 2]; 2]; 3],
    bow: u32,
    handlers: u32,
    count: u32,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct ActorType {
    identity: [u8; 12],
    voices: u32,
    blends: u32,
    actions: u32,
    behaviors: u32,
    animations: u32,
    events: u32,
    stats: [u8; 68],
}

struct Storage {
    addresses: BTreeMap<u32, u32>,
    start: u32,
    bytes: Vec<u8>,
}

impl Storage {
    fn insert(&mut self, ram: &mut Memory<'_>, address: u32, data: &[u8]) -> Result<()> {
        if let Some(&dest) = self.addresses.get(&address) {
            return ram.write(dest, data);
        }
        self.addresses
            .insert(address, self.start + self.bytes.len() as u32);
        self.bytes.extend_from_slice(data);
        Ok(())
    }

    fn dispatch<const N: usize>(
        &mut self,
        ram: &mut Memory<'_>,
        tables: &BTreeMap<u32, [u32; N]>,
        handlers: &BTreeMap<u32, u32>,
    ) -> Result<()> {
        for (&address, slots) in tables {
            let mut entries = [0; N];
            for (dest, key) in entries.iter_mut().zip(slots) {
                *dest = *handlers
                    .get(key)
                    .ok_or_else(|| format!("Unknown RFD actor action {key:#x}"))?;
            }
            self.insert(ram, address, cast_slice(&entries))?;
        }
        Ok(())
    }

    fn resolve(&self, key: u32) -> Result<u32> {
        self.addresses
            .get(&key)
            .copied()
            .ok_or_else(|| format!("Unknown RFD actor table {key:#x}"))
    }

    fn pointers(&self, ram: &mut Memory<'_>, target: u32, slots: &[u32]) -> Result<()> {
        let addresses: Vec<_> = slots
            .iter()
            .map(|&key| self.resolve(key))
            .collect::<Result<_>>()?;
        ram.write(target, cast_slice(&addresses))
    }
}

pub(super) fn bind(
    ram: &mut Memory<'_>,
    dest: u32,
    cue_tables: [u32; 49],
    profiles: &Profiles,
) -> Result<()> {
    let out: Destinations = ram.read(dest)?;
    let mut handlers = BTreeMap::new();
    for i in 0..out.count {
        let [key, callback] = ram.read::<[u32; 2]>(out.handlers + 8 * i)?;
        handlers.insert(key, callback);
    }
    let mut records = Storage {
        addresses: BTreeMap::from([(0, 0)]),
        start: out.records,
        bytes: Vec::with_capacity(out.capacity as usize),
    };
    for ((address, _), table) in cues::TABLES.into_iter().zip(cue_tables) {
        records.addresses.insert(address, table);
    }
    // The remaining replay and equipment code also names these tables directly.
    for (i, (alternate, extra)) in ALTERNATES.into_iter().enumerate() {
        let actor = &profiles.actors[&profiles.directory[i]];
        let [[animations, blends], [alternate_dest, extra_dest]] = out.players[i];
        records.addresses.insert(actor.animations, animations);
        records.addresses.insert(actor.blends, blends);
        records.addresses.insert(alternate, alternate_dest);
        records.addresses.insert(extra, extra_dest);
    }
    records
        .addresses
        .insert(profiles.actors[&profiles.directory[94]].animations, out.bow);
    for (&key, data) in &profiles.voices {
        records.insert(ram, key, data)?;
    }
    for (&key, data) in &profiles.animations {
        records.insert(ram, key, data)?;
    }
    for (&key, data) in &profiles.blends {
        records.insert(ram, key, data)?;
    }
    records.dispatch(ram, &profiles.actions, &handlers)?;
    records.dispatch(ram, &profiles.behaviors, &handlers)?;
    for (&key, actor) in &profiles.actors {
        let profile = ActorType {
            identity: actor.identity,
            voices: records.resolve(actor.voices)?,
            blends: records.resolve(actor.blends)?,
            actions: records.resolve(actor.actions)?,
            behaviors: records.resolve(actor.behaviors)?,
            animations: records.resolve(actor.animations)?,
            events: records.resolve(actor.events)?,
            stats: actor.stats,
        };
        records.insert(ram, key, bytes_of(&profile))?;
    }
    if records.bytes.len() > out.capacity as usize {
        return Err("RFD profiles exceed storage".into());
    }
    ram.write(out.records, &records.bytes)?;
    records.pointers(ram, out.directory, &profiles.directory)?;
    for (target, list) in out.equipment.into_iter().zip(&profiles.equipment) {
        records.pointers(ram, target, list)?;
    }
    Ok(())
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
#[ignore = "requires a user-supplied Xbox disc"]
fn character_and_equipment_aliases_survive_relocation() -> Result<()> {
    use std::collections::BTreeSet;
    let tables = crate::tests::files_from_disc()?.profiles;
    let mut data = vec![0; 0x34000];
    let mut ram = Memory(&mut data);
    let mut out = Destinations {
        records: 0x9000,
        capacity: 0x29000,
        directory: 0x100,
        equipment: [0x300, 0x350, 0x3a0, 0x3f0],
        players: [[[0; 2]; 2]; 3],
        bow: 0x5000,
        handlers: 0x6000,
        count: 0,
    };
    for (i, pair) in out.players.iter_mut().flatten().enumerate() {
        let base = 0x1000 + 0x800 * i as u32;
        *pair = [base, base + 0x600];
    }
    let keys: BTreeSet<_> = tables
        .actions
        .values()
        .flatten()
        .chain(tables.behaviors.values().flatten())
        .copied()
        .collect();
    for key in keys {
        out.count += 1;
        ram.write(
            out.handlers + (out.count - 1) * 8,
            bytes_of(&[key, out.count]),
        )?;
    }
    ram.write(4, bytes_of(&out))?;
    bind(
        &mut ram,
        4,
        std::array::from_fn(|i| 0x8000 + i as u32 * 80),
        &tables,
    )?;
    let ids = ram.read::<[u32; 114]>(out.directory)?;
    assert_eq!(ids[0], ids[97]);
    assert_eq!(ids[32], ids[44]);
    assert_eq!(ids[113], 0);
    let player: ActorType = ram.read(ids[0])?;
    let ayame: ActorType = ram.read(ids[1])?;
    assert_eq!(player.voices, ayame.voices);
    assert_ne!(player.animations, ayame.animations);
    assert_eq!(ram.read::<u32>(out.equipment[0] + 9 * 4)?, ayame.animations);
    assert_eq!(
        ram.read::<u32>(out.equipment[2] + 9 * 4)?,
        out.players[1][1][0]
    );
    for list in out.equipment {
        assert_eq!(ram.read::<u32>(list + 2 * 4)?, 0);
    }
    let bow: ActorType = ram.read(ids[94])?;
    assert_eq!(bow.animations, out.bow);
    assert_eq!(bow.behaviors, ram.read::<ActorType>(ids[36])?.behaviors);
    assert_ne!(bow.actions, ram.read::<ActorType>(ids[36])?.actions);
    Ok(())
}
