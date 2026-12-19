//! Hero attack strings. The current input reader and the reader installed
//! on the next swing are independent, even when the two windows coincide.
use super::sequence::{
    AIM, BLEND, CLIP, CONTINUE, COUNTERS, DELAY, FOLLOWUP, HIT_PLAYER, HOLD, NEXT_PHASE,
    NEXT_READER, NEXT_WINDOW, READER,
};
use super::*;
use crate::actors::chain;

mod solo;

const PRESSED: u32 = 832;
const FRAME: u32 = MODEL + 96;
const SLIDE: u32 = 892;
const OPENING: u16 = 8;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Hooks {
    turns: [u32; 2],
    poll: u32,
    queued: u32,
    rikimaru: [u32; 3],
    alternate: u32,
    weapon: [u32; 2],
    ayame: [u32; 4],
    tesshu: [u32; 2],
    windows: u32,
    scripts: u32,
    layout: u32,
    event: u32,
    grapple: u32,
    fists: u32,
    combo: u32,
    charge: u32,
    upper: u32,
}

impl Hooks {
    fn window(&self, service: u32, phase: u16) -> u32 {
        let base = match service {
            op::AlternateCombo | op::AlternateSecond => 6,
            op::Weapon5Combo | op::Weapon5Second | op::Weapon5Third => 10,
            op::AyameCombo | op::AyameSecond..=op::AyameFinish => 13,
            op::TesshuCombo | op::TesshuSecond | op::TesshuFinish => 20,
            _ => 0,
        };
        self.windows + 6 * (base + u32::from(phase) - 1)
    }
}

impl Player<'_, '_> {
    pub(super) fn hero_input(&mut self, service: u32) -> Result<u32> {
        let [hooks, japanese, _] = self.scene.args;
        let h: Hooks = self.ram.read(hooks)?;
        let idle = self.scene.idle;
        let finishing = matches!(service, op::RikimaruFinish | op::AyameFinish);
        let priority = match service {
            op::AlternateSecond => None,
            op::Weapon5Second | op::Weapon5Third => Some(op::ChainMovement),
            _ if finishing => Some(op::ReadQueuedChain),
            _ => Some(op::ChainAction),
        };
        if let Some(choice) = priority
            && chain::accept(self.ram, self.actor, choice, idle)?
        {
            return Ok(0);
        }
        let directional = |actor: &Self| chain::directional(actor.ram, actor.actor, japanese != 0);
        if (service == op::RikimaruFinish && !directional(self)?)
            || (service == op::AyameFinish && !self.skill(OPENING)?)
            || !self.has(PRESSED, X)?
        {
            return Ok(0);
        }
        let (clip, phase, next) = match service {
            op::RikimaruSecond if directional(self)? => {
                self.write(SLIDE, 8f32)?;
                (122, 4, h.queued)
            }
            op::RikimaruSecond => (118, 2, h.rikimaru[1]),
            op::RikimaruThird if self.skill(OPENING)? && directional(self)? => {
                self.write(SLIDE, 7f32)?;
                (124, 5, h.queued)
            }
            op::RikimaruThird => {
                self.write(SLIDE, 8f32)?;
                (120, 3, h.rikimaru[2])
            }
            op::RikimaruFinish => (126, 6, h.queued),
            op::AlternateSecond => (117, 2, idle),
            op::Weapon5Second => (121, 2, h.weapon[1]),
            op::Weapon5Third => (123, 3, idle),
            op::AyameSecond => (118, 2, h.ayame[1]),
            op::AyameThird if japanese != 0 && directional(self)? => (119, 5, h.queued),
            op::AyameThird => (120, 3, h.ayame[2]),
            op::AyameFourth if directional(self)? => (121, 7, h.queued),
            op::AyameFourth => (122, 4, h.ayame[3]),
            op::AyameFinish if directional(self)? => (124, 6, idle),
            op::AyameFinish => return Ok(0),
            op::TesshuSecond => {
                self.write(SLIDE, 3f32)?;
                (117, 2, h.tesshu[1])
            }
            op::TesshuFinish => {
                // Transfer to action 57 at the window boundary without
                // replacing the current animation or the stored phase.
                self.write(FOLLOWUP, 4u8)?;
                self.write(READER, [h.queued; 2])?;
                self.write(NEXT_WINDOW, h.window(service, 3))?;
                return Ok(0);
            }
            _ => unreachable!(),
        };
        self.write(CLIP, clip)?;
        if !finishing {
            self.write(
                READER,
                if priority == Some(op::ChainAction) {
                    h.poll
                } else {
                    idle
                },
            )?;
        }
        self.write(NEXT_READER, next)?;
        self.write(NEXT_WINDOW, h.window(service, phase))?;
        self.write(NEXT_PHASE, phase)?;
        self.write(FOLLOWUP, CONTINUE)?;
        Ok(0)
    }

