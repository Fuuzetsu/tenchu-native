//! Mission evaluation. One record holds the best score/time pair across
//! all layouts. Rank and availability are tracked separately per layout.
use crate::{
    campaign::Hero,
    save::{Progress, Record},
};
use bytemuck::{Pod, Zeroable};

// The four shorts at 0x46, 0x4a, 0x4c and 0x4e have different uses in
// each mode. Stage 20 uses all four to remember the previous counters.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
struct Objective {
    done: i32,
    time: i32,
    phase: i16,
    first: i16,
    enabled: i16,
    second: i16,
    flash: i16,
    total: i16,
}

// The mission controller consumes the same finish bits on both match types.
pub(crate) const REMATCH: u16 = 10;
pub(crate) const CHANGE_MATCH: u16 = 18;
pub(crate) const LEAVE_MATCH: u16 = 34;

pub(crate) mod banner;
mod bridge;
pub(crate) mod clear;
pub(crate) mod coop;
pub(crate) mod credits;
mod display;
pub(crate) mod lesson;
mod versus;
pub(crate) use bridge::{Screen, request};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Stats {
    time: u32,
    pub(crate) funds: u32,
    pub(crate) stealth_kills: u16,
    pub(crate) kills: u16,
    pub(crate) innocents: u16,
    sightings: u16,
    pub(crate) character: u16,
    pub(crate) stealth_gauge: u16,
    pub(crate) displayed_gauge: u16,
    pub(crate) score_codes: u16,
    continues: u16,
    reserved: u16,
}

#[derive(Clone, Copy, Default, Pod, Zeroable, Debug)]
#[repr(C)]
struct Score {
    stealth: i32,
    innocent: i32,
    kills: i32,
    stealth_kills: i32,
    total: i32,
    time: i32,
}

impl Stats {
    pub(crate) fn begin(
        ram: &mut crate::host::Memory<'_>,
        address: u32,
    ) -> tenchu_assets::Result<()> {
        let previous = ram.read::<Self>(address)?;
        let current = Self {
            character: previous.character,
            funds: previous.funds,
            reserved: previous.reserved,
            ..Self::default()
        };
        ram.write(address, bytemuck::bytes_of(&current))
    }

    pub(crate) fn total(self) -> i32 {
        self.score().total
    }

    fn score(self) -> Score {
        let spotted = i32::from(self.sightings);
        let bonus = (450 - (spotted * 30 + if spotted != 0 { 150 } else { 0 })).max(0);
        let codes = i32::from(self.score_codes) * 100;
        let penalty = if self.continues > 0 { -200 } else { 0 };
        let innocent = i32::from(self.innocents) * -50;
        let kills = i32::from(self.kills) * 5;
        let stealth_kills = i32::from(self.stealth_kills) * 20;
        Score {
            stealth: codes + bonus + penalty,
            innocent,
            kills,
            stealth_kills,
            total: bonus + innocent + kills + stealth_kills + codes + penalty,
            time: (self.time as i32).min(359994),
        }
    }
}

impl Score {
    fn rank(self) -> i8 {
        match self.total {
            ..100 => 1,
            100..250 => 2,
            250..350 => 3,
            350..450 => 4,
            _ => 5,
        }
    }

    fn record(self, record: &mut Record, layout: usize) {
        record.cleared = 1;
        record.rank[layout] = record.rank[layout].max(self.rank());
        if self.total > record.score || self.total == record.score && self.time < record.time {
            record.score = self.total;
            record.time = self.time;
        }
    }
}

const UNLOCK_THROUGH: [[i8; 20]; 3] = [
    [
        -1, -1, -1, 0, 0, 1, 2, 2, 6, 10, 9, 9, -1, 5, 11, 12, -1, -1, 7, -1,
    ],
    [
        -1, -1, -1, 0, 1, 2, 9, 9, 7, 10, 10, 8, -1, 8, 11, 12, -1, -1, 4, -1,
    ],
    [-1; 20],
];

