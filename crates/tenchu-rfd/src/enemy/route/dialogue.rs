//! Staged guard exchanges and idle pairs. Each participant advances its
//! own counters. Only the start and interruption flags are shared.
use super::*;
use crate::{
    actors::target,
    enemy::engage,
    host::op,
    model::{channels, motion},
};
use tenchu_assets::ReadAt;

const GROUP: u32 = 26;
const MOTION: u32 = 240;
const BODY_FLAGS: u32 = 796;
const PARTNER: u32 = 1156;
const VARIANT: u32 = 1300;
const MODE: u32 = 1302;
const HIT: u32 = 1336;
const GESTURE: u32 = 1770;
const PAUSE: u32 = 1784;
const FRAME: u32 = 1806;
const VISIBLE_FRAMES: u32 = 1824;
const SHARED_HIT: u32 = 0x290;
const LEVEL: u32 = 0x29a;
const SPEAKING: u32 = 0x2c8;
const CONTACT: u32 = 0x1000000;

#[derive(Clone, Copy)]
struct Exchange {
    behavior: u16,
    frames: [i16; 4],
    sounds: [u16; 4],
}

fn exchange(stage: u32, layout: u32) -> Option<Exchange> {
    let (behavior, frames, sounds) = match (stage, layout) {
        (0, 0) => (23, [153, 120, 183, 197], [3850, 3858, 3851, 3859]),
        (0, 1) => (29, [153, 120, 183, 197], [3850, 3858, 3851, 3859]),
        (1, 1) => (25, [156, 124, 145, 213], [3848, 3856, 3849, 3857]),
        (2, 0) => (26, [156, 124, 145, 213], [3848, 3856, 3849, 3857]),
        (3, 0) => (25, [242, 159, 165, 196], [3844, 3852, 3845, 3853]),
        (3, 1) => (23, [242, 159, 165, 196], [3844, 3852, 3845, 3853]),
        (4, 0) => (29, [181, 141, 153, 205], [3846, 3854, 3847, 3855]),
        (4, 1) => (23, [181, 141, 153, 205], [3846, 3854, 3847, 3855]),
        (29, 0) => (75, [96, 156, 156, 126], [3980, 3981, 3982, 3983]),
        (29, 1) => (75, [108, 96, 132, 114], [3988, 3989, 3990, 3991]),
        (30, 0) => (33, [144, 222, 132, 186], [3984, 3985, 3986, 3987]),
        (30, 1) => (76, [90, 222, 156, 192], [3992, 3993, 3994, 3995]),
        _ => return None,
    };
    Some(Exchange {
        behavior,
        frames,
        sounds,
    })
}

#[derive(Clone, Copy)]
enum Script {
    Pair(Exchange),
    Scenery(u16),
    Idle,
}

