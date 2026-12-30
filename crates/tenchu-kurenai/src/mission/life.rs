use super::Mission;
use crate::{
    character::Character,
    combat::Opponent,
    math::{normalized, sin_cos},
};
use glam::Vec3;

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Damage {
    pub source: Option<usize>,
    pub target: Option<usize>,
    pub owner: Option<usize>,
    pub target_motions: Option<u16>,
    pub position: Vec3,
    pub angle: f32,
    pub flags: u32,
    pub category: i16,
    pub successive: i16,
    pub repeated_item_hits: i8,
    pub return_blend: u8,
    pub last_source: Option<usize>,
    pub last_category: i16,
    pub invulnerable: i16,
    recent: [u16; 3],
    next: usize,
}

impl Damage {
    pub fn remember(&mut self, id: u16) {
        if id < 50000 {
            self.recent[self.next] = id;
            self.next = (self.next + 1) % 3;
        }
    }
}

fn stealth_category(category: i16, model: u16, survival: bool) -> u8 {
    if survival || (9000..10000).contains(&category) {
        return 0;
    }
    match model {
        0x17..=0x21 | 0x25..=0x27 => 1,
        0x22..=0x24 => 2,
        0x28..=0x2b => 3,
        _ => 0,
    }
}

impl Opponent {
    pub fn stealth_category(&self, survival: bool) -> u8 {
        stealth_category(self.category, self.model_resource, survival)
    }
}

impl Character {
    pub fn incoming<'a>(&self, mission: &'a Mission) -> Option<&'a Opponent> {
        if self.action_flags2 & 0x800000 != 0
            || self.damage.invulnerable > 0
            || self.action_flags & 0x4020 != 0
            || self.hit_confirmed == 0
        {
            return None;
        }
        mission
            .combat
            .object(self.last_hit)
            .filter(|source| !self.damage.recent.contains(&source.strike.id))
    }

    pub fn stealth_category(&self, survival: bool) -> u8 {
        stealth_category(self.category, self.model_resource, survival)
    }

    pub fn armored_damage(&self, source: &Opponent) -> f32 {
        let damage = source.strike.damage;
        if self.status & 1 == 0 {
            damage
        } else if source.strike.flags == 0x410b {
            0.5 * damage
        } else if source.category == 0x2713 {
            0.3 * damage
        } else {
            0.7 * damage
        }
    }

    pub fn burning_damage(&self, source: &Opponent) -> (u8, f32) {
        let radius = 10.0 + self.radius;
        let v = self.stage_position - source.position;
        let distance = v.x * v.x + v.z * v.z - radius * radius;
        let damage = source.strike.damage;
        if distance < 2500.0 {
            (2, damage)
        } else if distance < 10000.0 {
            (1, 0.6 * damage)
        } else {
            (0, 0.4 * damage)
        }
    }
}

impl Opponent {
    pub fn item_attack(&self) -> u8 {
        match self.category {
            10080..10084 => 3,
            10000..10120 => 1,
            10120..20000 => 2,
            _ => 0,
        }
    }
}

struct Cause {
    owner: Option<usize>,
    kind: usize,
    chance: i32,
    damage: f32,
}

impl Mission {
    pub(crate) fn kaiden(&mut self, chance: i32, count: u16) -> i16 {
        if self.random.integer(100, count) <= chance + self.kaiden_bonus {
            self.kaiden_bonus = 0;
            match self.episode {
                ..6 => 1,
                6..12 => 2,
                12..18 => 3,
                _ => 0,
            }
        } else {
            self.kaiden_bonus = (self.kaiden_bonus + 5).min(40);
            0
        }
    }

