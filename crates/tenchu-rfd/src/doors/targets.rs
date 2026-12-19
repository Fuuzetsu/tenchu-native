//! Two targets use scenery tasks until the story responds to a hit.
//! The castle target also leaves a key on the next event.
use super::*;
use crate::{bodies::Contacts, campaign::process::bits};
use tenchu_assets::darkness::areas::doors::Targets;

const LOAD: u32 = 1;
const REGISTER: u32 = 2;
const REMOVE: u32 = 3;
const CLIP: u32 = 4;
const DROP: u32 = 5;
const ADVANCE: u32 = 6;
const SHOW: u32 = 7;
const PHASE: u32 = 762;
const FRAME: u32 = 764;
const RELEASE: u32 = 766;
const SOURCE: u32 = 144;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Encounter {
    actor: u32,
    model: u32,
    clip: u32,
    bank: u32,
    blood: [f32; 4],
    pickup: [f32; 4],
    end: u32,
    active: u32,
    mode: u32,
    paused: u32,
    event: i32,
    loaded: u32,
    player: u32,
    hero: u32,
    flags: u32,
    nearest: u32,
    types: u32,
    release: u32,
    view: Activity,
}

impl Encounter {
    fn body(&self, ram: &mut Memory<'_>) -> Result<u32> {
        let a = self.actor;
        let kind = ram.read::<u32>(a + 816)?;
        let transform = ram.read::<[f32; 8]>(a + 272)?;
        ram.write(a + 32, bytes_of(&transform))?;
        Contacts::init_body(
            ram,
            a,
            ram.read(kind + 36)?,
            ram.read(kind + 40)?,
            ram.read(kind + 2)?,
        )?;
        ram.write(a + 136, &[2, 0])?;
        Ok(REGISTER)
    }

    fn init(&self, ram: &mut Memory<'_>, castle: bool, data: &Targets) -> Result<u32> {
        let a = self.actor;
        let [x, y, z, yaw] = data.standing[usize::from(castle)];
        ram.write(a + 272, bytes_of(&[x, y, z, 1.]))?;
        ram.write(a + 292, bytes_of(&yaw))?;
        if !castle {
            bits(ram, a + 372, 0, 0x1000)?;
        }
        ram.write(a + PHASE, &[0; 6])?;
        let kind = ram.read::<u32>(self.types + 4 * if castle { 36 } else { 30 })?;
        ram.write(a + 816, bytes_of(&kind))?;
        if castle { self.body(ram) } else { Ok(0) }
    }

    fn flag(&self, ram: &mut Memory<'_>, mask: u16) -> Result<u32> {
        let flags = ram.read::<u16>(self.flags)?;
        ram.write(self.flags, bytes_of(&(flags | mask)))?;
        Ok(REMOVE)
    }

    fn distance(&self, ram: &mut Memory<'_>) -> Result<()> {
        let [x, _, z] = ram.read::<[f32; 3]>(self.actor + 272)?;
        let [px, _, pz] = ram.read::<[f32; 3]>(self.player + 32)?;
        let dx = x - px;
        let dz = z - pz;
        let range = (dx * dx + dz * dz).sqrt();
        ram.write(self.actor + 1264, bytes_of(&range))?;
        if ram.read::<f32>(self.nearest)? > range {
            ram.write(self.nearest, bytes_of(&range))?;
        }
        Ok(())
    }

    fn estate(&self, ram: &mut Memory<'_>, prev: u32) -> Result<u32> {
        let a = self.actor;
        if prev == REMOVE {
            let count = ram.read::<u16>(a + RELEASE)?;
            ram.write(a + RELEASE, bytes_of(&count.wrapping_add(1)))?;
        }
        if self.event == 2 && ram.read::<u16>(a + RELEASE)? == 0 {
            return Ok(REMOVE);
        }
        if self.event != 1 || self.mode & 1 != 0 || self.loaded & 127 != 0 {
            return Ok(0);
        }
        if prev == REGISTER {
            ram.write(a + PHASE, bytes_of(&1u16))?;
        }
        if ram.read::<u16>(a + PHASE)? == 0 {
            return self.body(ram);
        }
        if ram.read::<u16>(a + FRAME)? == 0 {
            if ram.read::<u32>(a + SOURCE)? != 0 {
                if prev == REMOVE {
                    ram.write(a + FRAME, bytes_of(&1u16))?;
                } else if ram.read::<u8>(a + 138)? != 0 {
                    bits(ram, a + 372, 0, 0x400)?;
                    return self.flag(ram, 0x2000);
                }
                ram.write(a + SOURCE, &[0; 4])?;
            }
            self.distance(ram)?;
        }
        Ok(SHOW)
    }

