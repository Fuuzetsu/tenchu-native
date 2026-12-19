//! Standalone attacks use the shorter combo runner. The rising attack
//! records contacts before its event track advances and can hand control
//! to the grappling hook instead of running the rest of the swing.
use super::super::sequence::START_BLEND;
use super::*;
use crate::{actors::actor_damage_category, items::grapple};
use std::f32::consts::FRAC_PI_3;

const GOAL: u32 = 860;
const ITEM_SLOT: u32 = 804;
const FOLLOW_FRAME: u32 = WORK + 16;
const SPECIAL_TARGET: u32 = WORK + 48;
const HOOK_TIMER: u32 = WORK + 52;
const CONTACTS: u32 = WORK + 56;
const REQUEST: u32 = WORK + 68;
const SLOT: u32 = WORK + 70;
const GRAPPLE_SKILL: u16 = 0x10;
const SPAWN: u32 = 118;
const RELEASE: u32 = 119;
const SOUND: u32 = 28;

#[repr(u32)]
enum Track {
    Enemy57 = 25,
    Rise,
    HookRise,
    AyameHook,
    AyameRise,
    Slide,
    WeaponSlide,
    WeaponSpecial,
    Special,
    AyameSpecial,
    TesshuSpecial,
    Prone,
    AyameProne,
    TesshuProne,
    Single,
    Double,
    Upper,
}

impl Player<'_, '_> {
    fn set_track(&mut self, h: &Hooks, track: Track) -> Result<()> {
        self.write(EVENTS, self.ram.read::<u32>(h.scripts + 4 * track as u32)?)
    }

    pub(in crate::actors::player) fn strike_clip(
        &mut self,
        clip: i32,
        blend: i32,
        landing: u8,
    ) -> Result<()> {
        self.write(CLIP, clip)?;
        self.write(START_BLEND, blend)?;
        self.write(LANDING, landing)
    }

    pub(in crate::actors::player) fn free_weapon(&mut self) -> Result<()> {
        strikes::end(self.ram, self.actor)?;
        strikes::visibility(self.ram, self.actor + MODEL, true, false)
    }

    fn start_rise(&mut self, h: &Hooks, service: u32) -> Result<()> {
        self.free_weapon()?;
        self.unanchor()?;
        self.strike_clip(114, 3, 52)?;
        let track = match service {
            op::UpperStraight => Track::Upper,
            op::PlayerRise => {
                self.write(REQUEST, 0u32)?;
                match motion::clip(self.ram, self.actor, false, 114)?[2] {
                    9 => Track::Upper,
                    6 if self.skill(GRAPPLE_SKILL)? => Track::AyameHook,
                    6 => Track::AyameRise,
                    _ if self.skill(GRAPPLE_SKILL)? => Track::HookRise,
                    _ => Track::Rise,
                }
            }
            _ => Track::Rise,
        };
        self.set_track(h, track)?;
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        if service == op::PlayerRise {
            self.write(CONTACTS, [0u32; 3])?;
        } else if service == op::UpperStraight {
            self.write(SLIDE, 10f32)?;
        }
        Ok(())
    }

    fn has_actor_contact(&self, body: u32) -> Result<bool> {
        Ok(body != 0 && actor_damage_category(self.ram.read(body + 132)?))
    }

    fn hook_contacts(&mut self, h: &Hooks, frame: i32) -> Result<bool> {
        if self.has(STATE, 0x200)? || !self.skill(GRAPPLE_SKILL)? {
            return Ok(false);
        }
        if frame <= 32 {
            if self.has(RECENT, Y)? {
                self.write(REQUEST, 1i16)?;
            }
            let other = self.read::<u32>(140)?;
            if self.has_actor_contact(other)? {
                if target::character(self.ram, other)? == 10 {
                    return Ok(true);
                }
                let slot = self.read::<u16>(SLOT)?;
                self.write(CONTACTS + u32::from(slot) * 4, other)?;
                self.write(SLOT, if slot >= 2 { 0 } else { slot + 1 })?;
            }
        } else if self.read::<i16>(REQUEST)? != 0 {
            // Scan from slot two even after the write cursor wraps.
            for index in (0..3).rev() {
                let slot = CONTACTS + 4 * index;
                let actor = self.read::<u32>(slot)?;
                if actor == 0 || self.ram.read::<u32>(actor + STATE)? & 0x2000000 == 0 {
                    continue;
                }
                let [x, z] = target::delta(self.ram, self.actor + 600, actor + 600)?;
                let angle = target::relative(x, z, self.read(HEADING)?);
                if (-FRAC_PI_3..=FRAC_PI_3).contains(&angle) {
                    self.write(GOAL, target::heading(x, z))?;
                    self.free_weapon()?;
                    self.write(UPDATE, h.grapple)?;
                    self.phase(0)?;
                    return Ok(true);
                }
                self.write(slot, 0u32)?;
            }
        }
        Ok(false)
    }

