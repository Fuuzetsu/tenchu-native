use super::*;
use crate::extra::gaisen::{Binding, Director, NativeActor, radians};
use tenchu_core::game::events::Outcome;

impl<S: ReadAt> Session<'_, S> {
    fn extra_binding(&self, binding: Binding) -> Result<u32> {
        self.ram.read(match binding.native {
            None => data::PLAYER_ACTORS,
            Some(index) => data::STAGE_ACTORS + index as u32 * 4,
        })
    }

    pub(super) fn update_extra_gaisen(&mut self) -> Result<()> {
        if self.host.extra.as_ref().is_none_or(|a| a.gaisen.is_none()) {
            return Ok(());
        }
        let task = self.ram.read::<u32>(data::MISSION)?;
        if self.ram.read::<u16>(data::GAME_MODE)? != 3
            || task == 0
            || self.ram.read::<u32>(task + 40)? != 5
        {
            return Ok(());
        }
        let mut director = self.host.extra.as_mut().unwrap().gaisen.take().unwrap();
        let result = self.advance_extra_gaisen(&mut director);
        self.host.extra.as_mut().unwrap().gaisen = Some(director);
        result?;
        self.sync_extra_views()
    }

    fn advance_extra_gaisen(&mut self, director: &mut Director) -> Result<()> {
        for binding in &mut director.bindings {
            let actor = self.extra_binding(*binding)?;
            if actor == 0 || self.ram.read::<u32>(actor + 816)? == 0 {
                continue;
            }
            let maximum = self.ram.read::<f32>(actor + 80)?;
            if maximum <= 0. {
                continue;
            }
            let state = self.ram.read::<u32>(actor + 800)?;
            let health = self.ram.read::<f32>(actor + 72)?;
            let requests = self.ram.read::<u16>(actor + 760)?;
            let animation = crate::model::motion::AnimationClock::read(&self.ram, actor)?;
            let mut position = self.ram.read::<[f32; 3]>(actor + 600)?;
            // T1's grounded event coordinate is the floor. RFD's animation
            // anchor can bob above it, including across an exact cell boundary.
            if state & 0x200 == 0 {
                let support = glam::Vec3::from_array(position);
                if let Some(hit) = self.host.collision.surface_line(
                    support - glam::Vec3::Y * 10.,
                    glam::Vec3::Y * 20.,
                    0x20000,
                    true,
                ) {
                    position[1] = hit.point.y;
                }
            }
            binding.observation = Some(NativeActor {
                position,
                yaw: self.ram.read(actor + 292)?,
                health,
                maximum,
                busy: state & 0x8c4896d4 != 0 && requests & 1 == 0,
                dead: health <= 0.,
                death_frame: if state & 0x80 != 0 {
                    (animation.frame / 2).clamp(0, i32::from(i16::MAX)) as i16
                } else {
                    0
                },
                death_finished: requests & 1 != 0 || (state & 0x80 != 0 && animation.ended),
            });
        }
        let Some(observations) = director
            .bindings
            .iter()
            .map(|b| b.observation)
            .collect::<Option<Vec<_>>>()
        else {
            return Ok(());
        };
        let frame = self.ram.read(data::FRAME_TIMERS + 8)?;
        let sightings = self.ram.read(data::MISSION_STATS + 14)?;
        let active = director.source.cinematic.active;
        if !active {
            let stats: crate::results::Stats = self.ram.read(data::MISSION_STATS)?;
            director.source.statistics.criticals = stats.stealth_kills as i16;
            director.source.statistics.murders = stats.kills as i16;
            director.source.statistics.friend_hits = stats.innocents as i16;
        }
        if !director.update(frame, &observations, sightings)? {
            return Ok(());
        }
        for binding in &director.bindings {
            if !director.affected.contains(&binding.source) {
                continue;
            }
            let actor = self.extra_binding(*binding)?;
            if actor == 0 || self.ram.read::<u32>(actor + 816)? == 0 {
                continue;
            }
            let original = director.source.roster.get(binding.source);
            let changed = !director.source.cinematic.changed_actors.is_empty();
            if director.presenting || changed {
                if original.position.y == tenchu_core::terrain::NONE {
                    continue;
                }
                crate::actors::position::place(
                    &mut self.ram,
                    actor,
                    original.position.to_array().map(|v| v as f32 / 10.),
                )?;
                self.put(actor + 292, radians(original.rotation[1]))?;
            }
            if (active || changed) && !director.source.cinematic.active {
                if original.max_health > 0 && original.health >= 0 {
                    let maximum = self.ram.read::<f32>(actor + 80)?;
                    self.put(
                        actor + 72,
                        maximum * f32::from(original.health) / f32::from(original.max_health),
                    )?;
                }
                // The scene leaves its own root pose. Native action handlers
                // resume from that anchor rather than the pre-scene attack.
                self.put(actor + 800, 0u32)?;
                self.put(actor + 792, 10000u32)?;
                self.put(actor + 780, 10000u32)?;
                crate::actors::set_action(&mut self.ram, actor, 0)?;
                self.play_actor_animation(actor, 0, 0)?;
                self.put(actor + 1188, radians(original.rotation[1]))?;
            }
        }
        let result = director.source.events.outcome;
        if result != Outcome::Running {
            let actor = self.ram.read::<u32>(data::PLAYER_ACTORS)?;
            let requests = self.ram.read::<u16>(actor + 760)?;
            self.put(
                actor + 760,
                requests | if result == Outcome::Complete { 2u16 } else { 1 },
            )?;
        }
        Ok(())
    }

    pub(super) fn extra_gaisen_actor(&mut self, actor: u32) -> Result<bool> {
        let Some(director) = self.host.extra.as_ref().and_then(|a| a.gaisen.as_ref()) else {
            return Ok(false);
        };
        if self.ram.read::<u32>(data::ENEMY_SHUTDOWN)? != 0 {
            return Ok(false);
        }
        let mut index = None;
        for (i, &binding) in director.bindings.iter().enumerate() {
            if self.extra_binding(binding)? == actor {
                index = Some(i);
                break;
            }
        }
        let presenting = director.presenting || director.source.tick == 0;
        if let Some(index) = index {
            let binding = director.bindings[index];
            let hidden = director.hidden(binding.source);
            if hidden != binding.hidden {
                if hidden {
                    self.unregister_actor(actor)?;
                } else {
                    self.register_actor(actor)?;
                }
                self.host
                    .extra
                    .as_mut()
                    .unwrap()
                    .gaisen
                    .as_mut()
                    .unwrap()
                    .bindings[index]
                    .hidden = hidden;
            }
            if hidden {
                return Ok(true);
            }
        }
        if presenting {
            if let Some(index) = index {
                let director = self.host.extra.as_ref().unwrap().gaisen.as_ref().unwrap();
                let original = director.source.roster.get(director.bindings[index].source);
                crate::actors::visibility(
                    &mut self.ram,
                    actor + 160,
                    original.attribute & tenchu_core::ids::ATTR_WEAPON_DRAWN != 0,
                    false,
                )?;
                crate::model::motion::cinematic::apply(
                    &mut self.ram,
                    &self.host.files.rig,
                    data::MODEL_RESOURCES,
                    actor,
                    &director.source,
                    director.bindings[index].source,
                )?;
            }
            self.draw_actor_model(actor + 160, 3)?;
            return Ok(true);
        }
        Ok(false)
    }

    pub(super) fn extra_gaisen_camera(&mut self, camera: u32) -> Result<()> {
        let Some(director) = self
            .host
            .extra
            .as_ref()
            .and_then(|a| a.gaisen.as_ref())
            .filter(|d| d.presenting)
        else {
            return Ok(());
        };
        let source = &director.source.camera;
        let eye = source.position.to_array().map(|v| v as f32 / 10.);
        let target = source.reference.to_array().map(|v| v as f32 / 10.);
        self.put(camera, [eye[0], eye[1], eye[2], 1.])?;
        self.put(camera + 64, [target[0], target[1], target[2], 1.])?;
        // Preserve vertical field of view: 240 source lines become 480 here.
        self.put(
            camera + 80,
            f32::from(tenchu_core::projection::DISTANCE) * 2.,
        )?;
        Ok(())
    }
}
