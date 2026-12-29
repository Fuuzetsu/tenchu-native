use super::{
    Character, Combat, Hit, Item, Manager, Mission, Player, Random, Result, State, Update, Vec3,
    flight::direction,
};
use crate::math::{sin_cos, wrap};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};
use tenchu_assets::kurenai::items::Items;

impl Mission {
    pub(crate) fn scatter_caltrops(
        &mut self,
        owner: &Character,
        items: &Items,
        side: u8,
    ) -> Result<usize> {
        let id = self.items.held(owner, items, 0x2714, 7)?;
        let task = self.items.item_mut(id).unwrap();
        task.state = State::Caltrops;
        task.body.flags = 3;
        task.mode = side;
        self.combat.next_id();
        Ok(id)
    }
}

impl Manager {
    fn rebuild_cluster(&mut self, index: usize, combat: &mut Combat) {
        let mut low = Vec3::splat(1000000.);
        let mut high = -low;
        let mut spikes = [None; 4];
        for &id in &self.items[index].children {
            if let Some(item) = self.item(id) {
                low = low.min(item.body.position);
                high = high.max(item.body.position);
                spikes[item.child_index as usize] = Some(id);
            }
        }
        let task = &mut self.items[index];
        let mut cluster = task.opponent();
        if !task.children.is_empty() {
            task.live = task.children.len();
            let delta = high - low;
            task.body.position = (low + 0.5 * delta).with_y(high.y);
            task.body.radius = (0.5 * (delta.x * delta.x + delta.z * delta.z).sqrt()).max(10.);
            task.cluster_height = low.y - high.y - 10.;
            cluster.position = task.body.position;
            cluster.radius = task.body.radius;
        }
        cluster.spikes = spikes;
        cluster.strike.flags = 0x2000e;
        cluster.strike.damage = 3.;
        cluster.strike.id = combat.next_id();
        if let Some(o) = combat.object_mut(Some(task.id)) {
            *o = cluster;
        } else {
            combat.targets.push(cluster);
        }
        task.step = 11;
    }

    pub(super) fn caltrop_tick(
        &mut self,
        index: usize,
        player: &Player,
        items: &Items,
        combat: &mut Combat,
        rng: &mut Random,
        timer: &mut dyn FnMut() -> u16,
    ) -> bool {
        let id = self.items[index].id;
        if self.delete_timer > 0 || self.delete_all {
            for item in &mut self.items {
                if item.parent == Some(id) {
                    item.parent = None;
                }
            }
            combat.targets.retain(|t| t.id != id);
            return true;
        }
        let step = self.items[index].step;
        match step {
            0..=6 => {
                if step == 0 {
                    self.items[index].drop_facing = match rng.integer(3, timer()) {
                        1 => PI / 9.,
                        2 => -PI / 9.,
                        _ => 0.,
                    };
                }
                if step % 2 == 0
                    && let Ok(child) = self.held(&player.actor, items, 0x2714, 7)
                {
                    let parent = &mut self.items[index];
                    parent.children.push(child);
                    let (angle, mode, action) =
                        (parent.drop_facing, parent.mode, parent.user_action);
                    let spike = self.item_mut(child).unwrap();
                    spike.child_index = (step / 2) as u8;
                    spike.drop_facing = angle;
                    spike.mode = mode;
                    spike.parent = Some(id);
                    spike.user_action = action;
                    let mut o = spike.opponent();
                    o.strike.id = combat.next_id();
                    combat.spikes.push(o);
                }
                self.items[index].step += 1;
            }
            7 | 8 => {
                let task = &self.items[index];
                let lost = step == 7 && task.user_action != player.actor.action;
                if step == 7 && !lost && !task.scatter_requested {
                    return false;
                }
                for spike in self.items.iter_mut().filter(|i| i.parent == Some(id)) {
                    if lost {
                        spike.mode = 7;
                    } else {
                        spike.release(&player.model);
                    }
                }
                self.items[index].step = if lost { 8 } else { 9 };
            }
            9 | 10 => {
                if step == 9
                    && self.items[index]
                        .children
                        .iter()
                        .any(|&id| self.item(id).is_some_and(|i| !i.settled))
                {
                    return false;
                }
                self.rebuild_cluster(index, combat);
            }
            11 => {
                let task = &mut self.items[index];
                self.hit_phase = self.hit_phase.wrapping_add(1);
                if let Some(o) = combat.object_mut(Some(id)) {
                    o.strike.hits[0] = if self.hit_phase & 3 == 0 {
                        Hit::Cylinder {
                            center: task.body.position,
                            offset: Vec3::ZERO,
                            radius: task.body.radius,
                            height: task.cluster_height,
                        }
                    } else {
                        Hit::None
                    };
                }
                if task.children.is_empty() {
                    combat.targets.retain(|t| t.id != id);
                    return true;
                } else if task.children.len() != task.live {
                    task.step = 10;
                }
            }
            _ => (),
        }
        false
    }

