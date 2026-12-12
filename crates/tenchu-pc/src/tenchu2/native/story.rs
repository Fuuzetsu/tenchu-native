use tenchu_assets::{
    ReadAt, Result,
    disc::Disc,
    tenchu2::{
        effects::{Rules, Sprites},
        level::Level,
        math_tables, motions,
        story::Resources,
    },
};
use tenchu_core::{
    math::{Math, Matrix},
    tenchu2::story::{Playback, TextureChange},
};

#[cfg(not(target_arch = "wasm32"))]
pub(super) mod execution;
#[cfg(not(target_arch = "wasm32"))]
pub(super) mod state;

pub(super) mod injuries;

pub struct Story {
    pub sequence: usize,
    pub event: u16,
    pub resources: Resources,
    pub level: Level,
    pub math: Math,
    pub state: Playback,
    pub interpolation: Option<crate::visuals::interpolation::History>,
    pub models: super::models::story::Override,
    pub sprites: Sprites,
    pub contact: super::contact::History,
    pub(super) injuries: std::collections::BTreeMap<usize, injuries::Injury>,
    rules: Rules,
    basis: [[i16; 4]; 33],
    phase: u8,
}

impl Story {
    pub fn load(disc: &Disc<impl ReadAt>, sequence: usize, event: u16, seed: u32) -> Result<Self> {
        let resources = Resources::load(disc, event)?;
        let level = Level::japanese_scene(disc, resources.area, sequence, true)?;
        Self::new(
            disc,
            sequence,
            event,
            seed,
            resources,
            level,
            Rules::load(disc)?,
        )
    }

    fn new(
        disc: &Disc<impl ReadAt>,
        sequence: usize,
        event: u16,
        seed: u32,
        resources: Resources,
        level: Level,
        rules: Rules,
    ) -> Result<Self> {
        let mut state = Playback::new(&resources, seed);
        state.effects.particles.weather =
            tenchu_core::tenchu2::effects::weather::Weather::for_map(level.id, event, true);
        Ok(Self {
            sequence,
            event,
            resources,
            level,
            state,
            interpolation: None,
            models: Default::default(),
            sprites: Sprites::load(disc)?,
            rules,
            contact: Default::default(),
            injuries: Default::default(),
            math: Math {
                tables: math_tables(disc)?,
            },
            basis: motions::spline_basis(disc)?,
            phase: 0,
        })
    }

    pub fn step(&mut self, draw: bool) -> Result<()> {
        if self.state.frame >= 0 {
            self.phase += self.frames_per_second();
            if self.phase < 30 {
                return Ok(());
            }
            self.phase -= 30;
        }
        let changes = self.state.step(
            &self.resources,
            &self.basis,
            &self.math,
            &self.rules,
            &self.level,
            draw,
        )?;
        if draw {
            self.contact
                .record(self.state.effects.tick, &self.state.effects.frame);
        } else {
            self.contact.record(
                self.state.effects.tick,
                &tenchu_core::tenchu2::effects::Frame {
                    quads: self.state.effects.frame.quads.clone(),
                    ..Default::default()
                },
            );
        }
        for change in changes {
            if let TextureChange::Patch { model, index } = change {
                self.resources.faces[&model][usize::from(index)]
                    .apply(&mut self.resources.models.get_mut(&model).unwrap().vram);
            }
        }
        if let Some(mut history) = self.interpolation.take() {
            let snapshot = super::interpolation::story(self)?;
            history.record(snapshot);
            self.interpolation = Some(history);
        }
        Ok(())
    }

    pub fn frames_per_second(&self) -> u8 {
        match self.resources.edition {
            tenchu_assets::tenchu2::Edition::Japan => 30,
            tenchu_assets::tenchu2::Edition::Europe => 25,
        }
    }

    pub fn seconds(&self) -> f64 {
        f64::from(self.state.frame.max(0)) / f64::from(self.frames_per_second())
            + if self.phase == 25 { 1.0 / 30.0 } else { 0.0 }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn next_tick_rate(&self) -> u32 {
        // Six recorded ticks cover five PAL frames. Keep the extra input/rewind
        // tick at 1/30 s, then spend just 1/25 - 1/30 s finishing that frame.
        match self.phase {
            0 => 30,
            25 => 150,
            _ => 25,
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn interpolation_alpha(&self, alpha: f32) -> f32 {
        match self.phase {
            0 if self.frames_per_second() == 25 => alpha * 5.0 / 6.0,
            25 => (5.0 + alpha) / 6.0,
            _ => alpha,
        }
    }

    pub fn interpolate(&mut self, enabled: bool) -> Result<()> {
        if enabled && self.interpolation.is_none() {
            let mut history = crate::visuals::interpolation::History::default();
            history.reset_to(super::interpolation::story(self)?);
            self.interpolation = Some(history);
        } else if !enabled {
            self.interpolation = None;
        }
        Ok(())
    }

    pub(super) fn matrices(&self, slot: usize) -> Result<Option<Vec<Matrix>>> {
        let animation = &self.resources.script.actors[slot];
        let Some(model) = self.resources.models.get(&animation.model) else {
            return Ok(None);
        };
        let motion = &self.state.actors[slot];
        let pose = motion.pose(&model.parts)?;
        let mut matrices = pose.matrices(&self.math, Matrix::default());
        if let Some(injury) = self.injuries.get(&slot) {
            let parents = crate::visuals::appearance::parents(&model.parts);
            let mut detached = vec![false; matrices.len()];
            matrices[injury.index] = injury.matrix;
            detached[injury.index] = true;
            for _ in 0..matrices.len() {
                let mut changed = false;
                for index in 0..matrices.len() {
                    if !detached[index]
                        && let Some(parent) = parents[index].filter(|&p| detached[p])
                    {
                        matrices[index] = matrices[parent].compose(&Matrix {
                            rotation: self.math.rotate_yxz(pose.rotation[index]),
                            translation: pose.translation[index],
                        });
                        detached[index] = true;
                        changed = true;
                    }
                }
                if !changed {
                    break;
                }
            }
        }
        Ok(Some(matrices))
    }

    #[cfg(test)]
    pub fn restore(&mut self, state: Playback) {
        for (&model, indices) in &state.patches {
            for &index in indices.iter().flatten() {
                self.resources.faces[&model][usize::from(index)]
                    .apply(&mut self.resources.models.get_mut(&model).unwrap().vram);
            }
        }
        self.state = state;
        self.contact = Default::default();
        self.contact
            .record(self.state.effects.tick, &self.state.effects.frame);
        self.interpolation = None;
    }
}