    fn castle(
        &self,
        ram: &mut Memory<'_>,
        prev: u32,
        world: u32,
        data: &Targets,
        zone: tenchu_assets::darkness::events::Door,
    ) -> Result<u32> {
        if self.mode & 1 != 0 || self.event > 2 || self.event == 0 {
            return Ok(0);
        }
        let a = self.actor;
        if self.event == 2 {
            if prev == CLIP {
                let [x, _, z, _] = data.fallen;
                ram.write(world + 16, bytes_of(&[x, data.standing[1][1] - 5., z, 1.]))?;
                ram.write(world + 32, bytes_of(&data.pickup))?;
                return Ok(DROP);
            }
            if prev == DROP && ram.read::<u16>(a + RELEASE)? == 0 {
                return Ok(REMOVE);
            }
            if prev == REMOVE {
                ram.write(a + RELEASE, bytes_of(&1u16))?;
            }
            if ram.read::<u16>(a + FRAME)? == 0 {
                ram.write(a + FRAME, bytes_of(&1u16))?;
                ram.write(a + 272, bytes_of(&data.fallen))?;
                ram.write(a + 292, &[0; 4])?;
                ram.write(world + 8, bytes_of(&[54u32, 84]))?;
                return Ok(CLIP);
            }
        } else if ram.read::<u16>(a + RELEASE)? == 0 {
            if prev == CLIP {
                return self.flag(ram, 0x400);
            }
            if ram.read::<u32>(a + SOURCE)? != 0 {
                let pos = ram.read(self.player + 32)?;
                if prev == REMOVE {
                    ram.write(a + RELEASE, bytes_of(&1u16))?;
                } else if data.room.contains(pos)
                    || door::inside(zone, pos, ram.read::<u32>(self.hero + 800)? & 8 != 0)
                {
                    bits(ram, a + 372, 0, 0x400)?;
                    ram.write(world + 8, bytes_of(&[57u32, 84]))?;
                    return Ok(CLIP);
                }
                ram.write(a + SOURCE, &[0; 4])?;
            }
            self.distance(ram)?;
        }
        Ok(SHOW)
    }
}

pub(crate) fn request<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [world, callback, castle, prev]: [u32; 4],
) -> Result<u32> {
    let scene: Encounter = ram.read(world)?;
    let castle = castle != 0;
    let doors = &host.files.regions.doors;
    if callback != 0 {
        if prev == REGISTER {
            return Ok(0);
        }
        if prev == LOAD {
            return scene.init(ram, castle, &doors.targets);
        }
        let actor = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback,
                alternate: callback,
                priority: 9400,
                size: 2008,
                label: if castle { *b"BS10" } else { *b"BS05" },
                group: 16,
            },
        )?;
        let args = if castle {
            [actor, 25, 2, 89]
        } else {
            [actor, 20, 10, 20]
        };
        ram.write(world, bytes_of(&args))?;
        return Ok(LOAD);
    }
    if prev == ADVANCE {
        return Ok(SHOW);
    }
    if scene.end != 0 {
        ram.write(scene.actor + PHASE, &[0; 2])?;
        ram.write(scene.actor, bytes_of(&[scene.release, 0]))?;
        return Ok(0);
    }
    if scene.active == 0 {
        return Ok(0);
    }
    let next = if castle {
        let zone = doors.for_stage(2)[0]
            .zone
            .ok_or("Missing RFD castle entrance")?;
        let cmd = scene.castle(ram, prev, world, &doors.targets, zone)?;
        if cmd == SHOW {
            let pos = Vec3::from_array(ram.read(scene.actor + 272)?);
            if !scene.view.visible(pos, &host.terrain, &host.files.regions) {
                return Ok(0);
            }
        }
        cmd
    } else {
        scene.estate(ram, prev)?
    };
    Ok(if next == SHOW && scene.paused == 0 {
        ADVANCE
    } else {
        next
    })
}
