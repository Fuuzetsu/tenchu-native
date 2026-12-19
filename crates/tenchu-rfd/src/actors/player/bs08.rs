//! BS08 uses different stances under player and enemy control. Only
//! the enemy can change profiles, take the camera and leave a pickup.
use super::{
    sequence::{CLIP, HIT_PLAYER as LIMITED, HOLD, START_BLEND},
    *,
};
use crate::{audio::Audio, model};

const FRAME: u32 = MODEL + 96;
const INHIBIT: u32 = 0x10000;
const COMBAT: u32 = 1228;
const ITEM: u32 = 804;
const ENEMY_ID: u32 = 1222;
const TARGET: u32 = 1268;
const DISTANCE: u32 = 1264;
const PRESSED: u32 = 832;
const STANCE: u32 = 1212;
const VOICE: u32 = 27;
const MATERIAL: u32 = 124;
const FIRE: u32 = 129;
const SPAWN: u32 = 130;
const PLACE: u32 = 131;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Context {
    view: u32,
    locks: u32,
    alternate: u32,
    split: u32,
    layout: u32,
    music: i32,
}

fn track(clip: u32) -> Option<u32> {
    Some(match clip {
        116 => 8,
        118 => 9,
        120..=125 => clip - 110,
        173 => 16,
        175 => 17,
        189 => 18,
        _ => return None,
    })
}

impl Player<'_, '_> {
    fn bs08_start(&mut self, flags: u32) -> Result<()> {
        self.write(STATE, 0x100u32)?;
        self.change(FLAGS, 0, flags)?;
        self.change(COMBAT, 0, INHIBIT)
    }

    fn bs08_end(&mut self, blend: u8, state: u32, flags: u32) -> Result<()> {
        self.channel(0, 1, 1)?;
        self.channel(1, 2, 1)?;
        self.finish(blend)?;
        strikes::visibility(self.ram, self.actor + MODEL, true, false)?;
        self.change(STATE, state, 0)?;
        self.change(COMBAT, INHIBIT, 0)?;
        self.change(FLAGS, flags, 0)
    }

    fn bs08_directional(&mut self, resume: u32) -> Result<u32> {
        if self.read::<i16>(PHASE)? == 0 {
            self.bs08_start(0x30)?;
            self.play(0, 0)?;
            strikes::anchors(self.ram, self.actor)?;
            self.write(CLIP, 121u32)?;
            self.write(START_BLEND, 0u32)?;
            self.write(EVENTS, self.ram.read::<u32>(self.kind::<u32>(32)? + 44)?)?;
            self.write(LANDING, 52u8)?;
        }
        let next = self.attack_combo(op::AttackCombo, resume)?;
        if next != 0 {
            return Ok(next);
        }
        if target::player(self.ram, self.actor)? && (89..=97).contains(&self.read::<i32>(FRAME)?) {
            self.change(FLAGS, 32, 0)?;
            if self.read::<u32>(RECENT)? & (A | B) == A | B {
                strikes::visibility(self.ram, self.actor + MODEL, true, false)?;
                strikes::end(self.ram, self.actor)?;
                self.action(57)?;
            }
        }
        Ok(0)
    }

    fn bs08_fire(&mut self, phase: i16, resume: u32) -> Result<u32> {
        match phase {
            0 => {
                self.bs08_start(0x30)?;
                self.play(122, 0)?;
                strikes::anchors(self.ram, self.actor)?;
                self.write(EVENTS, self.ram.read::<u32>(self.kind::<u32>(32)? + 48)?)?;
                self.phase(1)?;
            }
            1 => {
                if resume == 0 {
                    return self.events(self.read(EVENTS)?);
                }
                let frame = self.read::<i32>(FRAME)?;
                if frame == 136 && resume == PLAY {
                    return Ok(MATERIAL);
                }
                if frame < 110 {
                    target::turn_toward(self.ram, self.actor, self.scene.pal != 0)?;
                }
                if self.hit_player_body()? {
                    if self.has(FLAGS, 16)? {
                        actions::release(self.ram, self.actor, false)?;
                    }
                    actions::anchor(self.ram, self.actor, self.scene.projection)?;
                    self.play(123, 2)?;
                    self.channel(0, 4, 1)?;
                    self.channel(1, 3, 1)?;
                    self.phase(2)?;
                } else if frame >= 134 {
                    if resume != FIRE {
                        return Ok(FIRE);
                    }
                    self.phase(2)?;
                }
            }
            2 if self.has(FLAGS, ENDED)? => {
                if self.has(FLAGS, 16)? {
                    actions::release(self.ram, self.actor, false)?;
                }
                self.bs08_end(53, 0x100, 0x30)?;
            }
            _ => {}
        }
        Ok(0)
    }

