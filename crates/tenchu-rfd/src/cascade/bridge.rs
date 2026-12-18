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
        rng: &mut Random,
        [kind, callbacks, pos, ayame]: [u32; 4],
    ) -> Result<u32> {
        let [callback, alternate] = ram.read::<[u32; 2]>(callbacks)?;
        let mut schedule = |ram: &mut Memory<'_>, origin: Vec3, mut effect: Effect| {
            let (size, label, priority) = match &effect {
                Effect::Mist(_) => (484, *b"fall", 23000),
                Effect::Spray(_) => (700, *b"fall", 23000),
                Effect::Drops(..) => (676, *b"fall", 23000),
                Effect::Sheet(_) => (88, *b"fall", 23000),
                Effect::Rings(r) if matches!(r.kind, Kind::PoolRipple | Kind::FallRipple) => {
                    (324, *b"fall", 23000)
                }
                Effect::Rings(r) if r.kind == Kind::Pillar => (320, *b"Hmn2", 23050),
                Effect::Rings(_) => (320, *b"fall", 23000),
                Effect::Basin(_) => (1_683_500, *b"Fal2", 23010),
                Effect::Stream(_) => (417_900, *b"Fpl2", 23000),
                Effect::Crest(_) => (4332, *b"Fsb2", 23010),
                Effect::Pillar(_) => (3316, *b"Pill", 23100),
            };
            let id = tasks.schedule(
                ram,
                pool,
                Spec {
                    callback,
                    alternate,
                    size,
                    group: 17,
                    label,
                    priority,
                },
            )?;
            if let Effect::Sheet(sheet) = &mut effect {
                sheet.buffer = pool.buffer(ram, sheet.reserve())?;
            }
            if let Effect::Stream(s) = &mut effect {
                s.buffers = [
                    pool.buffer(ram, s.rows() * 16)?,
                    pool.buffer(ram, s.rows() * 4)?,
                ];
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
        match kind {
            0 => {
                let id = schedule(ram, POOL, Effect::Basin(Default::default()))?;
                schedule(ram, prologue::SOURCE, Effect::Stream(Stream::new(rng)))?;
                for _ in 0..4 {
                    let drift =
                        Vec3::new((rng.unit() - 0.5) * 100., -10., (rng.unit() - 0.5) * 100.)
                            + POOL;
                    schedule(ram, drift, Effect::Rings(Rings::new(Kind::Fall)))?;
                    schedule(ram, drift, Effect::Rings(Rings::new(Kind::FallRipple)))?;
                }
                Ok(id)
            }
            1 => schedule(ram, prologue::SOURCE, Effect::Crest(Default::default())),
            2 => {
                let mut origin = Vec3::from_array(ram.read(pos)?);
                let id = schedule(ram, origin, Effect::Pillar(Default::default()))?;
                origin.y -= 10.;
                schedule(ram, origin, Effect::Rings(Rings::new(Kind::Pillar)))?;
                Ok(id)
            }
            _ => Err("Unknown RFD waterfall".into()),
        }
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
        if advance && water.finished(flags & 2 != 0) {
            match &water.effect {
                Effect::Sheet(s) => {
                    pool.release(s.buffer);
                }
                Effect::Stream(s) => {
                    for buffer in s.buffers {
                        pool.release(buffer);
                    }
                }
                _ => (),
            }
            self.tasks.remove(&id);
            return Ok(1);
        }
        let scene: Scene = ram.read(state)?;
        if !water.in_range(Vec3::from_slice(&scene.eye)) {
            return Ok(0);
        }
        if !water.cinematic() {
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
