//! Enemy scripts and reactions are selected by placement, independently
//! of the model currently assigned to an actor.
use crate::{
    actors,
    host::{Host, Memory, op},
};
use bytemuck::bytes_of;
use tenchu_assets::{ReadAt, Result};

const ALERT_STANCE: u32 = 0x8000;
const INHIBIT: u32 = 0x10000;
const CHANGING: u32 = 0x20000;
const PATROL: u32 = 0x40000;
const RECOVERING: u32 = 0x80000;
const SECOND_SCRIPT: u32 = 0x200;
const RESTART_NEAREST: u32 = 0x400;
const SEARCHED: i16 = 2;
const WATCHED: i16 = 4;
const FOUGHT: i16 = 8;

#[derive(Default)]
struct Decision {
    combat: u32,
    enemy: u32,
    script: u32,
    queued: u32,
    mission: u32,
    render: u32,
    alert: u16,
    history: i16,
    recovery: i16,
    phase: u16,
    route: u16,
    command: u16,
    model: u16,
    animation: i32,
    action_94: bool,
    can_draw: bool,
    show_weapon: bool,
}

#[repr(u32)]
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Response {
    Wait,
    Patrol,
    StartSearch,
    Watch,
    Search,
    Assess,
    Combat,
    Return,
    Fallen,
    Object,
    Follow,
    Item,
    Light,
    Script,
    Draw = crate::Pad::LEFT_THUMB as u32,
}

impl Decision {
    fn choose_route(&mut self) {
        if self.enemy & SECOND_SCRIPT != 0 {
            return;
        }
        // Placement bits use watched, searched, fought in that order.
        let mut mask = 0;
        for (trigger, seen) in [(0x40, WATCHED), (0x80, SEARCHED), (0x100, FOUGHT)] {
            if self.enemy & trigger != 0 {
                mask |= seen;
            }
        }
        if self.history & mask != 0 {
            self.route = 1;
            self.command = 0;
            self.history = 0;
            self.enemy |= SECOND_SCRIPT;
        }
    }

    fn patrol(&mut self) -> Response {
        self.choose_route();
        for (mask, response) in [
            (0x200000, Response::Return),
            (0x400000, Response::Fallen),
            (0x800000, Response::Object),
            (32, Response::Follow),
            (16, Response::Item),
            (4, Response::Light),
        ] {
            if self.combat & mask != 0 {
                return response;
            }
        }
        if self.combat & PATROL != 0 {
            if self.combat & RECOVERING == 0 {
                return Response::Script;
            }
            // Even an inhibited patrol consumes a recovery frame.
            let previous = self.recovery;
            self.recovery = self.recovery.wrapping_sub(1);
            if previous < 0 && self.combat & (INHIBIT | CHANGING) == 0 {
                self.phase = 0;
                self.script &= !0x80000000;
                self.combat &= !RECOVERING;
                return Response::Wait;
            }
        }
        self.enemy |= RESTART_NEAREST;
        Response::Patrol
    }

    fn armed(&mut self) -> Response {
        let mut reveal = || self.show_weapon = self.render & 0x100000 != 0;
        match self.alert {
            0 if self.mission & 2 == 0 => Response::Draw,
            0 => {
                reveal();
                Response::Patrol
            }
            1 => {
                self.history |= 1;
                Response::Patrol
            }
            2 => {
                if self.animation != 9 {
                    reveal();
                }
                self.history |= SEARCHED;
                Response::Search
            }
            4 => {
                self.history |= WATCHED;
                Response::Assess
            }
            8 => {
                self.history |= FOUGHT;
                if self.mission & 1 == 0 && !matches!(self.model, 15 | 20) {
                    reveal();
                }
                if self.action_94 {
                    self.queued = 0x80000000;
                }
                Response::Combat
            }
            _ => Response::Wait,
        }
    }

    fn choose(&mut self) -> Response {
        if self.combat & ALERT_STANCE != 0 {
            return self.armed();
        }
        match self.alert {
            0 => self.patrol(),
            1 => Response::Patrol,
            2 | 4 | 8 => {
                self.history |= self.alert as i16;
                self.enemy |= RESTART_NEAREST;
                match self.alert {
                    2 => Response::StartSearch,
                    4 => Response::Watch,
                    _ if self.can_draw => Response::Draw,
                    _ => Response::Wait,
                }
            }
            _ => Response::Wait,
        }
    }
}

const ALTERNATE: u32 = 1 << 16;

impl Response {
    fn dispatch(self, id: u16) -> Result<u32> {
        use Response::*;
        let interrupt = if self == Patrol { 0 } else { ALTERNATE };
        let slot = match self {
            Patrol => 0,
            StartSearch => 1,
            Watch => 2,
            Search => 3,
            Assess => 4,
            Combat => 5,
            _ => return Ok(self as u32),
        };
        // Row 21 uses guard investigation but switches to boss combat.
        Ok(match id {
            1 => op::EscortRoute,
            2 | 3 => [
                op::EnemyPatrol | ALTERNATE,
                op::CivilianStart,
                op::CivilianWatch,
                op::CivilianSearch,
                op::CivilianThreat,
                op::CivilianFlee,
            ][slot],
            21 if self == Combat => op::BossFight,
            4..=20 | 22 | 55..=57 | 71 | 72 => [
                op::PatrolBoss,
                op::BossStartSearch,
                op::BossWatchTarget,
                op::BossSearchArea,
                op::BossAssessThreat,
                op::BossFight,
            ][slot],
            21 | 23..=54 | 61 | 64..=69 | 73..=76 => [
                op::EnemyPatrol,
                op::GuardStartSearch,
                op::GuardWatchTarget,
                op::GuardSearchArea,
                op::GuardAssessThreat,
                op::GuardFight,
            ][slot],
            58 => op::IdleStageGuard | interrupt,
            59 | 70 => op::GuardDialogue | interrupt,
            60 => op::SceneryDialogue | interrupt,
            62 => op::EnemyJumpCombat,
            63 => op::GuardFight,
            _ => return Err(format!("Missing RFD response row {id}")),
        })
    }
}

