//! Mission counters use the game's HSync counter 2, including its 60-unit seconds.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Score {
    pub elapsed: i32,
    pub detected: i32,
    detection_start: Option<i32>,
    pub enemies: i16,
    pub civilians: i16,
    pub stealth_kills: i16,
    pub combat_kills: i16,
    pub enemy_accidents: i16,
    pub civilian_accidents: i16,
    pub detections: i16,
    pub unjust_kills: i16,
    pub stealth_types: [i16; 12],
    pub continues: i16,
    pub penalty_seconds: i16,
    pub secret: i16,
    pub extra_stealth: i16,
    pub scrolls: [i16; 5],
    no_damage: i8,
    no_kill_or_detection: i8,
    pub undetected: bool,
    pub no_items: bool,
    pub all_stealth: bool,
    pub all_combat: bool,
    pub bonus_400: bool,
    pub boss_kills: i8,
    pub enemy_hits: i8,
}

impl Default for Score {
    fn default() -> Self {
        Self {
            elapsed: 0,
            detected: 0,
            detection_start: None,
            enemies: 0,
            civilians: 0,
            stealth_kills: 0,
            combat_kills: 0,
            enemy_accidents: 0,
            civilian_accidents: 0,
            detections: 0,
            unjust_kills: 0,
            stealth_types: [0; 12],
            continues: 0,
            penalty_seconds: 0,
            secret: 0,
            extra_stealth: 0,
            scrolls: [0; 5],
            no_damage: 1,
            no_kill_or_detection: 1,
            undetected: true,
            no_items: true,
            all_stealth: false,
            all_combat: false,
            bonus_400: false,
            boss_kills: 0,
            enemy_hits: 0,
        }
    }
}

impl Score {
    pub fn scroll(&mut self, kind: usize) {
        if let Some(n) = self.scrolls.get_mut(kind) {
            *n = n.wrapping_add(1);
        } else if kind == 5 {
            // The accepted sixth halfword spans two signed flags.
            let pair = i16::from_le_bytes([self.no_damage as u8, self.no_kill_or_detection as u8]);
            let [a, b] = pair.wrapping_add(1).to_le_bytes();
            self.no_damage = a as i8;
            self.no_kill_or_detection = b as i8;
        }
    }

    pub fn stealth_kill(&mut self, kind: usize) {
        self.no_kill_or_detection = 0;
        self.stealth_kills =
            self.stealth_kills
                .wrapping_add(if matches!(kind, 10 | 11) { 2 } else { 1 });
        self.stealth_types[kind] = self.stealth_types[kind].wrapping_add(1);
        if i32::from(self.enemies)
            == i32::from(self.stealth_kills) + i32::from(self.enemy_accidents)
        {
            self.all_stealth = true;
        }
    }

    pub fn combat_kill(&mut self) {
        self.no_kill_or_detection = 0;
        self.combat_kills = self.combat_kills.wrapping_add(1);
        if self.combat_kills == self.enemies {
            self.all_combat = true;
        }
    }

    pub fn unjust_kill(&mut self) {
        self.no_kill_or_detection = 0;
        self.unjust_kills = self.unjust_kills.wrapping_add(1);
    }

    pub fn player_damage(&mut self) {
        self.no_damage = 0;
    }

    pub fn take_no_damage(&mut self) -> bool {
        if self.no_damage != 0 {
            return true;
        }
        self.no_damage = 1;
        false
    }

    pub fn take_enemy_hits(&mut self) -> i8 {
        std::mem::take(&mut self.enemy_hits)
    }

    pub fn detection(&mut self, cutscene_status: u32) {
        if cutscene_status & 4 == 0 {
            self.detections = self.detections.wrapping_add(1);
            self.undetected = false;
            self.no_kill_or_detection = 0;
        }
    }

