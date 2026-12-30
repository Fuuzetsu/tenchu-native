//! The hit task runs before the players. It processes the prior tick's
//! registered volumes and leaves one incoming and one outgoing contact.
use super::{Combat, Hit, Opponent};

const CALTROPS: i16 = 10004;
const ONE_WAY: u16 = 1;
const IGNORE_PLAYER: u16 = 2;
const PRIORITY: u16 = 4;
const FRIENDLY: u8 = 1;
const IGNORE_OWNER: u8 = 2;

fn shift_down(list: &mut [Opponent], mut root: usize) {
    let mut child = root * 2;
    while child < list.len() {
        if child + 1 < list.len() && list[child + 1].position.z > list[child].position.z {
            child += 1;
        }
        if list[root].position.z < list[child].position.z {
            list.swap(root, child);
            root = child;
            child = root * 2;
        } else {
            break;
        }
    }
}

fn sort_hits(list: &mut [Opponent]) {
    if list.len() <= 3 {
        for i in 1..list.len() {
            if list[i - 1].position.z > list[i].position.z {
                list.swap(i - 1, i);
            }
        }
        return;
    }
    let last = list.len() - 1;
    for root in (0..=last / 2).rev() {
        shift_down(list, root);
    }
    for tail in (1..=last).rev() {
        list.swap(0, tail);
        shift_down(&mut list[..tail], 0);
    }
}

impl Opponent {
    fn prepare(&mut self) {
        self.strike.hit_object = None;
        self.last_hit = None;
    }

    fn first_slot(&self) -> bool {
        self.strike.hits[0] != Hit::None
    }

    fn attacking(&self) -> bool {
        self.first_slot() || self.strike.hits[1] != Hit::None
    }

    fn hits(&self, target: &Self) -> bool {
        self.strike.hits.iter().any(|h| h.intersects(target.body))
    }

    fn ignores(&self, target: &Self) -> bool {
        self.attack_filter & IGNORE_OWNER != 0 && self.owner == Some(target.id)
    }

    fn friendly(&self, target: &Self) -> bool {
        self.chase_exempt || target.chase_exempt || self.attack_filter & FRIENDLY != 0
    }

    fn targetable(&self) -> bool {
        (!(10000..20000).contains(&self.category) || self.category == 10018)
            && (self.hit_confirmed != 1 || self.last_hit.is_none())
    }

    fn contact(&mut self, target: &mut Self) {
        target.last_hit = Some(self.id);
        self.last_hit = Some(target.id);
        self.hit_confirmed = 0;
        target.hit_confirmed = 0;
    }

    fn strike_target(&mut self, target: &mut Self) -> bool {
        target.last_hit = Some(self.id);
        target.hit_confirmed = if self.collision_flags & PRIORITY != 0 {
            1
        } else {
            2
        };
        if self.collision_flags & ONE_WAY != 0 {
            return false;
        }
        self.strike.hit_object = Some(target.id);
        true
    }

    fn player_hit(&mut self, other: &mut Self, keep_first: bool) {
        if other.collision_flags & IGNORE_PLAYER == 0 && self.hits(other) {
            if !keep_first || self.strike.hit_object.is_none() {
                self.strike.hit_object = Some(other.id);
            }
            other.last_hit = Some(self.id);
            other.hit_confirmed = 1;
        }
    }

    fn spike_hit(&mut self, cluster: &Self, spikes: &mut [Self]) {
        for id in cluster.spikes.into_iter().flatten() {
            if let Some(spike) = spikes.iter_mut().find(|t| t.id == id)
                && spike.strike.hits[0].intersects(self.body)
            {
                self.last_hit = Some(id);
                self.hit_confirmed = 1;
                if spike.collision_flags & ONE_WAY == 0 {
                    spike.strike.hit_object = Some(self.id);
                }
                return;
            }
        }
    }
}

impl crate::mission::Mission {
    pub fn check_contacts(&mut self) {
        self.combat
            .resolve_contacts(self.game.flags, self.practice.multi_target);
    }
}

impl Combat {
    pub fn insert_breakable(&mut self, target: Opponent) {
        self.breakables.push(target);
        sort_hits(&mut self.breakables);
    }

    pub fn set_range(&mut self, player: f32, enemy: f32) {
        self.range = [
            if player <= 50.0 { 300.0 } else { player },
            if enemy <= 50.0 { 200.0 } else { enemy },
        ];
    }

