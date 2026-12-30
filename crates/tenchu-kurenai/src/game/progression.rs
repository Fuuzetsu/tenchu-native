//! Episode selection uses live character slots and score flags when results are requested.
use super::{Exit, Request, Screen};
use crate::{
    character::Character,
    coop::Partner,
    enemy::{Enemy, Roster},
    mission::Mission,
    player::{Player, Resources, Warp},
};
use tenchu_assets::{Result, kurenai::Start};

impl Roster {
    pub(crate) fn find_model(&self, resource: u16) -> Option<usize> {
        (0..self.slot_count()).find(|&i| {
            self.get(i)
                .is_some_and(|e| e.unit.actor.model_resource == resource)
        })
    }
}

impl Mission {
    pub fn next_episode(
        &self,
        roster: &Roster,
        player: &Character,
        partner: Option<&Partner>,
    ) -> Result<u8> {
        let next = match self.episode {
            0 => {
                let survivor = (0..roster.slot_count())
                    .filter_map(|i| roster.get(i))
                    .any(|e| {
                        let c = &e.unit.actor;
                        c.model_resource != 16 && (c.life > 0. || c.life.is_nan())
                    });
                if survivor { 1 } else { 2 }
            }
            1 => 3,
            2 => 4,
            3 | 4 => 5,
            5 => 6,
            6 => 7 + u8::from(self.score.undetected),
            7 | 8 => {
                let carries = |c: &Character| c.inventory.count(crate::items::ROUTE_ITEM) != 0;
                9 + u8::from(carries(player) || partner.is_some_and(|p| carries(&p.player.actor)))
            }
            9 | 10 => 11,
            11 => 12,
            12 => {
                let enemy = roster.get(0).ok_or("Missing Kurenai episode 13 boss")?;
                if enemy.unit.actor.action_flags & 0x20 != 0 {
                    13
                } else {
                    14
                }
            }
            13 | 14 => 15,
            15 => {
                let enemy = roster
                    .find_model(13)
                    .and_then(|i| roster.get(i))
                    .ok_or("Missing Kurenai episode 16 boss")?;
                if enemy.unit.actor.action_flags & 0x20 != 0 {
                    17
                } else {
                    16
                }
            }
            _ => 100,
        };
        Ok(next)
    }

    pub(crate) fn story_requests(
        &mut self,
        data: &Resources,
        player: &Player,
        partner: Option<&Partner>,
        roster: &mut Roster,
    ) -> Result<()> {
        if self.game.screen == Screen::Leaving(Exit::Results) && self.game.next_episode.is_none() {
            self.game.next_episode = Some(self.next_episode(roster, &player.actor, partner)?);
        }
        for i in 0..self.game.requests.len() {
            if self.game.requests[i] == Request::ClearBattleEffects {
                for slot in 0..roster.slot_count() {
                    if let Some(e) = roster.get_mut(slot)
                        && e.unit.actor.definition == 6
                    {
                        e.unit.actor.guard.mode = 5;
                        break;
                    }
                }
            }
            if let Request::WarpBoss {
                actor,
                point,
                battle,
            } = self.game.requests[i]
            {
                let enemy = actor
                    .checked_sub(0x100)
                    .and_then(|id| roster.get_mut(id))
                    .ok_or("Missing Kurenai boss checkpoint actor")?;
                if battle {
                    enemy.unit.actor.life = 0.1;
                    self.end_poison(&mut enemy.unit.actor);
                }
                enemy.warp(data, self, point)?;
            }
        }
        Ok(())
    }
}

impl Enemy {
    pub(crate) fn warp(&mut self, data: &Resources, m: &mut Mission, point: Start) -> Result<()> {
        self.unit.warp(data, m, point, Warp::Direct)?;
        self.state.behavior_time = 0;
        self.state.think_step = 0;
        self.state.think_time = 0;
        Ok(())
    }
}
