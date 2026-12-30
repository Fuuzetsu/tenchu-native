use super::{
    Character, Hit, HitEvent, Item, Manager, Mission, Player, Random, Result, Stage, State, Update,
    Vec3,
};
use crate::{
    collision::{Query, Search},
    ground::Ground,
    math::{sin_cos, wrap},
};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, FRAC_PI_6, PI};
use tenchu_assets::kurenai::items::Items;

#[derive(Default, Debug, serde::Serialize, serde::Deserialize)]
pub(super) struct Blade {
    pub(super) shared_id: u16,
    heading: f32,
    turn_step: f32,
    turn: f32,
    acceleration: f32,
    check: bool,
}

impl Mission {
    pub(crate) fn spread_item(
        &mut self,
        owner: &Character,
        items: &Items,
        code: i16,
    ) -> Result<usize> {
        let id = self.items.held(owner, items, code, 7)?;
        let task = self.items.item_mut(id).unwrap();
        task.state = State::Spread;
        task.body.flags = 2;
        task.blade.shared_id = self.combat.next_id();
        Ok(id)
    }
}

impl Manager {
    pub(super) fn spread_tick(
        &mut self,
        index: usize,
        player: &Player,
        items: &Items,
        random: &mut Random,
        timer: &mut dyn FnMut() -> u16,
    ) -> bool {
        let parent = &self.items[index];
        if self.delete_all || player.actor.action != parent.user_action {
            return true;
        }
        let (limit, spread, frames, bone) = match parent.code {
            0x2772 => (8, FRAC_PI_2, 20., 7),
            0x276a => (5, 0.87266463, 26., 7),
            0x2780 => (3, FRAC_PI_6, 20., 5),
            _ => (8, FRAC_PI_3, 26., 7),
        };
        let count = parent.children.len();
        if count < limit {
            let Ok(id) = self.held(&player.actor, items, parent.code, bone) else {
                return false;
            };
            self.items[index].children.push(id);
            self.item_mut(id).unwrap().child_index = count as u8;
            return false;
        }
        if parent.body.flags & 0x4000 == 0 {
            return false;
        }
        let aim = parent.aim_point;
        let attack = parent.blade.shared_id;
        let children = std::mem::take(&mut self.items[index].children);
        for (i, id) in children.into_iter().enumerate() {
            // HappouManagerRun draws once per original entry, even when
            // cleanup has freed it and the other hero now owns the slot.
            let jitter = random.fraction(timer()) * PI / 90.;
            let Ok(Some(child)) = self.action_item(player.actor.id, Some(id)) else {
                continue;
            };
            child.release(&player.model);
            child.angles = player.model.rotation;
            let count = limit as f32;
            let base = spread - (i as f32 * (spread / (count * 0.5)) + spread / count);
            let angle = if i >= 4 { base - jitter } else { base + jitter };
            child.angles.y = angle;
            child.blade.turn_step = -angle / frames;
            child.blade.check = i % 2 == 0;
            child.blade.shared_id = attack;
            child.aim_point = aim;
        }
        true
    }
}

pub(super) fn dart_sweep(stage: &Stage, p: &mut Vec3, radius: f32, movement: Vec3) -> u8 {
    let q = Query {
        mask: 0x60000,
        exclude: 0,
        player: false,
    };
    let hits = q.search(
        &stage.groups,
        *p,
        movement,
        Search::Many {
            radius,
            capacity: 16,
        },
    );
    if let Some(hit) = hits
        .line
        .as_ref()
        .or_else(|| hits.contacts.iter().find(|h| h.distance < radius))
    {
        *p = hit.position;
        return 1;
    }
    let end = *p + movement;
    let ground = Ground::new(stage).height(end);
    if ground.y <= end.y {
        return if stage.attributes[ground.attribute.unwrap_or_default() as u8 as usize] == 15 {
            2
        } else {
            1
        };
    }
    *p = end;
    0
}

impl Item {
    fn spread_start(&mut self, ctx: &mut Update) {
        self.body.radius = 10.;
        let bolt = self.code == 0x276e;
        self.speed = if self.code == 0x2742 { 32. } else { 20. };
        self.speed -= ctx.fraction() * 2.;
        if !bolt && ctx.owner.actor.status & 0x40 != 0 {
            self.speed *= 1.5;
        }
        self.angles.y += ctx.owner.model.rotation.y;
        self.blade.heading = self.angles.y;
        self.enter(ctx.combat);
        let o = ctx.combat.object_mut(Some(self.id)).unwrap();
        (o.strike.flags, o.strike.damage) = match self.code {
            0x276e => (0x402000b, 5.),
            0x2772 => (0x402000c, 30.),
            _ => (0x2000c, 30.),
        };
        o.strike.id = self.blade.shared_id;
        o.collision_flags |= 4;
        o.attack_filter |= 2;
        if bolt {
            self.body.position.y += 30.;
        }
        ctx.events.push(HitEvent::ItemEffect {
            item: self.id,
            kind: if bolt { 0xa9 } else { 0x67 },
        });
        if !bolt {
            self.drift = -(ctx.fraction() * 4. - 2.);
            if let Some(aim) = self.aim_point {
                self.drift += 18. * aim.y;
            }
            if self.child_index == 0 {
                ctx.events.push(self.sound_event(0x33));
            }
        }
        // sweepStart aliases the retained normal at item offset 0x570.
        self.body.normal = self.body.position;
        self.step = 1;
    }

