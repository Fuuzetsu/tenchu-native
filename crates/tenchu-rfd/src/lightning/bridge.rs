use super::{izu::Strike, *};
use crate::{
    audio::Audio,
    host::Memory,
    pool::Pool,
    tasks::{Spec, Tasks},
    terrain::Terrain,
    weather::Scene,
};
use std::collections::HashMap;
use tenchu_assets::Result;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Lightning {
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
        [callback, alternate, source, pos]: [u32; 4],
    ) -> Result<u32> {
        let (label, priority, size) = if pos == 0 {
            (*b"THUN", 55, 728)
        } else {
            (*b"IZth", 23000, 552)
        };
        let id = tasks.schedule(
            ram,
            pool,
            Spec {
                callback,
                alternate,
                label,
                priority,
                size,
                group: 17,
            },
        )?;
        let bolt = if pos == 0 {
            self.active = Some(id);
            Bolt::Storm(Storm::new(source))
        } else {
            Bolt::Strike(Strike::new(Vec3::from_array(ram.read(pos)?), rng))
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
        [id, addr, flags, _]: [u32; 4],
    ) -> Result<u32> {
        let Some(bolt) = self.tasks.get_mut(&id) else {
            return Ok(1);
        };
        let advance = flags & 1 != 0;
        let end = flags & 2 != 0;
        let scene: Scene = ram.read(addr)?;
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
