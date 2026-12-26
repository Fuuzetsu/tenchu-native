//! The original event director observes RFD combat; it never runs T1 gameplay.
use super::{Prepared, source::gaisen_cast};
use serde::{Deserialize, Serialize};
use tenchu_assets::{Result, checkpoint::Capture};
use tenchu_core::{
    actor::State,
    game::{Game, cinematic::Observation, events::Outcome},
    ids::{ATTR_SUSPEND, ATTR_WEAPON_DRAWN},
};

#[derive(Clone, Copy, Serialize, Deserialize)]
pub(crate) struct Binding {
    pub source: usize,
    /// None is the native leader; Some indexes the prepared actor table.
    pub native: Option<usize>,
    pub observation: Option<NativeActor>,
    pub hidden: bool,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub(crate) struct NativeActor {
    pub position: [f32; 3],
    pub yaw: f32,
    pub health: f32,
    pub maximum: f32,
    pub busy: bool,
    pub dead: bool,
    pub death_frame: i16,
    pub death_finished: bool,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Director {
    pub source: Game,
    pub bindings: Vec<Binding>,
    pub presenting: bool,
    pub affected: Vec<usize>,
    last_frame: Option<u32>,
    half_tick: bool,
    gameplay_ticks: u32,
}

impl Director {
    pub fn new(source: Game, map: &mut Prepared) -> Result<Self> {
        if source.tick != 0 || source.trial.is_some() || source.coop.is_some() {
            return Err("Extra T1 mission requires a fresh original campaign director".into());
        }
        let cast = gaisen_cast(&source)?;
        map.actors = cast.actors;
        map.animals = cast.animals;
        let player = source.player();
        let [x, y, z] = player.position.to_array().map(|v| v as f32 / 10.);
        map.start = [x, y, z, radians(player.rotation[1])];
        let mut bindings = vec![Binding {
            source: source.player_id,
            native: None,
            observation: None,
            hidden: false,
        }];
        bindings.extend(map.actors.iter().enumerate().map(|(i, a)| Binding {
            source: a.source_slot,
            native: Some(i),
            observation: None,
            hidden: false,
        }));
        Ok(Self {
            source,
            bindings,
            presenting: false,
            affected: Vec::new(),
            last_frame: None,
            half_tick: false,
            gameplay_ticks: 0,
        })
    }

    pub fn capture<C: Capture>(&self, out: &mut C) -> std::result::Result<(), C::Error> {
        self.source.capture(out)?;
        out.value(&self.bindings)?;
        out.value(&self.presenting)?;
        out.value(&self.affected)?;
        out.value(&self.last_frame)?;
        out.value(&self.half_tick)?;
        out.value(&self.gameplay_ticks)
    }

    pub fn hidden(&self, source: usize) -> bool {
        let actor = self.source.roster.get(source);
        actor.health < 0 && actor.attribute & ATTR_SUSPEND != 0
    }

    /// True when the source advanced. A stopped native mission clock cannot
    /// advance a scene, even if a second viewport draws its actors again.
    pub fn update(&mut self, frame: u32, actors: &[NativeActor], sightings: u16) -> Result<bool> {
        if self.last_frame == Some(frame) || self.source.events.outcome != Outcome::Running {
            return Ok(false);
        }
        if actors.len() != self.bindings.len() {
            return Err("Incomplete native T1 observations".into());
        }
        self.last_frame = Some(frame);
        self.half_tick = !self.half_tick;
        if self.half_tick {
            return Ok(false);
        }
        let entering = !self.source.cinematic.active;
        if entering {
            self.source.clock = self.gameplay_ticks as i32;
            self.source.intelligence.found = sightings as i16;
            self.source.scene.finish_tick();
            for (binding, native) in self.bindings.iter().zip(actors) {
                let original = self.source.roster.get(binding.source);
                if self.hidden(binding.source) {
                    continue;
                }
                let health = if original.max_health <= 0 {
                    original.health
                } else {
                    source_health(native.health, native.maximum, original.max_health)?
                };
                let observation = Observation {
                    position: native.position.map(|v| (v * 10.) as i32).into(),
                    rotation: [0, (native.yaw * (4096. / std::f32::consts::TAU)) as i16, 0],
                    health,
                    status: if native.dead {
                        State::Dead
                    } else if native.busy {
                        State::Attack
                    } else {
                        State::Normal
                    },
                    suspended: original.attribute & ATTR_SUSPEND != 0,
                    armed: original.attribute & ATTR_WEAPON_DRAWN != 0,
                    death_frame: native.death_frame,
                    death_finished: native.death_finished,
                };
                self.source
                    .observe_cinematic_actor(binding.source, observation)?;
            }
        }
        self.presenting = self.source.step_cinematic(0)?;
        if entering {
            self.affected.clear();
        }
        for &id in &self.source.cinematic.changed_actors {
            if !self.affected.contains(&id) {
                self.affected.push(id);
            }
        }
        if !self.presenting {
            self.gameplay_ticks = self.gameplay_ticks.wrapping_add(1);
        }
        Ok(true)
    }
}

pub(crate) fn radians(yaw: i16) -> f32 {
    f32::from(yaw) * (std::f32::consts::TAU / 4096.)
}

fn source_health(health: f32, maximum: f32, source_maximum: i16) -> Result<i16> {
    if !health.is_finite() || !maximum.is_finite() || maximum <= 0. {
        return Err("Invalid native T1 actor health observation".into());
    }
    // Ceil preserves the authored <= threshold: a fractional amount above the
    // corresponding native fraction must not trigger a scene prematurely.
    Ok((health.max(0.) * f32::from(source_maximum) / maximum).ceil() as i16)
}

#[cfg(test)]
mod tests;
