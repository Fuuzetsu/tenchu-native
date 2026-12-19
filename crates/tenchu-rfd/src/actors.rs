//! Actor status, event eligibility and mission-local scheduling.
use bytemuck::{Pod, Zeroable};

pub(crate) mod actions;
pub(crate) use actions::{set as set_action, start_item};
pub(crate) mod air;
mod attack;
mod bridge;
pub(crate) mod chain;
pub(crate) mod damage;
mod effects;
pub(crate) mod fall;
pub(crate) mod frame;
mod gauge;
pub(crate) mod grab;
pub(crate) mod guard;
pub(crate) mod health;
pub(crate) mod kick;
pub(crate) mod movement;
pub(crate) mod pickup;
pub(crate) mod pit;
pub(crate) mod player;
pub(crate) mod position;
pub(crate) use gauge::hud;
pub(crate) mod scene;
pub(crate) mod shape;
pub(crate) mod stealth;
mod strikes;
pub(crate) use strikes::{flags, visibility};
pub(crate) mod target;
mod tasks;

pub(crate) fn hero(ram: &crate::host::Memory<'_>, actor: u32) -> tenchu_assets::Result<usize> {
    let kind = ram.read::<u32>(actor + 816)?;
    Ok(match ram.read::<u8>(kind)? {
        1 => 1,
        2 => 2,
        _ => 0,
    })
}

pub(crate) fn actor_damage_category(category: i16) -> bool {
    matches!(category, 1..=4 | 100..=9999)
}

#[derive(Default)]
pub(crate) struct Actors {
    serial: u16,
    pub(crate) swings: Option<[crate::bodies::Swing; 2]>,
    pauses: i16,
    blockers: i16,
    deaths: Option<tasks::Deaths>,
    negative: [tasks::Negative; 2],
}

impl Actors {
    pub(crate) fn allow_events(&mut self) {
        self.blockers = self.blockers.wrapping_sub(1);
    }
}

#[derive(Clone, Copy, Default, Pod, Zeroable)]
#[repr(C)]
struct Condition {
    state: u32,
    combat: u32,
    action: i32,
    health: f32,
    paired: u32,
    revival: u32,
}

impl Condition {
    fn busy(self) -> bool {
        self.state & 0x8c4896d4 != 0 || self.paired != 0
    }

    fn eligibility(self, actors: &Actors) -> u32 {
        if actors.blockers != 0 {
            return 7;
        }
        if self.state & 0x80040 != 0 {
            return 5;
        }
        match self.action {
            78 => 4,
            38..=47 | 52 | 53 | 57 => 5,
            21 => 6,
            _ if actors.pauses != 0 => 8,
            _ if self.health < 1. => {
                if self.combat & 0x10000000 == 0 && self.revival != 0 {
                    4
                } else {
                    2
                }
            }
            _ => 1,
        }
    }

    fn defeat(self) -> (u32, Source) {
        if self.combat & 0x10000000 != 0 {
            return (2, Source::Keep);
        }
        if self.state & 0x8000 != 0 && self.revival == 0 {
            match self.action {
                78 => {}
                80 => return (3, Source::Clear),
                _ => return (2, Source::Attacker),
            }
        }
        (1, Source::Keep)
    }
}

#[derive(PartialEq, Eq)]
#[repr(u32)]
enum Source {
    Keep,
    Clear,
    Attacker,
}

impl Actors {
    pub(crate) fn serial(&mut self) -> u16 {
        self.serial += 1;
        if self.serial >= 50000 {
            self.serial = 0;
        }
        self.serial
    }
}

pub(crate) fn facing(yaw: f32) -> u8 {
    use std::f32::consts::FRAC_PI_4;
    if yaw > -FRAC_PI_4 && yaw < FRAC_PI_4 {
        0
    } else if (FRAC_PI_4..3. * FRAC_PI_4).contains(&yaw) {
        1
    } else if yaw <= -FRAC_PI_4 && yaw > -3. * FRAC_PI_4 {
        3
    } else {
        2
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
struct Opponent {
    flags: u32,
    health: f32,
    has_attacker: u32,
    attacker_category: i32,
    attacker_model: i32,
}

impl Opponent {
    fn pending(&self) -> bool {
        // The source applies ! to flags before masking with ActorReady.
        self.flags != 0
            && self.health < 1.
            && (self.has_attacker == 0
                || (1..=4).contains(&self.attacker_category)
                || self.attacker_model == 71)
    }
}