    fn start_special(&mut self, h: &Hooks) -> Result<()> {
        let flags = self.read::<u32>(STATE)?;
        let blend = if flags & 2 != 0 {
            0
        } else if flags & 16 != 0 {
            6
        } else {
            3
        };
        self.strike_clip(141, blend, 50)?;
        self.change(STATE, 16, 0)?;
        self.write(FRAMES, 0i16)?;
        target::request(
            self.ram,
            self.bodies,
            op::AttackTarget,
            [self.actor, self.scene.stage, h.turns[0], h.turns[1]],
        )?;
        let (track, frame) = match motion::clip(self.ram, self.actor, false, 141)?[1] {
            85 => {
                strikes::anchors(self.ram, self.actor)?;
                (Track::AyameSpecial, 57)
            }
            9 => {
                strikes::anchors(self.ram, self.actor)?;
                (Track::TesshuSpecial, 45)
            }
            _ if equipment(self.ram, self.actor)? == 5 => (Track::WeaponSpecial, 47),
            _ => (Track::Special, 47),
        };
        self.set_track(h, track)?;
        self.write(FOLLOW_FRAME, frame)
    }

    fn special_contact(&mut self, frame: i32) -> Result<bool> {
        match self.read::<i16>(FRAMES)? {
            0 => {
                let body = self.read::<u32>(140)?;
                if body != 0 {
                    if self.has_actor_contact(body)? && target::character(self.ram, body)? != 10 {
                        self.write(SPECIAL_TARGET, body)?;
                        self.write(FRAMES, 1i16)?;
                    } else {
                        self.write(FRAMES, 4i16)?;
                    }
                }
            }
            1 => {
                let other = self.read::<u32>(SPECIAL_TARGET)?;
                if frame >= self.read::<i32>(FOLLOW_FRAME)?
                    && self.ram.read::<u32>(other + STATE)? & 0x2000000 != 0
                {
                    self.change(STATE, 2, 0)?;
                    self.write(FRAMES, 2i16)?;
                }
            }
            2 => {
                self.change(FLAGS, 32, 0)?;
                self.change(STATE, 2, 0)?;
                if self.has(HELD, X)? {
                    let body = self.read::<u32>(SPECIAL_TARGET)?;
                    let [x, z] = target::delta(self.ram, body + 32, self.actor + 600)?;
                    self.write(HEADING, wrap(x.atan2(z)))?;
                    self.action(60)?;
                    return Ok(true);
                }
            }
            _ => {}
        }
        Ok(false)
    }

    fn start_solo(&mut self, h: &Hooks, service: u32) -> Result<()> {
        match service {
            op::EnemyStrike57 => {
                let rising = self.has(STATE, 2)?;
                self.strike_clip(113, if rising { 8 } else { 0 }, 51)?;
                if rising {
                    self.change(STATE, 2, 0)?;
                }
                self.set_track(h, Track::Enemy57)?;
                self.write(CAMERA, 0i32)?;
                self.unanchor()?;
            }
            op::EnemyRise | op::PlayerRise | op::UpperStraight => self.start_rise(h, service)?,
            op::PlayerSpecial => self.start_special(h)?,
            op::ProneStrike => {
                self.write(CAMERA, 0i32)?;
                let blend = if self.has(STATE, 2)? {
                    self.change(STATE, 2, 0)?;
                    9
                } else if self.read::<i32>(ANIMATION)? == 0 {
                    0
                } else {
                    5
                };
                self.strike_clip(134, blend, 54)?;
                let track = match motion::clip(self.ram, self.actor, false, 134)?[2] {
                    6 => Track::AyameProne,
                    9 => Track::TesshuProne,
                    _ => Track::Prone,
                };
                self.set_track(h, track)?;
                self.write(FRAMES, 0i16)?;
            }
            op::AlternateDouble => {
                strikes::anchors(self.ram, self.actor)?;
                self.strike_clip(119, 0, 53)?;
                self.set_track(h, Track::Double)?;
            }
            op::AlternateSingle | op::WeaponSlide => {
                let weapon = service == op::WeaponSlide;
                self.write(CAMERA, 0i32)?;
                if weapon {
                    self.strike_clip(125, 9, 53)?;
                    self.set_track(h, Track::WeaponSlide)?;
                } else {
                    self.strike_clip(118, 9, 54)?;
                    self.set_track(h, Track::Single)?;
                }
                self.write(FRAMES, 0i16)?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                if weapon {
                    self.write(SLIDE, 15f32)?;
                }
            }
            op::SlidingStrike | op::TesshuSlide => {
                let normal = service == op::SlidingStrike;
                if normal {
                    self.change(FLAGS, 0, 0x10)?;
                    actions::release(self.ram, self.actor, false)?;
                }
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.write(SLIDE, if normal { 7f32 } else { 5f32 })?;
                self.strike_clip(115, 0, 53)?;
                if normal && self.kind::<u8>(0)? == 0 && !self.alternate_moves(h)? {
                    self.set_track(h, Track::Slide)?;
                } else {
                    self.write(EVENTS, actions::handler(self.ram, self.actor, 32, 7)?)?;
                }
            }
            _ => unreachable!(),
        }
        Ok(())
    }

