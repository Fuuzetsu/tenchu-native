//! Castle trapdoors. Bodies can trigger a lid, but only a player starts
//! the warning shake. The group loses collision before the first drop.
use crate::{
    actors::flags,
    host::{Host, Memory},
    pool::Pool,
    revolving::trap_area,
    tasks::{Spec, Tasks},
    terrain::Activity,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use tenchu_assets::{ReadAt, Result, darkness::areas::Regions};

pub(crate) const LOCK: u32 = 4;
pub(crate) const FORCE_ACTION: u32 = 2;
const DRAW: u32 = 1;
const VIBRATE: u32 = 2;
const DROP: u32 = 3;
const PHASE: u32 = 160;
const TIMER: u32 = 164;
const SLOT: u32 = 166;
const BRIGHTNESS: u32 = 172;
const POSITION: u32 = 180 + 112;
const LIGHT: u32 = 180 + 160;
const GEOMETRY: u32 = 592;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Scene {
    view: Activity,
    zones: u32,
    release: u32,
    end: u32,
    alternate: u32,
}

pub(crate) fn create(
    ram: &mut Memory<'_>,
    pool: &mut Pool,
    tasks: &mut Tasks,
    regions: &Regions,
    [group, callback, alternate, output]: [u32; 4],
) -> Result<u32> {
    let slot = ram.read::<u16>(group + 4)?;
    let data = regions
        .trapdoors
        .get(usize::from(slot))
        .ok_or("Invalid RFD trapdoor slot")?;
    let task = tasks.schedule(
        ram,
        pool,
        Spec {
            callback,
            alternate,
            group: 16,
            priority: 7000,
            size: 600,
            label: *b"FUTA",
        },
    )?;
    ram.write(task + PHASE, bytes_of(&[0u16, 0, 0, slot]))?;
    ram.write(task + GEOMETRY, bytes_of(&group))?;
    ram.write(output, bytes_of(&[data.offset, data.file]))?;
    ram.write(output + 8, bytes_of(&data.position))?;
    Ok(task)
}

impl<S: ReadAt> Host<S> {
    pub(crate) fn trap_response(
        &self,
        ram: &mut Memory<'_>,
        [actor, room, zones, effects]: [u32; 4],
    ) -> Result<u32> {
        let position = ram.read::<[f32; 3]>(actor + 32)?;
        let player = crate::arena::is_player(ram.read::<u8>(actor + 915)?);
        let regions = &self.files.regions;
        let area = self.terrain.castle_area(regions, position);
        if (80..=87).contains(&area) {
            let first = 2 * (area - 80) as usize;
            for lid in &regions.trapdoors[first..first + 2] {
                if lid.zone.contains(position) {
                    ram.write(
                        zones + lid.index * 4,
                        bytes_of(&if player { 2i32 } else { 1 }),
                    )?;
                    return Ok(0);
                }
            }
        }
        let mask = ram.read::<u32>(effects)?;
        if mask & 0x40000000 != 0 {
            let occupied = if self.story_room() {
                // An outside actor must neither take the hit nor clear the
                // shared crush signal before the occupants are updated.
                let mut occupied = false;
                let mut hit = false;
                for visitor in self.story_players(ram, ram.read(self.layout.players)?)? {
                    if trap_area(self.story_area(ram, visitor)?.into()) {
                        occupied = true;
                        hit |= visitor == actor;
                    }
                }
                if occupied && !hit {
                    return Ok(0);
                }
                occupied
            } else {
                trap_area(room as i32)
            };
            if mask & 0x80000000 != 0 || !occupied {
                flags(ram, effects, 0x40000000, 0)?;
                return Ok(0);
            }
            flags(ram, effects, 0, 0x20000000)?;
            return Ok(if player { FORCE_ACTION } else { 0 });
        }
        let mut result = 0;
        for (i, zone) in regions.gears.iter().enumerate() {
            if !zone.contains(position) {
                continue;
            }
            if (i == 0 && area == 79) || (i == 1 && matches!(area, 78 | 33)) {
                let mut change = 0x20000 << i;
                if player {
                    change |= 0x2000000 << i;
                    result |= LOCK;
                }
                flags(ram, effects, 0, change)?;
            }
            if mask & (0x10000000 >> i) != 0 {
                result |= FORCE_ACTION;
            }
        }
        Ok(result)
    }

    pub(crate) fn trapdoor(
        &mut self,
        ram: &mut Memory<'_>,
        [lid, address, resume, _]: [u32; 4],
    ) -> Result<u32> {
        let scene: Scene = ram.read(address)?;
        if scene.alternate == 0 && scene.end != 0 {
            ram.write(lid + PHASE, &[0; 2])?;
            ram.write(lid, bytes_of(&[scene.release, 0]))?;
            return Ok(0);
        }
        if scene.view.active == 0 {
            return Ok(0);
        }
        let phase = ram.read::<u16>(lid + PHASE)?;
        if scene.alternate != 0 {
            if phase == 4 {
                return Ok(0);
            }
        } else {
            let slot = ram.read::<u16>(lid + SLOT)?;
            let data = self
                .files
                .regions
                .trapdoors
                .get(usize::from(slot))
                .ok_or("Invalid RFD trapdoor slot")?;
            let zone = scene.zones + 4 * u32::from(slot);
            let trigger = ram.read::<i32>(zone)?;
            let time = ram.read::<u16>(lid + TIMER)?;
            match phase {
                0 if trigger != 0 => {
                    if resume == 0 && trigger == 2 {
                        return Ok(VIBRATE);
                    }
                    ram.write(lid + TIMER, bytes_of(&data.delay))?;
                    ram.write(lid + BRIGHTNESS, bytes_of(&128f32))?;
                    ram.write(lid + PHASE, bytes_of(&1u16))?;
                }
                1 if resume == 0 && time != 0 => {
                    if trigger == 2 {
                        let mut brightness = ram.read::<f32>(lid + BRIGHTNESS)? + 5.;
                        if brightness > 255. {
                            brightness = 128.;
                        }
                        ram.write(lid + BRIGHTNESS, bytes_of(&brightness))?;
                        ram.write(lid + LIGHT, bytes_of(&[brightness; 3]))?;
                        let y = ram.read::<f32>(lid + POSITION + 4)?
                            + if time & 1 == 0 { 3. } else { -3. };
                        ram.write(lid + POSITION + 4, bytes_of(&y))?;
                    }
                    ram.write(lid + TIMER, bytes_of(&(time - 1)))?;
                }
                1 if resume == 0 => {
                    ram.write(lid + LIGHT, bytes_of(&[128f32; 3]))?;
                    ram.write(lid + TIMER, bytes_of(&30u16))?;
                    return Ok(DROP);
                }
                1..=3 => {
                    if phase != 3 {
                        let group = ram.read::<u32>(lid + GEOMETRY)?;
                        self.collision.set_group_disabled(ram, group, true)?;
                        ram.write(lid + PHASE, bytes_of(&3u16))?;
                    }
                    if time != 0 {
                        let y = ram.read::<f32>(lid + POSITION + 4)? + 10.;
                        let alpha = (ram.read::<f32>(lid + LIGHT + 12)? - 2.).max(0.);
                        ram.write(lid + POSITION + 4, bytes_of(&y))?;
                        ram.write(lid + LIGHT + 12, bytes_of(&alpha))?;
                        ram.write(lid + TIMER, bytes_of(&(time - 1)))?;
                    } else {
                        // The transition itself still draws. Clear the trigger next tick.
                        ram.write(lid + PHASE, bytes_of(&4u16))?;
                    }
                }
                4 => {
                    ram.write(zone, &[0; 4])?;
                    return Ok(0);
                }
                _ => {}
            }
        }
        let p = Vec3::from_array(ram.read(lid + POSITION)?);
        Ok(
            if scene.view.visible(p, &self.terrain, &self.files.regions) {
                DRAW
            } else {
                0
            },
        )
    }
}