impl Script {
    // The response delay counts both speakers' clips. Each is rounded
    // separately in PAL mode. The scenery script uses unscaled ticks.
    fn line(self, phase: u16, reply: bool, pal: bool) -> (i16, u16) {
        if let Self::Pair(data) = self {
            let [a, b, c, d] = data.frames.map(|n| if pal { n * 50 / 60 } else { n });
            let [s0, s1, s2, s3] = data.sounds;
            match (phase, reply) {
                (3, false) => (0, s0),
                (3, true) => (a, s1),
                (4, false) => (a + b, s2),
                (4, true) => (b + c, s3),
                (5, false) => (c + d, 0),
                _ => (d, 0),
            }
        } else {
            match (phase, reply) {
                (3, false) => (0, 3191),
                (3, true) => (190, 3192),
                (4, false) => (400, 3193),
                (4, true) => (210, 0),
                _ => (240, 0),
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Context {
    stage: u32,
    layout: u32,
    event: i32,
    actors: u32,
    frame: u32,
    trace: u32,
    pal: u32,
    bank: [u32; 2],
}

fn increment(ram: &mut Memory<'_>, at: u32) -> Result<i16> {
    let n = ram.read::<i16>(at)?.wrapping_add(1);
    ram.write(at, bytes_of(&n))?;
    Ok(n)
}

fn expression(ram: &mut Memory<'_>, actor: u32, channel: u32, clip: u32) -> Result<()> {
    channels::request(ram, op::PlayChannel, [actor + MODEL, channel, clip, 1])?;
    Ok(())
}

fn contact(ram: &mut Memory<'_>, actor: u32, pal: bool) -> Result<bool> {
    if target::turn_to_face(ram, actor, pal, std::f32::consts::FRAC_PI_3)? {
        ram.write(actor + 1260, bytes_of(&500f32))?;
        ram.write(actor + ALERT, bytes_of(&4u16))?;
        flags(ram, actor + COMBAT, 0, 0x80)?;
        return Ok(true);
    }
    Ok(false)
}

fn partner(
    ram: &mut Memory<'_>,
    actor: u32,
    actors: u32,
    scenery: bool,
    reply: bool,
) -> Result<()> {
    let id = if scenery { 60 } else { 70 };
    for i in 0..ram.read::<i16>(actors + 704)? {
        let other = ram.read::<u32>(actors + i as u32 * 4)?;
        if other != 0
            && ram.read::<u16>(other + 1222)? == id
            && (ram.read::<u16>(other + VARIANT)? != 0) != reply
        {
            ram.write(actor + PARTNER, bytes_of(&other))?;
            if !scenery {
                let [x, z] = target::delta(ram, other + 32, actor + 32)?;
                let yaw = wrap(x.atan2(z));
                ram.write(actor + HEADING, bytes_of(&yaw))?;
            }
            break;
        }
    }
    Ok(())
}

impl Context {
    fn resume(self, ram: &mut Memory<'_>, actor: u32, script: Script, signal: bool) -> Result<()> {
        let behavior = match script {
            Script::Pair(data) => data.behavior,
            Script::Scenery(id) => id,
            Script::Idle => 23,
        };
        engage::behavior(ram, actor, behavior, self.stage == 30 && self.layout == 0)?;
        let idle = matches!(script, Script::Idle);
        if idle {
            ram.write(actor + GROUP, &[16])?;
        }
        if signal {
            flags(ram, self.actors + SHARED_HIT, 0, if idle { 1 } else { 4 })?;
        }
        ram.write(actor + MODE, bytes_of(&0u16))?;
        let route = ram.read::<u32>(actor + SCRIPTS)?;
        if route != 0 && ram.read::<u32>(route)? != 0 {
            flags(ram, actor + COMBAT, 0, 0x40000)?;
        }
        if !idle {
            flags(ram, actor + MOTION, 1, 0)?;
            phase(ram, actor, 0)?;
        }
        Ok(())
    }

    fn lines(self, ram: &mut Memory<'_>, actor: u32, script: Script, mut step: u16) -> Result<u16> {
        let reply = ram.read::<u16>(actor + VARIANT)? != 0;
        let scenery = matches!(script, Script::Scenery(_));
        let started = self.actors + SPEAKING;
        if step == 1 {
            partner(ram, actor, self.actors, scenery, reply)?;
            step = 2;
            phase(ram, actor, step)?;
        }
        if step == 2 {
            let distance = ram.read::<f32>(actor + 1264)?;
            let waiting = if scenery {
                self.event <= 0 || distance > 1200. || ram.read::<i16>(started)? != 0
            } else if reply {
                ram.read::<i16>(started)? == 0
            } else {
                distance > 1000.
            };
            if waiting {
                return Ok(0);
            }
            step = 3;
            phase(ram, actor, step)?;
        }
        let (delay, sound) = script.line(step, reply, self.pal != 0);
        if step == 3 && !reply {
            ram.write(started, bytes_of(&1i16))?;
        } else {
            if scenery && step == 3 && ram.read::<i16>(started)? == 0 {
                return Ok(0);
            }
            if increment(ram, actor + FRAME)? <= delay {
                return Ok(0);
            }
            ram.write(actor + FRAME, bytes_of(&0i16))?;
        }
        if scenery && sound != 0 {
            ram.write(actor + GESTURE, bytes_of(&0u16))?;
        }
        phase(ram, actor, step + 1)?;
        Ok(sound)
    }
}

impl<S: ReadAt> Host<S> {
    fn guard_fallen(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        c: Context,
        scenery: bool,
    ) -> Result<bool> {
        let tick = c
            .frame
            .wrapping_add(u32::from(ram.read::<u16>(actor + 1220)?));
        if tick & (if scenery { 31 } else { 63 }) == 0
            && self.notice_fallen(ram, actor, actor + POINT, c.trace)? != 0
        {
            flags(ram, actor + COMBAT, 0, 0x400000)?;
            return Ok(true);
        }
        Ok(false)
    }

    fn idle_stage_guard(&mut self, ram: &mut Memory<'_>, actor: u32, c: Context) -> Result<()> {
        match ram.read::<u16>(actor + PHASE)? {
            0 => {
                ram.write(actor + FRAME, bytes_of(&0i16))?;
                ram.write(actor + VISIBLE_FRAMES, bytes_of(&0i16))?;
                ram.write(actor + HIT, bytes_of(&1u32))?;
                expression(ram, actor, 0, 0)?;
                ram.write(actor + GROUP, &[128])?;
                let (anim, clip, next) = match ram.read::<u16>(actor + VARIANT)? & 3 {
                    1 => (192, 0, 1),
                    2 => (194, 0, 1),
                    _ => (191, 4, 2),
                };
                phase(ram, actor, next)?;
                motion::play_action(ram, &self.files.rig, c.bank, actor, anim, 10)?;
                expression(ram, actor, 1, clip)?;
            }
            2 if ram.read::<u32>(actor + BODY_FLAGS)? & 8 != 0 => {
                let repeat = increment(ram, actor + FRAME)? > 5;
                let (anim, clip) = if repeat { (193, 4) } else { (191, 3) };
                motion::play_action(ram, &self.files.rig, c.bank, actor, anim, 4)?;
                expression(ram, actor, 1, clip)?;
                if repeat {
                    ram.write(actor + FRAME, bytes_of(&0i16))?;
                }
            }
            _ => {}
        }
        if self.guard_fallen(ram, actor, c, false)? {
            phase(ram, actor, 0)?;
            c.resume(ram, actor, Script::Idle, true)?;
        }
        let combat = ram.read::<u32>(actor + COMBAT)?;
        let resume = if (ram.read::<u16>(c.actors + LEVEL)? == 8
            && ram.read::<f32>(actor + 1264)? < 500.)
            || ram.read::<u32>(c.actors + SHARED_HIT)? & 1 != 0
        {
            target::turn_to_face(ram, actor, c.pal != 0, std::f32::consts::FRAC_PI_3)?
        } else if combat & CONTACT != 0 {
            contact(ram, actor, c.pal != 0)?
        } else if combat & VISIBLE != 0 && increment(ram, actor + VISIBLE_FRAMES)? > 60 {
            ram.write(actor + ALERT, bytes_of(&4u16))?;
            true
        } else {
            false
        };
        if resume {
            c.resume(ram, actor, Script::Idle, true)?;
        }
        Ok(())
    }

    fn dialogue_gesture(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        c: Context,
        scenery: bool,
    ) -> Result<()> {
        let ended = ram.read::<u32>(actor + BODY_FLAGS)? & 8 != 0;
        match (scenery, ram.read::<u16>(actor + GESTURE)?) {
            (true, 0) => {
                motion::play_action(ram, &self.files.rig, c.bank, actor, 169, 12)?;
                expression(ram, actor, 1, 0)?;
                flags(ram, actor + MOTION, 0, 1)?;
                ram.write(actor + GESTURE, bytes_of(&1u16))?;
            }
            (true, 1) if ended => {
                flags(ram, actor + MOTION, 1, 0)?;
                motion::play_action(ram, &self.files.rig, c.bank, actor, 12, 8)?;
                ram.write(actor + GESTURE, bytes_of(&2u16))?;
            }
            (false, 0) if ended => {
                motion::play_action(ram, &self.files.rig, c.bank, actor, 12, 8)?;
                ram.write(actor + PAUSE, bytes_of(&((self.rng.next() & 90) + 100)))?;
                ram.write(actor + GESTURE, bytes_of(&1u16))?;
            }
            (false, 1) => {
                let time = ram.read::<i32>(actor + PAUSE)?.wrapping_sub(1);
                ram.write(actor + PAUSE, bytes_of(&time))?;
                if time <= 0 {
                    motion::play_action(ram, &self.files.rig, c.bank, actor, 169, 12)?;
                    flags(ram, actor + MOTION, 0, 1)?;
                    expression(ram, actor, 1, 0)?;
                    ram.write(actor + GESTURE, bytes_of(&0u16))?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn conversation(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        c: Context,
        script: Script,
    ) -> Result<u16> {
        let scenery = matches!(script, Script::Scenery(_));
        let mut sound = 0;
        match ram.read::<u16>(actor + PHASE)? {
            0 => {
                ram.write(c.actors + SPEAKING, bytes_of(&0i16))?;
                motion::play_action(ram, &self.files.rig, c.bank, actor, 169, 12)?;
                if !scenery {
                    flags(ram, actor + MOTION, 0, 1)?;
                }
                expression(ram, actor, 1, 0)?;
                ram.write(actor + FRAME, bytes_of(&0i16))?;
                ram.write(actor + VISIBLE_FRAMES, bytes_of(&0i16))?;
                ram.write(actor + GESTURE, bytes_of(&(if scenery { 2u16 } else { 0 })))?;
                ram.write(actor + PAUSE, bytes_of(&0i32))?;
                ram.write(actor + PARTNER, bytes_of(&0u32))?;
                ram.write(actor + HIT, bytes_of(&4u32))?;
                phase(ram, actor, 1)?;
            }
            step @ 1..=5 => sound = c.lines(ram, actor, script, step)?,
            6 => {
                c.resume(ram, actor, script, true)?;
                return Ok(0);
            }
            _ => {}
        }
        if self.guard_fallen(ram, actor, c, scenery)? || ram.read::<u16>(c.actors + LEVEL)? != 1 {
            c.resume(ram, actor, script, true)?;
            return Ok(sound);
        }
        let combat = ram.read::<u32>(actor + COMBAT)?;
        if combat & CONTACT != 0 {
            if contact(ram, actor, c.pal != 0)? {
                c.resume(ram, actor, script, true)?;
                return Ok(sound);
            }
        } else if combat & VISIBLE != 0
            && (increment(ram, actor + VISIBLE_FRAMES)? > 60
                || ram.read::<f32>(actor + 1264)? < 300.)
        {
            ram.write(actor + ALERT, bytes_of(&4u16))?;
            c.resume(ram, actor, script, true)?;
            if !scenery {
                motion::play_action(ram, &self.files.rig, c.bank, actor, 12, 8)?;
                flags(ram, actor + MOTION, 1, 0)?;
            }
            return Ok(sound);
        }
        let other = ram.read::<u32>(actor + PARTNER)?;
        if other != 0 {
            let lost = ram.read::<u16>(other + ALERT)? & 16 != 0;
            if lost || ram.read::<u32>(c.actors + SHARED_HIT)? & 4 != 0 {
                if lost {
                    ram.write(actor + ALERT, bytes_of(&2u16))?;
                    ram.write(actor + TIMER, bytes_of(&0i32))?;
                }
                c.resume(ram, actor, script, false)?;
                return Ok(sound);
            }
        }
        if ram.read::<i16>(c.actors + SPEAKING)? != 0 {
            self.dialogue_gesture(ram, actor, c, scenery)?;
        }
        Ok(sound)
    }

    pub(in crate::enemy) fn guard_dialogue(
        &mut self,
        ram: &mut Memory<'_>,
        service: u32,
        actor: u32,
        context: u32,
        interrupt: bool,
    ) -> Result<u32> {
        let c = ram.read::<Context>(context)?;
        let script = match service {
            op::GuardDialogue => {
                let Some(data) = exchange(c.stage, c.layout) else {
                    return Ok(0);
                };
                Script::Pair(data)
            }
            op::SceneryDialogue => {
                let kind = ram.read::<u32>(actor + 816)?;
                Script::Scenery(if ram.read::<u8>(kind)? == 46 { 23 } else { 25 })
            }
            op::IdleStageGuard => Script::Idle,
            _ => unreachable!(),
        };
        if interrupt {
            c.resume(ram, actor, script, true)?;
        } else if ram.read::<u32>(actor + COMBAT)? & 0x10000 == 0 {
            if matches!(script, Script::Idle) {
                self.idle_stage_guard(ram, actor, c)?;
            } else {
                return Ok(self.conversation(ram, actor, c, script)?.into());
            }
        }
        Ok(0)
    }
}
