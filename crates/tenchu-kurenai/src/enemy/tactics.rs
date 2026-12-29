use super::{Enemy, Roster};
use crate::{
    Stage,
    math::wrap,
    mission::Mission,
    player::{Actor, Resources},
};
use std::f32::consts::FRAC_PI_2;
use tenchu_assets::{
    Result,
    kurenai::character::{Choices, Definition},
};

fn choose(
    range: f32,
    def: &Definition,
    table: &[Choices; 3],
    m: &mut Mission,
    timer: &mut impl FnMut() -> u16,
) -> Option<usize> {
    let band = def.ranges.iter().position(|&r| range < r)?;
    let row = &table[band];
    let roll = m.random.integer(100, timer());
    let mut sum = 0;
    row.weights
        .iter()
        .take(row.count.max(0) as usize)
        .position(|&weight| {
            sum += i32::from(weight);
            weight != 0 && roll < sum
        })
}

impl Enemy {
    pub(super) fn turn_move(
        &self,
        roster: &Roster,
        stage: &Stage,
        distance: f32,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> i32 {
        let c = &self.unit.actor;
        if matches!(c.definition, 6 | 7)
            && let Some(partner) = roster
                .running()
                .find(|e| e.unit.actor.definition == 13 - c.definition && e.unit.actor.life > 1.)
        {
            let d = partner.unit.actor.stage_position - c.stage_position;
            return if wrap(d.x.atan2(d.z) - c.rotation.y) < 0. {
                2
            } else {
                1
            };
        }
        let angle = wrap(FRAC_PI_2 + c.rotation.y);
        match (
            self.danger(stage, m, angle, -distance),
            self.danger(stage, m, angle, distance),
        ) {
            (true, true) => 0,
            (false, true) => 1,
            (true, false) => 2,
            (false, false) => (m.random.draw(timer()) & 1) + 1,
        }
    }

    fn side_move(
        &self,
        roster: &Roster,
        stage: &Stage,
        jump: bool,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> u32 {
        match self.turn_move(roster, stage, 120., m, timer) {
            1 => {
                if jump {
                    0x8042
                } else {
                    0x8002
                }
            }
            2 => {
                if jump {
                    0x2042
                } else {
                    0x2002
                }
            }
            _ => 0,
        }
    }

    fn select_move(
        &mut self,
        roster: &Roster,
        stage: &Stage,
        choice: usize,
        duration: i32,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) {
        self.unit.actor.flags &= !0x200000;
        let c = &self.unit.actor;
        let yaw = c.rotation.y;
        let (phase, buttons) = match choice {
            0 => (20, 0),
            1 if !self.danger(stage, m, yaw, 50.) => (30, 0x1000),
            2 if self.state.retreat_delay <= 0 => {
                if self.danger(stage, m, yaw, -50.) {
                    (c.behavior_step, self.state.movement_buttons)
                } else {
                    (30, 0x4002)
                }
            }
            1..=3 => (30, self.side_move(roster, stage, false, m, timer)),
            4 if c.target_distance < 170. => (10, self.state.movement_buttons),
            4 => (
                60,
                if self.danger(stage, m, yaw, 50.) {
                    self.state.movement_buttons
                } else {
                    0x1042
                },
            ),
            5 if self.state.retreat_delay <= 0 => (
                60,
                if self.danger(stage, m, yaw, -50.) {
                    self.state.movement_buttons
                } else {
                    0x4042
                },
            ),
            5 | 6 => (60, self.side_move(roster, stage, true, m, timer)),
            7 => {
                self.state.escape_step = 0;
                (85, self.state.movement_buttons)
            }
            8 => (60, 0x44),
            9 => (60, 0x4040),
            10 => (60, 0x8000000),
            11 => (40, 0),
            12 => (10, 0),
            _ => (c.behavior_step, self.state.movement_buttons),
        };
        self.unit.actor.behavior_step = phase;
        self.state.movement_buttons = buttons;
        self.unit.actor.item_evasion_cooldown = duration;
    }

    fn paired_attack(&self, roster: &Roster) -> u8 {
        let Some(other) = roster
            .running()
            .find(|e| e.unit.actor.definition == 6 && e.unit.actor.life >= 1.)
        else {
            return 3;
        };
        let t = &other.unit.actor;
        if t.action_flags & 0x110400 != 0 {
            2
        } else if self.unit.actor.target_distance < 400. {
            1
        } else if t.target_distance > 400. {
            2
        } else {
            0
        }
    }

    fn attack_choice(
        &mut self,
        roster: &Roster,
        data: &Resources,
        stage: &Stage,
        target: &Actor,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let c = &mut self.unit.actor;
        let def = data.character(c);
        let distance = c.target_distance;
        if matches!(target.actor.action, 67 | 69 | 106 | 76) {
            c.behavior_step = 10;
            return Ok(());
        }
        if self.state.special_attack_ready != 0
            && c.life < 0.7 * c.maximum_life
            && match c.definition {
                25 => target.actor.life < 30. && distance < def.ranges[1],
                26 => !m.items.items.iter().any(|item| item.code == 0x2769),
                27 => true,
                _ => false,
            }
            && m.random.integer(100, timer()) < 10
        {
            self.state.buttons = if c.definition == 27 { 0x84 } else { 0x2088 };
            c.behavior_step = 35;
            return Ok(());
        }
        let mode = c.guard.mode;
        let partner = if c.definition == 7 {
            self.paired_attack(roster)
        } else {
            3
        };
        let c = &mut self.unit.actor;
        if partner == 0 {
            c.behavior_step = 12;
            return Ok(());
        }
        let weights = data.weights(mode)?;
        let Some(mut i) = choose(distance, def, &weights.attack, m, timer) else {
            c.behavior_step = 0;
            return Ok(());
        };
        if matches!(i, 2..=4 | 7) {
            if partner == 1 {
                c.behavior_step = 12;
                return Ok(());
            }
            if partner == 2 {
                i = 5;
            }
        }
        if i > 14 {
            return Ok(());
        }
        let action = def
            .attack_actions
            .as_ref()
            .ok_or("Missing Kurenai attack selection table")?[i];
        let action = if action == 22 {
            if (target.actor.stage_position.y - c.stage_position.y).abs() > 200. {
                2
            } else {
                1
            }
        } else {
            action
        };
        self.attack_slot(roster, stage, def, action, m, timer);
        Ok(())
    }

    fn attack_slot(
        &mut self,
        roster: &Roster,
        stage: &Stage,
        def: &Definition,
        action: i8,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) {
        let c = &mut self.unit.actor;
        if c.flags & 0x20 != 0 && !(16..=19).contains(&action) {
            c.behavior_step = 20;
            c.item_evasion_cooldown = 10;
            return;
        }
        if c.flags & 0x200000 != 0 {
            if matches!(action, 17..=19) {
                c.behavior_step = 10;
                return;
            }
            c.flags &= !0x200000;
        }
        match action {
            1..=15 => {
                let slot = (action - 1) as usize;
                self.state.buttons =
                    [0x80, 0x84, 0x88][slot / 5] | [0, 0x1000, 0x8000, 0x4000, 0x2000][slot % 5];
                c.behavior_step = 35;
            }
            16 => (),
            17..=19 => {
                let distance = if action == 19 { 400. } else { 100. };
                c.item_evasion_cooldown = (distance / def.run) as i32;
                c.behavior_step = 65;
            }
            23..=26 => {
                c.behavior_step = match action {
                    23 => 70,
                    24 => 75,
                    _ => 80,
                };
                c.item_evasion_cooldown = 40;
                self.state.movement_buttons = if action == 26 {
                    self.side_move(roster, stage, false, m, timer)
                } else {
                    0x4002
                };
            }
            21 => {
                if c.target_distance < 200. {
                    self.state.buttons = 0x2080;
                    c.behavior_step = 35;
                } else {
                    c.item_evasion_cooldown = 60;
                    c.behavior_step = 85;
                    self.state.escape_step = 0;
                    self.state.behavior_time = 0;
                }
            }
            // These comparisons use the behavior phase, not the selected action.
            27 | 28 => {
                self.state.buttons = if c.target_distance >= 400. {
                    match m.random.integer(100, timer()) {
                        ..40 => 0x8080,
                        40..60 => 0x4080,
                        60..90 => 0x2080,
                        _ => {
                            c.behavior_step = 17;
                            0
                        }
                    }
                } else if c.behavior_step == 27 {
                    0x80
                } else {
                    0x1080
                };
            }
            29 | 30 => {
                self.state.buttons = if c.target_distance < 400. {
                    match m.random.integer(100, timer()) {
                        ..50 => 0x80,
                        50..80 => 0x1080,
                        _ => {
                            c.behavior_step = 16;
                            0
                        }
                    }
                } else if c.behavior_step == 29 {
                    0x4080
                } else {
                    0x8080
                };
            }
            31 | 32 => {
                self.state.buttons = if roster
                    .running()
                    .any(|e| e.unit.actor.definition == 6 && e.unit.actor.life > 1.)
                {
                    let chance = if c.target_distance < 500. { 70 } else { 10 };
                    if m.random.integer(100, timer()) < chance {
                        0x4080
                    } else {
                        0x84
                    }
                } else if action == 31 {
                    0x8080
                } else {
                    0x2080
                };
            }
            _ => c.behavior_step = 35,
        }
    }

    pub(super) fn tactics(
        &mut self,
        roster: &Roster,
        data: &Resources,
        stage: &Stage,
        player: &Actor,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let c = &mut self.unit.actor;
        let def = data.character(c);
        let target = roster
            .actor(c.target, player)
            .ok_or("Missing Kurenai tactical target")?;
        let range = c.target_distance;
        let phase = c.behavior_step;
        let sees = c.flags & 0x80000000 != 0;
        match phase {
            5 => self.bs02_run(data, target),
            10 => {
                if m.difficulty > 0
                    && target.actor.action_flags & 0x40 != 0
                    && range < 190.
                    && (c.stage_position.y - target.actor.position.y).abs() < 20.
                {
                    self.state.buttons = 0x10000000;
                } else {
                    c.behavior_step =
                        match choose(range, def, &data.weights(c.guard.mode)?.tactic, m, timer) {
                            None => 0,
                            Some(0) => 12,
                            Some(1) => 40,
                            _ => phase,
                        };
                }
            }
            12 => {
                if let Some(i) = choose(range, def, &data.weights(c.guard.mode)?.movement, m, timer)
                {
                    let duration = m.random.integer(60, timer()) + 30;
                    self.select_move(roster, stage, i, duration, m, timer);
                } else {
                    c.behavior_step = 0;
                }
            }
            40 => self.attack_choice(roster, data, stage, target, m, timer)?,
            15 | 71 | 76 | 81 => {
                self.state.buttons = match phase {
                    15 => 0x8000000,
                    71 => 0x80,
                    76 => 0x1080,
                    _ => 0x1084,
                };
                c.behavior_step = 35;
            }
            16 => c.behavior_step = 12,
            17 | 35 => c.behavior_step = 10,
            20 | 30 | 31 | 85 | 86 => {
                let duration = c.item_evasion_cooldown;
                c.item_evasion_cooldown = duration.wrapping_sub(1);
                if phase == 20 && sees {
                    self.look_target(roster, player, 0.1);
                }
                if duration <= 0 {
                    let c = &mut self.unit.actor;
                    c.behavior_step = match phase {
                        85 => {
                            c.item_evasion_cooldown = 10;
                            86
                        }
                        86 => 0,
                        _ => 10,
                    };
                } else if phase == 85 {
                    self.run_away(data, stage, target, true, m, timer);
                } else if phase == 86 {
                    self.look_target(roster, player, 0.1);
                } else if phase != 20 {
                    self.state.buttons = self.state.movement_buttons;
                    if self.state.buttons & 0x1000 != 0 && range < 170. {
                        self.unit.actor.behavior_step = 10;
                    }
                    if sees {
                        self.look_target(roster, player, 0.1);
                    }
                }
            }
            60 => {
                if sees {
                    self.look_target(roster, player, 0.1);
                }
                self.state.buttons = self.state.movement_buttons;
                self.unit.actor.behavior_step = 10;
            }
            65 | 70 | 75 | 80 => {
                self.look_target(roster, player, 0.1);
                let c = &mut self.unit.actor;
                c.item_evasion_cooldown = c.item_evasion_cooldown.wrapping_sub(1);
                if phase == 65 {
                    self.state.buttons = 0x1020;
                    if c.item_evasion_cooldown <= 0 || c.flags & 0x1000000 != 0 {
                        c.behavior_step = 10;
                    }
                } else {
                    self.state.buttons = self.state.movement_buttons;
                    if c.item_evasion_cooldown <= 0 {
                        c.behavior_step += 1;
                    }
                }
            }
            _ => (),
        }
        Ok(())
    }
}

impl Resources {
    pub(super) fn weights(
        &self,
        mode: u16,
    ) -> Result<&tenchu_assets::kurenai::character::AttackWeights> {
        self.guard_weights
            .get(usize::from(mode))
            .and_then(Option::as_ref)
            .ok_or_else(|| format!("Missing Kurenai combat weights for guard mode {mode}"))
    }
}
