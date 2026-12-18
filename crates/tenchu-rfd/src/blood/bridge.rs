use super::*;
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
}

pub(crate) struct World<'a> {
    pub terrain: &'a Terrain,
    pub collision: &'a mut Stage,
    pub regions: &'a Regions,
    pub tiles: &'a Tiles,
    pub rng: &'a mut Random,
}

impl Blood {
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
            self.pools
                .insert(id, pools::Pool::new(Vec3::from_array(ram.read(point)?)));
        }
        Ok(id)
    }

    pub fn add(
        &mut self,
        ram: &Memory<'_>,
        [point, normal, ground, surface]: [u32; 4],
    ) -> Result<()> {
        if let Some(marks) = &mut self.marks {
            marks.latest = (marks.latest + 1) & 31;
            let mark = &mut marks.marks[marks.latest];
            mark.position = Vec3::from_array(ram.read(point)?);
            mark.point_w = ram.read(point + 12)?;
            mark.normal = Vec3::from_array(ram.read(normal)?);
            mark.wall = surface == 2;
            mark.ground = f32::from_bits(ground);
            mark.life = 2500;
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
            for half in 0..=frame.split as usize {
                let mut view = frame.view(ram, half)?;
                for mark in &marks.marks {
                    if mark.life != 0 && visible(mark.position) {
                        submitted = true;
                        mark.draw(&mut view, world.tiles);
                    }
                }
                frame.append(ram, &view)?;
            }
        } else if let Some(pool) = self.pools.get_mut(&id) {
            if end || advance && pool.life == 0 {
                self.pools.remove(&id);
                return Ok(1);
            }
            if advance {
                let mut last = None;
                pool.tick(stage, layout == 2 && scene && stage == 0, world.rng, |p| {
                    let (height, normal, hit) = world.collision.effect_ground(world.terrain, p);
                    last = hit.or(last);
                    (height, normal)
                });
                if let Some(hit) = last {
                    ram.write(index, bytes_of(&hit))?;
                }
            }
            if visible(pool.origin) && !(scene && layout == 1 && stage == 9 && event == 3) {
                for half in 0..=frame.split as usize {
                    let mut view = frame.view(ram, half)?;
                    pool.draw(&mut view);
                    frame.append(ram, &view)?;
                }
                submitted = true;
            }
        } else {
            return Ok(1);
        }
        Ok(u32::from(submitted) << 1)
    }
}
