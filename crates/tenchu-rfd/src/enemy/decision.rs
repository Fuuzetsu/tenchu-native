use bytemuck::{Pod, Zeroable};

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

#[derive(Clone, Copy, Pod, Zeroable, Default)]
#[repr(C)]
pub(super) struct Decision {
    pub combat: u32,
    pub enemy: u32,
    pub script: u32,
    pub queued: u32,
    pub mission: u32,
    pub render: u32,
    pub alert: u16,
    pub history: i16,
    pub recovery: i16,
    pub phase: u16,
    pub route: u16,
    pub command: u16,
    pub model: i32,
    pub animation: i32,
    pub action_94: u8,
    pub player: u8,
    pub second: u8,
    pub show_weapon: u8,
}

#[repr(u32)]
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub(super) enum Response {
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
        let mut reveal = || self.show_weapon = u8::from(self.render & 0x100000 != 0);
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
                if self.action_94 != 0 {
                    self.queued = 0x80000000;
                }
                Response::Combat
            }
            _ => Response::Wait,
        }
    }

    pub fn choose(&mut self) -> Response {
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
                    _ if self.player != 0 || self.second != 0 => Response::Draw,
                    _ => Response::Wait,
                }
            }
            _ => Response::Wait,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
