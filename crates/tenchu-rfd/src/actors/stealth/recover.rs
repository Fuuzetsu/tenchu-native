//! Transition rules between paired attacks, landings and the skip flash.
use super::*;
use crate::{
    actors::strikes,
    collision, math,
    model::{self, motion::Rig},
    terrain::Terrain,
};
use bytemuck::{Pod, Zeroable};
use tenchu_assets::darkness::expressions::Expressions;

const MODEL: u32 = 160;
const POSITION: u32 = MODEL + 112;
const MOTION: u32 = MODEL + 80;
const STATE: u32 = 800;
const COMBAT: u32 = 1228;
const ENDED: u32 = 8;
const SPLASH: u32 = 1;
const EVENTS: u32 = 2;
const LANDING: u32 = 3;
const NEEDLE: u32 = 4;
const FLASH: u32 = 5;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Stage {
    resources: u32,
    files: u32,
    projection: u32,
    stats: u32,
    idle: u32,
    skip: u32,
    scripts: u32,
    pal: u32,
    index: u32,
}

struct Attack<'a, 'm> {
    ram: &'a mut Memory<'m>,
    stage: Stage,
    actor: u32,
    rig: &'a Rig,
    expressions: &'a Expressions,
}

fn position(ram: &mut Memory<'_>, to: u32, from: u32) -> Result<()> {
    let point = ram.read::<[f32; 4]>(from)?;
    ram.write(to, bytes_of(&point))
}

impl Attack<'_, '_> {
    fn phase(&mut self, value: i16) -> Result<()> {
        self.ram.write(self.actor + PHASE, bytes_of(&value))
    }
    fn camera(&mut self, mode: u32) -> Result<()> {
        self.ram.write(self.actor + 768, bytes_of(&mode))
    }
    fn idle(&mut self) -> Result<()> {
        self.ram
            .write(self.actor + 776, bytes_of(&self.stage.idle))?;
        self.ram.write(self.actor + 784, bytes_of(&self.stage.idle))
    }
    fn count(&mut self) -> Result<()> {
        let player = u32::from(self.ram.read::<u8>(self.actor + 915)?);
        let address = self.stage.stats + player * 28 + 8;
        let kills = self.ram.read::<u16>(address)?.wrapping_add(1);
        self.ram.write(address, bytes_of(&kills))?;
        self.ram.write(self.actor + 906, &[0; 2])
    }
    fn play(&mut self, actor: u32, animation: u32, frames: u32) -> Result<()> {
        model::motion::play_action(
            self.ram,
            self.rig,
            [self.stage.resources, self.stage.files],
            actor,
            animation,
            frames,
        )
    }
    fn hand(&mut self, pose: u32, frames: f32) -> Result<()> {
        model::channels::request(
            self.ram,
            self.expressions,
            op::BlendChannel,
            [self.actor + MODEL, 2, pose, frames.to_bits()],
        )?;
        Ok(())
    }
    fn ended(&self) -> Result<bool> {
        Ok(self.ram.read::<u32>(self.actor + FLAGS)? & ENDED != 0)
    }
    fn skip(&mut self) -> Result<()> {
        self.ram
            .write(self.actor + 780, bytes_of(&self.stage.skip))?;
        self.phase(0)
    }
    fn interrupted(&self) -> Result<bool> {
        let a = self.actor;
        if self.ram.read::<u32>(a + 832)? & 0x200 != 0 {
            return Ok(true);
        }
        if self.ram.read::<u32>(a + PARTNER)? == 0 {
            return Ok(false);
        }
        let other = self.ram.read::<u32>(a + OTHER)?;
        Ok((self.ram.read::<f32>(a + POSITION + 4)?
            - self.ram.read::<f32>(other + POSITION + 4)?)
        .abs()
            > 90.)
    }
}

impl Attack<'_, '_> {
    fn rest(&mut self, blend: Option<u8>) -> Result<()> {
        let a = self.actor;
        let [normal, alternate] = if let Some(index) = blend {
            let table = self.ram.read::<u32>(a + 1176)?;
            self.ram.read::<[u16; 2]>(table + 4 * u32::from(index))?
        } else {
            [0; 2]
        };
        let [animation, frames, next] =
            actions::rest(self.ram, a, normal.into(), alternate.into())?;
        self.play(a, animation, frames)?;
        actions::set(self.ram, a, next)
    }

