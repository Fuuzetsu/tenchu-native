use super::{ActorResponse, HitEvent, ItemResponse, Mission};
use crate::{
    Stage,
    character::Character,
    collision::{Query, Search},
    combat::Opponent,
    math::wrap,
    motion::Model,
};
use glam::Vec3;
use std::f32::consts::FRAC_PI_2;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Victim {
    Player,
    Human,
    Dog,
    Bear,
}

pub(crate) fn blocked(stage: &Stage, position: Vec3, radius: f32, model: &Model) -> bool {
    grab_blocked(stage, position, radius, model.bone_position(1))
}

pub(crate) fn grab_blocked(stage: &Stage, position: Vec3, radius: f32, to: Vec3) -> bool {
    let from = position - Vec3::Y * 60.0;
    Query {
        mask: 0x840000,
        exclude: 0,
        player: false,
    }
    .search(&stage.groups, from, to - from, Search::Nearest { radius })
    .line
    .is_some()
}

pub(crate) fn visible(
    stage: &Stage,
    c: &Character,
    source: &Opponent,
    model: &Model,
    mine: bool,
) -> bool {
    let (eye, position) = if mine {
        (model.bone_position(1), source.position - Vec3::Y * 25.0)
    } else {
        let position = if source.category == 0x2720 {
            source.effect_position - Vec3::Y * 80.0
        } else {
            source.position
        };
        let delta = c.stage_position - position;
        if wrap(crate::math::atan2(delta.x, delta.z) - c.rotation.y).abs() > FRAC_PI_2 {
            return false;
        }
        (model.bone_position(9), position)
    };
    crate::collision::enemy_eyes(stage, eye, position - eye, !0x10, 0x10)
}

fn reaction(victim: Victim, c: &Character, kind: u32, dead: bool) -> i8 {
    use Victim::*;
    let mut result = i8::from(dead);
    if !dead {
        match kind {
            0x400 => return 25,
            0x3c0 => return 23,
            0x200 => return 24,
            0x140 => {
                return if c.action_flags & 0x1000408420 != 0 {
                    -1
                } else {
                    17
                };
            }
            0x1c0 => return if victim == Player { 4 } else { 15 },
            0x440 => return 26,
            0x540 => return 32,
            0x180 if matches!(victim, Player | Human) && c.action_flags & 0x8000000000 == 0 => {
                result = 27
            }
            _ => (),
        }
    }
    if victim != Bear && (victim != Player || !dead) {
        match kind {
            0x340 => return 8,
            0x100 if victim != Dog => return 10,
            0x40 => return 4,
            0x280 if victim == Dog => return 4,
            0x380 => return 31,
            0xc0 => return 5,
            0x80 => return 18,
            _ if victim == Player && c.action == 0x24 => return 2,
            _ => (),
        }
    }
    if c.action_flags & 0x44 != 0 {
        4
    } else {
        result
    }
}

