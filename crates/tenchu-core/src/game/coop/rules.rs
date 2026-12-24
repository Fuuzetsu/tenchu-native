use super::Game;
use crate::{collision::HIT, items::Kind};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Rules {
    pub melee: bool,
    pub projectiles: bool,
    pub explosives: bool,
    pub effects: bool,
    pub self_damage: bool,
    pub player_collision: bool,
}

impl Default for Rules {
    fn default() -> Self {
        Self {
            melee: false,
            projectiles: false,
            explosives: false,
            effects: false,
            self_damage: true,
            player_collision: true,
        }
    }
}

impl Rules {
    fn hits_teammates(self, kind: Kind) -> Option<bool> {
        match kind {
            Kind::Shuriken | Kind::Darts | Kind::Arrow | Kind::Gun => Some(self.projectiles),
            Kind::Grenade | Kind::Mine | Kind::Napalm | Kind::FireBreath | Kind::Lightning => {
                Some(self.explosives)
            }
            Kind::Caltrops | Kind::SmokeBomb | Kind::SleepingGas | Kind::PoisonedFood => {
                Some(self.effects)
            }
            _ => None,
        }
    }
}

impl crate::roster::Roster {
    // Automatic targeting happens before collision filtering, and some items
    // apply effects directly without ever producing a contact.
    pub(crate) fn blocks_item_target(&self, owner: usize, target: usize, kind: Kind) -> bool {
        self.coop_rules.is_some_and(|rules| {
            self.protected(target)
                || self.protected(owner)
                || (rules.hits_teammates(kind) == Some(false) && self.teammates(owner, target))
        })
    }
}

impl Game {
    pub fn coop_connected(&self, slot: usize) -> bool {
        self.coop
            .as_ref()
            .is_none_or(|c| c.players.get(slot).is_some_and(|p| p.connected))
    }

    pub(in crate::game) fn filter_coop_contacts(&mut self) {
        let Some(rules) = self.roster.coop_rules else {
            return;
        };
        for i in 0..self.collision.len {
            let contact = &self.collision.slots[i];
            let (owner, allowed, attack) =
                if let Some(item) = self.items.item_for_contact(&self.scene, i) {
                    let Some(owner) = item.owner() else { continue };
                    if matches!(item.behavior, crate::items::Behavior::Pickup { .. }) {
                        continue;
                    }
                    let Some(allowed) = rules.hits_teammates(item.kind) else {
                        continue;
                    };
                    (owner, allowed, true)
                } else if let Some(owner) = contact.actor() {
                    (
                        self.items.damage_owner(owner),
                        if contact.class & HIT != 0 {
                            rules.melee
                        } else {
                            rules.player_collision
                        },
                        contact.class & HIT != 0,
                    )
                } else {
                    continue;
                };
            if !self.roster.players.contains(&owner) {
                continue;
            }
            for j in 0..self.collision.len {
                let Some(target) = self.collision.slots[j].actor() else {
                    continue;
                };
                if !attack && self.collision.slots[j].class & HIT != 0 {
                    continue;
                }
                if !self.roster.players.contains(&target)
                    || (if owner == target {
                        !attack || rules.self_damage && !self.roster.protected(target)
                    } else {
                        if attack && (self.roster.protected(owner) || self.roster.protected(target))
                        {
                            false
                        } else if attack && !self.roster.teammates(owner, target) {
                            true
                        } else {
                            allowed
                        }
                    })
                {
                    continue;
                }
                // Remove both sides: a protected teammate must not consume the
                // weapon contact or stop the projectile before it reaches an enemy.
                for (a, b) in [(i, j), (j, i)] {
                    if self.collision.slots[a].results[b] != 0 {
                        self.collision.slots[a].results[b] = 0;
                        self.collision.slots[a].count -= 1;
                    }
                }
            }
        }
    }
}
