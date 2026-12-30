use super::{CLEANUP, REPLACING, SETUP, Tick, Tutorial};
use crate::{
    combat::{Hit, Opponent},
    enemy::Roster,
    input::SELECT,
    mission::{HitEvent, Mission},
};
use glam::Vec3;
use tenchu_assets::Result;

// Distinct from stage breakables (0x2000000 + group) and markers.
const TARGET: usize = 0x2200002;

fn kill_all(roster: &mut Roster) -> bool {
    for i in 0..roster.slot_count() {
        if let Some(enemy) = roster.get_mut(i)
            && enemy.unit.actor.action_flags2 & 1 != 0
            && enemy.state.removal_flags & 2 == 0
        {
            enemy.state.removal_flags |= 2;
            roster.kill_enemy(i);
        }
    }
    roster.active_count() == 0
}

fn ready(roster: &Roster) -> bool {
    (0..roster.slot_count())
        .filter_map(|i| roster.get(i))
        .filter(|enemy| enemy.unit.actor.action_flags2 & 1 != 0)
        .count()
        == roster.active_count()
}

fn appear(m: &mut Mission, actor: usize, position: Vec3) {
    m.hit_events.push(HitEvent::Effect {
        actor,
        kind: 45,
        position,
        angles: Vec3::ZERO,
    });
    m.hit_events.push(HitEvent::PositionSound(62, position));
}

impl Tutorial {
    pub(super) fn lesson_tick(
        &mut self,
        tick: &mut Tick,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if matches!(self.lesson, 2..=4 | 7) {
            tick.each(|m, p, _, _| {
                p.actor.life = p.actor.maximum_life;
                m.player_life.current = p.actor.life;
                m.player_life.previous = p.actor.life;
            });
        }
        if self.status & SETUP != 0 {
            tick.m.map_control(true);
            if matches!(self.lesson, 3 | 4 | 7) {
                if self.lesson_state == 0 {
                    if self.lesson == 4 {
                        self.texture = 0;
                    }
                    if kill_all(tick.roster) {
                        tick.each(|_, p, data, _| {
                            p.actor.inventory.preset(&data.items.tutorial_start)
                        });
                        let group = match self.lesson {
                            3 => 0..6,
                            4 => 6..8,
                            _ => 8..10,
                        };
                        for placement in group {
                            tick.roster.add(placement, tick.m, timer)?;
                        }
                        if self.lesson != 7 {
                            tick.each(|m, p, _, _| {
                                p.actor.can_carry = false;
                                m.lock_gauge.disabled = false;
                            });
                        }
                        self.lesson_state = 1;
                    }
                } else if ready(tick.roster) {
                    self.status &= !SETUP;
                }
            } else {
                tick.each(|_, p, data, _| {
                    p.actor.inventory.preset(if self.lesson == 2 {
                        &data.items.tutorial_third
                    } else {
                        &data.items.tutorial_start
                    })
                });
                match self.lesson {
                    1 => self.marker_bounce = 12.,
                    2 => self.place_target(tick.m),
                    6 => self.effect_timer = 0,
                    _ => (),
                }
                self.status &= !SETUP;
            }
        } else if self.status & CLEANUP != 0 {
            if matches!(self.lesson, 3 | 4) {
                tick.each(|m, _, _, _| m.lock_gauge.disabled = true);
            }
            if self.lesson == 4 {
                tick.each(|_, p, _, _| p.actor.can_carry = true);
            }
            if !kill_all(tick.roster) {
                return Ok(());
            }
            self.status &= !CLEANUP;
            match self.lesson {
                2 => tick.m.combat.breakables.retain(|b| b.id != TARGET),
                3 => {
                    tick.each(|_, p, _, _| p.actor.can_carry = true);
                    return Ok(());
                }
                4 => return Ok(()),
                _ => (),
            }
        }
        match self.lesson {
            1 => self.crawl(
                tick.projection,
                tick.player.actor.action_flags & 0x40000 != 0,
                tick.partner.is_some(),
            ),
            2 => self.projectiles(tick.m),
            3 => self.practice(tick, timer)?,
            4 => self.respawn(tick, timer)?,
            6 => {
                if tick.m.master.noises.iter().any(|n| n.kind != 0) {
                    self.effect_timer = 180;
                } else {
                    self.effect_timer = self.effect_timer.saturating_sub(1);
                }
                self.sensor_status = if self.effect_timer != 0 { 4 } else { 2 };
            }
            _ => (),
        }
        Ok(())
    }

