use super::{Audio, Command, Emitter, Frame, Kind, Locations, Point, Random};
use crate::audio::listener::squared;

fn level(origin: Point, source: Point, scale: f32) -> u16 {
    (16383. - squared(origin, source) * scale).clamp(0., 16383.) as u16
}

impl Emitter {
    pub(super) fn waterfall(
        &mut self,
        f: &Frame,
        hero: Point,
        places: &Locations,
        audio: &mut Audio,
    ) {
        if f.mode != 3 {
            self.phase = 0;
            return;
        }
        let point = self.trigger.source;
        if self.phase == 0 {
            if squared(point, hero) <= 1800. * 1800. {
                self.level = level(hero, point, places.waterfall_scale);
                audio.located(f.players, self.trigger.sound, hero, point);
                self.played = f.now;
                self.ticks = 0;
                self.phase = 1;
            }
        } else {
            if f.now.wrapping_sub(self.played).unsigned_abs() >= 100 {
                audio.located(f.players, self.trigger.sound, hero, point);
                self.played = f.now;
            }
            self.ticks = (self.ticks + 1) & 15;
            if self.ticks == 0 {
                if squared(point, hero) > 2000. * 2000. {
                    self.phase = 0;
                    return;
                }
                self.level = level(hero, point, places.waterfall_scale);
            }
        }
    }

    pub(super) fn voice(
        &mut self,
        f: &Frame,
        hero: Point,
        places: &Locations,
        audio: &mut Audio,
        rng: &mut Random,
    ) {
        if self.phase == 0 {
            if squared(self.trigger.start, hero) <= 250. * 250. {
                if f.alert <= 1 {
                    let sound = places.stage17[rng.below(2) as usize];
                    audio.located(f.players, sound, hero, self.trigger.source);
                    self.ticks = 0;
                    self.phase = 1;
                } else {
                    self.active = false;
                }
            }
        } else {
            if self.ticks > 600 {
                self.active = false;
            }
            self.ticks += 1;
        }
    }

    fn fade(&mut self, now: i32) -> bool {
        if now.wrapping_sub(self.level_frame).unsigned_abs() <= 10 {
            return true;
        }
        if self.level != 0 {
            self.level = self.level.wrapping_sub(0x500);
            if self.level < 0x4000 {
                self.level_frame = now;
                return true;
            }
            self.level = 0;
        }
        false
    }

    fn start_sound(&mut self, f: &Frame, origin: Point, scale: f32, audio: &mut Audio) -> bool {
        if audio.located(f.players, self.trigger.sound, origin, self.trigger.source) > 1500. {
            return false;
        }
        self.level = level(origin, self.trigger.source, scale);
        self.played = f.now;
        self.level_frame = f.now;
        true
    }

    fn repeat(&mut self, f: &Frame, hero: Point, origin: Point, scale: f32, audio: &mut Audio) {
        if f.now.wrapping_sub(self.played).unsigned_abs() >= 440 {
            // During the event, replay checks the hero even though levels
            // still use the moving camera eye.
            if audio.located(f.players, self.trigger.sound, hero, self.trigger.source) > 1500. {
                return;
            }
            self.played = f.now;
        }
        if f.now.wrapping_sub(self.level_frame).unsigned_abs() > 10 {
            self.level = level(origin, self.trigger.source, scale);
            self.level_frame = f.now;
        }
    }

    pub(super) fn resumed(
        &mut self,
        f: &Frame,
        hero: Point,
        places: &Locations,
        audio: &mut Audio,
    ) {
        if f.hit & 1 != 0 {
            self.level_frame = self.level_frame.wrapping_sub(100);
            self.phase = 2;
        }
        match self.phase {
            0 if squared(self.trigger.start, hero) <= 1800. * 1800. => {
                if self.start_sound(f, hero, places.stage3_scale, audio) {
                    self.phase = 1;
                }
            }
            1 => {
                if squared(self.trigger.start, hero) <= 2000. * 2000. {
                    self.repeat(f, hero, hero, places.stage3_scale, audio);
                } else {
                    self.phase = 0;
                }
            }
            2 => self.active = self.fade(f.now),
            _ => {}
        }
    }

    pub(super) fn camera(
        &mut self,
        f: &Frame,
        hero: Point,
        places: &Locations,
        audio: &mut Audio,
    ) -> Command {
        match self.phase {
            0 if squared(self.trigger.start, hero) <= 1900. * 1900. => {
                self.phase = 1;
                audio.listener.mode = 3;
                return Command::StartCamera;
            }
            1 => {
                audio.listener.camera(f.eye, f.target);
                if f.done != 0 {
                    audio.listener.mode = 0;
                    self.phase = 2;
                    return Command::FadeOut;
                }
                if self.playing {
                    self.repeat(f, hero, f.point, places.camera_scale, audio);
                } else if squared(self.trigger.source, f.point) <= 1800. * 1800. {
                    self.playing = self.start_sound(f, f.point, places.camera_scale, audio);
                }
            }
            2 => {
                if f.black != 0 {
                    self.phase = 0;
                    self.last = 0;
                    self.ticks = 0;
                    self.kind = Kind::Resumed;
                    self.trigger.radius = 1800.;
                    return Command::Resume;
                }
                if self.playing {
                    self.playing = self.fade(f.now);
                }
            }
            _ => {}
        }
        Command::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_fade_that_reaches_zero_exactly_waits_another_eleven_ticks() {
        let mut e = Emitter {
            task: 0,
            kind: Kind::Resumed,
            trigger: super::super::SoundTrigger {
                kind: super::super::SoundKind::Camera,
                start: [0.; 3],
                end: [0.; 3],
                source: [0.; 3],
                radius: 0.,
                sound: 0,
                alternate: None,
                channel: 0,
                engaged: false,
            },
            active: true,
            phase: 2,
            ticks: 0,
            last: 0,
            played: 0,
            playing: true,
            level_frame: 1,
            level: 0x500,
        };
        assert!(e.fade(12));
        assert_eq!(e.level, 0);
        assert!(e.fade(22));
        assert!(!e.fade(23));
    }
}
