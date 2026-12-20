use super::{Effect, Kind, Layer, River, Splash};
use crate::{
    effects::story::Scene,
    host::{Host, Memory, op},
    tasks::{Spec, Tasks, callback},
};
use tenchu_assets::Result;

impl<S> Host<S> {
    pub(crate) fn start_river(&mut self, ram: &mut Memory<'_>, kind: Layer) -> Result<()> {
        let cut = ram.read::<i16>(self.sky_data.cut)?;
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
            let id = self.tasks.schedule(
                ram,
                &mut self.pool,
                Spec {
                    callback: callback(op::StepRiver),
                    alternate: callback(op::DrawRiver),
                    priority,
                    size,
                    label: *b"St26",
                    group: 17,
                },
            )?;
            self.rivers.tasks.insert(id, effect);
            Ok::<_, String>(())
        };
        match kind {
            Layer::Fall => schedule(Effect::Mesh(River::new(Kind::Fall, cut)))?,
            Layer::Channel => {
                schedule(Effect::Smoke(Default::default()))?;
                for k in [Kind::River, Kind::Lip, Kind::Edge] {
                    schedule(Effect::Mesh(River::new(k, cut)))?;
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
            Layer::Flash => schedule(Effect::Flash(Default::default()))?,
        }
        Ok(())
    }

    pub(crate) fn river_task(
        &mut self,
        ram: &mut Memory<'_>,
        id: u32,
        scene: &Scene,
        advance: bool,
    ) -> Result<()> {
        let Some(effect) = self.rivers.tasks.get_mut(&id) else {
            return Tasks::destroy(ram, id);
        };
        let cut = scene.cut;
        let frame = scene.frame;
        let stage = &mut self.collision;
        let flares = &self.files.flares;
        if advance {
            let rng = &mut self.rng;
            match effect {
                Effect::Mesh(r) => r.tick(),
                Effect::Smoke(s) => s.tick(rng),
                Effect::Splash(s) => s.tick(rng),
                Effect::Sun | Effect::Flash(_) => (),
            }
        }
        let fall = matches!(effect,Effect::Mesh(r) if r.kind==Kind::Fall);
        let changed = matches!(effect,Effect::Mesh(r) if fall && r.cut!=cut);
        if scene.end || changed {
            self.rivers.tasks.remove(&id);
            return Tasks::destroy(ram, id);
        }
        if !fall && scene.running != matches!(effect, Effect::Flash(_)) {
            return Ok(());
        }
        // In split screen both passes submit to view zero. Only the sun's
        // visibility ray and placement follow the second camera.
        let mut view = frame.view(ram, 0)?;
        for half in 0..=usize::from(view.split) {
            match effect {
                Effect::Mesh(r) => r.draw(&mut view),
                Effect::Smoke(s) => s.draw(&mut view),
                Effect::Splash(s) => s.draw(&mut view),
                Effect::Sun => frame.camera(ram, half)?.sun(&mut view, stage, &flares.sun),
                Effect::Flash(f) => f.draw(&mut view, &flares.river, cut),
            }
        }
        frame.append(ram, &view)?;
        Ok(())
    }
}