    fn begin(&mut self, kind: u32, victim: u32) -> Result<()> {
        let a = self.actor;
        actions::behavior(self.ram, a, 6)?;
        if kind == op::GroundStealth {
            self.count()?;
        } else {
            entries::face(self.ram, a, victim, entries::ABOVE)?;
        }
        position(self.ram, a + POSITION, victim + POSITION)?;
        if matches!(kind, op::AirStealth | op::TesshuAir) {
            let heading = self.ram.read::<f32>(a + HEADING)?;
            self.ram.write(a + 1780, bytes_of(&heading))?;
        }
        let state = if matches!(kind, op::GroundStealth | op::TesshuAir) {
            64u32
        } else {
            0x240
        };
        self.ram.write(a + STATE, bytes_of(&state))?;
        flags(self.ram, a + COMBAT, 0, 64)?;
        let bits = match kind {
            op::GroundStealth => 0x20,
            op::AirStealth => 0x30,
            op::TesshuAir => 0x40130,
            op::AyameAir => 0x40030,
            op::StepStealth => 0xa0,
            _ => unreachable!(),
        };
        flags(self.ram, a + FLAGS, 0, bits)?;
        if kind == op::AyameAir {
            flags(self.ram, a + MOTION, 0, 1)?;
        }
        actions::anchor(self.ram, a, self.stage.projection)?;
        let clip = match kind {
            op::TesshuAir | op::AyameAir => 94,
            op::StepStealth => 96,
            _ => self.ram.read(a + 1768)?,
        };
        self.play(a, clip, 0)?;
        if kind != op::GroundStealth {
            self.count()?;
        }
        if matches!(kind, op::AyameAir | op::TesshuAir | op::StepStealth) {
            self.idle()?;
        }
        pair(self.ram, a, victim)?;
        if kind == op::TesshuAir {
            self.ram.write(a + 772, bytes_of(&4u32))?;
            self.ram.write(a + 1788, &[0; 4])?;
        }
        Ok(())
    }

    fn finish(&mut self, kind: u32) -> Result<()> {
        let a = self.actor;
        if kind != op::AyameAir {
            unpair(self.ram, a)?;
        }
        if matches!(kind, op::GroundStealth | op::AirStealth) {
            self.hand(0, 1.)?;
        }
        strikes::effect(self.ram, a + MODEL, false, false)?;
        flags(self.ram, a + COMBAT, 64, 0)?;
        flags(self.ram, a + MOTION, 1, 0)?;
        if kind != op::AyameAir {
            flags(
                self.ram,
                a + FLAGS,
                if kind == op::AirStealth { 16 } else { 0x100 },
                0,
            )?;
        }
        actions::release(self.ram, a, false)?;
        if self.ram.read::<u32>(a + 1776)? != 0 {
            if matches!(kind, op::GroundStealth | op::TesshuAir) {
                let view = self.ram.read::<f32>(a + VIEW)?;
                self.ram.write(a + HEADING, bytes_of(&view))?;
            }
            let delta = model::motion::opposite(
                self.ram,
                a,
                0,
                self.stage.resources,
                self.stage.projection,
            )?;
            for (axis, offset) in [0, 8].into_iter().zip(delta) {
                let value = self.ram.read::<f32>(a + POSITION + axis)? + offset;
                self.ram.write(a + POSITION + axis, bytes_of(&value))?;
            }
            self.camera(10)?;
        }
        if kind != op::TesshuAir {
            let turn = if kind == op::AyameAir {
                2.443_461
            } else {
                self.ram.read::<f32>(a + 1788)?
            };
            let heading = math::wrap(self.ram.read::<f32>(a + HEADING)? + turn);
            self.ram.write(a + HEADING, bytes_of(&heading))?;
        }
        let blend = if kind == op::AyameAir {
            16
        } else {
            self.ram.read(a + 913)?
        };
        self.rest(Some(blend))
    }

    fn ground(&mut self, kind: u32, phase: i16) -> Result<u32> {
        let a = self.actor;
        match phase {
            1 => {
                self.camera(49)?;
                flags(self.ram, a + MOTION, 0, 1)?;
                self.phase(2)?;
            }
            2 => {
                if self.ended()? {
                    flags(self.ram, a + STATE, 64, 0)?;
                    self.phase(3)?;
                } else if self.interrupted()? {
                    self.skip()?;
                    return Ok(0);
                }
                if kind == op::TesshuAir {
                    return Ok(self.stage.scripts
                        + ((VICTIMS.len() + 2) * CLIPS.len() + entries::ABOVE) as u32
                            * STRIDE as u32);
                }
            }
            3 => self.finish(kind)?,
            _ => {}
        }
        Ok(0)
    }
}

