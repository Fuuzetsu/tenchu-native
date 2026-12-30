//! Object and position requests are allocated when requested, then run as
//! ProLogic tasks after the ambient channels at the end of the game tick.
use super::effects::Effects;
use crate::{
    math::{sin_cos, wrap},
    motion::transform,
    random::Random,
};
use glam::{Mat4, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

pub(super) const ITEM_SOUNDS: [u16; 5] = [0x3a, 0x42, 0x44, 0x45, 0x37];

/// A looping item group's live source. The channel selects the shared
/// sample and the voice identifies its current ProLogic task.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ItemEmitter {
    pub channel: usize,
    pub voice: u8,
    pub sound: u16,
    pub position: Vec3,
}

impl super::Audio {
    pub fn item_loops(&self) -> impl Iterator<Item = ItemEmitter> {
        self.spatial
            .items
            .iter()
            .enumerate()
            .filter_map(|(channel, entry)| {
                let item = entry.as_ref().filter(|item| item.voice != 0)?;
                Some(ItemEmitter {
                    channel,
                    voice: item.voice,
                    sound: ITEM_SOUNDS[channel],
                    position: item.point,
                })
            })
    }
}

// Both screens share the same EE voice pool and task list. A stage
// source uses one listener for distance and the corresponding camera
// for pan, including when the screens face opposite directions.
pub(super) struct Listeners {
    pub lead: Listener,
    pub partner: Option<Listener>,
}

impl Listeners {
    pub fn closest(&self, point: Vec3) -> (&Listener, f32) {
        let first = distance(self.lead.position, point);
        if let Some(other) = &self.partner {
            let second = distance(other.position, point);
            if second < first {
                return (other, second);
            }
        }
        (&self.lead, first)
    }
}

pub(super) struct Listener {
    pub position: Vec3,
    pub view: Mat4,
    pub surround: bool,
}

pub(super) fn distance(origin: Vec3, position: Vec3) -> f32 {
    let delta = origin - position;
    (delta.x * delta.x + delta.y * delta.y + delta.z * delta.z).sqrt()
}

impl Listener {
    pub fn origin(actor: &crate::character::Character) -> Vec3 {
        actor.position + Vec3::Y * actor.height
    }

    pub fn angle(&self, point: Vec3, previous: Option<f32>) -> f32 {
        let p = transform(self.view, point.extend(1.));
        let mut angle = FRAC_PI_2 + crate::math::atan2(p.x, p.z);
        if let Some(last) = previous {
            let step = 5_f32.to_radians();
            angle = last + wrap(angle - last).clamp(-step, step);
        }
        // Rad_inRange2 retains two turns including both endpoints.
        if angle > TAU {
            angle -= 2. * TAU;
        } else if angle < -TAU {
            angle += 2. * TAU;
        }
        angle
    }

