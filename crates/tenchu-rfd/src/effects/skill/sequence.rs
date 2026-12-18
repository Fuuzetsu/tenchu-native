//! The scene actor and the skill card have different countdowns. Gameplay
//! resumes on dismissal. The card awards the skill after its own fade.
use super::*;
use crate::{
    Pad,
    actors::{Actors, flags},
    audio::Audio,
    campaign::{self, Hero},
};
use bytemuck::bytes_of;

const CREATE: u32 = 1;
const SHOT: u32 = 2;
const DISABLE_COLLISION: u32 = 3;
const HIDE_STAGE: u32 = 4;
const ENVIRONMENT: u32 = 5;
const FINISH: u32 = 6;
const CAMERA: u32 = 7;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Context {
    flags: u32,
    end: u32,
    pressed: u32,
    stage: i32,
    hero: u32,
    skills: u32,
    timer: u32,
    demo: u32,
    check: u32,
    display: u32,
    main: u32,
    update: u32,
    redraw: u32,
    player: u32,
    camera: u32,
    actor_size: u32,
    load: u32,
    release: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Sequence {
    actor: u32,
    player: i16,
    remaining: i16,
    phase: i16,
    reserved: i16,
}

impl Context {
    fn start(&self) -> bool {
        self.pressed & u32::from(Pad::START) != 0
    }

    fn reveal(&self, ram: &mut Memory<'_>) -> Result<()> {
        let display = ram.read::<u32>(self.display)?;
        if display != 0 {
            ram.write(display + 50, bytes_of(&1i16))?;
        }
        ram.write(self.check, bytes_of(&1i32))
    }

    fn restore_environment(&self, ram: &mut Memory<'_>) -> Result<u32> {
        ram.write(self.check, bytes_of(&0i32))?;
        Ok(ENVIRONMENT)
    }

    fn voice(&self) -> u16 {
        if self.hero == Hero::Rikimaru as u32 {
            3174
        } else {
            3877
        }
    }
}

impl Sequence {
    fn skip(&mut self, transition: i16) -> bool {
        self.phase = 4;
        if self.remaining > transition {
            self.remaining = transition;
            false
        } else {
            self.remaining = 15;
            true
        }
    }

    fn tick_reveal(&mut self, transition: i16) -> bool {
        if self.remaining != 0 && self.remaining != transition {
            self.remaining -= 1;
        }
        self.remaining < 15
    }
}

impl Display {
    fn tick(&mut self, ram: &Memory<'_>, ctx: &Context, audio: &mut Audio) -> Result<()> {
        let timing = Timing::new(ctx.flags);
        if ctx.start() && self.frame > 15 {
            if self.frame > timing.transition() {
                for id in [3172, 3173, ctx.voice()] {
                    audio.stop_effect(id);
                }
                self.frame = timing.transition();
            } else {
                self.frame = 15;
            }
        }
        let cue = if ctx.flags & 0x08000000 != 0 { 60 } else { 50 };
        if self.frame == timing.duration - 1 {
            audio.stereo(3172, None, false, [0x3fff; 2]);
        }
        if self.frame == timing.duration - timing.voice {
            audio.stereo(ctx.voice(), None, false, [0x3fff; 2]);
        }
        if self.frame == timing.transition() + cue {
            audio.stereo(3173, None, false, [0x3fff; 2]);
        }
        if self.frame > 15 {
            self.frame = ram.read(self.remaining)?;
        } else if self.frame != 0 {
            self.frame -= 1;
        }
        Ok(())
    }
}

pub(crate) fn update_display(
    ram: &mut Memory<'_>,
    audio: &mut Audio,
    [context, task, _, _]: [u32; 4],
) -> Result<()> {
    let ctx: Context = ram.read(context)?;
    let mut display: Display = ram.read(task + 32)?;
    if ctx.end != 0 || display.frame == 0 {
        let skill = Hero::ALL
            .get(ctx.hero as usize)
            .map_or(0, |&hero| campaign::reward(hero, ctx.stage as u8));
        let address = ctx.skills + display.player as u32 * 2;
        let active = ram.read::<u16>(address)?;
        ram.write(address, bytes_of(&(active | skill)))?;
        ram.write(ctx.display, bytes_of(&0u32))?;
        return Tasks::destroy(ram, task);
    }
    display.tick(ram, &ctx, audio)?;
    ram.write(task + 32, bytes_of(&display))
}

pub(crate) struct Playback<'a> {
    pub skills: &'a mut Skills,
    pub actors: &'a mut Actors,
    pub audio: &'a mut Audio,
    pub tasks: &'a mut Tasks,
    pub pool: &'a mut Pool,
}

