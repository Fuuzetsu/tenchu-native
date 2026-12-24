//! The active mesh set and the area tests for actors and static objects.
use super::{Terrain, Vec3};
use crate::host::{Host, Memory, op};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{Result, darkness::areas::Regions};

#[derive(Clone, Copy, Default, Pod, Zeroable)]
#[repr(C)]
pub(crate) struct Activity {
    player: [f32; 4],
    pub stage: i32,
    pub(crate) active: i32,
    flags: u32,
    pub mask: u32,
    loaded: u32,
    present: i32,
    suspended: i32,
}

fn garden(regions: &Regions, room: i8) -> u32 {
    regions
        .garden
        .get((i32::from(room) + 1) as usize)
        .copied()
        .unwrap_or(0)
}

pub(super) fn mapped(raw: i8) -> i8 {
    if raw == -1 { 0 } else { raw }
}

fn high_area(p: Vec3, raw: i8) -> i8 {
    if raw == 9
        && (5730.0..=6000.).contains(&p.x)
        && (-1800.0..=-1200.).contains(&p.z)
        && p.y <= -3700.
    {
        10
    } else {
        mapped(raw)
    }
}

fn floor(y: f32) -> i8 {
    if y > -1240. {
        0
    } else if y > -2940. {
        1
    } else if y > -5500. {
        2
    } else {
        3
    }
}

pub(super) fn static_floor(regions: &Regions, p: Vec3) -> i8 {
    if p.y > -1460.
        && regions
            .passages
            .iter()
            .any(|&[min_x, max_x, _, _, max_z, min_z]| {
                (min_x..=max_x).contains(&p.x) && (min_z..=max_z).contains(&p.z)
            })
    {
        return 0;
    }
    floor(p.y)
}

fn stairs(p: Vec3, layer: &mut i32, lookup: impl Fn(usize) -> i8) -> i8 {
    if *layer == 0 {
        *layer = i32::from(floor(p.y)) + 4;
    }
    // Keep this query on the entry layer, even when leaving the stairs.
    let area = mapped(lookup(*layer as u8 as usize));
    match area {
        4 => *layer = if p.y > -1240. { 4 } else { 5 },
        7 => *layer = if p.y > -2940. { 5 } else { 6 },
        16 => *layer = if p.y > -5500. { 6 } else { 7 },
        _ => {}
    }
    area
}

fn temple(player: Vec3, point: Vec3) -> bool {
    let regions = |p: Vec3| {
        [
            p.x < 5690. && p.z >= -3900.,
            p.x < 3700. && p.z < -3900.,
            (3700.0..5700.).contains(&p.x) && p.z < -3900.,
            p.x >= 5700. && p.z < -5000.,
            p.x >= 8300. && p.z >= -5000.,
            (5690.0..8300.).contains(&p.x) && p.z >= -5000.,
        ]
    };
    // The 5690 and 5700 boundaries overlap. The player takes the first
    // matching region but the object can satisfy more than one.
    let Some(i) = regions(player).iter().position(|&inside| inside) else {
        return true;
    };
    let visible = regions(point);
    visible[i] || visible[(i + 1) % 6] || visible[(i + 5) % 6]
}

impl Activity {
    pub(crate) fn sample<S>(host: &Host<S>, ram: &Memory<'_>) -> Result<Self> {
        let stage = host.sky_data;
        let mission = ram.read::<u32>(stage.mission)?;
        let actor = if mission != 0 {
            ram.read::<u32>(mission + 60)?
        } else {
            0
        };
        Ok(Self {
            player: if actor != 0 {
                ram.read(actor + 32)?
            } else {
                [0.; 4]
            },
            stage: ram.read::<i16>(host.layout.stage)?.into(),
            active: ram.read(stage.active)?,
            flags: ram.read(host.layout.mission_flags)?,
            mask: ram.read(stage.areas)?,
            loaded: ram.read::<u8>(stage.loaded)?.into(),
            present: i32::from(actor != 0),
            suspended: i32::from(host.tasks.gameplay_suspended()),
        })
    }

    pub(crate) fn visible(&self, p: Vec3, terrain: &Terrain, regions: &Regions) -> bool {
        self.allows(p, None, regions, |slot| terrain.area(p.to_array(), slot))
    }

    pub(crate) fn visible_to_party<S>(
        &self,
        p: Vec3,
        host: &Host<S>,
        ram: &Memory<'_>,
    ) -> Result<bool> {
        Ok(self.visible(p, &host.terrain, &host.files.regions) || host.partner_near(ram, p)?)
    }

