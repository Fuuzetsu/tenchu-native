//! Awards change the real gauge immediately. An independent task catches
//! the displayed value up one point at a time, even after dismissal.
pub(crate) mod hud;
use super::{Actors, strikes::flags, tasks::Suspension};
use crate::{
    campaign::{self, Hero},
    host::{Memory, op},
    pool::Pool,
    results::Stats,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

const MAX: u16 = 36;
const POINTS: u16 = 4;
const LAST: i16 = 8;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Glyph {
    x: i16,
    y: i16,
    alpha: u8,
    reserved: u8,
    fade: i16,
    spread: i16,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Burst {
    center: [f32; 2],
    corner: [f32; 2],
    speed: [f32; 2],
    alpha: u8,
    reserved: u8,
    fade: i16,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Award {
    points: i16,
    player: i16,
    symbols: i16,
    index: i16,
    interval: i16,
    remaining: i16,
    reserved: i16,
    phase: i16,
    glow: Glyph,
    glyph: Glyph,
    shadow: Glyph,
    padding: i16,
    burst: Burst,
}

impl Award {
    fn begin(&mut self, current: u16, amount: Option<i16>, player: i16, duration: i16) {
        let room = i32::from(MAX) - i32::from(current);
        self.points = amount.map_or(0, |points| i32::from(points).min(room) as i16);
        let total = i32::from(current) + i32::from(self.points);
        self.player = player;
        self.index = (current / POINTS) as i16;
        self.symbols = (total / i32::from(POINTS)) as i16 - self.index;
        self.remaining = if self.symbols == 0 {
            60
        } else {
            duration.wrapping_add((self.symbols - 1).wrapping_mul(10))
        };
        self.reserved = 0;
        self.phase = 0;
    }

    fn start_symbol(&mut self, duration: i16) {
        self.interval = if self.symbols > 1 { 10 } else { duration };
        if self.symbols != 0 {
            self.shadow.alpha = 0;
            self.shadow.fade = 1;
            self.shadow.x = -480;
            self.shadow.y = 80;
            self.burst.center = [1928., 2048.];
            self.burst.corner = [1828., 1908.];
            self.burst.speed = [0.2, 0.];
            self.burst.alpha = 0;
            self.glow.alpha = 120;
            self.glow.fade = -120 / self.interval;
            self.glyph.alpha = 128;
            self.glyph.x = -3200;
            self.glyph.y = -1600;
            self.glyph.spread = 3200;
        }
        self.phase = 1;
    }

    fn step(&mut self, duration: i16) {
        if self.interval == 0 {
            self.symbols = self.symbols.wrapping_sub(1);
            if self.symbols != 0 {
                self.phase = 0;
            }
            if self.index < LAST {
                self.index += 1;
            }
            return;
        }
        if self.symbols == 0 {
            return;
        }
        if self.interval % 2 != 0 {
            if self.interval > 30 {
                self.shadow.x = self.shadow.x.wrapping_add(16);
            }
            if self.shadow.alpha < 112 {
                self.shadow.alpha = self.shadow.alpha.wrapping_add(self.shadow.fade as u8);
            }
        }
        let burst = &mut self.burst;
        if self.phase == 1 && self.interval <= duration - 10 {
            burst.alpha = 48;
            burst.fade = 1;
            self.phase = 2;
        } else if self.phase == 2 {
            burst.speed[0] += 0.01;
            burst.center[0] += burst.speed[0];
            burst.center[1] += burst.speed[1];
            burst.corner[0] -= burst.speed[0] * 4.;
            burst.corner[1] -= burst.speed[1] * 2.;
            if self.interval % 2 != 0 && i16::from(burst.alpha) >= burst.fade {
                burst.alpha = burst.alpha.wrapping_sub(burst.fade as u8);
            }
        }
        self.glow.alpha = self.glow.alpha.wrapping_add(self.glow.fade as u8);
        if self.glyph.x < 0 {
            self.glyph.x += 320;
        }
        if self.glyph.y < 0 {
            self.glyph.y += 160;
        }
        if self.glyph.spread > 0 {
            self.glyph.spread -= 320;
        }
    }

    fn after_draw(&mut self) {
        if self.interval != 0 {
            self.interval = self.interval.wrapping_sub(1);
        }
        if self.remaining != 0 {
            self.remaining = self.remaining.wrapping_sub(1);
        }
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Change {
    player: i16,
    offset: i16,
    alpha: u8,
    reserved: u8,
    frames: i16,
    phase: i16,
}

impl Change {
    fn step(&mut self, raising: bool, stats: &mut Stats) -> Option<i32> {
        match self.phase {
            0 => {
                self.frames = if raising { 5 } else { 3 };
                if raising {
                    self.offset = self.frames * 10 + 12;
                    self.alpha = 0;
                }
                self.phase = 1;
            }
            1 => {
                if raising {
                    self.offset = self.offset.wrapping_sub(10);
                    self.alpha = self.alpha.wrapping_add(4);
                }
                if self.frames != 0 {
                    self.frames = self.frames.wrapping_sub(1);
                } else {
                    self.phase = 0;
                    if raising {
                        stats.displayed_gauge += 1;
                    } else {
                        stats.displayed_gauge -= 1;
                        let value = stats.displayed_gauge;
                        if value.is_multiple_of(POINTS) && value > stats.stealth_gauge {
                            return Some(i32::from(value / POINTS) - 1);
                        }
                    }
                }
            }
            _ => {}
        }
        None
    }
}

const START_SYMBOL: u32 = 1;
const DRAW: u32 = 2;
const SKILL: u32 = 3;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(super) struct World {
    pub(super) stats: u32,
    pub(super) skills: [u16; 2],
    timer: u32,
    pub(super) stage: i32,
    pub(super) flags: u32,
    pub(super) end: u32,
    award: [u32; 2],
    increase: [u32; 2],
    decrease: [u32; 2],
    fragments: [u32; 2],
    demo: u32,
}

impl World {
    fn duration(&self) -> i16 {
        if self.flags & 0x08000000 != 0 {
            100
        } else {
            120
        }
    }

    fn disabled(&self) -> bool {
        self.flags & 0x04000000 != 0 || matches!(self.stage, 10..=15 | 20..=27)
    }

    fn record(&self, player: i16) -> Result<u32> {
        if !(0..2).contains(&player) {
            return Err("Invalid RFD gauge player".into());
        }
        Ok(self.stats + player as u32 * size_of::<Stats>() as u32)
    }

    fn scatter(
        &self,
        ram: &mut Memory<'_>,
        tasks: &mut Tasks,
        pool: &mut Pool,
        index: i32,
    ) -> Result<()> {
        let task = tasks.schedule(
            ram,
            pool,
            Spec {
                callback: self.fragments[0],
                alternate: self.fragments[1],
                priority: 23000,
                size: 1092,
                label: *b"SSGf",
                group: 3,
            },
        )?;
        if task != 0 {
            ram.write(task + 32, bytes_of(&[(index * 20 + 36) as f32, 348.]))?;
            ram.write(task + 1030, bytes_of(&35i16))?;
        }
        Ok(())
    }

    fn change(
        &self,
        ram: &mut Memory<'_>,
        tasks: &mut Tasks,
        pool: &mut Pool,
        player: i16,
        amount: i16,
        raising: bool,
    ) -> Result<u32> {
        let address = self.record(player)?;
        let mut stats: Stats = ram.read(address)?;
        if !raising && (self.disabled() || stats.stealth_gauge == 0) {
            return Ok(0);
        }
        let ([callback, alternate], label) = if raising {
            (self.increase, *b"SSpl")
        } else {
            (self.decrease, *b"SSmn")
        };
        let task = tasks.schedule(
            ram,
            pool,
            Spec {
                callback,
                alternate,
                label,
                priority: 23000,
                size: 44,
                group: 3,
            },
        )?;
        if task != 0 {
            stats.stealth_gauge = if raising {
                (i32::from(stats.stealth_gauge) + i32::from(amount)).min(i32::from(MAX)) as u16
            } else if amount <= 0 {
                0
            } else {
                stats.stealth_gauge.saturating_sub(amount as u16)
            };
            ram.write(address, bytes_of(&stats))?;
            ram.write(task + 32, bytes_of(&player))?;
            ram.write(task + 40, &[0; 2])?;
            if !raising {
                let displayed = stats.displayed_gauge;
                let index =
                    i32::from(displayed / POINTS) - i32::from(displayed.is_multiple_of(POINTS));
                self.scatter(ram, tasks, pool, index)?;
            }
        }
        Ok(task)
    }

    fn step_change(
        &self,
        ram: &mut Memory<'_>,
        tasks: &mut Tasks,
        pool: &mut Pool,
        task: u32,
        raising: bool,
    ) -> Result<u32> {
        let mut change: Change = ram.read(task + 32)?;
        let address = self.record(change.player)?;
        let mut stats: Stats = ram.read(address)?;
        let done = if raising {
            stats.displayed_gauge >= stats.stealth_gauge
        } else {
            stats.displayed_gauge <= stats.stealth_gauge
        };
        if self.end != 0 || done {
            Tasks::destroy(ram, task)?;
            return Ok(0);
        }
        let scatter = change.step(raising, &mut stats);
        ram.write(task + 32, bytes_of(&change))?;
        ram.write(address, bytes_of(&stats))?;
        if let Some(index) = scatter {
            self.scatter(ram, tasks, pool, index)?;
        }
        Ok(u32::from(raising))
    }
}

impl Actors {
    pub(super) fn award(
        &mut self,
        ram: &mut Memory<'_>,
        tasks: &mut Tasks,
        pool: &mut Pool,
        world: &World,
        amount: i16,
        player: i16,
    ) -> Result<()> {
        if world.disabled() {
            return Ok(());
        }
        let current = ram.read::<Stats>(world.record(player)?)?.stealth_gauge;
        let task = tasks.schedule(
            ram,
            pool,
            Spec {
                callback: world.award[0],
                alternate: world.award[1],
                priority: 0,
                size: 108,
                label: *b"SSge",
                group: 3,
            },
        )?;
        if task != 0 {
            let mut award: Award = ram.read(task + 32)?;
            let allowed = world.stage != 17
                && ram.read::<Stats>(world.stats)?.character != Hero::Tesshu as u16;
            award.begin(current, allowed.then_some(amount), player, world.duration());
            ram.write(task + 32, bytes_of(&award))?;
            if world.change(ram, tasks, pool, player, award.points, true)? != 0 {
                self.blockers = self.blockers.wrapping_add(1);
            }
            if self.pause() == Suspension::Pause {
                tasks.suspend_actors(1);
            }
            flags(ram, world.timer, 0, 1)?;
        }
        Ok(())
    }

    fn step_award(
        &mut self,
        ram: &mut Memory<'_>,
        tasks: &mut Tasks,
        pool: &mut Pool,
        world: &World,
        [task, released, resume]: [u32; 3],
    ) -> Result<u32> {
        let mut award: Award = ram.read(task + 32)?;
        let done = world.end != 0 || award.remaining == 0 || released & 0x200 != 0;
        if resume == 0 && done {
            if self.resume() == Suspension::Resume {
                tasks.suspend_actors(0);
            }
            flags(ram, world.timer, 1, 0)?;
            let stats = ram.read::<Stats>(world.record(award.player)?)?;
            if stats.stealth_gauge == MAX {
                let skill = Hero::ALL
                    .get(stats.character as usize)
                    .map_or(0, |&hero| campaign::reward(hero, world.stage as u8));
                if world.skills[award.player as usize] & skill == 0 && world.stage != 28 {
                    let demo = tasks.schedule(
                        ram,
                        pool,
                        Spec {
                            callback: world.demo,
                            alternate: 0,
                            priority: 0,
                            size: 44,
                            label: *b"SSDe",
                            group: 3,
                        },
                    )?;
                    if demo != 0 {
                        self.blockers = self.blockers.wrapping_add(1);
                        flags(ram, world.timer, 0, 1)?;
                        return Ok(SKILL);
                    }
                }
            }
        }
        // The skill task blocks events before the award releases its own block.
        if done || resume == SKILL {
            self.allow_events();
            Tasks::destroy(ram, task)?;
            return Ok(0);
        }
        let action = if resume == DRAW {
            award.after_draw();
            0
        } else if award.phase == 0 {
            if resume != START_SYMBOL {
                return Ok(START_SYMBOL);
            }
            award.start_symbol(world.duration());
            DRAW
        } else {
            award.step(world.duration());
            DRAW
        };
        ram.write(task + 32, bytes_of(&award))?;
        Ok(action)
    }

    pub(crate) fn gauge(
        &mut self,
        ram: &mut Memory<'_>,
        tasks: &mut Tasks,
        pool: &mut Pool,
        service: u32,
        [context, a, b, resume]: [u32; 4],
    ) -> Result<u32> {
        let world: World = ram.read(context)?;
        match service {
            op::CreateGauge => return world.meter(ram, tasks, pool, a as i16, b, resume),
            op::AwardGauge => self.award(ram, tasks, pool, &world, a as i16, b as i16)?,
            op::LowerGauge => return world.change(ram, tasks, pool, b as i16, a as i16, false),
            op::StepAward => return self.step_award(ram, tasks, pool, &world, [a, b, resume]),
            op::StepIncrease | op::StepDecrease => {
                return world.step_change(ram, tasks, pool, a, service == op::StepIncrease);
            }
            _ => unreachable!(),
        }
        Ok(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_counter_changes_one_tick_after_the_animation_reaches_zero() {
        let mut change = Change::zeroed();
        let mut stats = Stats::default();
        for tick in 1..=63 {
            assert_eq!(change.step(true, &mut stats), None);
            assert_eq!(stats.displayed_gauge, tick / 7);
        }
        assert_eq!((change.offset, change.alpha), (2, 24));

        stats.stealth_gauge = 4;
        for tick in 1..=25 {
            // Scatter the second symbol at 8. The first survives at 4.
            let scatter = change.step(false, &mut stats);
            assert_eq!(scatter, (tick == 5).then_some(1));
            assert_eq!(stats.displayed_gauge, 9 - tick / 5);
        }
    }

    #[test]
    fn extra_symbols_spend_one_frame_changing_index() {
        let mut award = Award::zeroed();
        award.begin(30, Some(12), 0, 100);
        assert_eq!((award.points, award.symbols, award.remaining), (6, 2, 110));
        award.start_symbol(100);
        award.after_draw();
        for _ in 1..10 {
            award.step(100);
            award.after_draw();
        }
        assert_eq!((award.index, award.interval, award.glow.alpha), (7, 0, 12));
        award.step(100);
        award.after_draw();
        assert_eq!((award.index, award.phase, award.remaining), (8, 0, 99));
        award.start_symbol(100);
        award.after_draw();
        for _ in 1..=10 {
            award.step(100);
            award.after_draw();
        }
        assert_eq!((award.burst.alpha, award.glow.alpha), (48, 110));
        assert_eq!(
            (award.glyph.x, award.glyph.y, award.glyph.spread),
            (0, 0, 0)
        );
        assert_eq!((award.shadow.x, award.shadow.alpha), (-400, 5));
    }

    #[test]
    fn partial_symbol_and_disabled_points_have_a_fixed_pause_at_both_rates() {
        for duration in [100, 120] {
            for amount in [Some(2), None] {
                let mut award = Award::zeroed();
                award.begin(5, amount, 0, duration);
                assert_eq!((award.symbols, award.remaining), (0, 60));
                assert_eq!(award.points, amount.unwrap_or(0));
            }
        }
    }
}
