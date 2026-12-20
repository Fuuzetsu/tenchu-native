//! Stage sky tasks. Selection changes the mesh immediately and leaves the
//! scrolling task's two phases intact. The landscape has its own lifetime.
mod draw;
mod mesh;
mod moon;
mod tasks;
pub(crate) use draw::View;
pub(crate) use tasks::Bindings;

use crate::{
    effects::Point,
    host::{Memory, op},
    math::Matrix,
    pool::Pool,
    tasks::{Spec, Tasks},
};
use tenchu_assets::{Result, darkness::sky::Skies};

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Motion {
    degrees: u16,
    ticks: u16,
    offset: [f32; 2],
}

impl Motion {
    fn advance(&mut self, scroll: [f32; 2]) {
        self.degrees = (self.degrees + 1) % 360;
        for (offset, step) in self.offset.iter_mut().zip(scroll) {
            *offset += step;
            if *offset > 1. {
                *offset -= 1.;
            }
        }
        self.ticks = (self.ticks + 1) % 60001;
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Sky {
    task: Option<u32>,
    footprints: Option<u32>,
    preset: Option<usize>,
    variant: u32,
    motion: Motion,
    offsets: [f32; 2],
    landscape: Option<usize>,
    landscape_active: bool,
    projection: [Matrix; 3],
    vertices: Vec<Point>,
    moon: moon::Billboard,
}

impl Sky {
    fn select(&mut self, tables: &Skies, index: Option<usize>) -> Result<()> {
        if let Some(i) = index {
            let preset = tables.presets.get(i).ok_or("Invalid RFD sky preset")?;
            self.vertices = mesh::build(preset);
        }
        self.preset = index;
        Ok(())
    }

    pub(crate) fn request(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        tasks: &mut Tasks,
        tables: &Skies,
        command: u32,
        [a, b, c, _]: [u32; 4],
    ) -> Result<u32> {
        match command {
            op::StartSky if self.task.is_none() => {
                let index = if c == u32::MAX {
                    tables.select(a, b, self.variant)?.sky
                } else {
                    Some(c as usize)
                };
                self.select(tables, index)?;
                self.motion = Motion::default();
                self.task = Some(tasks.schedule(
                    ram,
                    pool,
                    Spec {
                        callback: crate::tasks::callback(op::UpdateSky),
                        alternate: 0,
                        priority: 50,
                        label: *b"SkyD",
                        size: 48,
                        group: 17,
                    },
                )?);
            }
            op::SelectSky if self.task.is_some() => {
                let selection = tables.select(a, b, c)?;
                self.variant = c;
                self.landscape = selection.landscape;
                self.select(tables, selection.sky)?;
            }
            op::UpdateSky => {
                if let Some(i) = self.preset {
                    self.motion.advance(tables.presets[i].scroll);
                    self.offsets = self.motion.offset;
                }
            }
            op::StopSky => {
                if let Some(task) = self.task.take() {
                    tasks.request(ram, pool, op::DestroyTask, [task, 0, 0, 0])?;
                    self.variant = 0;
                }
                self.vertices.clear();
                self.preset = None;
            }
            op::StartLandscape => {
                tasks.schedule(
                    ram,
                    pool,
                    Spec {
                        callback: crate::tasks::callback(op::StopLandscape),
                        alternate: crate::tasks::callback(op::StopLandscape),
                        priority: 51,
                        size: 32,
                        label: *b"land",
                        group: 17,
                    },
                )?;
                self.landscape = tables.select(a, b, 0)?.landscape;
                self.landscape_active = true;
            }
            op::StopLandscape => {
                tasks.request(ram, pool, op::DestroyTask, [a, 0, 0, 0])?;
                self.landscape_active = false;
            }
            op::Footprints if a != 0 => {
                // The offline executable resets the footprint count but never
                // adds a footprint. The manager still occupies a task slot.
                self.footprints = Some(tasks.schedule(
                    ram,
                    pool,
                    Spec {
                        label: *b"FotM",
                        callback: 0,
                        alternate: 0,
                        size: 32,
                        priority: 0,
                        group: 2,
                    },
                )?);
            }
            op::Footprints => {
                if let Some(id) = self.footprints.take() {
                    Tasks::destroy(ram, id)?;
                }
            }
            op::StartSky | op::SelectSky => {}
            _ => unreachable!(),
        }
        Ok(0)
    }

    fn visible(&self, tables: &Skies, view: &View) -> bool {
        if self.preset.is_some_and(|i| i >= 2) {
            return true;
        }
        if view.suspended != 0 {
            return false;
        }
        view.stage != 4
            || tables.regions.iter().any(|&[x, radius, z]| {
                let dx = x - view.primary[0];
                let dz = z - view.primary[2];
                dx * dx + dz * dz < radius
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires the user's Xbox disc"]
    fn dome_mapping_matches_the_recovered_grid_and_rings() -> Result<()> {
        use sha2::{Digest, Sha256};
        let files = crate::tests::files_from_disc()?;
        let mut digest = Sha256::new();
        for preset in &files.skies.presets {
            let vertices = mesh::build(preset);
            digest.update((vertices.len() as u32).to_le_bytes());
            for point in vertices {
                digest.update(point.color.to_le_bytes());
                for component in point.uv {
                    digest.update(component.to_le_bytes());
                }
            }
        }
        assert_eq!(
            format!("{:x}", digest.finalize()),
            "bf2f5574e96029e5a9b0b55f3a6c55ee96258782430bcee449037efee6d7acff"
        );
        Ok(())
    }

    #[test]
    fn sky_wraps_past_one_and_past_sixty_thousand() {
        let mut motion = Motion {
            degrees: 359,
            ticks: 59999,
            offset: [0.75, 0.875],
        };
        motion.advance([0.25, 0.25]);
        assert_eq!(motion.offset, [1., 0.125]);
        assert_eq!((motion.degrees, motion.ticks), (0, 60000));
        motion.advance([0.25, 0.25]);
        assert_eq!((motion.offset, motion.ticks), ([0.25, 0.375], 0));
    }
}
