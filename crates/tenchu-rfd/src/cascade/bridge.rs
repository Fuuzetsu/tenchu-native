use super::*;
use crate::{
    effects::story::Scene,
    host::{Host, Memory, op},
    tasks::{Spec, Tasks, callback},
    terrain::Activity,
};
use tenchu_assets::Result;
impl<S> Host<S> {
    pub(crate) fn waterfalls(&mut self, ram: &mut Memory<'_>, kind: SourceKind) -> Result<()> {
        let pool = &mut self.pool;
        let tasks = &mut self.tasks;
        let rng = &mut self.rng;
        let cascades = &mut self.cascades;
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
                    callback: callback(op::StepCascade),
                    alternate: callback(op::DrawCascade),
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
            cascades.tasks.insert(id, Water { origin, effect });
            Ok::<_, String>(id)
        };
        if let SourceKind::Stage(stage) = kind {
            for source in Source::placements(stage, ram.read::<u16>(self.layout.layout)? == 1) {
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
            return Ok(());
        }
        match kind {
            SourceKind::Basin => {
                let id = schedule(ram, POOL, Effect::Basin(Default::default()))?;
                schedule(ram, prologue::SOURCE, Effect::Stream(Stream::new(rng)))?;
                for _ in 0..4 {
                    let drift =
                        Vec3::new((rng.unit() - 0.5) * 100., -10., (rng.unit() - 0.5) * 100.)
                            + POOL;
                    schedule(ram, drift, Effect::Rings(Rings::new(Kind::Fall)))?;
                    schedule(ram, drift, Effect::Rings(Rings::new(Kind::FallRipple)))?;
                }
                self.waterfall = id;
            }
            SourceKind::Crest => {
                schedule(ram, prologue::SOURCE, Effect::Crest(Default::default()))?;
            }
            SourceKind::Pillar(mut origin) => {
                schedule(ram, origin, Effect::Pillar(Default::default()))?;
                origin.y -= 10.;
                schedule(ram, origin, Effect::Rings(Rings::new(Kind::Pillar)))?;
            }
            SourceKind::Stage(_) => unreachable!(),
        }
        Ok(())
    }
    pub(crate) fn waterfall_task(
        &mut self,
        ram: &mut Memory<'_>,
        id: u32,
        scene: &Scene,
        advance: bool,
    ) -> Result<()> {
        let activity = Activity::sample(self, ram)?;
        let Some(water) = self.cascades.tasks.get_mut(&id) else {
            return Tasks::destroy(ram, id);
        };
        if advance && water.finished(scene.end) {
            let pool = &mut self.pool;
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
            self.cascades.tasks.remove(&id);
            if self.waterfall == id {
                self.waterfall = 0;
            }
            return Tasks::destroy(ram, id);
        }
        if !water.in_range(scene.frame.camera(ram, 0)?.eye) {
            return Ok(());
        }
        if !water.cinematic() {
            let active = if activity.stage == 4 {
                let mask = if water.origin.x > 6000. { 0x1000 } else { 2 };
                activity.mask & mask != 0
            } else {
                activity.visible(water.origin, &self.terrain, &self.files.regions)
            };
            if !active {
                return Ok(());
            }
        }
        let mut view = scene.frame.view(ram, 0)?;
        water.render(&mut view, scene.cut.into(), advance, &mut self.rng);
        scene.frame.append(ram, &view)?;
        Ok(())
    }
}
