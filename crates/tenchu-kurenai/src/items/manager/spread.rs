use super::{
    Character, Hit, HitEvent, Item, Manager, Mission, Player, Random, Result, Stage, State, Update,
    Vec3,
};
use crate::{
    collision::{Query, Search},
    ground::Ground,
    math::{sin_cos, wrap},
};
use std::f32::consts::{FRAC_PI_3, FRAC_PI_6, PI};
use tenchu_assets::kurenai::items::Items;

#[derive(Default, Debug)]
pub(super) struct Blade {
    pub index: u8,
    shared_id: u16,
    turn_step: f32,
    turn: f32,
    acceleration: f32,
    start: Vec3,
    check: bool,
}

impl Mission {
    pub(crate) fn spread_shuriken(&mut self, owner: &Character, items: &Items) -> Result<usize> {
        let id = self.items.held(owner, items, 0x2742, 7)?;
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
        let count = parent.children.len();
        if count < 8 {
            let Ok(id) = self.held(&player.actor, items, 0x2742, 7) else {
                return false;
            };
            self.items[index].children.push(id);
            self.item_mut(id).unwrap().blade.index = count as u8;
            return false;
        }
        if parent.body.flags & 0x4000 == 0 {
            return false;
        }
        let aim = parent.aim_point;
        let attack = parent.blade.shared_id;
        let children = std::mem::take(&mut self.items[index].children);
        for (i, id) in children.into_iter().enumerate() {
            let Some(child) = self.item_mut(id) else {
                continue;
            };
            child.release(&player.model);
            child.angles = player.actor.rotation;
            let jitter = random.fraction(timer()) * PI / 90.;
            let base = FRAC_PI_3 - (i as f32 * (FRAC_PI_3 / 4.) + FRAC_PI_3 / 8.);
            let angle = if i >= 4 { base - jitter } else { base + jitter };
            child.angles.y = angle;
            child.blade.turn_step = -angle / 26.;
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
        self.speed = 32. - ctx.fraction() * 2.;
        if ctx.owner.actor.status & 0x40 != 0 {
            self.speed *= 1.5;
        }
        self.angles.y += ctx.owner.actor.rotation.y;
        self.enter(ctx.combat);
        let o = ctx.combat.object_mut(Some(self.id)).unwrap();
        o.strike.flags = 0x2000c;
        o.strike.damage = 30.;
        o.strike.id = self.blade.shared_id;
        o.collision_flags |= 4;
        o.attack_filter |= 2;
        ctx.events.push(HitEvent::ItemEffect {
            item: self.id,
            kind: 0x67,
        });
        self.drift = -(ctx.fraction() * 4. - 2.);
        if let Some(aim) = self.aim_point {
            self.drift += 18. * aim.y;
        }
        self.blade.start = self.body.position;
        if self.blade.index == 0 {
            ctx.events.push(HitEvent::Sound(self.id, 0x33));
        }
        self.step = 1;
    }

    fn blade_steer(&mut self, acceleration: f32) {
        let (s, c) = sin_cos(wrap(self.angles.y));
        self.angles.y = wrap(self.angles.y + self.blade.turn_step);
        self.drift += self.blade.acceleration;
        self.blade.acceleration += acceleration;
        self.body.velocity = Vec3::new(-s * self.speed, self.drift, -c * self.speed);
    }

    fn blade_sweep(&mut self, ctx: &Update, reflected: bool) -> u8 {
        let mut movement = self.body.velocity;
        let mut start = self.body.position;
        if reflected {
            if !self.blade.check {
                self.blade.start = start;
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
        self.body.velocity = (start + movement) - self.blade.start;
        if reflected {
            start = self.blade.start;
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
                self.angles.y = wrap(self.angles.y + PI);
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
            self.blade_steer(0.001);
        }
        let hit = self.blade_sweep(ctx, reflected);
        if hit != 0 {
            if !reflected {
                self.body.flags |= 0x200000;
            }
            self.state = if hit == 2 { State::Water } else { State::Stay };
            self.step = 0;
        }
        ctx.combat.object_mut(Some(self.id)).unwrap().strike.hits[0] = Hit::Sphere {
            center: self.body.position,
            radius: if reflected { 5. } else { 30. },
        };
        self.visible = true;
    }

    pub(super) fn blade_stay(&mut self, ctx: &mut Update) {
        if self.step == 0 {
            self.remove(ctx.combat);
        }
        if self.step < 4 {
            self.step += 1;
            if ctx.total_count & 1 != 0 && self.blade.index % 4 != 3 {
                return;
            }
        }
        self.shuriken_effect(ctx, 0x6b);
        self.body.flags |= 8;
    }
}
