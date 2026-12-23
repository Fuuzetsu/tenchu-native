//! Actor status, event eligibility and mission-local scheduling.
pub(crate) use bridge::defeat_state;

pub(crate) mod actions;
pub(crate) use actions::{set as set_action, start_item};
pub(crate) mod air;
mod attack;
mod bridge;
pub(crate) mod chain;
pub(crate) mod damage;
pub(crate) mod effects;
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
mod profiles;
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

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Actors {
    serial: u16,
    pub(crate) swings: Option<[crate::bodies::Swing; crate::arena::SLOTS]>,
    pauses: i16,
    blockers: i16,
    deaths: Option<tasks::Deaths>,
    death_manager: u32,
    negative: [tasks::Negative; 2],
}

impl Actors {
    pub(crate) fn events_blocked(&self) -> bool {
        self.blockers != 0
    }
    pub(crate) fn allow_events(&mut self) {
        self.blockers = self.blockers.wrapping_sub(1);
    }
}

#[derive(Clone, Copy)]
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
        if actors.events_blocked() {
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

pub(crate) fn defeat_pending(
    ram: &crate::host::Memory<'_>,
    actors: u32,
    extra: bool,
) -> tenchu_assets::Result<bool> {
    for slot in if extra { 3..17 } else { 8..14 } {
        let actor = ram.read::<u32>(actors + slot * 4)?;
        // The original tests !flags before masking with ActorReady.
        if actor == 0 || ram.read::<u32>(actor + 796)? == 0 {
            continue;
        }
        if extra && ram.read::<u8>(ram.read(actor + 816)?)? == 111 {
            continue;
        }
        if ram.read::<f32>(actor + 72)? < 1.0 {
            let attacker = ram.read::<u32>(actor + 1168)?;
            if attacker == 0 {
                return Ok(true);
            }
            let category = ram.read::<i16>(attacker + 132)?;
            if (1..=4).contains(&category)
                || extra && category == 10001
                || ram.read::<u16>(attacker + 376)? == 71
            {
                return Ok(true);
            }
        }
    }
    Ok(false)
}