    fn blade_steer(&mut self, acceleration: f32) {
        let (s, c) = sin_cos(wrap(self.blade.heading));
        self.blade.heading = wrap(self.blade.heading + self.blade.turn_step);
        self.angles.y = if self.code == 0x2772 {
            wrap(FRAC_PI_3 + self.angles.y)
        } else {
            self.blade.heading
        };
        self.drift += self.blade.acceleration;
        self.blade.acceleration += acceleration;
        self.body.velocity = Vec3::new(-s * self.speed, self.drift, -c * self.speed);
    }

    fn blade_sweep(&mut self, ctx: &Update, alternate: bool) -> u8 {
        let mut movement = self.body.velocity;
        let mut start = self.body.position;
        if alternate {
            if !self.blade.check {
                self.body.normal = start;
                self.body.position += movement;
                self.blade.check = true;
                return 0;
            }
            self.blade.check = false;
        } else if self.body.flags & 0x100 == 0 {
            let origin = ctx.owner.actor.position;
            movement.x = (start.x + movement.x) - origin.x;
            movement.z = (start.z + movement.z) - origin.z;
            start.x = origin.x;
            start.z = origin.z;
            self.body.flags |= 0x100;
        }
        self.body.velocity = (start + movement) - self.body.normal;
        if alternate {
            start = self.body.normal;
            movement = self.body.velocity;
        }
        let hit = dart_sweep(ctx.stage, &mut start, self.body.radius, movement);
        self.body.position = start;
        hit
    }

    pub(super) fn spread_blade(&mut self, ctx: &mut Update) {
        let reflected = self.state == State::Reflected;
        if reflected {
            if self.step == 0 {
                self.blade.heading = wrap(self.blade.heading + PI);
                self.step = 1;
            }
            self.blade_steer(0.008);
        } else {
            if self.step == 0 {
                self.spread_start(ctx);
            }
            if self.step == 1 {
                self.blade.turn += self.blade.turn_step;
                if self.blade.turn.abs() >= FRAC_PI_6 {
                    self.step = 2;
                }
            }
            self.blade_steer(if self.code == 0x276e { 0.0004 } else { 0.001 });
        }
        let alternate = reflected || self.code != 0x2742;
        let hit = self.blade_sweep(ctx, alternate);
        if hit != 0 {
            if !alternate {
                self.body.flags |= 0x200000;
            }
            self.state = if hit == 2 && self.code != 0x276e {
                State::Water
            } else {
                State::Stay
            };
            self.step = 0;
        }
        ctx.combat.object_mut(Some(self.id)).unwrap().strike.hits[0] = Hit::Sphere {
            center: self.body.position,
            radius: if reflected || self.code == 0x276e {
                5.
            } else {
                30.
            },
        };
        self.visible = true;
    }

    pub(super) fn blade_stay(&mut self, ctx: &mut Update) {
        if self.step == 0 {
            self.remove(ctx.combat);
        }
        if self.step < 4 {
            self.step += 1;
            if ctx.total_count & 1 != 0 && self.child_index % 4 != 3 {
                return;
            }
        }
        self.shuriken_effect(ctx, 0x6b);
        self.body.flags |= 8;
    }
}

impl Item {
    pub(super) fn paralysis_kunai(&mut self, ctx: &mut Update) {
        if self.step == 0 {
            self.owner = ctx.owner.actor.damage.target;
            let Some(target) = self.owner.and_then(|id| ctx.combat.partner(id)) else {
                self.body.flags |= 8;
                return;
            };
            let mut end = target.stage_position;
            if self.child_index != 0 {
                let angle = wrap(if self.child_index == 1 {
                    FRAC_PI_2 + target.yaw
                } else {
                    target.yaw - FRAC_PI_2
                });
                let (s, c) = sin_cos(angle);
                end.x += 30. * s;
                end.z += 30. * c;
            }
            self.travel = 5.;
            self.body.velocity = (end - self.body.position) * (1. / self.travel);
            ctx.events.push(HitEvent::ItemEffect {
                item: self.id,
                kind: 0x67,
            });
            if self.child_index == 0 {
                ctx.events.push(self.sound_event(0x33));
            }
            self.angles = super::projectile::orientation(self.body.velocity);
            self.step = 1;
        }
        if self.step == 1 {
            self.travel -= 1.;
            if self.travel <= 0. {
                self.body.flags |= 0x200000;
                self.step = 3;
            }
            self.body.position += self.body.velocity;
        } else if self.step == 3
            && self
                .owner
                .and_then(|id| ctx.combat.partner(id))
                .is_none_or(|c| c.action != 0x69)
        {
            self.body.flags |= 8;
        }
        self.visible = true;
    }
}
