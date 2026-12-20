//! The running task can create and retire other tasks during its callback.
//! Traversal follows the live order, including new work to the right.
mod bridge;

// A set high bit identifies a task dispatched directly in Rust. The
// remaining callbacks are indices in the temporary runtime's table.
pub(crate) const fn callback(service: u32) -> u32 {
    0x8000_0000 | service
}

pub(crate) const fn pair(step: u32, draw: u32) -> [u32; 2] {
    [callback(step), callback(draw)]
}

impl<S: tenchu_assets::ReadAt> crate::Game<S> {
    pub(crate) fn dispatch(&mut self, callback: u32, id: u32) -> tenchu_assets::Result<()> {
        use crate::host::op;
        // Adjacent character emitters reuse the same water height scratch
        // word, including when a rain task runs between them.
        if callback != self::callback(op::StepBubbles) && callback != self::callback(op::StepRain) {
            self.host.weather.bubble_height = 0.;
        }
        if callback != self::callback(op::StepTrailPuffs)
            && callback != self::callback(op::DrawTrailPuffs)
        {
            self.host.spark_tail = [0.; 4];
        }
        if callback & 0x8000_0000 == 0 {
            self.runtime
                .invoke(&mut self.host, crate::Operation::Task, callback, id)?;
            return Ok(());
        }
        match callback & 0x7fff_ffff {
            service @ op::StepBlast..=op::DrawRubble => {
                crate::effects::blast::step(&mut self.host, &mut self.runtime.memory(), id, service)
            }
            service @ op::StepStoryWind..=op::StepShockOwner => {
                crate::effects::story::step(&mut self.host, &mut self.runtime.memory(), id, service)
            }
            service @ op::StepWindow..=op::DrawSpot => crate::effects::windows::step(
                &mut self.host,
                &mut self.runtime.memory(),
                id,
                service,
            ),
            service @ op::StepMovingSphere..=op::DrawFixedSphere => crate::effects::sphere::step(
                &mut self.host,
                &mut self.runtime.memory(),
                id,
                service,
            ),
            service @ op::StepFlames..=op::DrawFlameContact => {
                crate::flames::step(&mut self.host, &mut self.runtime.memory(), id, service)
            }
            service @ (op::StepBloodPulse
            | op::StepWeaponWave
            | op::StepEm08Shot..=op::StepGuardBlast
            | op::ReleaseShot) => {
                crate::bodies::shot::step(&mut self.host, &mut self.runtime.memory(), id, service)
            }
            op::TimedCue => self.run_cues(id),
            op::StepLife | op::DrawLife => crate::effects::life::step(
                &mut self.host,
                &mut self.runtime.memory(),
                id,
                callback == self::callback(op::StepLife),
            ),
            service @ op::BeginStartup..=op::TitleRoute => self.run_campaign(service, id),
            service @ (op::UpdateSky | op::StopLandscape | op::UpdateMoon..=op::DropBackground) => {
                self.host.sky_task(&mut self.runtime.memory(), service, id)
            }
            _ => Err(format!("Unknown RFD task {callback:#x}")),
        }
    }
}

pub(crate) struct Spec {
    pub callback: u32,
    pub priority: i16,
    pub size: u32,
    pub label: [u8; 4],
    pub alternate: u32,
    pub group: u8,
}

#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Entry {
    id: u32,
    priority: i16,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Tasks {
    order: Vec<Entry>,
    cursor: usize,
    paused: bool,
    frozen: bool,
    actors: i16,
    gameplay: i16,
}

impl Tasks {
    pub(crate) fn ids(&self) -> impl ExactSizeIterator<Item = u32> + '_ {
        self.order.iter().map(|task| task.id)
    }

    fn start(&mut self, head: u32, tail: u32) {
        *self = Self {
            order: vec![
                Entry {
                    id: head,
                    priority: i16::MIN,
                },
                Entry {
                    id: tail,
                    priority: i16::MAX,
                },
            ],
            ..Self::default()
        };
    }

    fn insert(&mut self, task: Entry) -> usize {
        let at = 1 + self.order[1..].partition_point(|entry| entry.priority < task.priority);
        self.order.insert(at, task);
        if at < self.cursor {
            self.cursor += 1;
        }
        at
    }

    fn change_priority(&mut self, index: usize, priority: i16) -> usize {
        let task = self.order[index];
        if task.priority == priority {
            return index;
        }
        // Moving towards the head stops after an equal priority. Moving
        // towards the tail stops before it.
        let at = if priority < task.priority {
            self.order[..index].partition_point(|entry| entry.priority <= priority)
        } else {
            index + self.order[index + 1..].partition_point(|entry| entry.priority < priority)
        };
        if at != index {
            self.order.remove(index);
            self.order.insert(at, task);
        }
        self.order[at].priority = priority;
        at
    }

    fn begin(&mut self, paused: bool, frozen: bool, repeat: u32) {
        self.paused = paused;
        self.frozen = frozen && repeat & 0x20 == 0;
        self.cursor = 0;
    }

    fn alternate(&self, group: u8) -> bool {
        if self.paused {
            return true;
        }
        if self.actors != 0 {
            return group >= 16;
        }
        if self.frozen {
            return group >= 2;
        }
        self.gameplay != 0 && group >= 16 && group != 128
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insertion_during_a_callback_runs_later_priorities_on_the_same_tick() {
        let mut tasks = Tasks::default();
        tasks.start(1, 2);
        tasks.insert(Entry {
            id: 3,
            priority: 20,
        });
        tasks.insert(Entry {
            id: 4,
            priority: 30,
        });
        tasks.begin(false, false, 0);
        tasks.cursor = 2;
        tasks.insert(Entry {
            id: 5,
            priority: 20,
        });
        tasks.insert(Entry {
            id: 6,
            priority: 25,
        });
        tasks.insert(Entry {
            id: 7,
            priority: 10,
        });
        let ids = tasks.order.iter().map(|t| t.id).collect::<Vec<_>>();
        assert_eq!(ids, [1, 7, 5, 3, 6, 4, 2]);
        assert_eq!(&ids[tasks.cursor..], [6, 4, 2]);
    }

    #[test]
    fn crossing_equal_priorities_retains_the_approach_order() {
        let mut tasks = Tasks::default();
        tasks.start(1, 2);
        for id in 3..=7 {
            tasks.insert(Entry {
                id,
                priority: id as i16,
            });
        }
        let at = tasks.change_priority(1, 5);
        assert_eq!(tasks.order[at + 1].id, 5);
        let at = tasks.change_priority(5, 5);
        assert_eq!(tasks.order[at - 1].id, 5);
    }

    #[test]
    fn actor_suspension_overrides_freeze_and_the_group_128_exception() {
        let mut tasks = Tasks {
            gameplay: 1,
            ..Default::default()
        };
        tasks.begin(false, false, 0);
        assert!(!tasks.alternate(128));
        assert!(tasks.alternate(17));
        tasks.actors = 1;
        tasks.begin(false, true, 0);
        assert!(tasks.alternate(128));
        assert!(!tasks.alternate(2));
        tasks.actors = 0;
        assert!(tasks.alternate(2));
        tasks.begin(false, true, 0x20);
        assert!(!tasks.alternate(2));
        tasks.begin(true, false, 0);
        assert!(tasks.alternate(0));
    }
}