    pub fn contacts(&mut self, game_flags: u32) {
        self.resolve_contacts(game_flags, false);
    }

    fn resolve_contacts(&mut self, game_flags: u32, multi_target: bool) {
        sort_hits(&mut self.targets);
        for target in self.players.iter_mut().flatten().chain(&mut self.targets) {
            target.prepare();
        }
        if game_flags & 8 != 0 {
            return;
        }
        for player in self.players.iter_mut().flatten() {
            player_contacts(
                player,
                &mut self.targets,
                &self.rooms,
                &mut self.breakables,
                &mut self.spikes,
                self.range[0],
                multi_target,
            );
        }
        for index in 0..self.targets.len() {
            let (before, tail) = self.targets.split_at_mut(index);
            let (actor, after) = tail.split_first_mut().unwrap();
            enemy_contacts(
                actor,
                before,
                after,
                &mut self.breakables,
                &mut self.spikes,
                self.range[1],
            );
        }
    }
}

fn player_contacts(
    player: &mut Opponent,
    targets: &mut [Opponent],
    rooms: &crate::coop::RoomHolds,
    breakables: &mut [Opponent],
    spikes: &mut [Opponent],
    range: f32,
    multi_target: bool,
) {
    // Keep the first outgoing contact for the attacker's reaction.
    let multiple = multi_target && matches!(player.action, 0x32..=0x37) && player.strike.active();
    let low = player.position.z - range;
    let high = player.position.z + range;
    for other in &mut *targets {
        if other.position.z < low || !rooms.can_target(player.id, other.id) {
            continue;
        }
        if other.position.z > high {
            break;
        }
        if (player.strike.hit_object.is_none() || multiple && other.human()) && player.attacking() {
            player.player_hit(other, multiple);
        }
        if player.last_hit.is_none()
            && player.body != Hit::None
            && other.attacking()
            && player.collision_flags & IGNORE_PLAYER == 0
        {
            if other.category == CALTROPS {
                if player.body.intersects(other.strike.hits[0]) {
                    player.spike_hit(other, spikes);
                }
            } else if !other.ignores(player) && !other.chase_exempt && other.hits(player) {
                other.strike_target(player);
            }
        }
    }
    if player.strike.hit_object.is_none() && player.attacking() {
        for other in breakables {
            if (low..=high).contains(&other.position.z) {
                player.player_hit(other, false);
            }
        }
    }
    let mut shared_pickup = None;
    for other in targets {
        if other.position.z < low || !rooms.can_target(player.id, other.id) {
            continue;
        }
        if other.position.z > high {
            break;
        }
        if other.category == 20000 || player.last_hit.is_some() {
            continue;
        }
        if other.last_hit.is_none() {
            if other.body.intersects(player.body) {
                player.contact(other);
            }
        } else if player.id == crate::coop::PARTNER
            && other.last_hit == Some(0)
            && other.hit_confirmed == 0
            && other.item_flags & 0x24 == 4
            && other.item_attack() == 1
            && !other.attacking()
            && other.body.intersects(player.body)
        {
            shared_pickup = Some(other.id);
        }
    }
    // Preserve every ordinary contact and the item's first claimant.
    // P1 runs first and takes the lock if the item fits their inventory.
    if player.last_hit.is_none()
        && let Some(id) = shared_pickup
    {
        player.last_hit = Some(id);
        player.hit_confirmed = 0;
    }
}