    fn allows(
        &self,
        p: Vec3,
        layer: Option<&mut i32>,
        regions: &Regions,
        lookup: impl Fn(usize) -> i8,
    ) -> bool {
        if self.flags & 1 != 0 {
            return true;
        }
        if self.active == 0 {
            return false;
        }
        let player = Vec3::from_slice(&self.player);
        let selected = |id: i8| self.mask & 1u32.wrapping_shl(id as u32) != 0;
        let nearby = || {
            let d = player - p;
            self.present != 0 && d.x * d.x + d.z * d.z <= 9000000. && selected(lookup(1))
        };
        match self.stage {
            0 => matches!(
                (lookup(1), self.loaded & 0x7f),
                (1, 0) | (2, 1) | (3, 2) | (4 | 5, 1 | 4)
            ),
            1 => {
                let id = lookup(2);
                if self.mask == u32::MAX {
                    id == -1
                } else {
                    id != -1 && selected(id)
                }
            }
            2 => {
                let id = lookup(if layer.as_deref() == Some(&2) { 3 } else { 1 });
                id != -1 && selected(id)
            }
            3 if self.present == 0 => false,
            3 if player.x < 10500. => {
                if p.x >= 10500. {
                    return false;
                }
                let id = lookup(2);
                if self.suspended != 0 {
                    return matches!(id, 25 | 21);
                }
                // Low-X misses fall through to stage 4.
                (id != -1 && selected(id)) || nearby()
            }
            3 => {
                let id = lookup(3);
                p.x >= 10500. && id != -1 && selected(id)
            }
            4 => nearby(),
            5 => self.mask & garden(regions, lookup(1)) != 0,
            6 => selected(high_area(p, lookup(2))),
            7 => selected(match layer {
                Some(l) => stairs(p, l, lookup),
                None => lookup(static_floor(regions, p) as usize + 4),
            }),
            8 => layer.is_none() || selected(lookup(1)),
            9 => match layer {
                Some(&mut 1) => selected(lookup(2)),
                Some(_) => selected(lookup(1)),
                None => true,
            },
            17 => self.present != 0 && (player.x < 10500.) == (p.x < 10500.),
            29 => (player.x < 6100.) == (p.x < 6100.),
            30 => self.present == 0 || temple(player, p),
            _ => true,
        }
    }
}

impl Terrain {
    pub(crate) fn room_map(
        &self,
        slot: usize,
    ) -> Option<&tenchu_assets::darkness::collision::Area> {
        self.areas.get(slot).and_then(Option::as_ref)
    }

    pub(crate) fn area(&self, point: [f32; 3], slot: usize) -> i8 {
        self.areas
            .get(slot)
            .and_then(Option::as_ref)
            .map_or(-1, |map| map.raw(point))
    }
    pub(crate) fn room(&self, point: [f32; 3], slot: usize) -> i8 {
        mapped(self.area(point, slot))
    }
}

impl<S> Host<S> {
    // Story rooms also keep stage tasks and objects within 3000 units
    // of a living partner active, even outside the leader's area mask.
    fn partner_near(&self, ram: &Memory<'_>, point: Vec3) -> Result<bool> {
        for actor in self.story_partners(ram)? {
            let [x, _, z] = ram.read::<[f32; 3]>(actor + 32)?;
            let (dx, dz) = (x - point.x, z - point.z);
            if dx * dx + dz * dz <= 9000000. {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(crate) fn region_query(
        &self,
        ram: &mut Memory<'_>,
        op: u32,
        [a, b, c, _]: [u32; 4],
    ) -> Result<u32> {
        let regions = &self.files.regions;
        if op == op::GardenMask {
            return Ok(garden(regions, a as i8));
        }
        let point = Vec3::from_array(ram.read(a)?);
        let lookup = |slot| self.terrain.area(point.to_array(), slot);
        let mut layer = if b != 0 {
            Some(ram.read::<i32>(b)?)
        } else {
            None
        };
        let area = match op {
            op::HighArea => high_area(point, lookup(2)),
            op::StageFloor => static_floor(regions, point),
            op::StairArea => stairs(point, layer.as_mut().ok_or("Missing stage floor")?, lookup),
            op::ActiveArea => i8::from(
                ram.read::<Activity>(c)?
                    .allows(point, layer.as_mut(), regions, lookup)
                    || self.partner_near(ram, point)?,
            ),
            _ => unreachable!(),
        };
        if let Some(current) = layer {
            ram.write(b, bytes_of(&current))?;
        }
        Ok(area as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tracked_stairs_change_only_the_next_read() {
        let mut layer = 0;
        let point = Vec3::new(0., -3100., 0.);
        let rooms = |i| [0, 0, 0, 0, 0, 0, 16, 12][i];
        assert_eq!(stairs(point, &mut layer, rooms), 16);
        assert_eq!(layer, 6);
        let lower = Vec3::new(0., -5600., 0.);
        assert_eq!(stairs(lower, &mut layer, rooms), 16);
        assert_eq!(stairs(lower, &mut layer, rooms), 12);
    }
    #[test]
    fn temple_boundary_uses_both_object_regions() {
        let seam = Vec3::new(5695., 0., -4500.);
        let near = Vec3::new(4000., 0., -3000.);
        assert!(temple(near, seam));
        assert!(!temple(seam, near));
    }
}