impl<S: ReadAt> Host<S> {
    pub(super) fn choose_input(
        &mut self,
        ram: &mut Memory<'_>,
        [actor, mission, player, second]: [u32; 4],
    ) -> Result<u32> {
        let mut state = Decision {
            combat: ram.read(actor + 1228)?,
            enemy: ram.read(actor + 1232)?,
            script: ram.read(actor + 1248)?,
            queued: ram.read(actor + 1196)?,
            mission,
            render: ram.read(actor + 372)?,
            alert: ram.read(actor + 1224)?,
            history: ram.read(actor + 1342)?,
            recovery: ram.read(actor + 1332)?,
            phase: ram.read(actor + 1276)?,
            route: ram.read(actor + 1246)?,
            command: ram.read(actor + 1240)?,
            model: ram.read(actor + 376)?,
            animation: ram.read(actor + 792)?,
            ..Default::default()
        };
        if mission & 9 == 0
            && state.combat & INHIBIT == 0
            && state.queued == 0
            && !self.tools.tweaks.stealth
            && self.tools.guards.seeking_cover(ram, actor)?
        {
            return Ok(14);
        }
        if state.alert == 8 {
            if state.combat & ALERT_STANCE != 0 {
                state.action_94 = ram.read::<u8>(actor + 156)? != 0
                    && ram.read::<u16>(ram.read::<u32>(actor + 1172)? + 224 * 6)? != 25
                    && ram.read::<u32>(actor + 1268)? == player;
            } else {
                for target in [player, second] {
                    if target != 0
                        && self
                            .actors
                            .request(ram, op::ActorEligibility, [target, 0, 0, 0])?
                            != 2
                    {
                        state.can_draw = true;
                        break;
                    }
                }
            }
        }
        let choice = state.choose();
        ram.write(actor + 1228, bytes_of(&[state.combat, state.enemy]))?;
        ram.write(actor + 1248, bytes_of(&state.script))?;
        ram.write(actor + 1196, bytes_of(&state.queued))?;
        ram.write(actor + 1342, bytes_of(&state.history))?;
        ram.write(actor + 1332, bytes_of(&state.recovery))?;
        ram.write(actor + 1276, bytes_of(&state.phase))?;
        ram.write(actor + 1246, bytes_of(&state.route))?;
        ram.write(actor + 1240, bytes_of(&state.command))?;
        if state.show_weapon {
            actors::visibility(ram, actor + 160, true, false)?;
        }
        choice.dispatch(ram.read(actor + 1222)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn placement_21_investigates_like_a_guard_until_combat() -> Result<()> {
        use Response::*;
        for action in [Patrol, StartSearch, Watch, Search, Assess] {
            assert_eq!(action.dispatch(21)?, action.dispatch(23)?);
            assert_ne!(action.dispatch(21)?, action.dispatch(22)?);
        }
        assert_eq!(Combat.dispatch(21)?, Combat.dispatch(22)?);
        assert_ne!(Combat.dispatch(21)?, Combat.dispatch(23)?);
        Ok(())
    }

    #[test]
    fn dialogue_and_surprise_combat_override_the_usual_alert_sequence() -> Result<()> {
        use Response::*;
        for id in [58, 59, 60, 70] {
            assert_ne!(Patrol.dispatch(id)?, Watch.dispatch(id)?);
            assert_eq!(Combat.dispatch(id)?, Watch.dispatch(id)?);
            assert_eq!(Item.dispatch(id)?, Item.dispatch(23)?);
        }
        for action in [Patrol, StartSearch, Watch, Search, Assess, Combat] {
            assert_eq!(action.dispatch(62)?, op::EnemyJumpCombat);
            assert_eq!(action.dispatch(63)?, op::GuardFight);
        }
        Ok(())
    }

    #[test]
    fn alert_changes_script_before_investigation_takes_priority() {
        let mut d = Decision {
            enemy: 0x40,
            command: 9,
            combat: PATROL | 0x400000 | 0x800000,
            history: WATCHED,
            ..Default::default()
        };
        assert_eq!(d.choose(), Response::Fallen);
        assert_eq!((d.route, d.command, d.history), (1, 0, 0));
        d.command = 3;
        d.history = WATCHED;
        d.combat = PATROL;
        assert_eq!(d.choose(), Response::Script);
        assert_eq!((d.command, d.history), (3, WATCHED));
    }
    #[test]
    fn recovery_uses_the_previous_count_even_when_movement_changes() {
        let mut d = Decision {
            phase: 5,
            combat: PATROL | RECOVERING | CHANGING,
            script: 0x80000007,
            ..Default::default()
        };
        assert_eq!(d.choose(), Response::Patrol);
        assert_eq!(d.recovery, -1);
        assert_eq!(d.choose(), Response::Patrol);
        assert_eq!(d.recovery, -2);
        d.combat &= !CHANGING;
        assert_eq!(d.choose(), Response::Wait);
        assert_eq!((d.phase, d.script, d.recovery), (0, 7, -3));
        assert_eq!(d.choose(), Response::Script);
    }
}
