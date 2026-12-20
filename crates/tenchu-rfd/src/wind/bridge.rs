use super::Parameters;
use crate::{
    effects::{lava, splash, story},
    host::{Host, Memory},
};
use tenchu_assets::Result;

impl<S> Host<S> {
    pub(crate) fn stage_wind(
        &mut self,
        ram: &mut Memory<'_>,
        stage: u32,
        layout: u32,
        camera: u32,
    ) -> Result<u32> {
        let wind = story::wind(self, ram, Parameters::stage(stage))?;
        match stage {
            3 => {
                self.weather.start(
                    ram,
                    &mut self.pool,
                    &mut self.tasks,
                    &mut self.rng,
                    [5, camera, 0, 0],
                )?;
            }
            4 => {
                splash::cave::start(self, ram)?;
                self.weather.start(
                    ram,
                    &mut self.pool,
                    &mut self.tasks,
                    &mut self.rng,
                    [8, 0, 0, 0],
                )?;
            }
            6 => {
                for kind in [6, 9] {
                    self.weather.start(
                        ram,
                        &mut self.pool,
                        &mut self.tasks,
                        &mut self.rng,
                        [kind, 0, 0, 0],
                    )?;
                }
            }
            7 => lava::doors(self, ram)?,
            _ => {}
        }
        if layout == 0 && matches!(stage, 4 | 17) {
            let (position, angle) = if stage == 4 {
                ([11363.3, -4087.7, -6787.8, 1.], 0.)
            } else {
                ([3750., -650., -8890., 1.], std::f32::consts::FRAC_PI_2)
            };
            story::portal::start(self, ram, position, angle)?;
        }
        Ok(wind)
    }
}