impl Attack<'_, '_> {
    fn air(&mut self, phase: i16, victim: u32) -> Result<u32> {
        let a = self.actor;
        match phase {
            1 => {
                self.camera(49)?;
                self.phase(2)?;
            }
            2 | 3 => {
                if phase == 2
                    && self.ram.read::<f32>(a + 604)? + 2. >= self.ram.read::<f32>(victim + 36)?
                {
                    flags(self.ram, a + STATE, 0x200, 0)?;
                    return Ok(SPLASH);
                }
                if self.ended()? {
                    self.play(a, self.ram.read(a + 1772)?, 0)?;
                    flags(self.ram, a + MOTION, 0, 1)?;
                    self.phase(4)?;
                } else if self.interrupted()? {
                    self.skip()?;
                }
            }
            4 if self.ended()? => {
                flags(self.ram, a + STATE, 64, 0)?;
                self.phase(5)?;
            }
            5 => self.finish(op::AirStealth)?,
            _ => {}
        }
        Ok(0)
    }

    fn ayame(&mut self, phase: i16, victim: u32) -> Result<u32> {
        let a = self.actor;
        if phase == 1 {
            self.camera(49)?;
            self.ram.write(a + 772, bytes_of(&4u32))?;
            self.phase(2)?;
        }
        if matches!(phase, 1 | 2) {
            let movement =
                self.ram.read::<f32>(victim + 604)? - self.ram.read::<f32>(victim + 620)?;
            self.ram.write(a + 636, bytes_of(&movement))?;
            if self.ram.read::<i32>(a + MODEL + 96)? > 108 {
                unpair(self.ram, a)?;
                flags(self.ram, a + STATE, 0x200, 0)?;
                self.phase(3)?;
                return Ok(0);
            }
        }
        if matches!(phase, 1..=3) {
            if self.ended()? {
                flags(self.ram, a + STATE, 64, 0)?;
                self.phase(self.ram.read::<i16>(a + PHASE)?.wrapping_add(1))?;
            } else if self.interrupted()? {
                self.skip()?;
            }
        } else if phase == 4 {
            self.finish(op::AyameAir)?;
        }
        Ok(0)
    }

    fn across(&mut self, phase: i16, victim: u32, resume: u32) -> Result<u32> {
        let a = self.actor;
        match phase {
            1 => {
                position(self.ram, a + POSITION, victim + POSITION)?;
                self.camera(49)?;
                self.ram.write(a + 772, bytes_of(&5u32))?;
                flags(self.ram, a + MOTION, 0, 1)?;
                self.phase(2)?;
                return Ok(0);
            }
            2 => {
                if resume != EVENTS {
                    if self.ram.read::<u32>(a + 832)? & 0x200 != 0 {
                        self.skip()?;
                        return Ok(0);
                    }
                    return Ok(EVENTS);
                }
                if self.ram.read::<i32>(a + MODEL + 96)?
                    < i32::from(self.ram.read::<i16>(a + 1212)?)
                {
                    position(self.ram, a + POSITION, victim + POSITION)?;
                }
                if !self.ended()? {
                    return Ok(0);
                }
                actions::start(self.ram, a)?;
                unpair(self.ram, a)?;
                flags(self.ram, a + STATE, 64, 0)?;
                flags(self.ram, a + FLAGS, 0x80, 0)?;
                let speed = if entries::hero(self.ram, a)? == 2 {
                    8f32
                } else {
                    0.
                };
                self.ram.write(a + 884, bytes_of(&speed))?;
                self.camera(0)?;
                self.phase(3)?;
            }
            3 => {}
            4 => {
                if resume != LANDING {
                    return Ok(LANDING);
                }
                if self.ended()? {
                    self.hand(0, 1.)?;
                    strikes::effect(self.ram, a + MODEL, false, false)?;
                    flags(self.ram, a + FLAGS, 0x100, 0)?;
                    self.rest(None)?;
                }
                return Ok(0);
            }
            _ => return Ok(0),
        }
        let speed = self.ram.read::<f32>(a + 884)?;
        let heading = self.ram.read(a + HEADING)?;
        strikes::movement(self.ram, a, heading, speed)?;
        self.ram.write(a + 884, bytes_of(&(speed * 0.9)))?;
        if actions::step(self.ram, a, op::ActorDrop, 9., 0.2, self.stage.pal != 0)? != 0 {
            actions::finish(self.ram, a)?;
            self.idle()?;
            flags(self.ram, a + FLAGS, 0x60100, 0)?;
            flags(self.ram, a + STATE, 0x200, 0)?;
            flags(self.ram, a + MOTION, 1, 0)?;
            actions::release(self.ram, a, true)?;
            flags(self.ram, a + COMBAT, 0, 8)?;
            let y = self.ram.read::<f32>(a + 684)?;
            self.ram.write(a + POSITION + 4, bytes_of(&y))?;
            self.play(
                a,
                if entries::hero(self.ram, a)? == 2 {
                    106
                } else {
                    70
                },
                0,
            )?;
            self.phase(4)?;
        } else if self.ram.read::<u32>(a + 824)? & 0x100 != 0 {
            self.skip()?;
        }
        Ok(0)
    }
}

