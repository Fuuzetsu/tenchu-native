use super::{Roster, Task};
use crate::{
    character::Character,
    mission::{HitEvent, Mission},
    player::Resources,
};
use glam::Vec3;
use tenchu_assets::{Result, kurenai::patrol::Timing};

#[derive(Default, Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Noise {
    pub position: Vec3,
    pub range_squared: f32,
    pub kind: i16,
    pub frames: i16,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Master {
    pub talk: super::Talk,
    pub precaution: u8,
    pub previous: u8,
    pub frames: i16,
    pub grace: i16,
    pub level: i16,
    pub sender: Option<usize>,
    pub combat_slots: [Option<usize>; 3],
    pub distance: f32,
    pub status: i16,
    pub stop: i16,
    pub play_stop: Option<(usize, i32)>,
    pub patrol_signal: u32,
    pub(super) counters: std::collections::BTreeMap<u32, i16>,
    pub communication: u8,
    pub communication_frames: i16,
    pub communication_sender: Option<usize>,
    communication_target: Option<usize>,
    pub noise_disabled: [bool; 4],
    pub noises: [Noise; 4],
    write: usize,
}

impl Master {
    pub(super) fn new() -> Self {
        Self {
            precaution: 1,
            previous: 1,
            distance: 2000.,
            status: 2,
            grace: 15,
            ..Default::default()
        }
    }

    pub fn noise_at(&self, position: Vec3, group: u16) -> Option<Noise> {
        if *self.noise_disabled.get(usize::from(group))? {
            return None;
        }
        self.noises
            .iter()
            .find(|n| {
                let delta = position - n.position;
                n.kind != 0 && n.range_squared >= (delta.x * delta.x + delta.z * delta.z).abs()
            })
            .copied()
    }

    fn age_noise(&mut self) {
        for noise in &mut self.noises {
            if noise.frames > 0 {
                noise.frames -= 1;
            } else if noise.frames == 0 {
                noise.kind = 0;
                noise.frames = -1;
                self.write = self.write.saturating_sub(1);
            }
        }
    }

    fn reset(&mut self) {
        self.precaution = 1;
        self.frames = 0;
        self.level = -1;
        self.grace = 15;
    }
}

impl Character {
    pub fn invisibility(&self) -> u8 {
        if self.action_flags & 0x100 != 0 {
            2
        } else if self.status & 0x10 != 0 {
            3
        } else if self.status & 8 != 0 {
            2
        } else {
            u8::from(self.status & 0x20 != 0)
        }
    }
}

impl Mission {
    pub(crate) fn enemy_signals(&mut self, first: usize) {
        let master = &mut self.master;
        for &event in &self.hit_events[first..] {
            match event {
                HitEvent::Noise {
                    position,
                    range_squared,
                    kind,
                    difficulty,
                } if difficulty & 1i16.wrapping_shl(self.difficulty as u32) != 0 => {
                    master.noises[master.write] = Noise {
                        position,
                        range_squared,
                        kind,
                        frames: 5,
                    };
                    master.write = (master.write + 1) % 4;
                }
                HitEvent::Communication {
                    sender,
                    target,
                    kind,
                    frames,
                } => {
                    master.communication_sender = Some(sender);
                    master.communication_target = target;
                    master.communication = kind;
                    master.communication_frames = frames;
                }
                _ => (),
            }
        }
    }

    // A warning lasts twenty fields. The archer and his ally may
    // pursue different heroes, or change targets while it is active.
    pub(crate) fn bowgun_warning_position(&self) -> Option<Vec3> {
        let id = self.master.communication_target?;
        self.combat
            .players
            .iter()
            .flatten()
            .find(|p| p.id == id)
            .map(|p| p.stage_position)
    }

    pub(super) fn timing(&self, data: &Resources) -> Result<Timing> {
        data.timing
            .get(self.difficulty as usize)
            .copied()
            .ok_or_else(|| format!("Invalid Kurenai difficulty {}", self.difficulty))
    }

    pub fn alert(
        &mut self,
        data: &Resources,
        c: &mut Character,
        message: u8,
        level: i16,
    ) -> Result<()> {
        let timing = self.timing(data)?;
        let master = &mut self.master;
        if master.precaution <= message {
            master.precaution = message;
            master.level = master.level.max(level);
            master.sender = Some(c.id);
            self.enemy_control &= !2;
        }
        if (0..=5).contains(&master.level) {
            master.frames = timing.alert[master.level as usize / 2];
        }
        self.pending_precaution = self.pending_precaution.max(message);
        let cut = self.game.cutscene_status;
        if message == 17 {
            self.guard_alert(c);
        }
        if message == 17
            && cut & 4 == 0
            && (1000..5100).contains(&c.category)
            && c.flags & 0x100000 == 0
        {
            self.score.detection(cut);
            c.flags |= 0x100000;
        }
        Ok(())
    }
}

