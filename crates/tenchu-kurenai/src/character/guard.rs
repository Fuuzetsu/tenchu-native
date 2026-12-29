use super::Character;
use crate::{
    combat::Opponent,
    input::{Buttons, CIRCLE},
    math::wrap,
    mission::Mission,
};
use std::f32::consts::FRAC_PI_2;
use tenchu_assets::kurenai::player::EnemyRates;

#[derive(Debug, Default)]
pub struct Guard {
    pub enabled: bool,
    pub duration: i16,
    pub remaining: i16,
    pub cling_duration: i16,
    pub cling: i16,
    pub window: i8,
    pub cooldown: i8,
    pub mode: u16,
    pub rate: f32,
    pub boost: i16,
}

impl Guard {
    pub fn input(&mut self, buttons: Buttons) {
        let pressed = buttons.pressed & CIRCLE != 0;
        if self.cooldown <= 0 {
            if pressed {
                self.window = 6;
                self.cooldown = 26;
            }
        } else {
            if pressed {
                self.cooldown = 26;
            } else {
                self.cooldown -= 1;
            }
            if self.window > 0 {
                self.window -= 1;
            }
        }
    }

    fn broken(&mut self, hit: &Opponent) -> bool {
        self.remaining = self.remaining.wrapping_sub(hit.strike.impact_time);
        if hit.strike.flags & 0x10000 != 0 || self.remaining <= 0 {
            self.remaining = self.duration << 3;
            true
        } else {
            false
        }
    }
}

impl Character {
    pub fn recover(&mut self) {
        if self.action != 0x1d {
            self.guard.remaining = self
                .guard
                .remaining
                .wrapping_add(1)
                .min(self.guard.duration << 3);
        }
        if self.action_flags & 0x400 == 0 {
            self.guard.cling = self
                .guard
                .cling
                .wrapping_add(1)
                .min(self.guard.cling_duration << 3);
        }
    }

    pub fn update_protection(&mut self) {
        if self.damage.invulnerable > 0 {
            self.damage.invulnerable -= 1;
        }
        if self.guard.boost > 0 && self.action_flags & 0x100000 == 0 {
            self.guard.boost -= 1;
        }
    }

    pub(crate) fn ready_to_guard(&self) -> bool {
        (self.action as u32) < 5
            || matches!(self.motion, 0x49 | 0x4b | 0x4d | 0x4f)
            || matches!(self.motion, 0x65..=0x68) && (9000..10000).contains(&self.category)
    }

    fn enemy_guard(
        &mut self,
        mission: &mut Mission,
        rates: &EnemyRates,
        timer: &mut impl FnMut() -> u16,
    ) -> bool {
        if (mission.mode == crate::mission::GameMode::Survival
            && (1000..9000).contains(&self.category))
            || self.flags & 0x8000 == 0
        {
            return false;
        }
        if self.flags & 0x20 != 0 {
            return true;
        }
        let mut chance = 0.0;
        if self.guard.boost > 0 && self.guard.rate > 0.0 {
            let short = self.guard.boost < 30;
            self.guard.boost = 60;
            if short {
                return true;
            }
            match mission.difficulty {
                0 => chance = 10.0,
                1 => chance = 30.0,
                2 => return true,
                _ => (),
            }
        }
        let Some(episode) = u8::try_from(mission.episode)
            .ok()
            .and_then(|id| tenchu_assets::kurenai::episode_index(id).ok())
        else {
            return false;
        };
        let Some(level) = rates.level.get(mission.difficulty as usize) else {
            return false;
        };
        let Some(rate) = rates.episode.get(episode) else {
            return false;
        };
        chance += level.guard * (self.guard.rate + rate.guard);
        mission.random.integer(100, timer()) < (chance as i32)
    }

    pub fn guard_response(
        &mut self,
        source: &Opponent,
        held: u16,
        mission: &mut Mission,
        rates: &EnemyRates,
        timer: &mut impl FnMut() -> u16,
    ) -> u8 {
        if !self.guard.enabled {
            return 0;
        }
        let flags = self.action_flags;
        let human = source.human();
        let reflectable = source.strike.flags & 0x4000000 != 0;
        let special_item = matches!(source.category, 0x2788 | 0x2714);
        if flags & 0x400000000000 != 0 {
            let base = if flags & 0x4000000000000 != 0 { 13 } else { 10 };
            if human {
                return base + 2;
            }
            if !special_item {
                return base + u8::from(reflectable);
            }
        }
        if flags & 0x400000000 != 0 && reflectable {
            return 8;
        }
        let delta = self.stage_position - source.position;
        let angle = wrap(delta.x.atan2(delta.z) - self.rotation.y);
        let frontal = (-FRAC_PI_2..=FRAC_PI_2).contains(&angle);
        if human && (flags & 0x200000 != 0 || flags & 0x1000000000000 != 0 && frontal) {
            return 4;
        }
        if flags & 0x800000000000 != 0 && human && frontal {
            return 6;
        }
        let unblockable = source.strike.flags & 0x20000 != 0;
        if flags & 0x100000 != 0 && !unblockable {
            return 1;
        }
        if human && source.category != 5100 && frontal {
            if flags & 0x100000000 != 0 {
                return 5;
            }
            if flags & 0x800000000 != 0 {
                return 9;
            }
        }
        if !self.ready_to_guard() {
            return 0;
        }
        let blocking = held & CIRCLE != 0;
        if unblockable {
            if self.guard.mode == 1 && !special_item {
                return 13 + u8::from(reflectable);
            }
            return if self.abilities & 0x2000 != 0
                && reflectable
                && blocking
                && self.guard.window > 0
                && frontal
            {
                8
            } else {
                0
            };
        }
        if !frontal {
            return 0;
        }
        if self.control_type != 0 {
            if !self.enemy_guard(mission, rates, timer) {
                return 0;
            }
            return 1 + u8::from(self.guard.broken(source));
        }
        if blocking {
            if self.guard.broken(source) {
                return 2;
            }
            if self.abilities & 0x800 != 0 && self.guard.window > 0 && human {
                return 3;
            }
            return 1;
        }
        u8::from(self.status & 1 != 0 && mission.random.integer(100, timer()) < 20)
    }
}
