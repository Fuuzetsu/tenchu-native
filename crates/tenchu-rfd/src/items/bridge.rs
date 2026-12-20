//! Exchange item records with title, player and HUD tasks while those are
//! still compiled from the reference. No foreign pointers are dereferenced.
use super::{
    BASE, read_bag,
    stock::{Extra, Inventory},
    tables::*,
};
use crate::{
    host::{Memory, op},
    save,
    tools::Tools,
};
use bytemuck::bytes_of;
use tenchu_assets::Result;

pub(crate) fn definitions(
    ram: &mut Memory<'_>,
    items: &tenchu_assets::darkness::items::Items,
    [table, actions, bindings, count]: [u32; 4],
) -> Result<()> {
    let mut handlers = std::collections::BTreeMap::new();
    for index in 0..count {
        let [address, callback] = ram.read::<[u32; 2]>(bindings + index * 8)?;
        handlers.insert(address, callback);
    }
    for (index, id) in items.callbacks.iter().enumerate() {
        let callback = handlers
            .get(id)
            .ok_or_else(|| format!("Unknown RFD item callback {id:#x}"))?;
        ram.write(actions + index as u32 * 4, bytes_of(callback))?;
    }
    for (index, entry) in items.entries.iter().enumerate() {
        let first = actions + entry.first_slot as u32 * 4;
        ram.write(
            table + index as u32 * 8,
            bytes_of(&[entry.legacy_offset, first]),
        )?;
    }
    Ok(())
}

pub(crate) fn request(
    tools: &mut Tools,
    ram: &mut Memory<'_>,
    op: u32,
    [a, b, c, d]: [u32; 4],
) -> Result<u32> {
    let id = (b as i32).wrapping_sub(BASE) as i16;
    match op {
        op::ItemTables => {
            ram.write(a, bytes_of(&DEFAULTS))?;
            ram.write(b, bytes_of(&LIMITS))?;
            ram.write(c, bytes_of(&MENU))?;
            ram.write(d, bytes_of(&ICONS))?;
        }
        op::ExtraItem => {
            let mut extra: Extra = ram.read(a)?;
            extra.set(b as i16);
            ram.write(a, bytes_of(&extra))?;
        }
        op::AddStock => {
            let mut inventory: Inventory = ram.read(a)?;
            inventory.add(id, c as u16);
            ram.write(a, bytes_of(&inventory))?;
        }
        op::SaveInventory => {
            let mut saved: save::Stock = ram.read(b)?;
            ram.read::<Inventory>(a)?.save(&mut saved);
            ram.write(b, bytes_of(&saved))?;
        }
        op::GrantItems => {
            let mut progress: save::Progress = ram.read(a)?;
            progress.grant_all_items();
            ram.write(a, bytes_of(&progress))?;
        }
        _ => {
            let mut bag = read_bag(ram, a)?;
            let result = match op {
                op::ResetLoadout | op::SetupLoadout => {
                    let mut extra: Extra = ram.read(b)?;
                    if op == op::ResetLoadout {
                        bag.reset(&mut extra);
                    } else {
                        bag.stage = if (2..=4).contains(&d) { d } else { 1 };
                        bag.setup(&mut extra, c == 1);
                        if c == 1
                            && let Some(active) = &tools.challenge
                        {
                            for ((id, _), count) in
                                crate::EQUIPMENT.into_iter().zip(active.rules.items)
                            {
                                if count != 0 {
                                    bag.add(id as i16, count.min(25));
                                }
                            }
                        }
                    }
                    ram.write(b, bytes_of(&extra))?;
                    0
                }
                op::ResetInventory | op::StoreItems => {
                    let mut inventory: Inventory = ram.read(b)?;
                    if op == op::ResetInventory {
                        inventory.reset(&mut bag);
                    } else {
                        inventory.store(&mut bag, c != 0);
                    }
                    ram.write(b, bytes_of(&inventory))?;
                    0
                }
                op::StartingItems => {
                    if tools.challenge.is_none() {
                        bag.give_starting(b as i32);
                    }
                    0
                }
                op::ClearItems => {
                    bag.clear();
                    0
                }
                op::ConsumeItem => bag.consume(id).into(),
                op::TakeItem => bag.take(id).into(),
                op::AddItem => bag.add(id, c as u8).into(),
                op::HasItem => return Ok(bag.find(id).is_some().into()),
                op::CanCarryItem => return Ok(bag.can_carry(id).into()),
                op::CarriedCount => {
                    return Ok(bag.find(id).map_or(0, |i| bag.slots[i].count.into()));
                }
                op::RemoveItem | op::DiscardItem => {
                    if op == op::DiscardItem && b == u32::MAX {
                        bag.size = 0;
                    } else if let Some(i) = bag.find(id) {
                        bag.remove(i, op == op::RemoveItem);
                    } else {
                        return Ok(0);
                    }
                    1
                }
                op::RestoreItem => {
                    if c == 0 || !tools.keep_item(id) {
                        bag.restore(id);
                    }
                    0
                }
                op::EditBag => {
                    tools.error = bag.edit(&ram.read(b)?).err();
                    0
                }
                _ => return Err("Unknown RFD inventory operation".into()),
            };
            ram.write(a, bytes_of(&bag))?;
            return Ok(result);
        }
    }
    Ok(0)
}
