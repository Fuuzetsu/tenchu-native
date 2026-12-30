use super::{Control, Effect, Event, Player, Resources};
use crate::{
    character::Character,
    mission::{HitEvent, Mission},
};
use glam::Vec3;

impl Character {
    pub fn check_paralysis(&mut self, control: Control, cutscene: bool) -> bool {
        if self.poison_flags & 3 == 0
            || control.stage_read_status & 4 != 0
            || control.stage_load_paused
            || (self.control_type == 0 && control.game_flags & 1 != 0)
            || cutscene
            || self.poison_interval > 0
            || self.action_flags & 0xc14e620 != 0
            || self.action_flags2 & 0x8800000 != 0
            || self.damage.invulnerable > 0
        {
            return false;
        }
        if self.poison_flags & 2 != 0 {
            self.change_action(0x26);
            self.poison_interval = 180;
        } else {
            self.change_action(0x2b);
            self.poison_interval = 90;
        }
        true
    }
}

impl Mission {
    pub(super) fn status_effect(&mut self, c: &Character, kind: u16) {
        self.hit_events.push(HitEvent::Effect {
            actor: c.id,
            kind,
            position: c.stage_position,
            angles: c.rotation,
        });
    }

    pub fn status_time(&mut self, c: &mut Character) {
        if c.poison_flags & 3 != 0 {
            if c.control_type == 0 {
                self.player_life.status |= 0x20;
            }
            let remaining = c.poison_duration;
            c.poison_duration = remaining.wrapping_sub(1);
            if remaining < 0 {
                self.end_poison(c);
            }
            if c.poison_interval > 0 && c.action_flags & 0x2000000 == 0 {
                c.poison_interval -= 1;
            }
        }
        if c.status & 2 != 0 && c.life != 1.0 {
            c.status &= !2;
            if c.status & 4 != 0 && c.life >= 1.0 {
                self.status_effect(c, 0x5a);
            }
        }
        if c.status & 4 != 0 {
            if c.life < 1.0 {
                c.power_time = 0;
            }
            c.power_time = c.power_time.wrapping_sub(1);
            if c.power_time < 0 {
                c.status &= !4;
                if c.status & 2 != 0 {
                    self.status_effect(c, 0x5c);
                }
            }
        }
    }
}

impl Player {
    pub(super) fn update_status(&mut self, data: &Resources, m: &mut Mission) {
        m.status_time(&mut self.actor);
        let c = &mut self.actor;
        if c.status & 0x20 != 0 {
            match c.disguise_time {
                0 => {
                    m.particles.hit(110, c.id, c.position, Vec3::NEG_Y);
                    self.effects.push(Effect::Hit {
                        id: 0x6e,
                        position: Some(c.position),
                        direction: Some(Vec3::NEG_Y),
                    });
                    self.model.render_flags |= 0x1000;
                }
                -1 => {
                    let model = data.character(c).model;
                    self.model.switch_skin(&data.rigs[&model]);
                    c.model_resource = model;
                    m.hit_events.push(HitEvent::Skin(c.id, model));
                    c.status &= !0x20;
                }
                _ => (),
            }
            c.disguise_time = c.disguise_time.wrapping_sub(1);
        }
        self.update_concealment(m);
        if self.offset_prohibition > 0 {
            self.offset_prohibition -= 1;
        }
        self.actor.update_protection();
        if self.actor.action_flags2 & 0x400000000 != 0
            && self.actor.action_flags & 0x80000000000 == 0
        {
            m.particles.stealth_cloth(self.actor.id, false);
            self.events.push(Event::StealthCloth(false));
        }
        if self.actor.action != 0x3b {
            self.actor.action_flags2 &= !0x20000000000;
        }
        if self.actor.action != 0x51 {
            self.weapons.flags &= !0x10;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn poison_expiry_checks_the_old_time_and_freezes_interval_in_reaction() {
        let mut m = Mission::new(0, 1);
        let mut c = Character {
            poison_flags: 5,
            poison_owner: Some(10),
            poison_duration: 0,
            poison_interval: 1,
            action_flags: 0x2000000,
            ..Default::default()
        };
        m.status_time(&mut c);
        assert_eq!(
            (c.poison_duration, c.poison_interval, m.player_life.status),
            (-1, 1, 0x20)
        );
        c.action_flags = 0;
        m.status_time(&mut c);
        assert_eq!(
            (c.poison_duration, c.poison_interval, m.player_life.status),
            (0, 0, 0)
        );
        assert_eq!((c.poison_flags, c.poison_owner), (4, None));
        assert!(!c.check_paralysis(Control::default(), false));
    }

    #[test]
    fn power_and_last_health_effects_share_expiry() {
        let mut m = Mission::new(0, 1);
        for (life, expected, flags) in [(1.0, Some(0x5c), 2), (2.0, Some(0x5a), 0), (0.0, None, 0)]
        {
            let mut c = Character {
                life,
                status: 6,
                ..Default::default()
            };
            m.status_time(&mut c);
            assert_eq!(c.status, flags);
            assert_eq!(
                m.hit_events.pop().map(|e| match e {
                    HitEvent::Effect { kind, .. } => kind,
                    _ => panic!(),
                }),
                expected
            );
        }
    }
}
