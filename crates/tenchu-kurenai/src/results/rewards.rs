use super::{Event, Leaf, Results};
use crate::{input::CIRCLE, items::Rack, random::Random};
use tenchu_assets::{
    Result,
    kurenai::save::{ResultTables, Reward},
};

#[derive(Debug, Default)]
pub struct Rewards {
    pub active: bool,
    /// Restocks, new supplies, special items, first-time Kaiden bonus.
    pub groups: [Vec<Reward>; 4],
    pub shown: [usize; 4],
    pub group: usize,
    pub(super) draw_group: usize,
    pub(super) draw_shown: [usize; 4],
    pub panel_offset: [f32; 4],
    pub leaves: Vec<Leaf>,
    banner_delay: u8,
    reveal_delay: u8,
    reveal_timer: u16,
    step: u8,
}

fn draw_slot(
    rng: &mut Random,
    timer: &mut impl FnMut() -> u16,
    used: &mut u16,
    n: i32,
) -> Result<Option<usize>> {
    // A frozen diagnostic timer and a zero seed could reject forever. Refuse
    // that input after a full low-word period instead of substituting a prize.
    for _ in 0..=u16::MAX {
        let slot = rng.integer(n, timer()) as usize;
        let bit = 1 << slot;
        if *used & bit == 0 {
            *used |= bit;
            return Ok(Some(slot));
        }
        if *used == u16::MAX {
            return Ok(None);
        }
    }
    Err("Kurenai reward draw stalled".into())
}

impl Rewards {
    pub fn awaiting_input(&self) -> bool {
        self.active && self.step == 2
    }

    fn give(&mut self, rack: &mut Rack, group: usize, supply: Reward) -> Result<()> {
        rack.add(supply.item, supply.count)?;
        self.groups[group].push(supply);
        Ok(())
    }

    fn animate(&mut self, events: &mut Vec<Event>) -> bool {
        self.panel_offset[0] = (self.panel_offset[0] + 12.8).min(0.);
        self.panel_offset[1] = (self.panel_offset[1] - 12.8).max(0.);
        if self.banner_delay > 0 {
            self.banner_delay -= 1;
        } else {
            self.panel_offset[2] = (self.panel_offset[2] + 53.333332).min(0.);
            self.panel_offset[3] = (self.panel_offset[3] - 53.333332).max(0.);
        }
        let mut spawn = false;
        if self.reveal_delay > 0 {
            self.reveal_delay -= 1;
            spawn = self.reveal_delay == 0;
        }
        self.draw_group = self.group;
        self.draw_shown = self.shown;
        if self.reveal_delay == 0 {
            if self.group == 3 {
                self.shown[3] = self.groups[3].len();
                if self.step == 1 {
                    self.step = 2;
                }
            } else {
                self.reveal_timer += 1;
                if self.reveal_timer & 7 == 0 {
                    let group = self.group;
                    if self.shown[group] < self.groups[group].len() {
                        self.shown[group] += 1;
                        events.push(Event::Sound(21, 2));
                    } else {
                        self.group += 1;
                        if self.group == 3 && !self.groups[3].is_empty() {
                            events.push(Event::Sound(20, 2));
                        }
                    }
                }
            }
        }
        spawn
    }
}

impl Results {
    fn distribute(&mut self, tables: &ResultTables, timer: &mut impl FnMut() -> u16) -> Result<()> {
        let hero = &tables.heroes[self.hero as usize];
        let rank = self.score.rank() as usize;
        let counts = tables.counts[rank];
        for (i, group) in hero.normal.iter().enumerate() {
            let mut used = 0;
            for _ in 0..counts[i] {
                let n = if i == 0 { 5 } else { 4 };
                let slot = draw_slot(&mut self.random, timer, &mut used, n)?
                    .ok_or("Invalid Kurenai normal reward count")?;
                let supply = group[slot];
                let kind = usize::from(!self.rack.acquired(supply.item));
                self.rewards.give(&mut self.rack, kind, supply)?;
            }
        }
        let mut used = 0;
        for _ in 0..counts[3] {
            // Ineligible special items still consume a bit. Once exhausted
            // the search makes one unsuccessful draw per remaining prize.
            while let Some(slot) = draw_slot(&mut self.random, timer, &mut used, 16)? {
                let special = hero.special[slot];
                let eligible = match special.condition {
                    0 => self.rack.acquired(special.item),
                    1 => true,
                    2 => self.rack.get(special.item) == Some(0),
                    _ => false,
                };
                if eligible {
                    self.rewards.give(&mut self.rack, 2, special)?;
                    break;
                }
                if used == u16::MAX {
                    break;
                }
            }
        }
        if rank == 4 {
            let bonus = hero.kaiden[self.episode as usize];
            if !self.rack.acquired(bonus.item) {
                self.rewards.give(&mut self.rack, 3, bonus)?;
            }
        }
        Ok(())
    }

    pub(super) fn tick_rewards(
        &mut self,
        tables: &ResultTables,
        pressed: u16,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if self.rewards.step == 0 {
            self.distribute(tables, timer)?;
        }
        let r = &mut self.rewards;
        match r.step {
            0 => {
                r.panel_offset = [-255., 256., -640., 640.];
                r.banner_delay = 20;
                r.reveal_delay = 45;
                r.step = 1;
            }
            1 if pressed & CIRCLE != 0 => {
                r.shown = r.groups.each_ref().map(Vec::len);
                r.group = 3;
                r.panel_offset = [0.; 4];
                r.banner_delay = 0;
                r.reveal_delay = 0;
                self.child = 3;
                self.events.push(Event::Sound(22, 2));
            }
            2 if pressed & CIRCLE != 0 => {
                self.events.push(Event::Sound(22, 2));
                self.fade.start(30, 0x40000000, 0);
                r.step = 3;
            }
            3 if self.fade.finished() => {
                r.leaves.clear();
                self.child = 4;
                r.active = false;
                return Ok(());
            }
            _ => (),
        }
        if r.animate(&mut self.events) {
            self.child = 3;
            r.leaves = (0..60)
                .map(|_| Leaf::new(self.random.integer(180, timer()) + 1))
                .collect();
        } else {
            for leaf in &mut r.leaves {
                leaf.tick(&mut self.random, timer);
            }
        }
        Ok(())
    }
}
