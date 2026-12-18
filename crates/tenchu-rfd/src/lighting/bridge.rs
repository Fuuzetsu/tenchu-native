//! Model and scene callbacks still pass vectors and matrices by address.
use super::{active, bank::Light, inside, model::Model, select};
use crate::host::{Host, Memory, op};
use bytemuck::{bytes_of, cast_slice};
use glam::Vec3;
use tenchu_assets::{ReadAt, Result, darkness::lighting::Light as Preset};

impl<S: ReadAt> Host<S> {
    pub(crate) fn illumination(
        &mut self,
        ram: &mut Memory<'_>,
        op: u32,
        [a, b, c, d]: [u32; 4],
    ) -> Result<u32> {
        let bank = &mut self.lights;
        let slot = a as usize;
        match op {
            op::ResetLights => bank.reset(),
            op::ClearDynamic => bank.clear_dynamic(),
            op::LoadLighting => {
                let stage = self
                    .files
                    .lights
                    .get(slot)
                    .ok_or("Unknown RFD light bank")?;
                bank.load(stage, slot);
            }
            op::AddLight | op::SetLight => {
                let [x, y, z, r, g, blue, radius] = ram.read::<[f32; 7]>(b)?;
                let light = Light::new([x, y, z], [r, g, blue], radius, c != 0, d);
                return Ok(u32::from(if op == op::AddLight {
                    bank.add(light)
                } else {
                    bank.set(slot, light)
                }));
            }
            op::SetLightColor => return Ok(bank.color(slot, ram.read(b)?).into()),
            op::EnableLight => return Ok(bank.enable(slot, b != 0).into()),
            op::DisableLights => bank.disable_from(slot),
            op::AmbientColor => return Ok(bank.ambient(slot, ram.read(b)?).into()),
            op::LoadLight => {
                let light = Preset::read(&ram.bytes(b, 32)?, 0)?;
                return Ok(bank.set(slot, Light::from(light)).into());
            }
            op::ReadAmbient => ram.write(
                b,
                bytes_of(bank.ambient.get(slot).ok_or("Invalid RFD ambient slot")?),
            )?,
            op::SnapshotLights => ram.write(a, cast_slice(&bank.lights[..17]))?,
            op::ActivateVolume => {
                bank.volumes
                    .entries
                    .get_mut(slot)
                    .ok_or("Invalid RFD light volume")?
                    .mask |= 0x80000000;
            }
            op::EnemyLight => {
                let Some(volumes) = self
                    .files
                    .lights
                    .get(b as usize)
                    .and_then(|s| s.volumes.as_deref())
                else {
                    return Ok(0);
                };
                let point = ram.read(a)?;
                return Ok(4
                    | u32::from(active(point, volumes, c))
                    | u32::from(inside(point, &bank.volumes.entries)) << 1);
            }
            op::InsideLight => return Ok(inside(ram.read(a)?, &bank.volumes.entries).into()),
            op::StageLights => {
                return Ok(select(a as i32, b != 0, c).map_or(0, |(ambient, light)| {
                    u32::from(ambient) | u32::from(light) << 16
                }));
            }
            op::NearestLights => {
                let (ids, strength) = bank.nearest(Vec3::from(ram.read::<[f32; 3]>(a)?));
                ram.write(b, bytes_of(&ids))?;
                ram.write(c, bytes_of(&strength))?;
            }
            op::ShadowDirection => {
                let [x, y, z, scale] = ram.read::<[f32; 4]>(a)?;
                let direction =
                    bank.shadow(self.lamps.count, Vec3::new(x, y, z), scale, ram.read(c)?);
                ram.write(d, bytes_of(&direction.to_array()))?;
            }
            op::TransformLights => {
                let mut model: Model = ram.read(a)?;
                model.transform(bank, c, &ram.read(b)?);
                ram.write(a, bytes_of(&model))?;
            }
            op::RoomAmbient => {
                let room = self
                    .files
                    .rooms
                    .get(slot)
                    .ok_or("Unknown RFD ambient stage")?;
                let color = if b == 8 { room.indoor } else { room.ambient };
                bank.ambient(b as usize, color.ok_or("Missing RFD ambient color")?);
            }
            op::RoomFixed => {
                let lights = match a {
                    2 | 5 => &self.files.rooms[slot].fixed[..],
                    12 => &self.files.lights[12].lights[10..25],
                    _ => return Err("Invalid RFD fixed light group".into()),
                };
                for (i, &preset) in lights.iter().enumerate() {
                    bank.set(b as usize + i, preset.into());
                }
                return Ok(lights.len() as u32);
            }
            op::RoomBegin => {
                self.lamps.begin(match a {
                    1 => &self.files.rooms[0].fixed[..19],
                    2 => &self.files.rooms[0].fixed[19..],
                    3 => &self.files.rooms[9].fixed,
                    _ => &[],
                });
            }
            op::RoomSelect => {
                let focus = Vec3::from(ram.read::<[f32; 3]>(c)?);
                let room = self
                    .files
                    .rooms
                    .get(slot)
                    .ok_or("Unknown RFD room lighting")?;
                if a == 16 {
                    self.lamps
                        .consider(focus, &room.groups[0], |p| self.views.index(0, p) != 0);
                    return Ok(1);
                }
                self.lamps
                    .set(room, b as usize, d != 0, focus, &self.views)?;
                return Ok(room.sets[b as usize].count as u32);
            }
            op::RoomApply => {
                let lists = &mut self.flames.lists;
                let capacities = lists.groups.each_ref().map(|list| list.capacity as i16);
                let effects = self.lamps.apply(bank, a as u8, capacities);
                for (i, (group, sites)) in lists.groups.iter_mut().zip(&effects.sites).enumerate() {
                    group.set(sites.positions());
                    if i < 2 {
                        group.lights[..group.count].copy_from_slice(sites.lights());
                    }
                }
                lists.contacts.set(effects.contacts.positions());
            }
            op::EventLights => {
                if a & 4 == 0 {
                    return Ok(0);
                }
                let lists = &mut self.flames.lists;
                lists.clear(7);
                let count = ram.read::<u32>(b)? & 0xffffff;
                for i in 0..count {
                    let command: super::scene::Command = ram.read(b + 4 + i * 32)?;
                    command.apply(bank, lists)?;
                }
            }
            _ => unreachable!(),
        }
        Ok(0)
    }
}