impl Attack<'_, '_> {
    fn recover(
        &mut self,
        phase: i16,
        stage: &mut collision::Stage,
        terrain: &Terrain,
    ) -> Result<u32> {
        let a = self.actor;
        match phase {
            0 => {
                self.camera(0)?;
                flags(self.ram, a + COMBAT, 64, 0)?;
                flags(self.ram, a + MOTION, 1, 0)?;
                let heading = self.ram.read::<f32>(a + VIEW)?;
                self.ram.write(a + HEADING, bytes_of(&heading))?;
                flags(self.ram, a + FLAGS, 0x100, 0)?;
                position(self.ram, a + POSITION, a + 600)?;
                let grounded = if self.ram.read::<u32>(a + STATE)? & 0x200 != 0 {
                    let (height, grounded) =
                        stage.stealth_floor(self.ram, terrain, a, self.stage.index)?;
                    if grounded {
                        self.ram.write(a + POSITION + 4, bytes_of(&height))?;
                    }
                    grounded
                } else {
                    true
                };
                let clip = if grounded {
                    if self.ram.read::<u32>(a + 824)? & 0x4000 != 0 {
                        135
                    } else {
                        0
                    }
                } else {
                    63
                };
                self.play(a, clip, 0)?;
                if self.ram.read::<u32>(a + PARTNER)? != 0 {
                    let victim = self.ram.read::<u32>(a + OTHER)?;
                    if self.ram.read::<u32>(victim + STATE)? & 0x200 == 0 {
                        position(self.ram, victim + POSITION, victim + 600)?;
                        self.play(victim, 216, 0)?;
                        if self.ram.read::<i32>(victim + 808)? != 24 {
                            actions::set(self.ram, victim, 24)?;
                            self.ram.write(victim + STATE, bytes_of(&0x80u32))?;
                        }
                    }
                }
                unpair(self.ram, a)?;
                self.hand(0, 1.)?;
                self.ram.write(a + 1212, bytes_of(&2i16))?;
                self.phase(1)?;
            }
            1 => {}
            2 => {
                flags(self.ram, a + STATE, 64, 0)?;
                self.phase(3)?;
                return Ok(0);
            }
            3 => {
                let next = match self.ram.read::<u32>(a + 792)? {
                    135 => 16,
                    63 => 28,
                    _ => 0,
                };
                actions::set(self.ram, a, next)?;
                return Ok(0);
            }
            _ => return Ok(0),
        }
        let flash = self.ram.read::<i16>(a + 1212)?.wrapping_sub(1);
        self.ram.write(a + 1212, bytes_of(&flash))?;
        if flash < 0 {
            self.phase(2)?;
        }
        Ok(FLASH)
    }
}

