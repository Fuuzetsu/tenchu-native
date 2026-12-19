//! Training page progression and placement between lessons. The page
//! remains visible during the closing fade. Control resumes on the first
//! frame of the fade back to the stage.
use crate::{
    Pad,
    actors::{flags, set_action},
    graphics::{packet::Sprite, queue::Blend},
    host::{Host, Memory, op},
    math::wrap,
    model::motion,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{Result, darkness::objectives::Training};

const PLAYER: [([f32; 3], f32); 4] = [
    ([10440., -695., -4110.], 1.557258),
    ([13392., -400., -3725.], 0.125968),
    ([13400., -1148.2, -4880.], 1.032156),
    ([11609., -100., -6069.], 0.080437),
];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Lesson {
    done: u32,
    reserved: [u8; 8],
    finished: i32,
    phase: i32,
    unused: [u8; 10],
    lesson: i16,
    page: i16,
    pages: i16,
    unknown: i16,
    visible: u8,
    padding: [u8; 17],
    image: Sprite,
    prompt: Sprite,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Scene {
    player: u32,
    actors: u32,
    mission: u32,
    timers: u32,
    locks: u32,
    index: u32,
    force: u32,
    buttons: u32,
    pal: u32,
    mode: u32,
    models: [u32; 2],
}

fn restore(ram: &mut Memory<'_>, actor: u32) -> Result<()> {
    let callbacks: [u32; 2] = ram.read(actor + 0x780)?;
    ram.write(actor, bytes_of(&callbacks))
}

fn sync(ram: &mut Memory<'_>, actor: u32) -> Result<()> {
    let position: [f32; 4] = ram.read(actor + 272)?;
    for offset in [304, 616, 600, 32] {
        ram.write(actor + offset, bytes_of(&position))?;
    }
    Ok(())
}

fn place_enemy(
    ram: &mut Memory<'_>,
    actors: u32,
    index: usize,
    training: &Training,
) -> Result<u32> {
    let actor = ram.read::<u32>(actors + 4 * index as u32)?;
    let (position, degrees) = training.opponents[index];
    ram.write(actor + 272, bytes_of(&position))?;
    ram.write(actor + 292, bytes_of(&wrap(degrees * 0.017453292)))?;
    Ok(actor)
}

impl Lesson {
    fn position<S>(&self, host: &Host<S>, ram: &mut Memory<'_>, scene: Scene) -> Result<()> {
        let player = scene.player;
        if self.lesson == 0 {
            restore(ram, player)?;
        } else {
            let (position, heading) = PLAYER[self.lesson as usize - 1];
            ram.write(player + 272, bytes_of(&position))?;
            ram.write(player + 292, bytes_of(&wrap(heading)))?;
            let mut opponents = [0; 4];
            let mut boss = 0;
            if self.lesson == 3 {
                for (i, enemy) in opponents.iter_mut().enumerate() {
                    *enemy =
                        place_enemy(ram, scene.actors, i + 1, &host.files.objectives.training)?;
                }
            } else if self.lesson == 4 {
                boss = place_enemy(ram, scene.actors, 0, &host.files.objectives.training)?;
            }
            sync(ram, player)?;
            restore(ram, player)?;
            if self.lesson == 3 {
                for enemy in opponents {
                    sync(ram, enemy)?;
                    restore(ram, enemy)?;
                }
            } else if self.lesson == 4 {
                restore(ram, boss)?;
                sync(ram, boss)?;
                flags(ram, scene.mission, 0, 2)?;
            }
        }
        set_action(ram, player, 0)?;
        motion::play_action(ram, &host.files.rig, scene.models, player, 0, 0)
    }

    fn input(&mut self, keys: u16) {
        if keys & Pad::START != 0 {
            self.finished = 1;
        }
        if keys & Pad::A != 0 {
            self.page += 1;
            if self.page < self.pages {
                self.image.texture += 1;
            } else {
                self.finished = 1;
            }
        } else if keys & Pad::B != 0 && self.page != 0 {
            self.page -= 1;
            self.image.texture -= 1;
        }
    }

    fn show<S>(&self, host: &mut Host<S>) -> Result<()> {
        let q = &mut host.graphics.queue;
        q.blend = Blend::Translucent;
        q.select(self.image.texture as u32)?;
        q.sprite(&self.image);
        for top in [0., 464.] {
            q.screen_rectangle([0., top, 640., top + 16.], 0.11111108, 0xff000000);
        }
        Ok(())
    }

    fn step<S>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        scene: Scene,
        task: u32,
        resume: bool,
    ) -> Result<u32> {
        if scene.mode == 12 {
            host.tasks.suspend_gameplay(0);
            flags(ram, scene.mission, 1, 0)?;
            Tasks::destroy(ram, task)?;
            return Ok(0);
        }
        let fps = if scene.pal != 0 { 50 } else { 60 };
        let fade = &mut host.graphics.overlay.fade;
        if self.phase == 0 {
            flags(ram, scene.timers, 0, 1)?;
            flags(ram, scene.locks, 0, 9)?;
            host.tasks.suspend_gameplay(1);
            fade.start(fps / 2, 0);
            self.phase = 1;
        }
        if self.phase == 1 && fade.complete() {
            let training = &host.files.objectives.training;
            self.image = Sprite::from_layout(&training.image);
            self.image.texture = training.pages[self.lesson as usize].1 as i32;
            fade.start(fps, 1);
            self.phase = 2;
        }
        if self.phase == 2 {
            self.visible = 1;
            if fade.complete() {
                ram.write(scene.force, bytes_of(&1i32))?;
                self.phase = 3;
            }
        }
        match self.phase {
            3 => {
                self.input(scene.buttons as u16);
                if self.finished != 0 {
                    fade.start(fps / 2, 0);
                    ram.write(scene.force, &[0; 4])?;
                    self.phase = 4;
                }
            }
            4 if resume => {
                let next = ram.read::<i8>(scene.index)?.wrapping_add(1);
                ram.write(scene.index, bytes_of(&next))?;
                flags(ram, scene.mission, !2, 0)?;
                flags(ram, scene.timers, 1, 0)?;
                flags(ram, scene.locks, 9, 0)?;
                fade.start(fps, 1);
                self.phase = 5;
            }
            4 if fade.complete() => {
                self.visible = 0;
                self.position(host, ram, scene)?;
                return Ok(1);
            }
            _ => {}
        }
        if self.phase == 5 {
            host.tasks.suspend_gameplay(0);
            ram.write(self.done, bytes_of(&self.finished))?;
            Tasks::destroy(ram, task)?;
        } else if self.visible != 0 {
            self.show(host)?;
        }
        Ok(0)
    }
}

pub(crate) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    op: u32,
    [a, b, c, d]: [u32; 4],
) -> Result<u32> {
    if op == op::StartLesson {
        let &(pages, _) = host
            .files
            .objectives
            .training
            .pages
            .get(b as usize)
            .ok_or("Invalid RFD training lesson")?;
        let task = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback: c,
                priority: 151,
                size: 216,
                label: *b"less",
                alternate: d,
                group: 0x80,
            },
        )?;
        let mut lesson: Lesson = ram.read(task + 32)?;
        lesson.done = a;
        lesson.finished = 0;
        lesson.phase = 0;
        lesson.lesson = b as i16;
        lesson.page = 0;
        lesson.pages = pages;
        lesson.visible = 0;
        ram.write(task + 32, bytes_of(&lesson))?;
        return Ok(task);
    }
    let scene = ram.read(b)?;
    let mut lesson = ram.read::<Lesson>(a + 32)?;
    let cue = lesson.step(host, ram, scene, a, c != 0)?;
    ram.write(a + 32, bytes_of(&lesson))?;
    Ok(cue)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forward_wins_over_back_and_does_not_enter_the_next_lesson_texture() {
        let mut lesson = Lesson {
            pages: 3,
            ..Lesson::zeroed()
        };
        lesson.image.texture = 117;
        lesson.input(Pad::B);
        assert_eq!(lesson.page, 0);
        lesson.input(Pad::A | Pad::B);
        assert_eq!((lesson.page, lesson.image.texture), (1, 118));
        lesson.input(Pad::A);
        lesson.input(Pad::A);
        assert_eq!(
            (lesson.page, lesson.image.texture, lesson.finished),
            (3, 119, 1)
        );
    }
}