impl Roster {
    fn clear_detections(&mut self, m: &mut Mission) {
        for slot in self.slots.iter_mut().flatten() {
            if let Task::Running(enemy) = slot {
                let c = &mut enemy.unit.actor;
                c.flags &= !0x100000;
                if let Some(t) = m.combat.targets.iter_mut().find(|t| t.id == c.id) {
                    t.flags &= !0x100000;
                }
            }
        }
    }

    pub fn clear_precaution(&mut self, m: &mut Mission) {
        m.master.frames = 0;
        m.master.precaution = 1;
        for task in self.slots.iter_mut().flatten() {
            if let Task::Running(e) = task
                && e.unit.actor.behavior_state != 1
            {
                e.resume_patrol();
                if let Some(t) = m
                    .combat
                    .targets
                    .iter_mut()
                    .find(|t| t.id == e.unit.actor.id)
                {
                    t.flags &= !0x80100;
                }
            }
        }
    }

    pub fn check_play_stop(&mut self, m: &mut Mission) -> Result<()> {
        if m.enemy_control & 0x20 != 0 {
            let (id, action) = m
                .master
                .play_stop
                .ok_or("Missing Kurenai play-stop owner")?;
            let e = self
                .by_id_mut(id)
                .ok_or("Missing Kurenai play-stop character")?;
            if e.unit.actor.action != action {
                e.unit.model.lod = 1;
                m.enemy_control &= !0x20;
                m.game.flags &= !1;
                m.hit_events.push(HitEvent::StopSound(3300));
            }
        }
        Ok(())
    }

    /// Priority 9000 consumes last tick's high-water mark before 9100 actors run.
    pub fn tick_master(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        player: &Character,
        partner: Option<&Character>,
    ) -> Result<()> {
        let timing = m.timing(data)?;
        let hidden_for_practice = m.ignore_player();
        let master = &mut m.master;
        master.distance = 2000.0;
        master.status = 2;
        for cooldown in &mut m.voice_cooldown {
            if *cooldown > 0 {
                *cooldown -= 1;
            }
        }
        self.check_play_stop(m)?;
        let master = &mut m.master;
        if m.semimaru_frames > 0 {
            m.semimaru_frames -= 1;
        }
        master.talk.tick(self, player, partner, &mut m.hit_events)?;
        if master.communication_frames > 0 {
            master.communication_frames -= 1;
            if master.communication_frames == 0 {
                master.communication = 0;
                master.communication_target = None;
            }
        }
        let cut = m.game.cutscene_status & 4 != 0;
        if cut {
            if master.precaution < 8 {
                master.precaution = 13;
                master.grace = 0;
            }
            m.enemy_control &= !2;
            master.frames = 6;
        }
        let pending = m.pending_precaution;
        let mut clear = false;
        match master.precaution {
            7 => {
                if pending < 7 {
                    master.precaution = pending;
                    master.frames = 0;
                    master.level = -1;
                }
                master.status = 8;
            }
            8..=16 => {
                if master.grace > 0 {
                    master.grace -= 1;
                }
                // The master clears detection flags for the entire roster.
                let concealed = |actor: &Character| matches!(actor.invisibility(), 1 | 2);
                let hidden =
                    hidden_for_practice || concealed(player) && partner.is_none_or(concealed);
                let whistle = m.items.whistle & 0x8000 != 0;
                if !cut && (hidden || whistle) {
                    if !hidden {
                        m.enemy_control |= 2;
                    }
                    master.reset();
                    clear = true;
                } else {
                    master.frames = master.frames.wrapping_sub(1);
                    if master.frames <= 0 || m.enemies.alive == 0 {
                        master.reset();
                        clear = true;
                    }
                    master.status = 4;
                }
            }
            17 => {
                if master.grace > 0 {
                    master.grace -= 1;
                }
                if pending != 17 {
                    if pending > 7 {
                        master.frames = timing.alert[2];
                        master.level = 5;
                        master.grace = 15;
                    } else if cut {
                        master.frames = 0;
                        master.level = -1;
                        master.grace = 15;
                    }
                    master.precaution = pending;
                }
                master.status = 16;
            }
            _ => (),
        }
        master.age_noise();
        master.previous = pending;
        m.pending_precaution = 1;
        if clear {
            self.clear_detections(m);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_uses_slot_order_and_horizontal_distance_through_zero_frame() {
        let mut m = Mission::new(0, 1);
        for (kind, difficulty) in [(1, 5), (2, 7), (3, 2)] {
            m.hit_events.push(HitEvent::Noise {
                position: Vec3::new(3.0, 1000.0, 4.0),
                range_squared: 25.0,
                kind,
                difficulty,
            });
        }
        m.enemy_signals(0);
        for _ in 0..5 {
            m.master.age_noise();
        }
        let first = m.master.noise_at(Vec3::ZERO, 0).unwrap();
        assert_eq!((first.kind, first.frames), (2, 0));
        assert!(m.master.noise_at(Vec3::NEG_X, 0).is_none());
        m.master.noise_disabled[1] = true;
        assert!(m.master.noise_at(Vec3::ZERO, 1).is_none());
        m.master.age_noise();
        assert!(m.master.noise_at(Vec3::ZERO, 0).is_none());
    }
}
