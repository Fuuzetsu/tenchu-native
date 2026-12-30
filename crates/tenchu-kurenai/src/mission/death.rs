use super::{HitEvent, Mission};
use crate::{character::Character, combat::Opponent, math::wrap, player::Player};
use std::f32::consts::PI;
use tenchu_assets::Result;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Enemies {
    pub semimaru: Option<usize>,
    pub alive: i16,
    pub dead: i16,
    /// Retained for checkpoint compatibility. Live boss records are in Game::slots.
    pub bosses: [Option<usize>; 5],
    pub win_pose: Option<usize>,
}

impl Mission {
    pub(crate) fn accident(&mut self, c: &mut Character) {
        if c.action_flags2 & 0x100000000 == 0 {
            if c.category == 100 {
                self.score.civilian_accidents = self.score.civilian_accidents.wrapping_add(1);
            } else {
                self.score.enemy_accidents = self.score.enemy_accidents.wrapping_add(1);
            }
            c.action_flags2 |= 0x100000000;
        }
    }

    pub(crate) fn mark_dead(&mut self, c: &mut Character) {
        if c.control_type != 0 && c.flags & 0x800 == 0 {
            self.enemies.alive = self.enemies.alive.wrapping_sub(1);
            self.enemies.dead = self.enemies.dead.wrapping_add(1);
            c.flags |= 0x800;
        }
    }

    pub fn current_boss(&self) -> Option<&Opponent> {
        // GetNowBossPointer walks the five active battle checkpoints in order.
        self.game.slots[1..]
            .iter()
            .filter(|slot| slot.active)
            .filter_map(|slot| self.combat.damage_owner(Some(slot.actor)))
            .filter(|actor| actor.action_flags2 & 0x1000000 == 0)
            .reduce(|boss, next| if next.life <= boss.life { boss } else { next })
    }

    pub(crate) fn call_win_pose(&mut self, c: &Character, cutscene_status: u32) {
        // Both death callbacks wait for the same boss. The other player
        // may still be watching the pose or have reached camera 41 already.
        if cutscene_status & 4 != 0
            && let Some(other) = self.combat.damage_owner(self.combat.player_owners()[1])
            && other.life < 1.
            && (self.enemies.win_pose.is_some() || other.action_flags & 0x20 != 0)
        {
            return;
        }
        self.enemy_control |= 8;
        self.enemies.win_pose = if cutscene_status & 4 != 0 {
            self.current_boss().map(|o| o.id)
        } else {
            self.combat
                .object(c.damage.owner)
                .filter(|o| o.life >= 1.0 && o.flags & 0x10004000 == 0 && o.id != c.id)
                .map(|o| o.id)
        };
    }

    pub(crate) fn win_pose_done(&mut self) -> bool {
        // EneMst_WinPoseEndCheck follows the character through removal
        // from the hit list. A defeated boss can still play action 0x59.
        if self
            .enemies
            .win_pose
            .and_then(|id| self.combat.partner(id))
            .is_some_and(|o| o.action == 0x59)
        {
            return false;
        }
        self.enemy_control &= !8;
        self.enemies.win_pose = None;
        true
    }

    pub fn try_win_pose(&mut self, c: &mut Character, has_motion: bool) -> bool {
        if self.enemy_control & 8 == 0 || self.enemies.win_pose != Some(c.id) {
            return false;
        }
        self.enemy_control &= !8;
        if (!(9000..10000).contains(&c.category) && c.life < 1.0)
            || c.action_flags & 0x20000004 != 0
            || c.flags & 0x10004000 != 0
        {
            self.enemies.win_pose = None;
            return false;
        }
        if has_motion {
            c.change_action(0x59);
        }
        true
    }
}

impl Player {
    fn drop_item(&mut self, m: &mut Mission, item: i16, points: i16) -> Result<()> {
        self.action_facing = wrap(self.action_facing + 0.6981317);
        m.items
            .enemy_drop(&self.actor, item, self.action_facing, points)?;
        m.hit_events.push(HitEvent::Drop {
            actor: self.actor.id,
            item,
            action: self.actor.action as i16,
            facing: self.action_facing,
            points,
        });
        Ok(())
    }

    pub(crate) fn drop_items(
        &mut self,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<bool> {
        if self.actor.drop_step == 0 {
            if self.actor.control_type == 0 {
                return Ok(true);
            }
            self.actor.drop_code = 0x2711;
            self.action_facing = m.random.fraction(timer()) * 2.0 * PI - PI;
            self.actor.drop_step = 1;
        }
        if self.actor.drop_step == 1 {
            let points = self.actor.kaiden_points;
            if m.episode < 18 && points > 0 {
                let item = match points {
                    1 => 0x2777,
                    2 => 0x277a,
                    3 => 0x277b,
                    4 => 0x277c,
                    _ => 0x277d,
                };
                self.drop_item(m, item, points)?;
                self.actor.kaiden_points = 0;
                return Ok(false);
            }
            self.actor.drop_step = 2;
        }
        if self.actor.drop_step == 2 {
            while self.actor.drop_code < 0x2788 {
                let code = self.actor.drop_code;
                let skip = code == 0x276b
                    || matches!(code, 0x2742 | 0x274d)
                        && matches!(self.actor.definition, 0xb | 0xd | 0xe);
                if !skip && self.actor.inventory.scatter(code) {
                    self.drop_item(m, code, 0)?;
                    return Ok(false);
                }
                self.actor.drop_code += 1;
            }
            self.actor.drop_step = 3;
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn victory_cut_prefers_the_first_highest_life_boss_and_waits_for_its_motion() {
        let mut m = Mission::new(1, 1);
        for (id, life) in [(1, 20.0), (2, 60.0), (3, 60.0)] {
            m.combat.targets.push(Opponent {
                id,
                life,
                ..Default::default()
            });
        }
        for (slot, actor) in [(2, 1), (3, 3), (5, 2)] {
            m.game.slots[slot].active = true;
            m.game.slots[slot].actor = actor;
        }
        m.game.slots[1].actor = 2;
        let mut player = Character::default();
        player.damage.owner = Some(1);
        m.call_win_pose(&player, 4);
        assert_eq!(m.enemies.win_pose, Some(3));
        let mut boss = Character {
            id: 3,
            category: 9000,
            life: 60.0,
            ..Default::default()
        };
        assert!(m.try_win_pose(&mut boss, true));
        boss.update_contact(&mut m.combat, false);
        assert!(!m.win_pose_done());
        boss.change_action(1);
        boss.update_contact(&mut m.combat, false);
        assert!(m.win_pose_done());
        m.call_win_pose(&player, 0);
        assert_eq!(m.enemies.win_pose, Some(1));
    }
}
