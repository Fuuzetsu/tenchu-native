use super::{GameControl, Mission, Players, Request, Result, Roster};
use crate::enemy::Enemy;

impl GameControl {
    pub(super) fn target_mut<'a>(
        &self,
        roster: &'a mut Roster,
        index: usize,
    ) -> Result<&'a mut Enemy> {
        self.targets[index]
            .and_then(|i| roster.get_mut(i))
            .ok_or_else(|| format!("Missing Kurenai story target {index}"))
    }
}

impl Roster {
    fn battle_others(&mut self, sleep: bool) {
        for i in 0..self.slot_count() {
            if let Some(e) = self.get_mut(i)
                && e.unit.actor.model_resource >= 23
                && e.state.removal_flags == 0
            {
                e.state.sleep = sleep;
                if sleep {
                    e.unit.actor.action_flags2 |= 0x800000000;
                } else {
                    e.unit.actor.action_flags2 &= !0x800000000;
                }
            }
        }
    }
}

impl Mission {
    pub(super) fn episode_seven(
        &mut self,
        players: Players<'_>,
        roster: &mut Roster,
    ) -> Result<()> {
        if self.game.episode_step == 1 && self.game.find_bosses(roster, self.episode) {
            roster.battle_others(true);
            self.game.episode_step = 2;
        }
        if self.game.episode_step == 2
            && self.game.cutscene_status & 4 != 0
            && self.start_battle(roster, 2, 1)
        {
            self.game.episode_step = 3;
        }
        let g = &mut self.game;
        if g.episode_step == 3 && g.target(roster, 0)?.action_flags & 0x20 != 0 {
            g.judgment = 2;
            g.cutscene_status &= !4;
            roster.battle_others(false);
            g.slots[1].active = false;
            g.requests.push(Request::LoopMusic(14));
            g.episode_step = 4;
        }
        match g.episode_step {
            4 if g.judgment == 3 && players.cutscene_ready(g) => self.result_fade(),
            5 => self.finish_results(),
            _ => (),
        }
        Ok(())
    }

    pub(super) fn episode_eight(
        &mut self,
        players: Players<'_>,
        roster: &mut Roster,
    ) -> Result<()> {
        loop {
            let g = &mut self.game;
            let step = g.episode_step;
            match step {
                1 if g.find_bosses(roster, self.episode) => g.episode_step += 1,
                2 | 6 if g.cutscene_status & 4 != 0 => {
                    let second = g.episode_step == 6;
                    let (battle, mask) = if second { (4, 2) } else { (3, 1) };
                    if !self.start_battle(roster, battle, mask) {
                        break;
                    }
                    roster.battle_others(true);
                    self.game.episode_step += 1;
                }
                3 if g.target(roster, 0)?.life < 30. && players.can_shift(g) => {
                    g.stage_events |= 1;
                    g.episode_step += 1;
                }
                4 if g.cutscene_status & 4 == 0 => {
                    g.target_mut(roster, 0)?.state.sleep = true;
                    g.end_battle(roster, 1);
                    roster.battle_others(false);
                    g.slots[1].active = false;
                    g.episode_step += 1;
                }
                5 => {
                    match g.judgment {
                        4 => g.episode_step = 6,
                        6 => g.episode_step = 50,
                        _ => (),
                    }
                    break;
                }
                7 if g.target(roster, 1)?.action_flags & 0x20 != 0 && players.can_shift(g) => {
                    g.stage_events |= 2;
                    g.episode_step += 1;
                }
                8 if g.cutscene_status & 4 == 0 => {
                    g.slots[2].active = false;
                    g.end_battle(roster, 2);
                    roster.battle_others(false);
                    g.episode_step = 50;
                    break;
                }
                50 if g.judgment == 7 && players.cutscene_ready(g) => {
                    self.result_fade();
                    break;
                }
                51 => {
                    self.finish_results();
                    break;
                }
                _ => break,
            }
        }
        let g = &mut self.game;
        if self.episode == 8
            && g.cutscene_status & 4 == 0
            && players.cutscene_ready(g)
            && g.stage_read_status & 4 == 0
            && !self.score.undetected
        {
            g.special_end = true;
        }
        Ok(())
    }

    pub(super) fn final_battles(
        &mut self,
        players: Players<'_>,
        roster: &mut Roster,
    ) -> Result<()> {
        let first = if self.episode == 16 { 3 } else { 2 };
        loop {
            let g = &mut self.game;
            let step = g.episode_step;
            match step {
                1 if g.find_bosses(roster, self.episode) => (),
                2 | 6 => {
                    let i = usize::from(g.episode_step == 6);
                    if g.judgment != first + i as i16 || !self.start_battle(roster, 9 + i, 1 << i) {
                        break;
                    }
                }
                3 | 7
                    if g.target(roster, usize::from(g.episode_step == 7))?
                        .action_flags
                        & 0x20
                        != 0 => {}
                4 | 8 if players.can_shift(g) => {
                    g.stage_events |= if g.episode_step == 4 { 2 } else { 4 }
                }
                5 | 9 if g.cutscene_status & 4 == 0 => {
                    g.end_battle(roster, if g.episode_step == 5 { 1 } else { 2 })
                }
                _ => break,
            }
            self.game.episode_step += 1;
        }
        Ok(())
    }
}