    fn drive_slide(&mut self, service: u32, frame: i32) -> Result<bool> {
        match service {
            op::SlidingStrike => {
                let mut speed = self.read::<f32>(SLIDE)? - 0.1;
                if speed < 0. {
                    speed = 0.;
                }
                self.write(SLIDE, speed)?;
                if (30..=45).contains(&frame) {
                    self.scaled_slide(speed, 0.2)?;
                }
                if (39..=50).contains(&frame) && target::player(self.ram, self.actor)? {
                    return self.combo(58);
                }
            }
            op::WeaponSlide => self.hero_slide(2, 34, 0.95)?,
            op::TesshuSlide => {
                if (18..=40).contains(&frame) {
                    let speed = self.read::<f32>(SLIDE)?;
                    self.scaled_slide(speed, 0.1)?;
                    self.write(SLIDE, speed * 0.98)?;
                }
                if (34..=47).contains(&frame) {
                    return self.combo(58);
                }
            }
            _ => {}
        }
        Ok(false)
    }

    pub(in crate::actors::player) fn solo_attack(
        &mut self,
        service: u32,
        resume: u32,
    ) -> Result<u32> {
        if resume == 0 {
            let h: Hooks = self.ram.read(self.scene.args[0])?;
            let phase = self.read::<i16>(PHASE)?;
            if phase == 0 {
                self.start_solo(&h, service)?;
            }
            let frame = self.read::<i32>(FRAME)?;
            match service {
                op::UpperStraight => self.hero_slide(16, 21, 0.8)?,
                op::PlayerRise if self.hook_contacts(&h, frame)? => return Ok(0),
                op::PlayerSpecial if phase == 1 && self.special_contact(frame)? => return Ok(82),
                op::SlidingStrike | op::WeaponSlide | op::TesshuSlide
                    if phase == 1 && self.drive_slide(service, frame)? =>
                {
                    return Ok(0);
                }
                _ => {}
            }
        }
        let event = self.attack_combo(op::AttackCombo, resume)?;
        if event == 0 && self.read::<i32>(ANIMATION)? == 0 {
            match service {
                op::SlidingStrike | op::TesshuSlide => {
                    self.change(FLAGS, 0x50, 0)?;
                    actions::release(self.ram, self.actor, false)?;
                }
                op::PlayerSpecial => {
                    self.write(STATE, 2u32)?;
                    let table = self.kind::<u32>(16)?;
                    let index = u32::from(self.read::<u8>(LANDING)?);
                    self.play(135, u32::from(self.ram.read::<u16>(table + 4 * index + 2)?))?;
                    self.action(16)?;
                }
                _ => {}
            }
        }
        Ok(event)
    }

    pub(in crate::actors::player) fn follow_grapple(&mut self, resume: u32) -> Result<u32> {
        match self.read::<i16>(PHASE)? {
            0 => match resume {
                0 => {
                    self.write(STATE, 16u32)?;
                    self.change(FLAGS, 0, 32)?;
                    self.change(MOTION, 0, 1)?;
                    actions::release(self.ram, self.actor, false)?;
                    self.play(103, 6)?;
                    return Ok(SPAWN);
                }
                SPAWN => {
                    let [_, negative, positive] = self.scene.args;
                    target::start_aim(
                        self.ram,
                        self.actor,
                        self.read(GOAL)?,
                        [negative, positive],
                    )?;
                    return self.call_out(SOUND, 26);
                }
                _ => {
                    self.write(HOOK_TIMER, 0i32)?;
                    self.phase(1)?;
                }
            },
            1 if self.has(FLAGS, ENDED)? => {
                self.play(104, 0)?;
                self.phase(2)?;
            }
            2 if self.read::<i32>(FRAME)? >= 14 => {
                if resume == 0 {
                    return Ok(RELEASE);
                }
                self.phase(3)?;
            }
            3 if self.read::<i32>(FRAME)? >= 22 => {
                self.play(207, 6)?;
                self.phase(4)?;
            }
            4 if grapple::status(self.ram, self.read(ITEM_SLOT)?)? != 0 => {
                self.play(204, 2)?;
                self.phase(5)?;
            }
            5 => {
                if self.read::<i32>(FRAME)? >= 20 {
                    self.change(FLAGS, 32, 0)?;
                    self.change(STATE, 2, 0)?;
                    if self.has(HELD, X)? {
                        self.action(if self.has(HELD, LEFT)? { 18 } else { 60 })?;
                        return Ok(0);
                    }
                }
                if self.has(FLAGS, ENDED)? {
                    self.change(MOTION, 1, 0)?;
                    self.finish(31)?;
                }
            }
            _ => {}
        }
        Ok(0)
    }
}
