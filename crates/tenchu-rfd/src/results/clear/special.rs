//! Timed fights and Rikimaru's training course. The course waits for
//! both the lesson task and the screen fade between the three areas.
use super::*;
use crate::actors::player::view;
use tenchu_assets::ReadAt;

fn lesson_area(phase: i16, [x, _, z]: [f32; 3]) -> bool {
    let (left, right, near, far) = match phase {
        20 => (9870., 10840., -4790., -3180.),
        30 => (12900., 14000., -4130., -3180.),
        40 => (13175., 13640., -5000., -4675.),
        _ => return false,
    };
    x > left && x < right && z > near && z < far
}

fn down(ram: &Memory<'_>, stage: u32, n: u32) -> Result<bool> {
    for slot in 1..=n {
        if !defeated(ram, ram.read(stage + 4 * slot)?)? {
            return Ok(false);
        }
    }
    Ok(true)
}

impl Event {
    fn lesson(&mut self, ram: &mut Memory<'_>, scene: Mission, next: i16) -> Result<Cue> {
        flags(ram, scene.mission, 0, 0x101)?;
        self.status.done = 0;
        self.status.phase = next;
        Ok(Cue::Lesson)
    }

    pub(super) fn special<S: ReadAt>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        scene: Mission,
        stage: u32,
    ) -> Result<Cue> {
        let phase = self.status.phase;
        if phase == 100 || phase < 100 && scene.limit & 0x80 != 0 {
            self.status.phase = 101;
            return Ok(Cue::TimeUp);
        }
        if phase == 101 {
            if self.status.done != 0 {
                scene.action(ram, 0x82)?;
            }
            return Ok(Cue::None);
        }
        let actors = scene.actors;
        let boss = ram.read::<u32>(actors)?;
        let done = self.status.done != 0;
        let fade = &mut host.graphics.overlay.fade;
        match (stage, phase) {
            (16, 0) if scene.index >= 3 => {
                remove(ram, actors, 5..11)?;
                for slot in [1, 2] {
                    let actor = ram.read::<u32>(actors + 4 * slot)?;
                    ram.write(actor + 1224, bytes_of(&8u16))?;
                }
                self.status.phase = 1;
            }
            (16, 1) if down(ram, actors, 2)? => {
                scene.signal(ram, 1)?;
                self.status.phase = 2;
            }
            (16, 2) if scene.index != 3 => {
                remove(ram, actors, 1..4)?;
                ram.write(boss + 1224, bytes_of(&8u16))?;
                self.status.phase = 3;
            }
            (28, 0) => {
                ram.write(scene.event_index, &[0])?;
                flags(ram, scene.locks, 0, 9)?;
                self.status.phase = 1;
            }
            (28, 1) if scene.mode == 3 => return self.lesson(ram, scene, 10),
            (28, 10 | 21 | 31) if done && fade.complete() => {
                self.status.phase = match phase {
                    10 => 20,
                    21 => 30,
                    _ => 40,
                };
            }
            (28, 20 | 30 | 40)
                if ram.read::<u32>(scene.player + 800)? & 0x200 == 0
                    && lesson_area(phase, ram.read(scene.player + 32)?) =>
            {
                return self.lesson(ram, scene, phase + 1);
            }
            (28, 41 | 51) if done => self.status.phase += 1,
            (28, 42) if fade.complete() => self.status.phase = 50,
            (28, 50) if down(ram, actors, 4)? && !host.actors.events_blocked() => {
                return self.lesson(ram, scene, 51);
            }
            (28, 52) => self.status.phase = 53,
            (28, 53) => {
                remove(ram, actors, 1..5)?;
                ram.write(boss + 1224, bytes_of(&8u16))?;
                self.status.phase = 54;
            }
            (28, 54) => {
                if host.audio.request(
                    &mut host.files,
                    &mut host.pool,
                    ram,
                    op::LoadSong,
                    [63, 1, 0, 0],
                )? != 0
                {
                    host.audio.request(
                        &mut host.files,
                        &mut host.pool,
                        ram,
                        op::PlaySong,
                        [0; 4],
                    )?;
                    self.status.phase = 55;
                }
            }
            (28, 55) if fade.complete() => self.status.phase = 60,
            (16, 3) | (28, 60) => {
                if ram.read::<f32>(boss + 72)? >= 1.0 {
                    return Ok(Cue::None);
                }
                if stage == 28 && scene.difficulty <= 0 {
                    scene.action(ram, 0x400)?;
                }
                self.status.phase += 1;
            }
            (16, 4) | (28, 61) => {
                let mask = if stage == 16 { 0x80 } else { 0x8080 };
                if ram.read::<u32>(boss + 800)? & mask != 0 {
                    view::bind(ram, scene.camera, boss, 49, 24)?;
                    self.status.phase += 1;
                }
            }
            (16, 5) if defeated(ram, boss)? => {
                scene.action(ram, 2)?;
                self.status.phase = 6;
            }
            (28, 62) if defeated(ram, boss)? => {
                scene.record(ram)?;
                flags(ram, scene.mission, 2, 0)?;
                fade.start(if scene.pal() { 25 } else { 30 }, 0);
                self.status.phase = 63;
            }
            (28, 63) if fade.complete() => {
                scene.action(ram, 2)?;
                self.status.phase = 64;
            }
            _ => {}
        }
        Ok(Cue::None)
    }
}

#[cfg(test)]
mod tests {
    use super::lesson_area;
    #[test]
    fn training_areas_use_open_horizontal_bounds_at_any_height() {
        assert!(!lesson_area(20, [9870., 0., -3800.]));
        assert!(lesson_area(20, [9870f32.next_up(), 3000., -3800.]));
        assert!(!lesson_area(30, [13300., 0., -3180.]));
        assert!(lesson_area(40, [13300., -2000., -4900.]));
        assert!(!lesson_area(30, [13300., -2000., -4900.]));
    }
}
