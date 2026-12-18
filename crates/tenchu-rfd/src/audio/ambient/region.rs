use super::{Audio, Emitter, Frame, Kind, Point};
use crate::audio::listener::squared;
use glam::Vec3;

pub(super) fn nearest(start: Point, end: Point, listener: Point) -> (Point, f32) {
    let delta = Vec3::from(start) - Vec3::from(end);
    let local = Vec3::from(listener) - Vec3::from(end);
    let t = delta.dot(local) / delta.length_squared();
    if t > 1. {
        return (start, squared(start, listener).sqrt());
    }
    if t < 0. {
        return (end, squared(end, listener).sqrt());
    }
    let step = delta * t;
    ((Vec3::from(end) + step).to_array(), (step - local).length())
}

impl Emitter {
    pub(super) fn region(&mut self, f: &Frame, hero: Point, audio: &mut Audio) {
        if f.mode != 3 {
            if f.mode == 5 {
                self.ticks = 0;
            }
            self.phase = 0;
            return;
        }
        if matches!(self.kind, Kind::Hive) && f.in_area == 0 {
            self.ticks = 180;
            self.phase = 0;
            return;
        }
        let start = self.phase == 0;
        if self.last.wrapping_sub(f.now).wrapping_abs() < if start { self.ticks } else { 7 } {
            return;
        }
        let (point, dist, interval) = if let Kind::River(r) = self.kind {
            let (point, dist) = nearest(r.start, r.end, hero);
            (point, dist, r.interval)
        } else {
            (
                self.trigger.start,
                squared(self.trigger.start, hero).sqrt(),
                110,
            )
        };
        self.last = f.now;
        self.trigger.source = point;
        if !start && self.played.wrapping_sub(f.now).unsigned_abs() < interval {
            return;
        }
        if dist > 1000. {
            self.ticks = if !start {
                1
            } else if dist > 2000. {
                180
            } else {
                10
            };
            self.phase = 0;
            return;
        }
        // setAmbientLevels and resetAmbientChannel are the retail return-one
        // hooks. The first river call alone uses the channel and level.
        if let Kind::River(r) = self.kind
            && start
        {
            let level = (16383. - (dist - r.radius as f32).max(0.) * 30.).max(0.) as u16;
            audio.effects.stereo(
                &audio.banks,
                r.sound,
                Some(self.trigger.channel),
                false,
                [level; 2],
                audio.milliseconds(),
            );
        } else {
            audio.located(f.players, self.trigger.sound, hero, point);
        }
        self.played = f.now;
        self.phase = 1;
    }
}
