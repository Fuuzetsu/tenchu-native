use super::{Enemy, Roster};
use crate::{character::Character, mission::HitEvent, player::Resources};
use glam::Vec3;
use tenchu_assets::{Result, kurenai::patrol::Line};

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Participant {
    actor: Option<usize>,
    command: usize,
    frames: i16,
    action: i16,
    step: i16,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Talk {
    pub step: i16,
    pub midpoint: Vec3,
    pub sound: i16,
    roles: [Participant; 2],
}

impl Default for Talk {
    fn default() -> Self {
        Self {
            step: 100,
            midpoint: Vec3::ZERO,
            sound: -1,
            roles: Default::default(),
        }
    }
}

impl Participant {
    fn line(&self, roster: &Roster, index: usize) -> Result<Line> {
        roster
            .layout
            .talk
            .as_ref()
            .and_then(|script| script.roles.get(index))
            .and_then(|lines| lines.get(self.command))
            .copied()
            .ok_or_else(|| {
                format!(
                    "Missing Kurenai conversation role {index} line {}",
                    self.command
                )
            })
    }

    fn actor<'a>(&self, roster: &'a Roster) -> Option<&'a Character> {
        Some(&roster.get(self.actor?.checked_sub(0x100)?)?.unit.actor)
    }
}

impl Talk {
    pub(super) fn tick(
        &mut self,
        roster: &Roster,
        player: &Character,
        partner: Option<&Character>,
        events: &mut Vec<HitEvent>,
    ) -> Result<()> {
        match self.step {
            0 => {
                if let (Some(a), Some(b)) =
                    (self.roles[0].actor(roster), self.roles[1].actor(roster))
                {
                    self.midpoint = (a.stage_position + b.stage_position) * 0.5;
                    self.step = 1;
                }
            }
            1 => {
                let script = roster
                    .layout
                    .talk
                    .as_ref()
                    .ok_or("Missing Kurenai conversation")?;
                let in_range = |actor: &Character| {
                    (self.midpoint - actor.stage_position).length_squared()
                        < script.range * script.range
                };
                if in_range(player) || partner.is_some_and(in_range) {
                    self.step = 2;
                }
            }
            2 => {
                for i in 0..2 {
                    let role = &mut self.roles[i];
                    match role.step {
                        0 => {
                            let line = role.line(roster, i)?;
                            role.action = line.action;
                            role.frames = (line.duration * 60.) as i32 as i16;
                            role.step = if line.action == 3 { 100 } else { 1 };
                        }
                        1 => {
                            role.frames = role.frames.wrapping_sub(1);
                            if role.frames <= 0 {
                                role.command += 1;
                                role.step = 0;
                            }
                        }
                        _ => (),
                    }
                    if !matches!(role.actor(roster).map(|c| c.motion), Some(0x90 | 8 | 0x106)) {
                        for r in &mut self.roles {
                            r.action = 3;
                            r.step = 100;
                        }
                        if self.sound != -1 {
                            events.push(HitEvent::StopSound(self.sound as u16));
                        }
                    }
                }
                if self.roles.iter().all(|r| r.step == 100) {
                    self.step = 100;
                }
            }
            _ => (),
        }
        Ok(())
    }
}

impl Enemy {
    pub(super) fn request_talk(
        &mut self,
        data: &Resources,
        event: &mut Talk,
        index: usize,
    ) -> Result<()> {
        let role = event
            .roles
            .get_mut(index)
            .ok_or_else(|| format!("Invalid Kurenai conversation role {index}"))?;
        self.unit.change_motion(data, 0x106, 0)?;
        role.actor = Some(self.unit.actor.id);
        role.step = 0;
        role.action = 0;
        if index == 0 {
            event.step = 0;
        }
        self.state.patrol.counter = 0;
        self.state.patrol.wall_attempts = index as i16;
        self.unit.actor.behavior_step = 90;
        Ok(())
    }

    pub(super) fn talk_action(
        &mut self,
        roster: &Roster,
        data: &Resources,
        event: &mut Talk,
        events: &mut Vec<HitEvent>,
    ) -> Result<()> {
        let index = self.state.patrol.wall_attempts as usize;
        let role = event
            .roles
            .get(index)
            .ok_or("Invalid Kurenai conversation index")?;
        if role.action == self.state.patrol.counter {
            return Ok(());
        }
        match role.action {
            1 | 2 => {
                self.unit.model.hold(false);
                self.unit
                    .change_motion(data, if role.action == 1 { 0x90 } else { 0x106 }, 6)?;
                if role.action == 1 {
                    event.sound = role.line(roster, index)?.sound;
                    events.push(self.unit.actor.sound_event(event.sound as u16));
                }
            }
            3 => {
                self.unit.change_motion(data, 8, 6)?;
                self.state.patrol.advance();
                self.unit.actor.behavior_step = 1;
            }
            _ => (),
        }
        self.state.patrol.counter = role.action;
        Ok(())
    }
}
