use super::*;
use crate::{
    effects::Frame,
    host::Memory,
    pool::Pool,
    tasks::{Spec, Tasks},
    terrain::{Activity, Terrain},
};
use bytemuck::{Pod, Zeroable};
use tenchu_assets::{Result, darkness::areas::Regions};

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Scene {
    frame: Frame,
    activity: Activity,
    eye: [f32; 4],
    cut: i32,
}

impl Cascades {
    pub(crate) fn start(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        tasks: &mut Tasks,
        [kind, callbacks, pos, ayame]: [u32; 4],
    ) -> Result<u32> {
        let [callback, alternate] = ram.read::<[u32; 2]>(callbacks)?;
        let mut schedule = |ram: &mut Memory<'_>, origin: Vec3, mut effect: Effect| {
            let size = match &effect {
                Effect::Mist(_) => 484,
                Effect::Spray(_) => 700,
                Effect::Drops(..) => 676,
                Effect::Sheet(_) => 88,
                Effect::Rings(r) if matches!(r.kind, Kind::PoolRipple | Kind::FallRipple) => 324,
                Effect::Rings(_) => 320,
            };
            let pillar = matches!(&effect, Effect::Rings(r) if r.kind == Kind::Pillar);
            let id = tasks.schedule(
                ram,
                pool,
                Spec {
                    callback,
                    alternate,
                    size,
                    group: 17,
                    label: if pillar { *b"Hmn2" } else { *b"fall" },
                    priority: if pillar { 23050 } else { 23000 },
                },
            )?;
            if let Effect::Sheet(sheet) = &mut effect {
                sheet.buffer = pool.buffer(ram, sheet.reserve())?;
            }
            self.tasks.insert(id, Water { origin, effect });
            Ok::<_, String>(id)
        };
        if kind == 4 || kind == 6 {
            for source in Source::placements(kind, ayame != 0) {
                let p = source.landing();
                schedule(ram, p, Effect::Mist(Default::default()))?;
                schedule(ram, p, Effect::Spray(Default::default()))?;
                schedule(
                    ram,
                    source.origin,
                    Effect::Drops(source, Default::default()),
                )?;
                schedule(ram, p, Effect::Rings(Rings::new(Kind::PoolRipple)))?;
                schedule(ram, p, Effect::Rings(Rings::new(Kind::Pool)))?;
                schedule(ram, source.origin, Effect::Sheet(Sheet::new(source)))?;
            }
            return Ok(0);
        }
        let mut origin = Vec3::from_array(ram.read(pos)?);
        let kind = match kind {
            0 => Kind::Fall,
            1 => Kind::FallRipple,
            2 => {
                origin.y -= 10.;
                Kind::Pillar
            }
            _ => return Err("Unknown RFD waterfall".into()),
        };
        schedule(ram, origin, Effect::Rings(Rings::new(kind)))
    }

    pub(crate) fn run(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        terrain: &Terrain,
        regions: &Regions,
        rng: &mut Random,
        [id, state, flags, _]: [u32; 4],
    ) -> Result<u32> {
        let Some(water) = self.tasks.get_mut(&id) else {
            return Ok(1);
        };
        let advance = flags & 1 != 0;
        if advance && (flags & 2 != 0 || matches!(&water.effect, Effect::Rings(r) if r.life == 0)) {
            if let Effect::Sheet(s) = &water.effect {
                pool.release(s.buffer);
            }
            self.tasks.remove(&id);
            return Ok(1);
        }
        let scene: Scene = ram.read(state)?;
        if !water.in_range(Vec3::from_slice(&scene.eye)) {
            return Ok(0);
        }
        let cinematic = matches!(&water.effect, Effect::Rings(r) if matches!(
            r.kind, Kind::Fall | Kind::FallRipple | Kind::Pillar
        ));
        if !cinematic {
            let active = if scene.activity.stage == 4 {
                let mask = if water.origin.x > 6000. { 0x1000 } else { 2 };
                scene.activity.mask & mask != 0
            } else {
                scene.activity.visible(water.origin, terrain, regions)
            };
            if !active {
                return Ok(0);
            }
        }
        let mut view = scene.frame.view(ram, 0)?;
        water.render(&mut view, scene.cut, advance, rng);
        scene.frame.append(ram, &view)?;
        Ok(0)
    }
}