impl Mission {
    pub(super) fn classify(
        &mut self,
        c: &mut Character,
        source: &Opponent,
        model: &Model,
        stage: &Stage,
        timer: &mut impl FnMut() -> u16,
    ) -> i8 {
        use Victim::*;
        let victim = match (c.control_type, c.definition) {
            (0, _) => Player,
            (_, 0x20 | 0x21) => Dog,
            (_, 0xc | 0x22) => Bear,
            (_, 0x31) => {
                self.semimaru_frames = 0;
                return -1;
            }
            _ => Human,
        };
        if source.category == 0x2788 {
            let old = c.damage.repeated_item_hits;
            c.damage.repeated_item_hits = old.wrapping_add(1);
            if old >= 3 {
                return -1;
            }
        } else {
            c.damage.repeated_item_hits = 0;
        }
        if victim == Player && source.category == 0x2765 && c.status & 1 != 0 {
            return -1;
        }
        if victim == Bear && matches!(source.category, 0x2714 | 0x271e | 0x2721) {
            self.consume(source);
            return -1;
        }
        let attack = source.strike.flags;
        let state = c.action_flags;
        let air = state & 4 != 0;
        if (if attack & 0x2000000 != 0 {
            !air
        } else {
            attack & 0x1000000 != 0 && air
        }) || (victim == Bear || attack & 0x800000 != 0) && state & 2 != 0
        {
            return -1;
        }
        let mut kind = attack & 0xfc0;
        let mut damage = source.strike.damage;
        if victim == Player {
            damage = c.armored_damage(source);
            if source.category == 0x271f && !visible(stage, c, source, model, true) {
                return -1;
            }
        } else if victim == Bear && state & 0x8000000000000 != 0 && kind != 0x2c0 {
            if self.lose_life(c, damage, Some(source), 0, timer) {
                return if state & 0x44 != 0 { 4 } else { 1 };
            }
            self.hit_events.push(HitEvent::BearDamage(c.id, source.id));
            return 21;
        } else if attack & 0x10000000 != 0 {
            let (band, power) = c.burning_damage(source);
            damage = power;
            if band == 0 && c.life >= 1.0 && !air {
                kind = 0x1c0;
            }
        }
        if kind == 0x500 {
            c.damage.remember(source.strike.id);
            self.item_response(source.id, ItemResponse::Omen(c.id));
            return -1;
        }
        if victim == Player {
            if c.action_flags2 & 0x8000000 != 0 {
                c.guard.cling = c.guard.cling.wrapping_sub(source.strike.impact_time);
                if source.strike.damage < 40.0 && c.guard.cling > 0 {
                    if self.lose_life(c, source.strike.damage, Some(source), 0, timer) {
                        return reaction(victim, c, kind, true);
                    }
                    c.damage.remember(source.strike.id);
                    return 21;
                }
            }
            if state & 0x200000000 != 0 {
                return if self.lose_life(c, damage, Some(source), 0, timer) {
                    1
                } else {
                    22
                };
            }
            if state & 0x20000000 != 0 {
                if kind == 0x400 {
                    return -1;
                }
                self.lose_life(c, damage, Some(source), 0, timer);
                return 20;
            }
            if state & 0x80000000 != 0 {
                self.lose_life(c, damage, Some(source), 0, timer);
                return 19;
            }
        }
        if state & 0x10000 != 0 {
            if attack & 0x8000 == 0 {
                return -1;
            }
            self.lose_life(c, damage, Some(source), 0, timer);
            return 3;
        }
        let human = source.human();
        let human_owner = self
            .combat
            .damage_owner(source.owner)
            .is_some_and(Opponent::human);
        match kind {
            0x240 | 0x280 if human && (victim == Player || kind == 0x240) => {
                if source.life < 1.0 || blocked(stage, source.stage_position, source.radius, model)
                {
                    return -1;
                }
                return if kind == 0x240 { 11 } else { 12 };
            }
            0x280 if human && victim == Human => {
                self.lose_life(c, damage, Some(source), 0x40, timer);
                return if state & 0x20000000000 != 0 {
                    29
                } else if air {
                    4
                } else {
                    28
                };
            }
            0x280 if human && victim == Bear => {
                self.actor_response(source.id, ActorResponse::Throw)
            }
            0x2c0 if victim != Player && human_owner => return 13,
            0x300 if victim != Player && human => {
                if source.category == 2 && source.motion == 0x44
                    || blocked(stage, source.stage_position, source.radius, model)
                {
                    return -1;
                }
                return 14;
            }
            0x4c0 if victim != Bear && !air && human_owner => {
                if source.item_flags & 0x4000 != 0 {
                    return -1;
                }
                if let Some(item) = self.combat.object_mut(Some(source.id)) {
                    item.item_flags |= 0x4000;
                }
                return 30;
            }
            _ => (),
        }
        if victim != Bear && state & 0x1800 != 0 {
            if victim == Dog && c.stage_position.y > source.position.y - 20.0 {
                return -1;
            }
            let basic = matches!(kind, 0x40 | 0x80 | 0x100);
            if state & 0x1000 != 0 {
                let hit = if victim == Player {
                    attack & 0x1c0 == 0
                } else {
                    !basic
                };
                if kind == 0xc0 || hit {
                    self.lose_life(c, damage, Some(source), 0, timer);
                    return if kind == 0xc0 { 5 } else { 9 };
                }
            } else if !basic && !(victim == Human && matches!(kind, 0x380 | 0x340)) {
                self.lose_life(c, damage, Some(source), 0, timer);
                return if victim != Player && attack == 0x10c1 {
                    5
                } else {
                    6
                };
            }
        }
        if matches!(kind, 0x400 | 0x440) {
            let mut mask = 0x1000008020;
            if victim == Player {
                mask |= 0x20000000;
            }
            if kind == 0x440 {
                mask |= 0x400000;
            }
            if state & mask != 0 || kind == 0x440 && !visible(stage, c, source, model, false) {
                return -1;
            }
        }
        let dead = self.lose_life(c, damage, Some(source), 0, timer);
        if victim != Player && human {
            self.actor_response(source.id, ActorResponse::DisguiseEnd);
            if victim == Dog && kind == 0x280 {
                self.actor_response(source.id, ActorResponse::Throw);
            }
        }
        reaction(victim, c, kind, dead)
    }
}