fn enemy_contacts(
    actor: &mut Opponent,
    before: &mut [Opponent],
    after: &mut [Opponent],
    breakables: &mut [Opponent],
    spikes: &mut [Opponent],
    range: f32,
) {
    let bounds = actor.position.z - range..=actor.position.z + range;
    // Both retail attack gates inspect slot zero twice.
    if actor.first_slot() {
        for other in before.iter_mut().chain(&mut *after) {
            if !bounds.contains(&other.position.z)
                || (other.first_slot() && other.body == Hit::None)
                || !other.targetable()
            {
                continue;
            }
            if actor.category == CALTROPS {
                if actor.body.intersects(other.strike.hits[0]) {
                    other.spike_hit(actor, spikes);
                }
            } else if !actor.ignores(other)
                && actor.friendly(other)
                && actor.hits(other)
                && actor.strike_target(other)
            {
                break;
            }
        }
        for other in breakables {
            if bounds.contains(&other.position.z) && actor.hits(other) && actor.strike_target(other)
            {
                break;
            }
        }
    }
    for other in before.iter_mut().chain(after) {
        if other.last_hit.is_some() || !bounds.contains(&other.position.z) {
            continue;
        }
        if other.first_slot() {
            if !actor.targetable() {
                continue;
            }
            if other.category == CALTROPS {
                if actor.body.intersects(other.strike.hits[0]) {
                    actor.spike_hit(other, spikes);
                }
                continue;
            }
            if other.ignores(actor) {
                continue;
            }
            if (other.friendly(actor) || (10001..=29998).contains(&other.category))
                && other.hits(actor)
                && other.strike_target(actor)
            {
                break;
            }
        }
        if actor.last_hit.is_none()
            && other.last_hit.is_none()
            && (!(10000..=29998).contains(&actor.category)
                || !(10000..=29998).contains(&other.category))
            && other.body.intersects(actor.body)
        {
            actor.contact(other);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn near_target_keeps_player_on_tie_and_excludes_dead_and_special_actors() {
        use glam::Vec3;
        let make = |id, definition, life, x| Opponent {
            id,
            definition,
            life,
            category: 100,
            stage_position: Vec3::X * x,
            ..Default::default()
        };
        let mut combat = Combat::default();
        combat.players[0] = Some(make(2, 1, 15., 50.));
        combat.targets.extend([
            make(3, 0x33, 100., 10.),
            make(4, 1, 0.99, 20.),
            make(5, 1, 1., -50.),
        ]);
        assert!(combat.near_target(Vec3::ZERO, 2500.).is_none());
        assert_eq!(combat.near_target(Vec3::ZERO, 2501.).unwrap().id, 2);
        assert_eq!(combat.near_target(Vec3::NEG_X, 2500.).unwrap().id, 5);
    }

    fn actor(id: usize, z: f32) -> Opponent {
        let position = glam::Vec3::Z * z;
        Opponent {
            id,
            position,
            stage_position: position,
            category: 1000,
            body: Hit::Sphere {
                center: position,
                radius: 1.0,
            },
            ..Default::default()
        }
    }

    #[test]
    fn shared_pickup_yields_to_other_contacts_and_attacks() {
        let mut drop = actor(11, 0.);
        drop.category = 10085;
        drop.item_flags = 4;
        let mut combat = Combat {
            players: [Some(actor(0, -1.)), Some(actor(1, 1.))],
            targets: vec![drop, actor(12, 2.)],
            ..Default::default()
        };
        combat.contacts(0);
        assert_eq!(
            combat.players.map(|p| p.unwrap().last_hit),
            [Some(11), Some(12)]
        );
        assert_eq!(combat.targets[0].last_hit, Some(0));
        assert_eq!(combat.targets[1].last_hit, Some(1));

        combat.targets[1].body = Hit::None;
        combat.targets[1].strike.hits[0] = actor(12, 2.).body;
        combat.contacts(0);
        let partner = combat.players[1].unwrap();
        assert_eq!((partner.last_hit, partner.hit_confirmed), (Some(12), 2));
        assert_eq!(combat.targets[1].strike.hit_object, Some(1));

        combat.targets.pop();
        combat.contacts(0);
        assert_eq!(combat.players.map(|p| p.unwrap().last_hit), [Some(11); 2]);
        assert_eq!(combat.targets[0].last_hit, Some(0));
    }

    #[test]
    fn local_secondary_contacts_require_an_active_melee_attack_and_a_character() {
        let mut player = actor(7, 0.);
        player.action = 0x33;
        player.strike.hits[0] = actor(3, 5.).body;
        player.strike.slots[0] = Some(super::super::Attack {
            slot: 0,
            shape: 1,
            radius: 1,
            height: 1,
            damage: 1,
            impact: 0,
            offset: [0; 3],
            flags: 0,
            bones: [0; 2],
        });
        let mut combat = Combat {
            players: [None, Some(player)],
            targets: vec![actor(1, 5.), actor(2, 5.)],
            ..Default::default()
        };
        combat.resolve_contacts(0, true);
        assert_eq!(combat.players[1].unwrap().strike.hit_object, Some(1));
        assert!(combat.targets.iter().all(|o| o.last_hit == Some(7)));
        for (action, category, flags, active) in [
            (0x61, 1000, 0, true),
            (0x33, 10001, 0, true),
            (0x33, 1000, IGNORE_PLAYER, true),
            (0x33, 1000, 0, false),
        ] {
            let p = combat.players[1].as_mut().unwrap();
            p.action = action;
            if !active {
                p.strike.slots[0] = None;
            }
            combat.targets[1].category = category;
            combat.targets[1].collision_flags = flags;
            combat.resolve_contacts(0, true);
            assert_eq!(combat.targets[0].last_hit, Some(7));
            assert_eq!(combat.targets[1].last_hit, None);
        }
    }

    #[test]
    fn one_pass_can_hide_a_target_until_the_following_tick() {
        let mut player = actor(0, 0.0);
        player.strike.hits[1] = actor(3, 5.0).body;
        let mut combat = Combat {
            players: [Some(player), None],
            targets: vec![actor(1, 500.0), actor(2, 400.0), actor(3, 5.0)],
            ..Default::default()
        };
        combat.contacts(0);
        assert_eq!(combat.targets[0].id, 2);
        assert_eq!(combat.players[0].unwrap().strike.hit_object, None);
        combat.contacts(0);
        assert_eq!(combat.players[0].unwrap().strike.hit_object, Some(3));
        assert_eq!(combat.targets[0].last_hit, Some(0));
        combat.contacts(8);
        assert_eq!(combat.players[0].unwrap().strike.hit_object, None);
        assert_eq!(combat.targets[0].last_hit, None);
        assert_eq!(combat.targets[0].hit_confirmed, 1);
    }

    #[test]
    fn first_actor_beats_breakables_but_all_breakables_can_be_hit() {
        let mut combat = Combat::default();
        let mut player = actor(0, 0.0);
        player.strike.hits[0] = actor(1, 5.0).body;
        combat.players[0] = Some(player);
        combat.targets.push(actor(1, 5.0));
        combat.insert_breakable(actor(2, 4.0));
        combat.insert_breakable(actor(3, 6.0));
        combat.contacts(0);
        assert_eq!(combat.players[0].unwrap().strike.hit_object, Some(1));
        assert!(combat.breakables.iter().all(|b| b.last_hit.is_none()));
        combat.targets[0].collision_flags |= IGNORE_PLAYER;
        combat.contacts(0);
        assert_eq!(combat.players[0].unwrap().strike.hit_object, Some(3));
        assert!(combat.breakables.iter().all(|b| b.last_hit == Some(0)));
    }

    #[test]
    fn only_player_pass_accepts_an_attack_in_slot_one_alone() {
        let mut attacker = actor(3, 10.0);
        attacker.attack_filter = FRIENDLY;
        attacker.strike.hits[1] = actor(0, 0.0).body;
        let mut combat = Combat {
            targets: vec![attacker, actor(4, 0.0)],
            ..Default::default()
        };
        combat.contacts(0);
        assert_eq!(combat.targets[0].last_hit, None);
        combat.targets.pop();
        combat.targets[0] = attacker;
        combat.players[0] = Some(actor(0, 0.0));
        combat.contacts(0);
        assert_eq!(combat.players[0].unwrap().last_hit, Some(3));
        assert_eq!(combat.players[0].unwrap().hit_confirmed, 2);
        combat.targets[0].attack_filter = IGNORE_OWNER;
        combat.targets[0].owner = Some(0);
        combat.contacts(0);
        assert_eq!(combat.players[0].unwrap().last_hit, None);
    }

    #[test]
    fn caltrops_choose_the_first_touching_spike_with_its_own_one_way_flag() {
        let mut cluster = actor(2, 10.0);
        cluster.category = CALTROPS;
        cluster.spikes = [None, Some(20), Some(21), Some(22)];
        let mut spikes = Vec::new();
        for (id, z) in [(20, 5.0), (21, 0.5), (22, 0.0)] {
            let mut spike = actor(id, z);
            spike.strike.hits[0] = spike.body;
            spikes.push(spike);
        }
        spikes[1].collision_flags = ONE_WAY;
        cluster.strike.hits[0] = actor(0, 0.0).body;
        let mut combat = Combat {
            spikes,
            targets: vec![cluster],
            players: [Some(actor(0, 0.0)), None],
            ..Default::default()
        };
        combat.contacts(0);
        let player = combat.players[0].unwrap();
        assert_eq!((player.last_hit, player.hit_confirmed), (Some(21), 1));
        assert!(combat.spikes.iter().all(|s| s.strike.hit_object.is_none()));
    }
}