    // LifeSet compares the source with glbPlayer. A hero waiting for
    // substitution still owns attacks after leaving the collision list.
    fn player_owners(&self) -> impl Iterator<Item = usize> + '_ {
        self.combat.players.iter().flatten().map(|p| p.id).chain(
            [0, crate::coop::PARTNER]
                .into_iter()
                .filter(|id| self.combat.off_list.contains_key(id)),
        )
    }

    fn damage_cause(
        &self,
        c: &Character,
        source: Option<&Opponent>,
        damage: f32,
        stealth: bool,
    ) -> Cause {
        let mut cause = Cause {
            owner: None,
            kind: 6,
            chance: 0,
            damage,
        };
        let Some(source) = source else {
            return cause;
        };
        cause.chance = 60;
        match source.item_attack() {
            1 => {
                cause.owner = source.owner;
                match source.category {
                    0x2748 if stealth => {
                        cause.damage = 10000.0;
                        cause.kind = 7;
                    }
                    0x2717 if stealth => {
                        cause.damage = 10000.0;
                        cause.kind = 9;
                        cause.chance = 30;
                    }
                    0x2748 | 0x2717 => (),
                    0x2713 => {
                        if stealth
                            && self
                                .combat
                                .damage_owner(source.owner)
                                .is_some_and(|owner| owner.human() && owner.abilities & 0x8000 != 0)
                            && source.position.y - c.stage_position.y < 0.8 * c.height
                        {
                            // The original overwrites X and leaves the stack's Y untouched.
                            let facing =
                                Vec3::new(0.0, self.shuriken_facing_y, sin_cos(c.rotation.y).1);
                            if normalized(source.velocity).dot(facing) < 0.0 {
                                cause.damage = 10000.0;
                                cause.chance = 100;
                            }
                        }
                        cause.kind = 7;
                    }
                    _ => cause.kind = 7,
                }
            }
            2 => {
                cause.owner = source.owner;
                cause.kind = 7;
            }
            _ if source.category == 5100 && source.definition == 49 => {
                cause.owner = self.player_owners().next();
                cause.chance = 0;
            }
            _ => {
                if stealth && (2..4).contains(&source.category) {
                    cause.damage = 10000.0;
                }
                cause.owner = Some(source.id);
                if matches!(source.strike.flags & 0x3f, 2 | 4) {
                    cause.kind = 8;
                }
            }
        }
        cause
    }

    fn record_death(
        &mut self,
        c: &mut Character,
        cause: Cause,
        credited: bool,
        stealth: bool,
        timer: &mut impl FnMut() -> u16,
    ) {
        const RECORDED: u64 = 0x100000000;
        let fresh = c.action_flags2 & RECORDED == 0;
        let boss = (9000..10000).contains(&c.category);
        if credited {
            if (100..1000).contains(&c.category) {
                if fresh {
                    self.score.unjust_kill();
                    self.evaluation.unjust_kills = self.evaluation.unjust_kills.wrapping_add(1);
                }
            } else if stealth {
                if fresh {
                    self.score.stealth_kill(cause.kind);
                    self.evaluation.stealth_kills = self.evaluation.stealth_kills.wrapping_add(1);
                    if !c.animal() {
                        c.kaiden_points = self.kaiden(cause.chance, timer());
                    }
                }
                self.stealth_effects = self.stealth_effects.wrapping_add(1);
            } else if fresh {
                if boss {
                    self.score.boss_kills = self.score.boss_kills.wrapping_add(1);
                } else {
                    self.score.combat_kill();
                }
                self.evaluation.combat_kills = self.evaluation.combat_kills.wrapping_add(1);
            }
        } else if fresh {
            if boss {
                self.score.boss_kills = self.score.boss_kills.wrapping_add(1);
            } else if c.category == 100 {
                self.score.civilian_accidents = self.score.civilian_accidents.wrapping_add(1);
            } else {
                self.score.enemy_accidents = self.score.enemy_accidents.wrapping_add(1);
            }
            c.action_flags2 |= 0x8000;
        }
        c.action_flags2 |= RECORDED;
    }

    /// Apply the lethal transition before scoring the source of the damage.
    pub(crate) fn end_life(&mut self, c: &mut Character) {
        if c.definition == 7 {
            self.enemy_control |= 0x10;
        }
        if c.control_type == 0 {
            c.wound.heal(false);
            c.action_flags2 |= 0x800000;
        } else {
            c.behavior_state = 1;
        }
        c.life = 0.0;
        c.think(6);
    }

    /// Each invocation of the timer supplies the COUNT sample at one k2rand call.
    pub fn lose_life(
        &mut self,
        c: &mut Character,
        damage: f32,
        source: Option<&Opponent>,
        flags: u64,
        timer: &mut impl FnMut() -> u16,
    ) -> bool {
        let player = c.control_type == 0;
        let damage = match (self.difficulty, player) {
            (0, true) | (2, false) => damage * 0.8,
            (2, true) | (0, false) => damage * 1.3,
            _ => damage,
        };
        c.damage.last_source = source.map(|s| s.id);
        c.damage.last_category = source.map_or(-1, |s| s.category);
        if c.life < 1.0 {
            c.life = 0.0;
            c.previous_life = 0.0;
            return true;
        }
        let stealth = c.flags & 0x8000 == 0
            && self.pending_precaution < 16
            && flags & 0x20 == 0
            && c.stealth_category(self.mode == super::GameMode::Survival) != 0;
        let cause = self.damage_cause(c, source, damage, stealth);
        let owned = cause
            .owner
            .is_some_and(|id| self.player_owners().any(|player| player == id));
        if c.flags & 2 == 0 {
            c.previous_life = c.life;
            let loss = cause.damage * (0.7 + 0.3 * self.random.fraction(timer()));
            if !player || !self.practice.god_mode {
                let loss = if player
                    && loss > 0.
                    && self.practice.damage_escalation.enabled()
                    && let Some((_, bonus)) = cause.owner.and_then(|id| self.detections(id))
                    && bonus > 0
                {
                    loss * (1. + f32::from(bonus) / 100.)
                } else {
                    loss
                };
                let loss = if player {
                    self.stowed_damage(c, loss)
                } else {
                    loss
                };
                c.life -= loss;
                if player {
                    if c.life >= 1.
                        && loss > 0.
                        && cause.owner != Some(c.id)
                        && let Some(source) = source
                    {
                        c.wound.hit(source.category);
                    }
                    self.score.player_damage();
                } else if owned {
                    self.score.enemy_hits = self.score.enemy_hits.wrapping_add(1);
                }
            }
        } else {
            c.flags &= !2;
        }
        let dead = c.life < 1.0;
        if dead {
            self.end_life(c);
            // life.c excludes the player as victim even for a player-owned item.
            self.record_death(c, cause, owned && !player, stealth, timer);
        }
        if player {
            if c.poison_flags & 3 != 0 {
                self.player_life.status = 0x20;
            } else {
                self.player_life.status |= 0x10;
            }
            if flags & 0x40 == 0 {
                self.player_life.previous = c.previous_life;
                self.player_life.current = c.life;
            }
            c.disguise_time = 0;
        }
        dead
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mission() -> Mission {
        let mut mission = Mission::new(10, 1);
        mission.combat.players[0] = Some(Opponent {
            id: 1,
            category: 2,
            ..Default::default()
        });
        mission
    }

    fn enemy(category: i16) -> Character {
        Character {
            control_type: 2,
            id: 8,
            life: 100.0,
            model_resource: 0x17,
            category,
            ..Default::default()
        }
    }

    #[test]
    fn stealth_uses_a_second_timer_sample_and_resets_reward_chance() {
        let mut m = mission();
        m.kaiden_bonus = 5;
        m.score.enemies = 1;
        let mut t = enemy(1000);
        let p = m.combat.players[0];
        let mut readings = [0, 42599].into_iter();
        assert!(m.lose_life(&mut t, 2.0, p.as_ref(), 0, &mut || readings.next().unwrap()));
        assert_eq!(readings.next(), None);
        assert_eq!((t.kaiden_points, m.kaiden_bonus), (2, 0));
        assert_eq!(
            (m.score.stealth_types[6], m.evaluation.stealth_kills),
            (1, 1)
        );
        assert!(m.score.all_stealth);
        assert!(m.lose_life(&mut t, 2.0, p.as_ref(), 0, &mut || panic!()));
        assert_eq!((m.score.enemy_hits, t.previous_life), (1, 0.0));
    }

    #[test]
    fn armor_difficulty_and_negated_hits_preserve_draw_order() {
        let mut m = mission();
        m.difficulty = 2;
        let mut t = Character {
            life: 100.0,
            control_type: 0,
            status: 1,
            flags: 2,
            ..Default::default()
        };
        let mut hit = Opponent {
            category: 0x2713,
            ..Default::default()
        };
        hit.strike.flags = 0x410b;
        hit.strike.damage = 20.0;
        let damage = t.armored_damage(&hit);
        assert_eq!(damage, 10.0);
        assert!(!m.lose_life(&mut t, damage, Some(&hit), 0, &mut || panic!()));
        assert!(m.score.take_no_damage());
        assert!(!m.lose_life(&mut t, damage, Some(&hit), 0, &mut || 0));
        assert_eq!(m.player_life.previous, 100.0);
        assert_eq!(m.player_life.current, 90.9);
        assert!(!m.score.take_no_damage());
        t.poison_flags = 1;
        m.lose_life(&mut t, damage, None, 0x40, &mut || 0);
        assert_eq!((m.player_life.current, m.player_life.status), (90.9, 0x20));
    }

    #[test]
    fn repeat_sightings_scale_only_the_owners_health_damage() {
        let mut m = mission();
        m.practice.damage_escalation.increment = 80;
        m.practice.damage_escalation.maximum = 50;
        let mut guard = enemy(1000);
        guard.target = Some(1);
        guard.behavior_state = 1;
        m.guard_view(&guard, None);
        m.guard_alert(&guard);
        assert_eq!(m.detections(8), Some((0, 0)));
        m.guard_view(&guard, Some(1));
        m.guard_alert(&guard);
        m.master.precaution = 17;
        m.guard_view(&guard, None);
        m.guard_view(&guard, Some(1));
        m.guard_alert(&guard);
        assert_eq!(m.detections(8), Some((1, 0)));
        m.master.precaution = 1;
        guard.behavior_state = 9;
        m.guard_view(&guard, Some(1));
        m.guard_alert(&guard);
        assert_eq!(m.detections(8), Some((1, 0)));
        guard.behavior_state = 1;
        m.guard_view(&guard, Some(1));
        m.guard_alert(&guard);
        assert_eq!(m.detections(8), Some((2, 50)));
        for (id, category, owner, expected) in [
            (8, 1000, None, 79.),
            (990, 10003, Some(8), 79.),
            (990, 10003, Some(9), 86.),
            (9, 1000, None, 86.),
        ] {
            m.random = Default::default();
            let mut player = Character {
                life: 100.,
                control_type: 0,
                ..Default::default()
            };
            let hit = Opponent {
                id,
                category,
                owner,
                ..Default::default()
            };
            let mut timer = [0].into_iter();
            assert!(!m.lose_life(&mut player, 20., Some(&hit), 0, &mut || {
                timer.next().unwrap()
            }));
            assert_eq!(player.life, expected);
        }
        m.set_practice(Default::default());
        m.practice.damage_escalation.increment = 50;
        assert_eq!(m.detections(8), None);
    }

    #[test]
    fn attribution_distinguishes_civilian_boss_and_accident() {
        let mut m = mission();
        let mut t = enemy(100);
        let item = Opponent {
            category: 10001,
            owner: Some(1),
            ..Default::default()
        };
        assert!(m.lose_life(&mut t, 1000.0, Some(&item), 0, &mut || 0));
        assert_eq!(m.evaluation.unjust_kills, 1);
        let mut boss = enemy(9000);
        let p = m.combat.players[0];
        assert!(!m.lose_life(&mut boss, 5.0, p.as_ref(), 0, &mut || 0));
        assert!(m.lose_life(&mut boss, 1000.0, p.as_ref(), 0, &mut || 0));
        assert_eq!(
            (
                m.score.boss_kills,
                m.score.combat_kills,
                m.evaluation.combat_kills
            ),
            (1, 0, 1)
        );
        let mut victim = enemy(101);
        assert!(m.lose_life(&mut victim, 1000.0, None, 0, &mut || 0));
        assert_eq!(
            (m.score.civilian_accidents, m.score.enemy_accidents),
            (0, 1)
        );
        assert_eq!(victim.action_flags2 & 0x100008000, 0x100008000);
    }

    #[test]
    fn fourth_distinct_attack_evicts_first_and_out_of_range_ids_are_ignored() {
        let mut m = mission();
        let mut t = enemy(1000);
        t.last_hit = Some(1);
        t.hit_confirmed = 1;
        m.combat.players[0].as_mut().unwrap().strike.id = 17;
        for id in [17, 18, 19, 50000] {
            t.damage.remember(id);
        }
        assert!(t.incoming(&m).is_none());
        t.damage.remember(20);
        assert_eq!(t.incoming(&m).unwrap().id, 1);
        t.action_flags |= 0x4000;
        assert!(t.incoming(&m).is_none());
    }
}
