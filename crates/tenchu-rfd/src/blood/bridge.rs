use super::*;
use crate::math::Matrix;
use crate::{
    collision::Stage,
    effects::Frame,
    host::Memory,
    pool::Pool,
    tasks::{Spec, Tasks},
    terrain::{Activity, Terrain},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{Result, darkness::areas::Regions};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Scene {
    frame: Frame,
    activity: Activity,
    layout: i32,
    event: i32,
    mission: u32,
    index: u32,
    setting: u32,
    display: u32,
    rendered: u32,
    cut: i32,
}

pub(crate) struct World<'a> {
    pub terrain: &'a Terrain,
    pub collision: &'a mut Stage,
    pub regions: &'a Regions,
    pub basis: Matrix,
    pub tiles: &'a Tiles,
    pub rng: &'a mut Random,
}

impl Blood {
    pub fn layer(&self, id: u32) -> crate::EffectLayer {
        use crate::EffectLayer;
        if self.marks.as_ref().is_some_and(|marks| marks.id == id) {
            return EffectLayer::BloodMark;
        }
        match self.effects.get(&id) {
            Some(Effect::Spray(_) | Effect::Bleed(_)) => EffectLayer::BloodSpray,
            Some(Effect::Pool(_)) => EffectLayer::BloodPool,
            None => EffectLayer::None,
        }
    }

    pub fn mode(setting: u32) -> u32 {
        match setting {
            3 => 2,
            4 => 0,
            _ => 1,
        }
    }

    pub fn start(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        tasks: &mut Tasks,
        [callback, alternate, point, flags]: [u32; 4],
    ) -> Result<u32> {
        let (priority, size, label) = if point == 0 {
            (9299, 17764, *b"kabe")
        } else if flags == 1 {
            (8999, 588, *b"Deat")
        } else {
            return Ok(0);
        };
        let id = tasks.schedule(
            ram,
            pool,
            Spec {
                callback,
                alternate,
                priority,
                size,
                label,
                group: 17,
            },
        )?;
        if point == 0 {
            let mut marks = Box::<Marks>::default();
            marks.id = id;
            self.marks = Some(marks);
        } else {
            self.serial = self.serial.wrapping_add(1);
            let mut pool = pools::Pool::new(Vec3::from_array(ram.read(point)?));
            pool.serial = self.serial;
            self.effects.insert(id, Effect::Pool(Box::new(pool)));
        }
        Ok(id)
    }

    pub fn add(
        &mut self,
        ram: &Memory<'_>,
        [point, normal, ground, surface]: [u32; 4],
    ) -> Result<()> {
        if let Some(marks) = &mut self.marks {
            marks.add(
                &mut self.serial,
                spray::Contact {
                    position: ram.read(point)?,
                    normal: Vec3::from_array(ram.read(normal)?),
                    ground: f32::from_bits(ground),
                    wall: surface == 2,
                },
            );
        }
        Ok(())
    }

    pub fn axis(ram: &mut Memory<'_>, points: u32, out: u32) -> Result<()> {
        let axis = wall_axis(ram.read(points)?);
        ram.write(out, bytes_of(&axis.extend(0.).to_array()))
    }

