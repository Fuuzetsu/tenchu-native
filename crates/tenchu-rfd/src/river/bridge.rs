use super::{Effect, Kind, River, Rivers, Splash};
use crate::{
    collision::Stage,
    effects::Frame,
    host::Memory,
    pool::Pool,
    random::Random,
    tasks::{Spec, Tasks},
};
use tenchu_assets::{Result, darkness::lighting::flares::Flares};

impl Rivers {
    pub(crate) fn start(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        tasks: &mut Tasks,
        [kind, callbacks, _, _]: [u32; 4],
    ) -> Result<u32> {
        let [callback, alternate, cut] = ram.read::<[u32; 3]>(callbacks)?;
        let mut schedule = |effect| {
            let size = match &effect {
                Effect::Mesh(r) => match r.kind {
                    Kind::Fall => 72632,
                    Kind::River => 39476,
                    Kind::Lip => 1388,
                    Kind::Edge => 7220,
                },
                Effect::Smoke(_) => 1708,
                Effect::Splash(_) => 420,
                Effect::Sun => 32,
                Effect::Flash(_) => 36,
            };
            let priority = if matches!(effect, Effect::Sun | Effect::Flash(_)) {
                23001
            } else {
                23000
            };
            let id = tasks.schedule(
                ram,
                pool,
                Spec {
                    callback,
                    alternate,
                    priority,
                    size,
                    label: *b"St26",
                    group: 17,
                },
            )?;
            self.tasks.insert(id, effect);
            Ok::<_, String>(())
        };
        match kind {
            0 => schedule(Effect::Mesh(River::new(Kind::Fall, cut as i16)))?,
            1 => {
                schedule(Effect::Smoke(Default::default()))?;
                for k in [Kind::River, Kind::Lip, Kind::Edge] {
                    schedule(Effect::Mesh(River::new(k, cut as i16)))?;
                }
                for (x, z) in [
                    (8600., -10050.),
                    (8529., -10140.),
                    (8555., -10452.),
                    (8612., -9810.),
                    (8672., -8371.),
                    (8495., -7680.),
                    (8421., -7581.),
                    (8532., -7566.),
                ] {
                    schedule(Effect::Splash(Box::new(Splash::new(x, z))))?;
                }
                schedule(Effect::Sun)?;
            }
            2 => schedule(Effect::Flash(Default::default()))?,
            _ => return Err("Unknown RFD river task".into()),
        }
        Ok(0)
    }

    pub(crate) fn run(
        &mut self,
        ram: &mut Memory<'_>,
        stage: &mut Stage,
        flares: &Flares,
        rng: &mut Random,
        [id, addr, flags, cut]: [u32; 4],
    ) -> Result<u32> {
        let Some(effect) = self.tasks.get_mut(&id) else {
            return Ok(1);
        };
        let cut = cut as i16;
        if flags & 1 != 0 {
            match effect {
                Effect::Mesh(r) => r.tick(),
                Effect::Smoke(s) => s.tick(rng),
                Effect::Splash(s) => s.tick(rng),
                Effect::Sun | Effect::Flash(_) => (),
            }
        }
        let fall = matches!(effect,Effect::Mesh(r) if r.kind==Kind::Fall);
        let changed = matches!(effect,Effect::Mesh(r) if fall && r.cut!=cut);
        if flags & 2 != 0 || changed {
            self.tasks.remove(&id);
            return Ok(1);
        }
        let scene = flags & 4 != 0;
        if !fall && scene != matches!(effect, Effect::Flash(_)) {
            return Ok(0);
        }
        let frame: Frame = ram.read(addr)?;
        // In split screen both passes submit to view zero. Only the sun's
        // visibility ray and placement follow the second camera.
        let mut view = frame.view(ram, 0)?;
        for half in 0..=usize::from(view.split) {
            match effect {
                Effect::Mesh(r) => r.draw(&mut view, frame.transformed),
                Effect::Smoke(s) => s.draw(&mut view),
                Effect::Splash(s) => s.draw(&mut view),
                Effect::Sun => frame.camera(ram, half)?.sun(&mut view, stage, &flares.sun),
                Effect::Flash(f) => f.draw(&mut view, &flares.river, cut),
            }
        }
        frame.append(ram, &view)?;
        Ok(0)
    }
}