    pub fn start_detection(&mut self, ticks: i32, cutscene_status: u32) {
        if cutscene_status & 4 != 0 {
            self.end_detection(ticks);
            return;
        }
        self.detection_start.get_or_insert(ticks);
        self.undetected = false;
        self.no_kill_or_detection = 0;
    }

    fn detected_at(&self, ticks: i32) -> i32 {
        self.detection_start.map_or(self.detected, |start| {
            self.detected.wrapping_add(ticks.wrapping_sub(start))
        })
    }

    fn penalty(ticks: i32) -> i16 {
        (ticks.wrapping_sub(900).max(0) / 60) as i16
    }

    pub fn end_detection(&mut self, ticks: i32) {
        if self.detection_start.is_some() {
            self.detected = self.detected_at(ticks);
            self.detection_start = None;
            self.penalty_seconds = Self::penalty(self.detected);
        }
    }

    pub fn exit(&mut self, ticks: i32) {
        self.elapsed = ticks;
        self.end_detection(ticks);
    }

    pub fn running_total(&mut self, ticks: i32) -> i16 {
        self.elapsed = ticks;
        self.penalty_seconds = Self::penalty(self.detected_at(ticks));
        self.result().total
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct MissionResult {
    pub time: [i16; 3],
    pub detected_time: [i16; 3],
    pub enemies: i16,
    pub enemies_killed: i16,
    pub civilians: i16,
    pub civilians_killed: i16,
    pub stealth_kills: i16,
    pub double_kills: i16,
    pub combat_kills: i16,
    pub detections: i16,
    pub unjust_kills: i16,
    pub continues: i16,
    pub penalty_seconds: i16,
    pub stealth_points: i16,
    pub combat_points: i16,
    pub detection_points: i16,
    pub unjust_points: i16,
    pub stealth_bonus: i16,
    pub continue_penalty: i16,
    pub detection_penalty: i16,
    pub undetected_bonus: i16,
    pub no_damage_bonus: i16,
    pub no_kill_or_detection_bonus: i16,
    pub no_items_bonus: i16,
    pub all_stealth_bonus: i16,
    pub all_combat_bonus: i16,
    pub boss_bonus: i16,
    pub bonus_400: i16,
    pub secret: i16,
    pub bonus: i16,
    pub total: i16,
    pub scrolls: [i16; 5],
}

impl MissionResult {
    pub fn rank(&self) -> u8 {
        match self.total {
            300.. => 4,
            200.. => 3,
            100.. => 2,
            1.. => 1,
            _ => 0,
        }
    }
}

fn display_time(ticks: i32) -> [i16; 3] {
    let minutes = (ticks / 3600) as i16;
    if minutes > 59 {
        [59, 59, 9]
    } else {
        [minutes, (ticks / 60 % 60) as i16, (ticks % 60 / 6) as i16]
    }
}

impl Score {
    pub fn result(&self) -> MissionResult {
        let t = self.stealth_types.map(|n| i32::from(n) * 20);
        let weighted = t[0]
            + (t[0] >> 1)
            + t[1]
            + t[2]
            + t[3]
            + t[4]
            + t[5]
            + t[10]
            + t[11]
            + ((t[6] >> 1) + (t[6] >> 2))
            + (t[7] >> 1)
            + (t[8] >> 1)
            + (t[9] >> 2);
        let double_kills = self.stealth_types[10].wrapping_add(self.stealth_types[11]);
        let mut r = MissionResult {
            time: display_time(self.elapsed),
            detected_time: display_time(self.detected),
            enemies: self.enemies,
            enemies_killed: self
                .stealth_kills
                .wrapping_add(self.combat_kills)
                .wrapping_add(self.enemy_accidents),
            civilians: self.civilians,
            civilians_killed: self.unjust_kills.wrapping_add(self.civilian_accidents),
            stealth_kills: self.stealth_kills,
            double_kills,
            combat_kills: self.combat_kills,
            detections: self.detections,
            unjust_kills: self.unjust_kills,
            continues: self.continues,
            penalty_seconds: self.penalty_seconds.min(999),
            stealth_points: (i32::from(self.stealth_kills) * 20
                + ((i32::from(double_kills) * 20) >> 1)) as i16,
            combat_points: self.combat_kills.wrapping_mul(5),
            detection_points: self.detections.wrapping_mul(-25).max(-300),
            unjust_points: self.unjust_kills.wrapping_mul(-50),
            stealth_bonus: self.extra_stealth.wrapping_add((weighted >> 2) as i16),
            continue_penalty: self.continues.wrapping_mul(-200).max(-999),
            detection_penalty: self.penalty_seconds.wrapping_mul(-2).max(-999),
            undetected_bonus: if self.undetected { 200 } else { 0 },
            no_damage_bonus: if self.no_damage != 0 { 50 } else { 0 },
            no_kill_or_detection_bonus: if self.no_kill_or_detection != 0 {
                100
            } else {
                0
            },
            no_items_bonus: if self.no_items { 100 } else { 0 },
            all_stealth_bonus: if self.all_stealth { 50 } else { 0 },
            all_combat_bonus: if self.all_combat { 650 } else { 0 },
            boss_bonus: if self.boss_kills != 0 { 20 } else { 0 },
            bonus_400: if self.bonus_400 { 400 } else { 0 },
            secret: self.secret.clamp(-999, 999),
            scrolls: self.scrolls,
            ..Default::default()
        };
        r.bonus = [
            r.stealth_bonus,
            r.continue_penalty,
            r.detection_penalty,
            r.undetected_bonus,
            r.no_damage_bonus,
            r.no_kill_or_detection_bonus,
            r.no_items_bonus,
            r.all_stealth_bonus,
            r.all_combat_bonus,
            r.bonus_400,
            r.boss_bonus,
            r.secret,
        ]
        .into_iter()
        .fold(0, i16::wrapping_add)
        .clamp(-999, 999);
        r.total = [
            r.stealth_points,
            r.combat_points,
            r.detection_points,
            r.unjust_points,
            r.bonus,
        ]
        .into_iter()
        .fold(0, i16::wrapping_add)
        .clamp(-999, 999);
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_detection_counts_for_penalty_before_display() {
        let mut score = Score::default();
        score.start_detection(10, 0);
        score.start_detection(121, 0);
        assert_eq!(score.running_total(969), 150);
        assert_eq!(score.running_total(970), 148);
        assert_eq!(score.result().detected_time, [0, 0, 0]);
        score.start_detection(970, 4);
        score.detection(4);
        score.exit(216000);
        let result = score.result();
        assert_eq!(
            (result.detected_time, result.time),
            ([0, 16, 0], [59, 59, 9])
        );
        assert_eq!(
            (result.detections, result.total, result.rank()),
            (0, 148, 2)
        );
    }

    #[test]
    fn double_kill_and_thresholds() {
        let mut score = Score {
            enemies: 3,
            ..Default::default()
        };
        score.stealth_kill(10);
        score.stealth_kill(0);
        let r = score.result();
        assert_eq!(
            (r.stealth_points, r.stealth_bonus, r.all_stealth_bonus),
            (70, 12, 50)
        );
        assert_eq!((r.total, r.rank()), (482, 4));
        for _ in 0..13 {
            score.detection(0);
        }
        let r = score.result();
        assert_eq!((r.detection_points, r.total, r.rank()), (-300, -18, 0));
        score.continues = 6;
        score.secret = -1200;
        assert_eq!(score.result().total, -999);
    }

    #[test]
    fn sixth_scroll_writes_through_the_damage_flag() {
        let mut score = Score::default();
        score.player_damage();
        assert_eq!(score.result().no_damage_bonus, 0);
        score.scroll(5);
        assert!(score.take_no_damage());
        assert_eq!(score.result().scrolls, [0; 5]);
        score.player_damage();
        assert!(!score.take_no_damage());
        assert!(score.take_no_damage());
    }
}