pub(crate) fn run(
    ram: &mut Memory<'_>,
    rig: &Rig,
    expressions: &Expressions,
    scripts: &mut Scripts,
    (collision, terrain): (&mut collision::Stage, &Terrain),
    kind: u32,
    [actor, context, resume, _]: [u32; 4],
) -> Result<u32> {
    let stage: Stage = ram.read(context)?;
    let mut attack = Attack {
        ram,
        stage,
        actor,
        rig,
        expressions,
    };
    let mut phase = attack.ram.read::<i16>(actor + PHASE)?;
    if kind == op::StealthRecovery {
        return attack.recover(phase, collision, terrain);
    }
    let victim = attack.ram.read(actor + OTHER)?;
    if resume == 0 {
        attack.ram.write(actor + MODEL + 380, &[0; 2])?;
    } else if resume == SPLASH {
        attack.phase(3)?;
        phase = 3;
    }
    if phase == 0 {
        scripts.bind(attack.ram, stage.scripts)?;
        if resume != NEEDLE {
            attack.begin(kind, victim)?;
        }
        if kind == op::StepStealth {
            let hero = entries::hero(attack.ram, actor)?;
            if hero == 2 {
                if resume != NEEDLE {
                    return Ok(NEEDLE);
                }
                attack.hand(4, 10.)?;
            }
            let events =
                stage.scripts + (((VICTIMS.len() + hero) * CLIPS.len() + 5) * STRIDE) as u32;
            attack.ram.write(actor + 1216, bytes_of(&events))?;
            attack.ram.write(
                actor + 1212,
                bytes_of(&if hero == 2 { 214i16 } else { 162 }),
            )?;
        }
        attack.phase(1)?;
        return Ok(0);
    }
    match kind {
        op::GroundStealth | op::TesshuAir => attack.ground(kind, phase),
        op::AirStealth => attack.air(phase, victim),
        op::AyameAir => attack.ayame(phase, victim),
        op::StepStealth => attack.across(phase, victim, resume),
        _ => unreachable!(),
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn air_attack_can_play_the_next_clip_on_approach_or_on_the_landing_tick() -> Result<()> {
        let rig = Rig::new(Default::default());
        let expressions = Expressions::default();
        let actor = 32;
        let victim = 2100u32;
        for (height, landed) in [(3f32, false), (2., true)] {
            let mut ram = Memory(&mut [0; 6000]);
            ram.write(actor + PHASE, bytes_of(&2i16))?;
            ram.write(actor + OTHER, bytes_of(&victim))?;
            ram.write(actor + FLAGS, bytes_of(&ENDED))?;
            ram.write(actor + STATE, bytes_of(&0x240u32))?;
            ram.write(actor + 1772, bytes_of(&94u32))?;
            ram.write(actor + 1172, bytes_of(&4250u32))?;
            ram.write(victim + 36, bytes_of(&height))?;
            let mut scripts = Scripts {
                scripts: vec![],
                base: None,
            };
            let mut step = |ram: &mut Memory<'_>, resume| {
                run(
                    ram,
                    &rig,
                    &expressions,
                    &mut scripts,
                    (&mut collision::Stage::default(), &Terrain::default()),
                    op::AirStealth,
                    [actor, 4000, resume, 0],
                )
            };
            if landed {
                assert_eq!(step(&mut ram, 0)?, SPLASH);
                assert_eq!(ram.read::<u32>(actor + STATE)?, 64);
                assert_eq!(ram.read::<i16>(actor + PHASE)?, 2);
            }
            assert_eq!(step(&mut ram, if landed { SPLASH } else { 0 })?, 0);
            assert_eq!(ram.read::<i16>(actor + PHASE)?, 4);
            assert_eq!(ram.read::<u32>(actor + 792)?, 94);
            assert_eq!(ram.read::<u32>(actor + STATE)? & 0x200 == 0, landed);
        }
        Ok(())
    }

    #[test]
    fn skip_at_exactly_ninety_units_needs_the_button_edge() -> Result<()> {
        let rig = Rig::new(Default::default());
        let actor = 32;
        let victim = 2100u32;
        let mut ram = Memory(&mut [0; 5000]);
        ram.write(actor + OTHER, bytes_of(&victim))?;
        ram.write(actor + PARTNER, bytes_of(&victim))?;
        ram.write(actor + POSITION + 4, bytes_of(&90f32))?;
        ram.write(actor + 824, bytes_of(&0x200u32))?;
        let attack = Attack {
            ram: &mut ram,
            actor,
            stage: Stage::zeroed(),
            rig: &rig,
            expressions: &Expressions::default(),
        };
        assert!(!attack.interrupted()?);
        attack.ram.write(actor + 832, bytes_of(&0x200u32))?;
        assert!(attack.interrupted()?);
        attack.ram.write(actor + 832, &[0; 4])?;
        attack
            .ram
            .write(victim + POSITION + 4, bytes_of(&(-0.01f32)))?;
        assert!(attack.interrupted()?);
        unpair(attack.ram, actor)?;
        assert!(!attack.interrupted()?);
        Ok(())
    }
}
