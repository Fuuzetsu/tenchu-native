//! Initial patrols apply the difficulty mask. Reinforcements enter at
//! the model wait step and keep the placement's unwrapped heading.
use super::*;
use crate::math::wrap;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Scene {
    pub(super) stage: u32,
    pub(super) actors: u32,
    pub(super) types: u32,
    pub(super) update: u32,
    pub(super) normal: u32,
    pub(super) alternate: u32,
    pub(super) debug: u32,
    pub(super) difficulty: u32,
    pub(super) layout: u32,
    pub(super) index: u32,
    pub(super) position: u32,
    pub(super) id: u32,
    pub(super) heading: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct Placement {
    pub(crate) profile: [u8; 2],
    pub(crate) variant: i16,
    pub(crate) mode: i16,
    pub(crate) heading: i16,
    pub(crate) flags: u32,
    pub(crate) radius: f32,
    pub(crate) position: [f32; 4],
    pub(crate) difficulty: u32,
    pub(crate) items: [u16; 4],
    pub(crate) group: i16,
    pub(crate) wait: u16,
    pub(crate) home: [i16; 2],
    pub(crate) scripts: u32,
    pub(crate) reserved: [u8; 8],
}

fn origin(ram: &mut Memory<'_>, actor: u32, mut position: [f32; 4]) -> Result<()> {
    position[3] = 1.;
    ram.write(actor + 600, bytes_of(&position))?;
    ram.write(actor + 648, bytes_of(&[position; 2]))
}

fn profile(ram: &mut Memory<'_>, actor: u32, kind: u32) -> Result<()> {
    let animation = ram.read::<u32>(kind + 28)?;
    let blends = ram.read::<u32>(kind + 16)?;
    ram.write(actor + 1172, bytes_of(&[animation, blends]))
}

pub(super) fn reject(ram: &mut Memory<'_>, actors: u32, actor: u32, index: u32) -> Result<()> {
    ram.write(actors + index * 4, &[0; 4])?;
    let active = ram.read::<i16>(actors + ACTIVE)?;
    ram.write(actors + ACTIVE, bytes_of(&active.wrapping_sub(1)))?;
    Tasks::destroy(ram, actor)
}

impl Placement {
    fn enemy_flags(&self) -> u32 {
        (self.flags & 63) | ((self.flags >> 22) & 7) << 6 | ((self.flags >> 6) & 0xffff) << 16
    }

    fn setup(&self, ram: &mut Memory<'_>, actor: u32, s: Scene, initial: bool) -> Result<bool> {
        if self.profile[1] == 0 {
            return Ok(false);
        }
        let kind = ram.read::<u32>(s.types + u32::from(self.profile[0]) * 4)?;
        ram.write(actor + 1228, &[0; 4])?;
        ram.write(actor + 816, bytes_of(&kind))?;
        if initial && self.difficulty & (1 << s.difficulty.min(2)) == 0 {
            return Ok(false);
        }
        profile(ram, actor, kind)?;
        ram.write(actor + 1222, bytes_of(&u16::from(self.profile[1])))?;
        ram.write(actor + 1300, bytes_of(&[self.variant, self.mode]))?;
        let angle = f32::from(self.heading) * 0.017453292;
        let heading = if initial { wrap(angle) } else { angle };
        ram.write(actor + 1188, bytes_of(&heading))?;
        ram.write(actor + 1246, &[0; 2])?;
        ram.write(actor + 1256, bytes_of(&(self.radius * self.radius)))?;
        let home = [
            f32::from(self.home[0]) * 10.,
            self.position[1],
            f32::from(self.home[1]) * 10.,
            1.,
        ];
        ram.write(actor + 712, bytes_of(&home))?;
        origin(ram, actor, self.position)?;
        ram.write(actor + 1232, bytes_of(&[self.enemy_flags(), self.scripts]))?;
        if self.scripts != 0 && ram.read::<u32>(self.scripts)? != 0 && self.mode == 0 {
            flags(ram, actor + 1228, 0, 0x40000)?;
        }
        Ok(true)
    }
}

impl<S> Host<S> {
    fn event_spawn(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        s: Scene,
        position: [f32; 4],
    ) -> Result<()> {
        let kind = ram.read::<u32>(s.types + s.index * 4)?;
        ram.write(actor + 816, bytes_of(&kind))?;
        profile(ram, actor, kind)?;
        ram.write(actor + 1222, bytes_of(&(s.id as u16)))?;
        ram.write(actor + 1300, &[0; 4])?;
        origin(ram, actor, position)?;
        ram.write(actor + 1188, bytes_of(&s.heading))?;
        ram.write(actor + MODEL + 132, bytes_of(&s.heading))?;
        ram.write(actor + 940, &[0; 8])?;
        ram.write(actor + 1232, &[0; 8])?;
        items::placements::equip_enemy(ram, &mut self.rng, actor, [0; 4], false)?;
        ram.write(actor + 1902, &[0; 2])
    }

    pub(super) fn place_enemy(
        &mut self,
        ram: &mut Memory<'_>,
        current: u32,
        scene: u32,
    ) -> Result<u32> {
        let scene: Scene = ram.read(scene)?;
        let point = (scene.position != 0)
            .then(|| ram.read(scene.position))
            .transpose()?;
        self.spawn_at(ram, current, scene, point)
    }

    pub(crate) fn whistle_dog(
        &mut self,
        ram: &mut Memory<'_>,
        item: u32,
        scene: u32,
        pal: bool,
    ) -> Result<u32> {
        use crate::items::world::{HEAD, TIME, retire};
        let time = ram.read::<i16>(item + TIME)?;
        if time > 0 {
            ram.write(item + TIME, bytes_of(&(time - 1)))?;
            return Ok(0);
        }
        let mut s: Scene = ram.read(scene)?;
        if ram.read::<u8>(s.actors + 0x2db)? != 0 {
            return Ok(0);
        }
        s.index = 10;
        s.id = 63;
        let point = ram.read(item + HEAD)?;
        if self.spawn_at(ram, 0, s, Some(point))? != 0 {
            ram.write(
                s.actors + 0x2d0,
                bytes_of(&if pal { 2000i16 } else { 2400 }),
            )?;
            ram.write(s.actors + 0x2db, &[1])?;
        }
        // A full roster still consumes the whistle.
        retire(ram, item)?;
        Ok(if pal { 25 } else { 30 })
    }

    pub(crate) fn spawn_copy(
        &mut self,
        ram: &mut Memory<'_>,
        source: u32,
        point: [f32; 4],
        heading: f32,
    ) -> Result<u32> {
        let l = self.layout;
        let kind = ram.read::<u32>(source + 816)?;
        for index in 0..=112 {
            if ram.read::<u32>(l.actor_types + 4 * index)? != kind {
                continue;
            }
            let id = ram.read::<u16>(source + 1222)?.into();
            return self.spawn_profile(ram, index, id, point, heading);
        }
        Err("This enemy type cannot be placed here.".into())
    }

    pub(super) fn spawn_profile(
        &mut self,
        ram: &mut Memory<'_>,
        index: u32,
        id: u32,
        point: [f32; 4],
        heading: f32,
    ) -> Result<u32> {
        let l = self.layout;
        let count = ram.read::<i16>(l.actors + COUNT)?;
        if count >= 128 {
            return Err("All Xbox actor slots are in use.".into());
        }
        let scene = Scene {
            stage: ram.read::<u16>(l.stage)?.into(),
            actors: l.actors,
            types: l.actor_types,
            update: l.update_enemy,
            normal: l.enemy,
            alternate: l.draw_enemy,
            debug: l.debug_text,
            difficulty: ram.read::<i8>(l.difficulty)? as u32,
            layout: 0,
            index,
            position: 0,
            id,
            heading,
        };
        if self.spawn_at(ram, 0, scene, Some(point))? != 0 {
            return ram.read(l.actors + 4 * count as u32);
        }
        Err("This enemy type cannot be placed here.".into())
    }

    fn spawn_at(
        &mut self,
        ram: &mut Memory<'_>,
        current: u32,
        s: Scene,
        point: Option<[f32; 4]>,
    ) -> Result<u32> {
        let initial = current != 0;
        let count = ram.read::<i16>(s.actors + COUNT)?;
        let (actor, index) = if initial {
            if s.layout == 0 {
                return Ok(1);
            }
            (current, s.index)
        } else {
            let reserved = if point.is_some() {
                self.tools
                    .waves
                    .as_ref()
                    .map_or(0, |waves| waves.reserved())
            } else {
                0
            };
            if count >= 128 - reserved as i16 {
                return Ok(0);
            }
            let index = u32::try_from(count).map_err(|_| "Negative RFD roster size")?;
            let actor = self.allocate_enemy(ram, s.update, index, s.debug)?;
            ram.write(actor + PHASE, bytes_of(&[1i16, 0]))?;
            ram.write(actor + 1228, &[0; 4])?;
            ram.write(actor + 1224, &[0; 2])?;
            ram.write(actor + 1336, &[0; 4])?;
            ram.write(actor + MODEL + 128, &[0; 16])?;
            (actor, index)
        };
        if let Some(point) = point {
            self.event_spawn(ram, actor, s, point)?;
        } else {
            if !initial && !matches!(s.stage,0..=9|12..=16|21..=25) {
                return Err("Invalid RFD reinforcement stage".into());
            }
            let p = if !initial
                && s.stage == 21
                && let Some(active) = &mut self.tools.waves
            {
                // The two stage 21 starts face the players. Fill additional rows
                // towards the players without indexing past the authored table.
                let mut p = ram.read::<Placement>(s.layout + (s.index % 2) * 64)?;
                let profile = active.register(s.index as usize, actor)?;
                p.profile = [profile.kind, profile.response];
                p.position[0] -= (s.index / 2) as f32 * 210.;
                p
            } else {
                let offset = s
                    .index
                    .checked_mul(64)
                    .and_then(|i| s.layout.checked_add(i))
                    .ok_or("Invalid RFD placement index")?;
                ram.read::<Placement>(offset)?
            };
            if !p.setup(ram, actor, s, initial)? {
                reject(ram, s.actors, actor, index)?;
                return Ok(u32::from(!initial));
            }
            items::placements::equip_enemy(ram, &mut self.rng, actor, p.items, initial)?;
            ram.write(actor + 1902, bytes_of(&p.group))?;
        }
        ram.write(actor + 0x780, bytes_of(&[s.normal, s.alternate]))?;
        if !initial {
            ram.write(s.actors + 4 * index, bytes_of(&actor))?;
            let active = ram.read::<i16>(s.actors + ACTIVE)?;
            ram.write(
                s.actors + COUNT,
                bytes_of(&[count + 1, active.wrapping_add(1)]),
            )?;
        }
        Ok(1)
    }
}