    pub fn gain(&self, angle: f32, volume: f32) -> [u16; 2] {
        let (s, c) = sin_cos(0.5 * angle);
        [c, s].map(|scale| {
            let v = volume * scale;
            if self.surround {
                ((v * 2.) as i32 as u16) >> 1
            } else {
                // Loop attenuation continues below zero. The EE masks
                // the absolute value to 16 bits after integer conversion.
                v.abs() as u32 as u16
            }
        })
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Spatial {
    tasks: Vec<Task>,
    items: [Option<ItemLoop>; ITEM_SOUNDS.len()],
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
enum Loop {
    Item(usize),
    Object(usize),
    Stopping,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Task {
    sound: u16,
    voice: u8,
    point: Vec3,
    object: Option<usize>,
    looping: Option<Loop>,
    angle: Option<f32>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct ItemLoop {
    voice: u8,
    nearest: usize,
    point: Vec3,
    idle_frames: u8,
}

impl Spatial {
    pub(super) fn validate(&self) -> super::Result<()> {
        if self.tasks.iter().any(|t| {
            t.voice >= 24 || matches!(t.looping,Some(Loop::Item(i)) if i >= self.items.len())
        }) || self.items.iter().flatten().any(|item| item.voice >= 24)
        {
            return Err("Invalid Kurenai spatial channel".into());
        }
        Ok(())
    }

    pub fn request(
        &mut self,
        effects: &mut Effects,
        sound: u16,
        point: Vec3,
        object: Option<usize>,
        looping: bool,
    ) {
        if let Some(voice) = effects.allocate() {
            // _TaskMake inserts before every equal-priority task.
            self.tasks.insert(
                0,
                Task {
                    voice,
                    sound,
                    point,
                    object,
                    looping: object.filter(|_| looping).map(Loop::Object),
                    angle: None,
                },
            );
        }
    }

    // The winning strike in action 0x4a shares sound 38 with guard
    // contacts. Mark the original spatial channel until it is reallocated.
    pub(super) fn mark_clash(&self, effects: &mut Effects, actor: usize) {
        for task in &self.tasks {
            if task.sound == 38 && task.object == Some(actor) {
                effects.mark_clash(task.voice);
            }
        }
    }

    pub fn stop_loop(&mut self, actor: usize, sound: u16) {
        if let Some(task) = self
            .tasks
            .iter_mut()
            .find(|t| t.sound == sound && matches!(t.looping,Some(Loop::Object(id)) if id == actor))
        {
            // The stop flag is consumed by ProLogicLoopMain, never by Init.
            task.looping = Some(Loop::Stopping);
        }
    }

    pub fn item(
        &mut self,
        effects: &mut Effects,
        group: usize,
        (id, point): (usize, Vec3),
        closer: impl FnOnce(usize) -> bool,
    ) {
        let Some(looping) = self.items.get_mut(group) else {
            return;
        };
        if let Some(current) = looping {
            if id != current.nearest && closer(current.nearest) {
                current.nearest = id;
            }
            current.idle_frames = 1;
        } else {
            let voice = effects.allocate().unwrap_or(0);
            if voice != 0 {
                self.tasks.insert(
                    0,
                    Task {
                        sound: ITEM_SOUNDS[group],
                        point,
                        voice,
                        looping: Some(Loop::Item(group)),
                        object: None,
                        angle: None,
                    },
                );
            }
            *looping = Some(ItemLoop {
                voice,
                point,
                nearest: id,
                idle_frames: 1,
            });
        }
    }

    pub fn items(&mut self, positions: &impl Fn(usize) -> Option<Vec3>) {
        for group in &mut self.items {
            let Some(current) = group else { continue };
            if current.idle_frames == 3 {
                // K2SE_LoopSeOff sets the stop byte on the current task.
                // The item manager can request this channel again later
                // on the same field, before ProLogicLoopMain runs.
                if let Some(task) = self
                    .tasks
                    .iter_mut()
                    .find(|t| t.voice == current.voice && t.looping.is_some())
                {
                    task.looping = Some(Loop::Stopping);
                }
                *group = None;
            } else {
                current.point = positions(current.nearest).unwrap_or(current.point);
                current.idle_frames += 1;
            }
        }
    }

    pub fn tick(
        &mut self,
        listeners: &Listeners,
        positions: &impl Fn(usize) -> Option<Vec3>,
        effects: &mut Effects,
        random: &mut Random,
        timer: &mut dyn FnMut() -> u16,
    ) {
        self.tasks.retain_mut(|task| {
            let voice = task.voice;
            let initial = task.angle.is_none();
            if !initial {
                if matches!(task.looping, Some(Loop::Stopping)) {
                    effects.stop(voice);
                    return false;
                }
                if let Some(Loop::Item(group)) = task.looping {
                    let current = self.items[group]
                        .as_ref()
                        .filter(|item| item.voice == voice);
                    let Some(item) = current else {
                        effects.stop(voice);
                        return false;
                    };
                    task.point = item.point;
                } else if task.looping.is_none() && !effects.in_use(voice) {
                    return false;
                } else if let Some(id) = task.object {
                    if let Some(position) = positions(id) {
                        task.point = position;
                    } else {
                        task.object = None;
                    }
                }
            }
            // JP breakables, sliding doors, pitfalls and rotating walls.
            // Detached actors and lesson or survival cues can also have
            // no object, so restrict the second camera to stage effects.
            let (listener, range) = if task.object.is_none()
                && task.looping.is_none()
                && matches!(task.sound, 47 | 48 | 3153 | 3154 | 3156 | 3159 | 3160)
            {
                listeners.closest(task.point)
            } else {
                (
                    &listeners.lead,
                    distance(listeners.lead.position, task.point),
                )
            };
            let angle = listener.angle(task.point, task.angle);
            task.angle = Some(angle);
            let distance = (range - 150.).max(0.);
            let volume = 16383. - 8. * distance;
            // ProLogicLoopInit/Main retain the original signed falloff even
            // when a non-looping object would have gone out of range.
            if task.looping.is_none() && volume < 1. {
                if initial {
                    effects.release_temporary(voice);
                } else {
                    effects.stop_reserved(voice);
                }
                return false;
            }
            let gain = listener.gain(angle, volume);
            if initial {
                if task.looping.is_some() {
                    effects.reserve(voice, true);
                }
                effects.play(task.sound, voice, gain, random, timer);
            } else {
                effects.gain(voice, gain);
            }
            true
        });
    }

    pub fn kill(&mut self, effects: &mut Effects) {
        for task in self.tasks.drain(..) {
            if task.looping.is_some() {
                effects.stop(task.voice);
            }
        }
        self.items = Default::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracking_limits_pan_and_keeps_inverted_rear_surround_phase() {
        let mut listener = Listener {
            position: Vec3::ZERO,
            view: Mat4::IDENTITY,
            surround: true,
        };
        let initial = listener.angle(Vec3::NEG_X, None);
        assert_eq!(initial, f32::EPSILON);
        let angle = listener.angle(Vec3::X, Some(initial));
        assert_eq!(angle - initial, 5_f32.to_radians());
        let rear = listener.angle(Vec3::NEG_Z, None);
        let [left, right] = listener.gain(rear, 16383.);
        assert!(left > 16383 && right < 16383);
        listener.surround = false;
        assert!(listener.gain(rear, 16383.).iter().all(|&gain| gain < 16383));
    }
}
