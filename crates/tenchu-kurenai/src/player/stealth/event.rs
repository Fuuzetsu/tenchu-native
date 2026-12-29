use super::{Player, Resources};
use crate::{
    enemy::Roster,
    mission::{HitEvent, Mission},
};
use tenchu_assets::Result;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct KillEvent {
    pub victim: usize,
    pub action: i32,
    pub technique: i16,
    pub step: i16,
    pub flash_frames: i16,
    pub recovered: bool,
    initial_life: f32,
}

impl KillEvent {
    pub(super) fn new(victim: usize, action: i32, technique: i16) -> Self {
        Self {
            victim,
            action,
            technique,
            step: 0,
            flash_frames: 0,
            recovered: false,
            initial_life: 0.,
        }
    }
}

impl Roster {
    /// Priority 9 runs before the next player update.
    pub fn tick_stealth_event(
        &mut self,
        data: &Resources,
        player: &Player,
        m: &mut Mission,
        shutdown: bool,
    ) -> Result<()> {
        m.stealth.presentation.trim = m.stealth.event.is_some();
        m.stealth.presentation.flash = false;
        let Some(event) = m.stealth.event.as_mut() else {
            return Ok(());
        };
        m.hit_events.push(HitEvent::StealthTrim);
        if shutdown {
            event.step = 100;
        }
        match event.step {
            0 => {
                m.stealth.presentation.blur = 64;
                m.hit_events.push(HitEvent::StealthBlur(64));
                event.initial_life = player.actor.life;
                event.step = 1;
                return Ok(());
            }
            1 => {
                event.recovered |= event.initial_life < player.actor.life;
                let victim = &mut self
                    .by_id_mut(event.victim)
                    .ok_or("Missing Kurenai stealth victim")?
                    .unit;
                if event.action != player.actor.action && victim.actor.action_flags2 & 0x200000 == 0
                {
                    if victim.actor.action != 0x21 {
                        victim.change_motion(data, 0x43, 0)?;
                        victim.actor.change_action(0x21);
                        victim.actor.update_contact(&mut m.combat, false);
                    }
                    event.flash_frames = 2;
                } else if player.actor.action_flags & 0x200 != 0 {
                    return Ok(());
                } else {
                    event.flash_frames = 0;
                }
                event.step = 2;
            }
            _ => (),
        }
        if event.step == 2 {
            m.stealth.presentation.blur = 0;
            m.hit_events.push(HitEvent::StealthBlur(0));
            m.hit_events.push(HitEvent::KillTechCamera(0));
            event.step = 3;
            return Ok(());
        }
        if event.step == 3 {
            event.flash_frames = event.flash_frames.wrapping_sub(1);
            if event.flash_frames > 0 {
                m.stealth.presentation.flash = true;
                m.hit_events.push(HitEvent::StealthFlash);
                return Ok(());
            }
        }
        m.stealth.presentation.blur = 0;
        m.game.timer_stopped = false;
        m.game.shift_locks = m.game.shift_locks.saturating_sub(1);
        m.hit_events.push(HitEvent::StealthBlur(0));
        m.stealth.event = None;
        Ok(())
    }
}