    fn place_target(&mut self, m: &mut Mission) {
        let position = self.tables.target.into();
        m.combat.insert_breakable(Opponent {
            id: TARGET,
            category: 20000,
            position,
            stage_position: position,
            radius: 10.,
            collision_flags: 1,
            body: Hit::Cylinder {
                center: position,
                offset: Vec3::ZERO,
                radius: 10.,
                height: -15.,
            },
            ..Default::default()
        });
        self.hit_position = self.tables.hit.into();
        self.marker_alpha = 0;
    }

    fn projectiles(&mut self, m: &mut Mission) {
        if let Some(target) = m.combat.object_mut(Some(TARGET))
            && let Some(hit) = target.last_hit.take()
            && target.hit_confirmed != 0
            && self.marker_alpha == 0
            && let Some(item) = m.combat.object(Some(hit))
            && (10000..10080).contains(&item.category)
            && item.item_flags & 0x80000 == 0
        {
            self.hit_position = item.position - Vec3::Y * 50.;
            self.effect_timer = 4;
            self.marker_alpha = 128;
        }
        self.target_hit();
    }

    fn practice(&mut self, tick: &mut Tick, timer: &mut impl FnMut() -> u16) -> Result<()> {
        let m = &mut *tick.m;
        if self.status & REPLACING == 0 {
            if super::can_shift(m, tick.player, tick.partner.as_deref())
                && tick.port.digital.pressed & SELECT != 0
            {
                self.status |= REPLACING;
                self.lesson_state = 0;
                m.map_control(true);
            }
            return Ok(());
        }
        // Select can start a reset during setup. The area warp and
        // TutorialGame can both release map control before these guards
        // retire. Keep the reset lock until the replacement fade ends.
        m.map_control(true);
        if self.lesson_state == 0 {
            m.game.fade.start(10, 0x40000000, 0);
            self.lesson_state = 1;
        }
        if self.lesson_state == 1 {
            if !m.game.fade.finished() {
                return Ok(());
            }
            tick.hud.reset_enemies(m);
            if let Some(partner) = tick.partner.as_deref_mut() {
                partner.hud.reset_enemies(m);
            }
            m.particles.kill_practice_blood();
            self.lesson_state = 2;
        }
        if self.lesson_state == 2 {
            if kill_all(tick.roster) {
                for placement in 0..6 {
                    tick.roster.add(placement, m, timer)?;
                }
                self.lesson_state = 3;
            }
            return Ok(());
        }
        if self.lesson_state == 3 {
            if !ready(tick.roster) {
                return Ok(());
            }
            m.game.fade.start(10, 0x20000000, 0);
            self.lesson_state = 4;
        }
        if m.game.fade.finished() {
            self.status &= !REPLACING;
            m.map_control(false);
        }
        Ok(())
    }

    fn respawn(&mut self, tick: &mut Tick, timer: &mut impl FnMut() -> u16) -> Result<()> {
        let roster = &mut *tick.roster;
        if roster.slot_count() == 0 {
            return Ok(());
        }
        if roster.active_count() < 2 {
            self.status |= REPLACING;
            let placement = 6 + self.texture;
            if let Some(slot) = roster.add(placement, tick.m, timer)? {
                let point = Vec3::from_slice(&roster.layout.placements[placement].position);
                appear(tick.m, 0x100 + slot, point);
            }
            self.texture ^= 1;
        } else {
            self.status &= !REPLACING;
            for i in 0..roster.slot_count() {
                if let Some(enemy) = roster.get_mut(i)
                    && enemy.unit.actor.action_flags & 0x20 != 0
                    && enemy.state.removal_flags & 1 == 0
                {
                    let c = &enemy.unit.actor;
                    appear(tick.m, c.id, c.position);
                    enemy.state.removal_flags |= 1;
                    roster.kill_enemy(i);
                }
            }
        }
        Ok(())
    }
}
