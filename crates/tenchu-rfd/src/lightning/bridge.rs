use super::{izu::Strike, *};
use crate::{
    audio::Audio,
    host::Memory,
    pool::Pool,
    tasks::{Spec, Tasks},
    terrain::Terrain,
};
use std::collections::HashMap;
use tenchu_assets::Result;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Lightning {
    #[serde(serialize_with = "crate::checkpoint::ordered_tasks")]
    tasks: HashMap<u32, Bolt>,
    active: Option<u32>,
}

#[derive(serde::Serialize, serde::Deserialize)]
enum Bolt {
    Storm(Storm),
    Strike(Strike),
}

impl Lightning {
    pub fn storm(&self, id: u32) -> bool {
        self.active == Some(id)
    }

    pub fn flashing(&self) -> bool {
        matches!(self.active.and_then(|id|self.tasks.get(&id)),Some(Bolt::Storm(storm)) if storm.intensity<2)
    }

    pub fn start(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        tasks: &mut Tasks,
        rng: &mut Random,
        source: u32,
        point: Option<Vec3>,
    ) -> Result<u32> {
        let (label, priority, size) = if point.is_none() {
            (*b"THUN", 55, 728)
        } else {
            (*b"IZth", 23000, 552)
        };
        let id = tasks.schedule(
            ram,
            pool,
            Spec {
                callback: crate::tasks::callback(crate::host::op::StepLightning),
                alternate: crate::tasks::callback(crate::host::op::DrawLightning),
                label,
                priority,
                size,
                group: 17,
            },
        )?;
        let bolt = if let Some(point) = point {
            Bolt::Strike(Strike::new(point, rng))
        } else {
            self.active = Some(id);
            Bolt::Storm(Storm::new(source))
        };
        self.tasks.insert(id, bolt);
        Ok(id)
    }

    pub fn run(
        &mut self,
        ram: &mut Memory<'_>,
        terrain: &Terrain,
        audio: &mut Audio,
        rng: &mut Random,
        crate::weather::Step {
            id,
            scene,
            advance,
            end,
        }: crate::weather::Step,
    ) -> Result<u32> {
        let Some(bolt) = self.tasks.get_mut(&id) else {
            return Ok(1);
        };
        let frame = scene.frame;
        let mut view = frame.view(ram, 0)?;
        match bolt {
            Bolt::Storm(storm) => {
                if advance {
                    if end || ram.read::<u32>(storm.source + 212)? & 0x400 != 0 {
                        self.active = None;
                        self.tasks.remove(&id);
                        return Ok(1);
                    }
                    let p = Vec3::from_array(ram.read(storm.source + 144)?);
                    storm.tick(p, |p| terrain.height(p, false).0, rng);
                }
                if let Some(sound) = storm.sound(scene.mode == 1, rng) {
                    audio.stereo(sound.id, None, false, sound.levels);
                }
                if scene.hide_storm()
                    || (scene.stage == 0 && crate::rain::covered(frame.camera(ram, 0)?.eye))
                {
                    return Ok(0);
                }
                storm.draw(&mut view, scene.stage == 2);
            }
            Bolt::Strike(strike) => {
                if advance {
                    if end || strike.life == 0 {
                        self.tasks.remove(&id);
                        return Ok(1);
                    }
                    strike.tick(rng);
                }
                strike.draw(&mut view, rng);
            }
        }
        frame.append(ram, &view)?;
        Ok(0)
    }
}