impl Playback<'_> {
    fn display(
        &mut self,
        ram: &mut Memory<'_>,
        ctx: &Context,
        task: u32,
        sequence: &Sequence,
    ) -> Result<()> {
        if ram.read::<u32>(ctx.display)? != 0 {
            return Ok(());
        }
        let id = self.tasks.schedule(
            ram,
            self.pool,
            Spec {
                callback: ctx.main,
                alternate: 0,
                priority: 1,
                size: 112,
                label: *b"SSDm",
                group: 3,
            },
        )?;
        let display = Display {
            position: ram.read(sequence.actor + 272)?,
            remaining: task + 38,
            frame: sequence.remaining,
            ..Display::zeroed()
        };
        ram.write(id + 32, bytes_of(&display))?;

        // Both rings stay scheduled, although the second replaces the
        // first in the display's list of handles.
        for (field, effect) in [
            (88, Effect::Backdrop(Default::default())),
            (
                104,
                Effect::Fragments(vec![fragments::Piece::default(); 600].into()),
            ),
            (84, Effect::Flash(Default::default())),
            (76, Effect::Light(Default::default())),
            (60, Effect::Disc(Default::default())),
            (64, Effect::Ring(rings::Ring::new(0.01))),
            (64, Effect::Ring(rings::Ring::new(-0.01))),
            (68, Effect::Symbols(Default::default())),
            (80, Effect::Smoke(vec![smoke::Puff::default(); 50].into())),
            (
                72,
                Effect::Panels {
                    strips: vec![panels::Panel::default(); 64].into(),
                    radius: 40.,
                },
            ),
        ] {
            let (size, label) = match effect {
                Effect::Fragments(_) => (30652, *b"SSDf"),
                Effect::Smoke(_) => (1688, *b"SSDs"),
                Effect::Panels { .. } => (1512, *b"SSDp"),
                Effect::Disc(_) => (48, *b"SSDe"),
                Effect::Ring(_) => (184, *b"SSDf"),
                Effect::Symbols(_) => (812, *b"SSDm"),
                Effect::Light(_) => (48, *b"SSDl"),
                Effect::Flash(_) | Effect::Backdrop(_) => (44, *b"SSDf"),
            };
            let handle = self.tasks.schedule(
                ram,
                self.pool,
                Spec {
                    callback: ctx.update,
                    alternate: if matches!(effect, Effect::Fragments(_)) {
                        ctx.update
                    } else {
                        ctx.redraw
                    },
                    priority: if matches!(effect, Effect::Backdrop(_)) {
                        23001
                    } else {
                        23000
                    },
                    size,
                    label,
                    group: 3,
                },
            )?;
            self.skills.effects.insert(handle, (id, effect));
            ram.write(id + field, bytes_of(&handle))?;
        }
        ram.write(ctx.display, bytes_of(&id))
    }

    pub fn step(
        &mut self,
        ram: &mut Memory<'_>,
        [context, task, resume, _]: [u32; 4],
    ) -> Result<u32> {
        let ctx: Context = ram.read(context)?;
        let mut sequence: Sequence = ram.read(task + 32)?;
        let timing = Timing::new(ctx.flags);
        let transition = timing.transition();
        let actor = sequence.actor;
        if resume == 0 && ctx.start() && (2..=4).contains(&sequence.phase) {
            if sequence.phase < 4 {
                ctx.reveal(ram)?;
            }
            if sequence.skip(transition) {
                self.audio.stereo(39, None, false, [0x3fff; 2]);
            }
        }

        match resume {
            ENVIRONMENT => {
                Tasks::destroy(ram, task)?;
                flags(ram, ctx.timer, 1, 0)?;
                return Ok(FINISH);
            }
            FINISH => {
                flags(ram, ctx.demo, 1, 0)?;
                return Ok(0);
            }
            _ => {}
        }
        let action = match sequence.phase {
            0 if resume == CREATE => {
                let mode = ram.read::<i32>(ctx.player + 768)?;
                if (37..=40).contains(&mode) {
                    ram.write(ctx.player + 768, bytes_of(&0i32))?;
                }
                HIDE_STAGE
            }
            0 if resume == HIDE_STAGE => {
                self.tasks.suspend_gameplay(1);
                ram.write(actor + 26, &[128])?;
                sequence.phase = 1;
                0
            }
            0 => {
                sequence.actor = crate::actors::scene::performer(
                    ram,
                    self.tasks,
                    self.pool,
                    ctx.player,
                    ctx.actor_size,
                    ctx.load,
                )?;
                if sequence.actor == 0 {
                    sequence.phase = 100;
                    0
                } else {
                    CREATE
                }
            }
            1 if resume != SHOT => {
                if ram.read::<u32>(actor + 796)? & 1 != 0 {
                    SHOT
                } else {
                    0
                }
            }
            1 | 2 => {
                if sequence.phase == 1 {
                    sequence.remaining = timing.duration;
                    self.display(ram, &ctx, task, &sequence)?;
                    flags(ram, ctx.demo, 0, 1)?;
                    sequence.phase = 2;
                }
                if ram.read::<u32>(actor + 796)? & 1 != 0 {
                    flags(ram, actor + 796, 0, 2)?;
                    sequence.phase = 3;
                }
                CAMERA
            }
            3 => {
                if ram.read::<u16>(actor + 760)? != 0 {
                    ctx.reveal(ram)?;
                    sequence.phase = 4;
                }
                if sequence.remaining > transition {
                    sequence.remaining -= 1;
                }
                CAMERA
            }
            4 if sequence.remaining <= transition && resume != DISABLE_COLLISION => {
                ram.write(actor + 320, &[0; 16])?;
                DISABLE_COLLISION
            }
            4 | 5 => {
                if sequence.phase == 5 || sequence.tick_reveal(transition) {
                    sequence.remaining = 0;
                    ram.write(ctx.camera + 44, bytes_of(&-1i32))?;
                    self.tasks.suspend_gameplay(0);
                    self.actors.allow_events();
                    crate::actors::scene::remove(ram, actor, ctx.release)?;
                    ctx.restore_environment(ram)?
                } else {
                    CAMERA
                }
            }
            100 => return ctx.restore_environment(ram),
            _ => CAMERA,
        };
        ram.write(task + 32, bytes_of(&sequence))?;
        Ok(action)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_transition_holds_until_start_and_a_second_press_dismisses_immediately() {
        for flags in [0, 0x08000000] {
            let timing = Timing::new(flags);
            let mut scene = Sequence {
                remaining: timing.duration,
                phase: 3,
                ..Sequence::zeroed()
            };
            let hold = timing.transition();
            assert!(!scene.skip(hold));
            for _ in 0..timing.duration {
                assert!(!scene.tick_reveal(hold));
            }
            assert_eq!(scene.remaining, hold);
            assert!(scene.skip(hold));
            assert!(scene.tick_reveal(hold));
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn card_grants_the_skill_after_its_fade_even_after_the_scene_has_closed() -> Result<()> {
        let mut ram = Memory(&mut [0; 1024]);
        let mut audio = Audio::default();
        let context = Context {
            pressed: u32::from(Pad::START),
            stage: 1,
            hero: Hero::Ayame as u32,
            display: 64,
            skills: 68,
            ..Context::zeroed()
        };
        let display = Display {
            frame: 795,
            reveal: 1,
            ..Display::zeroed()
        };
        ram.write(64, bytes_of(&400u32))?;
        ram.write(68, bytes_of(&1u16))?;
        ram.write(100, bytes_of(&context))?;
        ram.write(432, bytes_of(&display))?;
        for _ in 0..15 {
            update_display(&mut ram, &mut audio, [100, 400, 0, 0])?;
            assert_eq!(ram.read::<u16>(68)?, 1);
        }
        update_display(&mut ram, &mut audio, [100, 400, 0, 0])?;
        assert_eq!(ram.read::<u16>(68)?, 9);
        assert_eq!(ram.read::<u32>(64)?, 0);
        Ok(())
    }
}