impl Progress {
    fn unlock(
        &mut self,
        hero: Hero,
        mission: usize,
        layout: usize,
        difficulty: i8,
        flags: &mut u16,
    ) {
        let open = |rank: &mut i8| *rank = (*rank).max(0);
        let hero = hero as usize;
        let end = Hero::ALL[hero].story().len() - 1;
        let records = &mut self.missions[hero];
        if mission < end {
            open(&mut records[mission + 1].rank[0]);
        }
        if layout < 2 {
            open(&mut records[mission].rank[layout + 1]);
        }
        let consecutive = records[..10].iter().take_while(|r| r.cleared != 0).count();
        for index in 1..=consecutive / 2 {
            open(&mut self.extra[index].rank[0]);
        }
        let through = |row: &[Record]| row.iter().all(|r| r.cleared != 0);
        let both = through(&self.missions[0][..12]) && through(&self.missions[1][..12]);
        if mission == end && matches!(difficulty, 1 | 2) && both && through(&self.missions[2][..8])
        {
            open(&mut self.missions[0][12].rank[0]);
        }
        if Hero::ALL.iter().all(|&h| {
            self.missions[h as usize][..h.story().len()]
                .iter()
                .all(|r| r.rank.into_iter().any(|rank| rank >= 4))
        }) {
            *flags |= 1;
        }
        for (bit, &last) in UNLOCK_THROUGH[hero].iter().enumerate().skip(2) {
            let unlocked = match bit {
                2 => both,
                12 => self.missions[2][3].cleared != 0,
                15 => self.missions[0][12].cleared != 0,
                16 | 17 => self.missions[bit - 16][..12]
                    .iter()
                    .all(|r| r.rank.contains(&5)),
                19 => self.missions[2][2].cleared != 0,
                _ => last >= 0 && through(&self.missions[hero][..=last as usize]),
            };
            if unlocked {
                self.unlocks |= 1 << bit;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_sighting_and_best_time_tiebreak() {
        let mut stats = Stats {
            time: 480000,
            ..Default::default()
        };
        let mut record = Progress::default().missions[0][0];
        let clear = stats.score();
        assert_eq!((clear.rank(), clear.total, clear.time), (5, 450, 359994));
        clear.record(&mut record, 0);
        stats.sightings = 1;
        stats.time = 5300;
        let spotted = stats.score();
        assert_eq!((spotted.rank(), spotted.total), (3, 270));
        spotted.record(&mut record, 1);
        assert_eq!(record.time, 359994);
        stats.stealth_kills = 9;
        stats.score().record(&mut record, 2);
        assert_eq!(record.rank, [5, 3, 5]);
        assert_eq!(record.time, 5300);
        stats.continues = 3;
        assert_eq!(stats.score().total, 250);
    }

    #[test]
    fn campaign_unlocks_require_contiguous_clears_and_per_mission_ranks() {
        let mut p = Progress::default();
        let mut flags = 0;
        for hero in Hero::ALL {
            for index in 0..hero.story().len() {
                let record = &mut p.missions[hero as usize][index];
                record.cleared = 1;
                record.rank[index % 3] = if hero == Hero::Rikimaru { 5 } else { 4 };
            }
        }
        p.missions[1][1].cleared = 0;
        p.missions[1][1].rank[1] = 3;
        p.unlock(Hero::Ayame, 11, 1, 2, &mut flags);
        assert_eq!(flags, 0);
        assert_eq!(p.unlocks & 4, 0);
        assert_eq!(p.extra[1].rank[0], -1);
        p.missions[1][1].cleared = 1;
        p.missions[1][1].rank[1] = 4;
        p.unlock(Hero::Ayame, 11, 1, 0, &mut flags);
        assert_eq!(flags, 1);
        assert_eq!(p.unlocks & 4, 4);
        assert_eq!(p.unlocks & (3 << 16), 1 << 16);
        assert!(p.extra.iter().all(|r| r.rank[0] >= 0));
        assert_eq!(p.missions[0][12].rank[0], -1);
        p.unlock(Hero::Tesshu, 7, 1, 1, &mut flags);
        assert_eq!(p.missions[0][12].rank[0], 0);
    }
}