    pub(super) fn borrow_strike(&mut self, service: u32) -> Result<u32> {
        // Use the shared animation channel for the whole attack. The equipped
        // weapon's normal and alternate clip tables remain untouched.
        let h: Hooks = self.ram.read(self.scene.args[0])?;
        self.write(820, h.fists)?;
        let (callback, service) = match service {
            op::PlayerRise | op::AlternateDouble => (h.upper, op::UpperStraight),
            _ => (h.combo, op::TesshuCombo),
        };
        self.write(780, callback)?;
        self.fists = true;
        Ok(service)
    }
    fn hero_start(&mut self, service: u32, h: &Hooks) -> Result<u32> {
        self.write(COUNTERS, [0u32; 3])?;
        self.write(DELAY, 0u16)?;
        self.write(HOLD, 0i16)?;
        self.write(AIM, 1u16)?;
        self.write(BLEND, 0i32)?;
        if matches!(service, op::RikimaruCombo | op::TesshuCombo) {
            self.write(COUNTERS + 12, 0u8)?;
            self.write(HIT_PLAYER, 0i16)?;
        }
        self.write(NEXT_WINDOW, h.window(service, 1))?;
        let reverse = matches!(
            service,
            op::RikimaruCombo | op::AyameCombo | op::TesshuCombo
        ) && (if self.has(HELD, RIGHT)? {
            chain::beyond(self.ram, self.actor, chain::REVERSE)?
        } else {
            self.back_special && matches!(self.read::<u32>(812)?, 0 | 5) && self.back_attack()?
        });
        let (clip, reader, script) = match service {
            op::RikimaruCombo if reverse => (117, self.scene.idle, 0),
            op::RikimaruCombo => (116, h.rikimaru[0], 1),
            op::Weapon5Combo => (119, h.weapon[0], 9),
            op::AlternateCombo => (116, h.alternate, 12),
            op::AyameCombo if reverse => (125, self.scene.idle, 21),
            op::AyameCombo => {
                self.write(SLIDE, 8.5f32)?;
                (116, h.ayame[0], 14)
            }
            op::TesshuCombo if reverse => (122, self.scene.idle, 22),
            op::TesshuCombo => {
                self.write(SLIDE, 3f32)?;
                (116, h.tesshu[0], 23)
            }
            _ => unreachable!(),
        };
        self.write(CLIP, clip)?;
        self.write(READER, reader)?;
        Ok(script)
    }

    fn alternate_moves(&self, h: &Hooks) -> Result<bool> {
        Ok(self.scene.args[2] & 1 != 0
            || (self.scene.stage == 4
                && self.ram.read::<u16>(h.layout)? == 0
                && self.ram.read::<i8>(h.event)? >= 2))
    }

    pub(super) fn scaled_slide(&mut self, speed: f32, scale: f32) -> Result<()> {
        self.slide_forward(if self.has(STATE, 0x200)? {
            speed * scale
        } else {
            speed
        })
    }

    pub(super) fn hero_slide(&mut self, first: i32, last: i32, decay: f32) -> Result<()> {
        if (first..=last).contains(&self.read::<i32>(FRAME)?) {
            let speed = self.read::<f32>(SLIDE)?;
            self.scaled_slide(speed, 0.2)?;
            self.write(SLIDE, speed * decay)?;
        }
        Ok(())
    }

    pub(super) fn hero_combo(&mut self, service: u32, resume: u32) -> Result<u32> {
        let hooks = self.scene.args[0];
        let h: Hooks = self.ram.read(hooks)?;
        if resume != 0 {
            if self.assist.is_some() {
                let phase = self.read::<i16>(PHASE)?;
                let opening = if phase == 0 { CLIP } else { ANIMATION };
                if self.read::<i32>(808)? != 60
                    || !target::player(self.ram, self.actor)?
                    || self.read::<f32>(72)? < 1.
                    || (phase <= 1
                        && service != op::Weapon5Combo
                        && self.read::<i32>(opening)? != 116)
                {
                    self.assist = None;
                }
            }
            let result = self.attack_chain(op::AttackChain, resume, h.turns)?;
            if self.fists && self.read::<u32>(808)? == 57 && self.read::<i16>(PHASE)? == 0 {
                self.write(780, h.charge)?;
            }
            return Ok(result);
        }
        let script = match (service, self.read::<i16>(PHASE)?) {
            (_, 0) => Some(self.hero_start(service, &h)?),
            (op::RikimaruCombo, 2) => Some(2),
            (op::RikimaruCombo, 3) => Some(3),
            (op::RikimaruCombo, phase @ (4 | 6)) => {
                let alternate = self.alternate_moves(&h)?;
                if phase == 4 {
                    self.hero_slide(10, 22, 0.93)?;
                    Some(if alternate { 6 } else { 7 })
                } else {
                    self.hero_slide(7, 17, 0.93)?;
                    Some(if alternate { 4 } else { 5 })
                }
            }
            (op::RikimaruCombo, 5) => {
                self.hero_slide(16, 34, 0.94)?;
                Some(8)
            }
            (op::Weapon5Combo, 2) => Some(10),
            (op::Weapon5Combo, 3) => Some(11),
            (op::AlternateCombo, 2) => Some(13),
            (op::AyameCombo, 2) => {
                self.hero_slide(i32::MIN, 16, 0.94)?;
                Some(15)
            }
            (op::AyameCombo, 3) => Some(17),
            (op::AyameCombo, 4) => Some(19),
            (op::AyameCombo, 5) => Some(16),
            (op::AyameCombo, 6) => Some(20),
            (op::AyameCombo, 7) => Some(18),
            (op::TesshuCombo, 1 | 2) => {
                let clip = self.read::<i32>(ANIMATION)?;
                if matches!(clip, 116 | 117) {
                    self.hero_slide(4, 14, 0.9)?;
                }
                (clip == 117).then_some(24)
            }
            _ => None,
        };
        if let Some(index) = script {
            self.write(EVENTS, self.ram.read::<u32>(h.scripts + 4 * index)?)?;
        }
        self.events(self.read(EVENTS)?)
    }
}
