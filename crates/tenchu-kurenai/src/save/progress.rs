use super::{Progress, Save};
use crate::{
    items::Selection,
    mission::{GameMode, Mission},
    score::MissionResult,
};
use tenchu_assets::{
    Result,
    kurenai::{player::Hero, save::Tables},
};

// The last entry bounds the second ending of mission 12.
const FIRST: [u8; 13] = [0, 1, 3, 5, 6, 7, 9, 11, 12, 13, 15, 16, 18];

pub fn mission_number(episode: u8) -> u8 {
    if episode >= 18 {
        return 0;
    }
    FIRST.partition_point(|&first| first <= episode) as u8
}

pub fn first_episode(mission: u8) -> Option<u8> {
    (1..=12)
        .contains(&mission)
        .then(|| FIRST[mission as usize - 1])
}

fn unlock(flag: &mut i8) -> bool {
    let locked = *flag == -1;
    if locked {
        *flag = 0;
    }
    locked
}

fn view(flag: &mut i8) -> bool {
    if *flag == 0 {
        *flag = 1;
    }
    *flag != -1
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Extras {
    pub survival: bool,
    pub costumes: bool,
}

impl Save {
    pub fn apply(&self, mission: &mut Mission) {
        mission.stealth.enabled = self.settings.stealth_kills;
        mission.particles.no_blood = self.settings.restriction() == 4;
        mission.boss_status = self.game.bosses.map(|boss| boss.status as i8);
        mission.cutscene_unlock = self.game.cutscenes;
        mission.costumes = std::array::from_fn(|i| self.game.characters[i].selected_costume as u8);
    }
}

impl Progress {
    /// Boss introductions and completed scenes are independent of mission results.
    pub fn collect(&mut self, mission: &Mission) {
        for (boss, status) in self.bosses.iter_mut().zip(mission.boss_status) {
            if boss.status == -1 {
                boss.status = status.into();
            }
        }
        for (scene, status) in self.cutscenes.iter_mut().zip(mission.cutscene_unlock) {
            if *scene == -1 {
                *scene = status;
            }
        }
    }

    pub fn title_enabled(&self, index: usize) -> bool {
        match index {
            0 | 2 | 4 | 5 => true,
            1 => self.missions[0].available == 1,
            3 => self.bosses[0].status != -1,
            _ => false,
        }
    }

    pub fn last_mission(&self, mode: GameMode) -> u8 {
        let required = i16::from(mode != GameMode::Story);
        self.missions
            .iter()
            .rposition(|m| m.available >= required)
            .map_or(0, |i| mission_number(i as u8))
    }

    pub fn max_layout(&self, episode: u8) -> i16 {
        match self.missions.get(episode as usize) {
            None => -1,
            Some(_) if self.missions.iter().all(|m| m.available == 1) => 2,
            Some(m) => m.available,
        }
    }

    pub fn narration(&mut self, episode: u8) {
        if episode < 18 {
            unlock(&mut self.movies[mission_number(episode) as usize]);
        }
    }

    pub fn preview(&mut self, episode: u8) {
        if (1..=17).contains(&episode) {
            unlock(&mut self.movies[episode as usize + 12]);
        }
    }

    pub fn staff_roll(&mut self) {
        unlock(&mut self.movies[30]);
    }

    pub fn view_movie(&mut self, tables: &Tables, page: usize) -> Option<i16> {
        let &code = tables.movie_codes.get(page)?;
        view(&mut self.movies[page]).then_some(code)
    }

    pub fn view_gallery(&mut self, page: usize) -> bool {
        page < 20 && view(&mut self.gallery[page])
    }

    pub fn view_cutscene(&mut self, tables: &Tables, page: usize) -> Option<u8> {
        let &index = tables.cutscene_codes.get(page)?;
        if self.cutscenes[index as usize] == -1 {
            return None;
        }
        // extraCutScene reads the menu index before writing the mapped scene.
        if self.cutscenes[page] == 0 {
            self.cutscenes[index as usize] = 1;
        }
        Some(index)
    }

    pub fn select_costume(&mut self, hero: Hero, costume: u8) -> bool {
        let c = &mut self.characters[hero as usize];
        if costume > 3
            || (hero == Hero::Rin && costume > 1)
            || !view(&mut c.costumes[costume as usize])
        {
            return false;
        }
        c.selected_costume = costume.into();
        true
    }

    pub fn costumes(&self) -> [u8; 2] {
        self.characters
            .each_ref()
            .map(|c| Selection::default().costume(GameMode::Story, c.selected_costume as u8, 0))
    }

    pub fn complete_lesson(&mut self, lesson: usize) -> bool {
        if let Some(done) = self.tutorial.get_mut(lesson)
            && *done == 0
        {
            *done = 1;
            true
        } else {
            false
        }
    }

    /// The return to lesson selection checks only Rin's Utusemi stock.
    pub fn tutorial_reward(&mut self) -> bool {
        if self.tutorial.contains(&0) || self.characters[0].stock[36] != -1 {
            return false;
        }
        for c in &mut self.characters {
            c.stock[36] = 1;
        }
        true
    }

    fn story_cleared(&self, min_difficulty: usize) -> bool {
        FIRST.windows(2).all(|pair| {
            (pair[0]..pair[1]).any(|episode| {
                let hero = Hero::for_episode(episode).unwrap();
                self.missions[episode as usize].rank[hero as usize][0][min_difficulty..]
                    .iter()
                    .any(|&rank| rank != -1)
            })
        })
    }

    fn excess_points(&self) -> i32 {
        self.characters
            .iter()
            .map(|c| c.points.wrapping_sub(550).max(0))
            .fold(0, i32::wrapping_add)
    }

    pub fn check_survival(&mut self) -> bool {
        let survival = self.story_cleared(1);
        if survival {
            for stage in &mut self.survival[1..] {
                if stage.status == -1 {
                    stage.status = 0;
                }
            }
            if self.survival[1..].iter().all(|s| s.status == 1) && self.survival[0].status == -1 {
                self.survival[0].status = 0;
            }
        }

        survival
    }

    pub fn extras(&mut self) -> Extras {
        let survival = self.check_survival();
        let cleared = self.story_cleared(0);
        if cleared {
            for c in &mut self.characters {
                unlock(&mut c.costumes[1]);
            }
        }
        let total = self.excess_points();
        let ayame = &mut self.characters[1].costumes;
        if total >= 450 {
            unlock(&mut ayame[2]);
        }
        if total >= 500 {
            unlock(&mut ayame[3]);
        }
        Extras {
            survival,
            costumes: cleared || ayame[2] != -1 || ayame[3] != -1,
        }
    }

    /// checkGalleryRelease also reports already enabled modes and costumes.
    pub fn check_gallery(&mut self, tables: &Tables) -> bool {
        let extras = self.extras();
        let movie = self.check_movie();
        let pictures = self.check_pictures(tables);
        extras.survival || extras.costumes || movie || pictures
    }

    pub(crate) fn check_movie(&mut self) -> bool {
        let complete = self.missions.iter().all(|m| {
            m.rank
                .iter()
                .flatten()
                .all(|row| row.iter().any(|&rank| rank != -1))
        });
        complete && unlock(&mut self.movies[31])
    }

    pub(crate) fn check_pictures(&mut self, tables: &Tables) -> bool {
        let mut released = false;
        for [boss, image] in tables.boss_gallery {
            if self.bosses[boss as usize].status != -1 {
                released |= unlock(&mut self.gallery[image as usize]);
            }
        }
        let count = (self.excess_points() / 50).clamp(0, 8) as usize;
        for flag in &mut self.gallery[11..11 + count] {
            released |= unlock(flag);
        }
        if self.story_cleared(0) {
            released |= unlock(&mut self.gallery[19]);
        }
        released
    }

    /// The options menu recomputes both counters in tenths of a percent.
    pub fn completion(&mut self, tables: &Tables) -> (i32, i32) {
        self.check_gallery(tables);
        let mut done = self.missions.iter().filter(|m| m.available == 1).count();
        self.mission_completion = (done * 1000 / 18) as i32;
        for m in &self.missions {
            done += m
                .rank
                .iter()
                .flatten()
                .flatten()
                .filter(|&&r| r >= 0)
                .count();
        }
        for (c, items) in self.characters.iter().zip(&tables.completion_items) {
            done += (c.unlocks & 0x1fff).count_ones() as usize;
            done += items
                .iter()
                .filter(|&&id| c.stock[id as usize] >= 0)
                .count();
        }
        done += self.gallery[11..19].iter().filter(|&&v| v >= 0).count();
        done += self.characters[1].costumes[2..]
            .iter()
            .filter(|&&v| v >= 0)
            .count();
        done += usize::from(self.survival[0].status >= 0);
        let total = 18 + 18 * 2 * 3 * 3 + 2 * (13 + 9 + 8 + 8) + 8 + 2 + 1;
        self.overall_completion = (done * 1000 / total) as i32;
        (self.mission_completion, self.overall_completion)
    }

    /// Pass the latched destination in Story, and None in All Missions.
    pub fn record(
        &mut self,
        episode: u8,
        hero: Hero,
        layout: u8,
        difficulty: i16,
        score: &MissionResult,
        next: Option<u8>,
    ) -> Result<bool> {
        if layout >= 3
            || !(0..3).contains(&difficulty)
            || next.is_some_and(|n| !matches!(n, 1..=17 | 100))
        {
            return Err("Invalid Kurenai mission result".into());
        }
        let m = self
            .missions
            .get_mut(episode as usize)
            .ok_or("Invalid Kurenai result episode")?;
        m.available = 1;
        let (h, l, d) = (hero as usize, layout as usize, difficulty as usize);
        let [minutes, seconds, tenths] = score.time.map(i32::from);
        let elapsed = minutes * 3600 + seconds * 60 + tenths * 6;
        let total = i32::from(score.total);
        let improved = m.rank[h][l][d] == -1
            || m.score[h][l][d] < total
            || (m.score[h][l][d] == total && elapsed < m.time[h][l][d]);
        if improved {
            m.rank[h][l][d] = score.rank() as i8;
            m.score[h][l][d] = total;
            m.time[h][l][d] = elapsed;
        }
        if let Some(next @ 1..=17) = next {
            let state = &mut self.missions[next as usize].available;
            if *state == -1 {
                *state = 0;
            }
            self.preview(next);
        }
        Ok(improved)
    }
}

fn insert_record(
    values: &mut [i32; 3],
    value: i32,
    beats: impl Fn(i32, i32) -> bool,
) -> Option<usize> {
    let rank = values.iter().position(|&previous| beats(value, previous))?;
    values.copy_within(rank..2, rank + 1);
    values[rank] = value;
    Some(rank)
}

impl Progress {
    /// Ranked practice times are always stored in 60 Hz ticks.
    pub fn record_practice(
        &mut self,
        episode: u8,
        hero: Hero,
        difficulty: i16,
        tenths: u32,
    ) -> Result<Option<usize>> {
        if !(21..=31).contains(&episode) || !(0..=2).contains(&difficulty) || tenths > 359994 {
            return Err("Invalid Kurenai practice record".into());
        }
        let frames = tenths / 10 * 60 + tenths % 10 * 6;
        let row =
            &mut self.bosses[(episode - 21) as usize].times[hero as usize][difficulty as usize];
        Ok(insert_record(row, frames as i32, |time, previous| {
            time < previous
        }))
    }

    /// Ties move past the tied records and can still displace a lower score.
    pub fn record_survival(
        &mut self,
        episode: u8,
        hero: Hero,
        points: i32,
    ) -> Result<Option<usize>> {
        if !(33..=39).contains(&episode) || !(0..=999999).contains(&points) {
            return Err("Invalid Kurenai survival record".into());
        }
        let row = &mut self.survival[(episode - 33) as usize].scores[hero as usize];
        Ok(insert_record(row, points, |score, previous| {
            score > previous
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::score::Score;

    #[test]
    fn branching_stories_use_the_assigned_player_on_layout_zero() {
        let mut p = Progress::default();
        assert_eq!(p.last_mission(GameMode::Story), 1);
        assert_eq!(p.last_mission(GameMode::AllMissions), 0);
        assert!(!p.title_enabled(1));
        for episode in [0, 2, 4, 5, 6, 8, 10, 11, 12, 14, 15, 17] {
            let hero = Hero::for_episode(episode).unwrap();
            let level = if episode == 14 { 0 } else { 1 };
            p.record(episode, hero, 0, level, &Score::default().result(), None)
                .unwrap();
        }
        assert!(p.title_enabled(1));
        assert_eq!(p.max_layout(1), -1);
        assert_eq!(p.max_layout(2), 1);
        assert_eq!(p.last_mission(GameMode::Story), 12);
        assert!(p.extras().costumes);
        assert!(p.select_costume(Hero::Ayame, 1));
        assert_eq!(p.costumes(), [0, 1]);
        p.missions[13].rank[0][1][2] = 4;
        p.missions[13].rank[1][0][2] = 4;
        assert!(!p.extras().survival);
        p.missions[13].rank[0][0][2] = 0;
        assert!(p.extras().survival);
        assert!(p.survival[1..].iter().all(|s| s.status == 0));
        for stage in &mut p.survival[1..] {
            stage.status = 1;
        }
        assert_eq!(p.survival[0].status, -1);
        p.extras();
        assert_eq!(p.survival[0].status, 0);
    }

    #[test]
    fn faster_ties_use_display_tenths_and_unimproved_replays_unlock_branches() {
        let mut p = Progress::default();
        let mut score = Score::default();
        score.exit(121);
        let record = |p: &mut Progress, s: &Score, next| {
            p.record(0, Hero::Ayame, 0, 1, &s.result(), Some(next))
                .unwrap()
        };
        assert!(record(&mut p, &score, 1));
        score.exit(120);
        assert!(!record(&mut p, &score, 2));
        assert_eq!(p.missions[1].available, 0);
        assert_eq!(p.missions[2].available, 0);
        assert_eq!(&p.movies[13..15], &[0, 0]);
        score.exit(119);
        assert!(record(&mut p, &score, 2));
        assert_eq!(p.missions[0].time[1][0][1], 114);
        score.player_damage();
        score.exit(20);
        assert!(!record(&mut p, &score, 1));
        assert_eq!(p.missions[0].time[1][0][1], 114);
        assert_eq!(p.missions[0].score[0][0][1], -1024);
        p.record(17, Hero::Rin, 0, 1, &score.result(), Some(100))
            .unwrap();
        assert_eq!(p.movies[30], -1);
        p.staff_roll();
        assert_eq!(p.movies[30], 0);
    }

    #[test]
    fn lessons_gate_both_rewards_on_rin_and_settings_survive_an_aborted_stage() {
        let mut save = Save::default();
        save.game.characters[1].stock[36] = 3;
        for i in 0..8 {
            assert!(!save.game.tutorial_reward());
            assert!(save.game.complete_lesson(i));
            assert!(!save.game.complete_lesson(i));
        }
        assert!(save.game.tutorial_reward());
        assert!(!save.game.tutorial_reward());
        assert_eq!(save.game.characters.each_ref().map(|c| c.stock[36]), [1, 1]);

        let mut mission = Mission::new(0, 1);
        save.settings.stealth_kills = false;
        save.game.cutscenes[0] = 1;
        save.apply(&mut mission);
        assert!(!mission.stealth.enabled);
        assert_eq!(mission.cutscene_unlock[0], 1);
        mission.boss_status[0] = 0;
        mission.cutscene_unlock[1] = 0;
        save.game.collect(&mission);
        assert_eq!(&save.game.cutscenes[..2], &[1, 0]);
        assert!(save.game.title_enabled(3));
        assert!(!save.game.title_enabled(1));
        assert_eq!(save.game.missions[0].available, 0);
    }

    #[test]
    fn side_rankings_insert_after_ties_and_keep_independent_rows() {
        let mut p = Progress::default();
        let hero = Hero::Ayame;
        for (time, rank) in [(701, 0), (701, 1), (770, 2), (650, 0)] {
            assert_eq!(p.record_practice(22, hero, 2, time).unwrap(), Some(rank));
        }
        assert_eq!(p.bosses[1].times[1][2], [3900, 4206, 4206]);
        assert_eq!(p.record_practice(22, hero, 2, 701).unwrap(), None);
        assert_eq!(p.bosses[1].times[0][2], [359994; 3]);
        assert_eq!(p.record_survival(33, hero, 10).unwrap(), Some(1));
        assert_eq!(p.record_survival(33, hero, 15).unwrap(), Some(0));
        assert_eq!(p.record_survival(33, hero, 10).unwrap(), None);
        assert_eq!(p.survival[0].scores[1], [15, 10, 10]);
        assert_eq!(p.survival[1].scores[1], [10, 5, 1]);
        assert!(p.record_survival(32, hero, 100).is_err());
        assert!(p.record_practice(32, hero, 0, 500).is_err());
    }
}