    fn bs08_special(&mut self, phase: i16) -> Result<u32> {
        match phase {
            0 => {
                self.bs08_start(32)?;
                if self.has(FLAGS, 16)? {
                    actions::release(self.ram, self.actor, false)?;
                }
                self.play(173, 8)?;
                self.write(STANCE, 0i16)?;
                self.phase(1)?;
            }
            1 | 2 => {
                if phase == 1 {
                    if !self.has(FLAGS, ENDED)? {
                        return Ok(0);
                    }
                    self.play(174, 0)?;
                    self.write(STANCE, 600i16)?;
                    self.phase(2)?;
                }
                if self.has(PRESSED, X)? {
                    self.play(124, 4)?;
                    self.phase(3)?;
                } else {
                    let time = self.read::<i16>(STANCE)?.wrapping_sub(1);
                    self.write(STANCE, time)?;
                    if time < 0 || self.has(PRESSED, B)? {
                        self.play(175, 4)?;
                        self.phase(3)?;
                    }
                }
            }
            3 if self.has(FLAGS, ENDED)? => self.finish(54)?,
            _ => {}
        }
        Ok(0)
    }

    pub(super) fn bs08_attack(&mut self, service: u32, resume: u32) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        let play = match service {
            op::Bs08DirectionalAttack => return self.bs08_directional(resume),
            op::Bs08Attack59 => phase == 2,
            op::Bs08Special => matches!(phase, 1 | 3),
            _ => true,
        };
        if play
            && resume == 0
            && let Some(index) = track(self.read(ANIMATION)?)
        {
            return self.motion_events(index);
        }
        match service {
            op::Bs08Attack59 => self.bs08_fire(phase, resume),
            op::Bs08Special => self.bs08_special(phase),
            _ => self.slam_grab(resume, false),
        }
    }
    fn bs08_camera(&mut self, c: &Context) -> Result<()> {
        flags(self.ram, c.locks, 13, 0)?;
        if c.split == 0 {
            self.change(STATE, 0x80000, 0)?;
            view::restore(self.ram, c.view)?;
        }
        Ok(())
    }

    fn bs08_volume(&mut self, c: &Context, audio: &mut Audio) -> Result<()> {
        if self.read::<i16>(LIMITED)? != 0 {
            flags(self.ram, c.locks, 16, 0)?;
            audio.limit_music(0x3fff, c.music as i8);
            self.write(LIMITED, 0i16)?;
        }
        Ok(())
    }

    fn bs08_enter(&mut self, c: &Context, audio: &mut Audio) -> Result<()> {
        self.bs08_start(32)?;
        self.write(HOLD, 0i16)?;
        self.write(LIMITED, 0i16)?;
        if self.read::<u16>(ENEMY_ID)? != 18 {
            self.change(STATE, 0, 0x80000)?;
            if c.split == 0 {
                view::bind(self.ram, c.view, self.actor, 49, 28)?;
            }
            flags(self.ram, c.locks, 0, 16)?;
            audio.limit_music(1, c.music as i8);
            self.write(LIMITED, 1i16)?;
            flags(self.ram, c.locks, 0, 13)?;
            self.write(816, c.alternate)?;
            let behavior = if c.layout == 0 && self.scene.stage == 30 {
                if self.kind::<u8>(0)? == 55 { 32 } else { 33 }
            } else {
                18
            };
            self.write(ENEMY_ID, behavior as u16)?;
        }
        self.phase(1)
    }

    fn bs08_wait(&mut self, c: &Context, resume: u32) -> Result<u32> {
        if self.read::<f32>(DISTANCE)? < 250. {
            if !target::player(self.ram, self.actor)? {
                let target = self.read::<u32>(TARGET)?;
                let [x, z] = target::delta(self.ram, target + 32, self.actor + 32)?;
                self.write(HEADING, wrap(wrap(x.atan2(z))))?;
            }
            self.play(124, 4)?;
            self.channel(0, 4, 1)?;
            self.channel(1, 4, 1)?;
            self.bs08_camera(c)?;
            self.phase(30)?;
        } else {
            if resume == 0
                && let Some(index) = track(self.read(ANIMATION)?)
            {
                return self.motion_events(index);
            }
            if self.has(FLAGS, ENDED)? {
                let hold = self.read::<i16>(HOLD)?.wrapping_add(1);
                self.write(HOLD, hold)?;
                if hold == 1 {
                    self.play(176, 0)?;
                    self.phase(10)?;
                } else if hold >= 8 {
                    self.play(175, 0)?;
                    self.phase(50)?;
                } else {
                    self.play(174, 0)?;
                }
            }
        }
        Ok(0)
    }

    fn bs08_drop(&mut self, c: &Context, phase: i16, resume: u32) -> Result<u32> {
        if phase == 10 {
            if self.read::<i32>(FRAME)? > 158 {
                if resume != SPAWN {
                    let code = match self.rng.below(100) {
                        81.. => 3,
                        46..=80 => 9,
                        36..=45 => 14,
                        _ => 11,
                    };
                    return self.call_out(SPAWN, code);
                }
                self.phase(11)?;
            }
        } else {
            if phase == 11 && self.read::<i32>(FRAME)? > 180 {
                if resume != VOICE {
                    return self.call_out(VOICE, 22);
                }
                self.phase(12)?;
            }
            if self.read::<i32>(FRAME)? > 195 {
                if resume != PLACE {
                    self.bs08_camera(c)?;
                    let mut point = model::joint_point(self.ram, self.actor + MODEL, 7)?;
                    point[1] = self.read::<f32>(36)? - 5.;
                    self.ram.write(
                        self.world + std::mem::offset_of!(Scene, point) as u32,
                        bytes_of(&point),
                    )?;
                    return Ok(PLACE);
                }
                self.write(ITEM, 0u32)?;
                self.phase(3)?;
            }
        }
        Ok(0)
    }

    pub(super) fn bs08_item(&mut self, resume: u32, audio: &mut Audio) -> Result<u32> {
        let c: Context = self.ram.read(self.scene.args[1])?;
        let phase = self.read::<i16>(PHASE)?;
        match phase {
            0 => self.bs08_enter(&c, audio)?,
            1..=3 => {
                if phase == 1 {
                    self.play(173, 8)?;
                    self.channel(0, 6, 1)?;
                    self.channel(1, 0, 1)?;
                    self.phase(2)?;
                }
                if phase != 3 {
                    if resume == 0 {
                        target::turn_toward(self.ram, self.actor, self.scene.pal != 0)?;
                        if let Some(index) = track(self.read(ANIMATION)?) {
                            return self.motion_events(index);
                        }
                    }
                    if !self.has(FLAGS, ENDED)? {
                        return Ok(0);
                    }
                    self.play(174, 0)?;
                    self.phase(3)?;
                }
                return self.bs08_wait(&c, resume);
            }
            10..=12 => return self.bs08_drop(&c, phase, resume),
            30 | 50 => {
                if resume == 0 {
                    if phase == 30 && self.hit_player_body()? {
                        if c.split == 0 {
                            view::bind(self.ram, c.view, self.actor, 49, 25)?;
                        }
                        self.bs08_volume(&c, audio)?;
                        self.phase(50)?;
                    }
                    if let Some(index) = track(self.read(ANIMATION)?) {
                        return self.motion_events(index);
                    }
                }
                if self.has(FLAGS, ENDED)? {
                    if self.has(FLAGS, 16)? {
                        actions::release(self.ram, self.actor, false)?;
                    }
                    self.bs08_volume(&c, audio)?;
                    self.bs08_end(54, 0x80100, 32)?;
                }
            }
            _ => {}
        }
        Ok(0)
    }
}