    pub fn run(
        &mut self,
        ram: &mut Memory<'_>,
        world: World<'_>,
        [id, addr, flags, _]: [u32; 4],
    ) -> Result<u32> {
        let advance = flags & 1 != 0;
        let end = advance && flags & 2 != 0;
        let Scene {
            frame,
            activity,
            layout,
            event,
            mission,
            index,
            setting,
            display,
            rendered,
            cut,
        } = ram.read(addr)?;
        let stage = activity.stage;
        let scene = mission & 1 != 0;
        let visible =
            |p| !(stage == 2 && scene) && activity.visible(p, world.terrain, world.regions);
        let mut submitted = false;
        if let Some(marks) = &mut self.marks
            && marks.id == id
        {
            if end {
                self.marks = None;
                return Ok(1);
            }
            if advance {
                for mark in marks.marks.iter_mut().filter(|m| m.life != 0) {
                    mark.tick(stage, world.rng);
                }
            }
            frame.draw_views(ram, |view| {
                for mark in &marks.marks {
                    if mark.life != 0 && visible(mark.position) {
                        submitted = true;
                        mark.draw(view, world.tiles);
                    }
                }
            })?;
        } else if let Some(Effect::Spray(spray)) = self.effects.get_mut(&id) {
            if end || advance && (spray.done() || ram.read::<u32>(spray.model + 212)? & 0x400 != 0)
            {
                self.effects.remove(&id);
                return Ok(1);
            }
            let source = crate::model::joint(ram, spray.model, spray.joint)?;
            let attachment =
                crate::model::attachment(ram, spray.model, spray.joint, display, world.basis)?;
            if advance {
                let (contact, hit) = spray.tick(
                    world.collision,
                    world.terrain,
                    world.rng,
                    source,
                    attachment,
                );
                if let Some(hit) = hit {
                    ram.write(index, bytes_of(&hit))?;
                }
                if Self::mode(setting) == 1
                    && let Some(marks) = &mut self.marks
                    && let Some(contact) = contact
                {
                    marks.add(&mut self.serial, contact);
                }
            }
            frame.draw_views(ram, |view| spray.draw(view, source))?;
            submitted = true;
        } else if let Some(Effect::Bleed(emitter)) = self.effects.get_mut(&id) {
            let model = emitter.model;
            if end
                || advance
                    && (emitter.done(cut as i16) || ram.read::<u32>(model + 212)? & 0x400 != 0)
            {
                self.effects.remove(&id);
                return Ok(1);
            }
            if advance {
                let joint =
                    crate::model::attachment(ram, model, emitter.joint, display, world.basis)?;
                emitter.tick(joint, world.rng);
            }
            if ram.read::<u32>(model + 376)? == rendered {
                for half in 0..=frame.split as usize {
                    let camera = frame.camera(ram, half)?;
                    let mut view = frame.view(ram, half)?;
                    emitter.draw(&mut view, camera.target - camera.eye);
                    frame.append(ram, &view)?;
                }
            }
        } else if let Some(Effect::Pool(pool)) = self.effects.get_mut(&id) {
            if end || advance && pool.life == 0 {
                self.effects.remove(&id);
                return Ok(1);
            }
            if advance {
                let mut last = None;
                pool.tick(stage, layout == 2 && scene && stage == 0, world.rng, |p| {
                    let (height, normal, hit, _) = world.collision.effect_ground(world.terrain, p);
                    last = hit.or(last);
                    (height, normal)
                });
                if let Some(hit) = last {
                    ram.write(index, bytes_of(&hit))?;
                }
            }
            if visible(pool.origin) && !(scene && layout == 1 && stage == 9 && event == 3) {
                frame.draw_views(ram, |view| pool.draw(view))?;
                submitted = true;
            }
        } else {
            return Ok(1);
        }
        Ok(u32::from(submitted) << 1)
    }

    pub fn start_bleed(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        tasks: &mut Tasks,
        [callback, alternate, address, _]: [u32; 4],
    ) -> Result<u32> {
        let [model, joint, offset, direction, flags, setting, cut] =
            ram.read::<[u32; 7]>(address)?;
        if Self::mode(setting) == 0 {
            return Ok(0);
        }
        let (offset, direction) = if offset == 0 {
            (Vec3::new(-3., -4., -8.5), [-0.2, -0.3, -0.5, 0.])
        } else {
            (Vec3::from_array(ram.read(offset)?), ram.read(direction)?)
        };
        let id = tasks.schedule(
            ram,
            pool,
            Spec {
                callback,
                alternate,
                priority: 23000,
                size: 860,
                label: *b"Blee",
                group: if flags & 8 != 0 { 3 } else { 17 },
            },
        )?;
        let effect = bleed::Bleed::new(model, joint, offset, direction, flags as u16, cut as i16);
        self.effects.insert(id, Effect::Bleed(Box::new(effect)));
        Ok(id)
    }

    pub fn start_cut(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        tasks: &mut Tasks,
        [callback, alternate, addr, only_streams]: [u32; 4],
    ) -> Result<u32> {
        let [model, joint, direction, flags, setting] = ram.read::<[u32; 5]>(addr)?;
        if Self::mode(setting) == 0
            || only_streams == 0 && !impacts::allows_cut(ram.read(model + 216)?)
        {
            return Ok(0);
        }
        let direction = if direction == 0 {
            Vec3::Z
        } else {
            Vec3::from_array(ram.read(direction)?)
        };
        let mut launch = |streams| -> Result<u32> {
            let size = if streams { 276 } else { 1784 };
            let id = tasks.schedule(
                ram,
                pool,
                Spec {
                    callback,
                    alternate,
                    priority: 23000,
                    size,
                    label: *b"kiri",
                    group: if flags & 8 != 0 { 3 } else { 17 },
                },
            )?;
            let spray = spray::Spray::new(model, joint, flags as u16, direction, streams);
            self.effects.insert(id, Effect::Spray(spray));
            Ok(id)
        };
        if only_streams == 0 {
            launch(false)?;
        }
        launch(true)
    }
}