    pub(super) fn unlink_child(&mut self, index: usize, combat: &mut Combat) {
        let id = self.items[index].id;
        if let Some(parent) = self.items[index].parent.and_then(|p| self.item_mut(p)) {
            parent.children.retain(|&child| child != id);
            if let Some(cluster) = combat.object_mut(Some(parent.id)) {
                for slot in &mut cluster.spikes {
                    if *slot == Some(id) {
                        *slot = None;
                    }
                }
            }
        }
        combat.spikes.retain(|s| s.id != id);
    }
}

impl Item {
    pub(super) fn caltrop_start(&mut self, ctx: &mut Update) {
        let yaw = ctx.owner.actor.rotation.y;
        self.body.velocity.y = 0.;
        let mut heading = match self.mode {
            1 | 2 => {
                let sign = if self.mode == 1 { 1. } else { -1. };
                let (s, c) = sin_cos(wrap(FRAC_PI_2 + yaw));
                self.body.position += Vec3::new(s, 0., c) * (30. * sign);
                self.body.flags |= 0x100;
                wrap(yaw + (-sign * TAU / 3. + self.drop_facing))
            }
            8 => yaw,
            10 => 0.,
            _ => {
                if matches!(self.mode, 5 | 7) {
                    self.body.velocity.y = -10. - ctx.fraction();
                }
                wrap(yaw + (PI + self.drop_facing))
            }
        };
        self.speed = if self.mode == 10 {
            0.
        } else if self.child_index == 0 {
            1.5
        } else {
            match self.child_index {
                1 => heading = wrap(heading + FRAC_PI_4),
                2 => (),
                _ => heading = wrap(heading - FRAC_PI_4),
            }
            5.
        };
        self.bounce_speed = -1.;
        self.direction = direction(heading);
        self.frames = 0;
        self.bounce_count = 0;
        self.gravity = 0.5;
        self.drag = 0.06;
    }

    pub(super) fn caltrop_stay(&mut self, ctx: &mut Update) {
        if self.step == 0 {
            if self.bounce_count == 0 {
                self.bounce_speed = -3.;
            }
            self.bounce_count += 1;
            if self.bounce_count >= 3 {
                if let Some(o) = ctx.combat.object_mut(Some(self.id)) {
                    o.body = Hit::None;
                    o.collision_flags |= 5;
                    o.strike.flags = 0x2000e;
                    o.strike.damage = 3.;
                    o.position = self.body.position;
                }
                self.settled = true;
                self.step = 2;
                self.visible = true;
                return;
            }
            self.speed = 4.;
            self.body.velocity.y = self.bounce_speed;
            self.bounce_speed *= 0.4;
            self.step = 1;
        }
        if self.step == 1 {
            self.move_horizontal(ctx, false);
        } else {
            self.support_broke(ctx, State::Release);
            self.visible = true;
            if let Some(o) = ctx.combat.object_mut(Some(self.id)) {
                o.strike.hits[0] = Hit::Cylinder {
                    center: self.body.position,
                    offset: Vec3::ZERO,
                    radius: 10.,
                    height: -10.,
                };
            }
        }
    }
}
