mod battle;
mod boss;
mod bs02;
mod bs05;
mod defense;
mod grab;
mod idle;
mod ranged;
mod special;
mod strikes;
use super::{Actor, Control, Resources};
use crate::{
    Stage,
    enemy::{Enemy, OtherHero, Roster},
    mission::{ActorResponse, HitEvent, Mission},
};
use tenchu_assets::Result;

impl Actor {
    fn react_to(&mut self, m: &mut Mission, response: crate::mission::ActorResponse) {
        if let crate::mission::ActorResponse::Unpair { reset_camera: true } = response {
            self.camera_action = 0;
        }
        if matches!(
            response,
            ActorResponse::Assassinate { .. } | ActorResponse::Paralyze { .. }
        ) {
            self.model.shapes[1].animate(2, false);
            self.model.shapes[0].animate(0, false);
            if let ActorResponse::Assassinate {
                motion: Some(id), ..
            } = response
            {
                self.move_mode = id;
                if !matches!(id, 0xa7 | 0xaf) {
                    self.model.relax_hands();
                }
            }
        }
        let c = &mut self.actor;
        c.read_contact(&mut m.combat, c.control_type == 0);
        m.apply_response(c, &mut self.model, response);
        c.update_contact(&mut m.combat, c.control_type == 0);
    }

    fn win_pose(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if self.actor.step == 0 {
            self.actor.think(6);
            self.camera_action = 0;
            self.tech_camera(m, 42);
            self.change_motion(data, 2, 0)?;
            if self.actor.definition == 6 {
                let index = usize::from(self.actor.guard.mode == 46) * 2
                    + (m.random.draw(timer()) & 1) as usize;
                if let Some(sound) = m.voice_sound(&self.actor, data, 19, Some(index), timer) {
                    m.hit_events.push(self.actor.sound_event(sound));
                }
            } else {
                self.voice(data, m, 19, timer);
            }
            self.actor.step = 1;
        } else if self.motion_end() {
            self.neutral_motion(data, 0, 0)?;
        }
        Ok(())
    }
}

impl Mission {
    pub(crate) fn respond_to(&mut self, unit: &mut Actor, first: usize) {
        for i in first..self.hit_events.len() {
            if let HitEvent::Actor(id, response) = self.hit_events[i]
                && unit.actor.id == id
            {
                unit.react_to(self, response);
            }
        }
    }
}

impl Roster {
    pub fn apply_responses(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        first: usize,
    ) -> Result<()> {
        for i in first..m.hit_events.len() {
            if let HitEvent::Actor(id, response) = m.hit_events[i]
                && let Some(e) = self.by_id_mut(id)
            {
                if matches!(response, ActorResponse::Paralyze { .. }) {
                    e.state.behavior_time = 0;
                    e.state.placement_flags |= 0x400;
                }
                e.unit.react_to(m, response);
            } else if let HitEvent::LifeGauge {
                actor,
                life,
                previous: None,
                ..
            } = m.hit_events[i]
                && let Some(e) = self.by_id_mut(actor)
            {
                e.unit.actor.previous_life = life;
            } else if let HitEvent::EnemyMotion(id, motion) = m.hit_events[i]
                && let Some(e) = self.by_id_mut(id)
            {
                e.unit.change_motion(data, motion, 0)?;
                e.unit.actor.update_contact(&mut m.combat, false);
            } else if let HitEvent::CancelStealth { actor, multiple } = m.hit_events[i]
                && let Some(e) = self.by_id_mut(actor)
            {
                e.unit.cancel_victim(data, m, multiple)?;
            } else if let HitEvent::ForgetCorpse(id) = m.hit_events[i]
                && let Some(body) = self.by_id_mut(id)
            {
                let mask = !1u32.wrapping_shl(body.state.placement as u32);
                for slot in 0..self.slot_count() {
                    if let Some(enemy) = self.get_mut(slot) {
                        enemy.state.corpse_memory &= mask;
                    }
                }
            }
        }
        Ok(())
    }
}

impl Enemy {
    pub(crate) fn tick(
        &mut self,
        roster: &mut Roster,
        data: &Resources,
        stage: &Stage,
        (player, other): (&mut Actor, Option<OtherHero<'_>>),
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let companion = self.unit.actor.companion();
        if !self.begin_tick(data, stage, m, &player.actor) {
            if companion && m.game.cutscene_status & 1 == 0 && m.semimaru_frames <= 0 {
                self.dismiss(m, false);
            }
            return Ok(());
        }
        let control = Control {
            port: 2,
            game_flags: m.game.flags,
            cutscene_status: m.game.cutscene_status,
            stage_read_status: m.game.stage_read_status,
            // A menu pause skips this callback entirely. A streaming pause
            // can begin after dispatch but before an active enemy runs.
            stage_load_paused: m.game.paused,
            precaution: m.master.precaution,
            pending_precaution: m.pending_precaution,
            ..Default::default()
        };
        self.check_tailing(m, &player.actor);
        let first = m.hit_events.len();
        let a = &mut self.unit;
        a.events.clear();
        a.effects.clear();
        if !a.abyss_check(stage, m)
            && a.actor.action_flags & 0x200 == 0
            && !a.enemy_damage(data, stage, m, timer)
            && (companion || !a.actor.check_paralysis(control, m.in_cutscene))
        {
            if a.actor.action_flags & 0x20000000 == 0 && a.actor.deep_water(stage) {
                if a.actor.definition == 49 {
                    m.semimaru_frames = 0;
                } else {
                    a.actor.change_action(0x5e);
                }
            } else if !companion {
                a.check_pickup(m, self.state.ignore_rice);
            }
        }
        m.respond_to(player, first);
        if companion {
            if m.semimaru_frames <= 0 {
                self.dismiss(m, true);
                return Ok(());
            }
        } else {
            let has_pose = data.character(&a.actor).motions[2].is_some();
            m.try_win_pose(&mut a.actor, has_pose);
        }
        a.move_direction = a.actor.rotation.y;
        self.select_target(roster, data, stage, m, player);
        self.state.buttons = 0;
        if let Some(profile) = &mut self.state.profile {
            profile.request = None;
        }
        if (m.practice.keep_active || self.can_move(true, 3500.)) && m.enemy_control & 1 == 0 {
            let technique = m.camera_flags & 4 != 0
                || other
                    .as_ref()
                    .is_some_and(|hero| *hero.camera_flags & 4 != 0);
            self.think(
                roster,
                data,
                stage,
                (player, technique, other.as_ref()),
                m,
                timer,
            )?;
        }
        let a = &mut self.unit;
        if !companion && m.game.flags & 4 != 0 {
            self.state.movement_buttons = 0;
            self.state.buttons = 0;
        }
        let buttons = self.state.buttons as u16;
        a.input.buttons = crate::input::Buttons {
            held: buttons,
            pressed: buttons,
            buffered: buttons,
        };
        a.matched_commands = 0;
        a.actor.recover();
        a.update_status(data, m);
        if !companion && self.state.retreat_delay > 0 {
            self.state.retreat_delay -= 1;
        }
        a.whistle_requested = false;
        let action_events = m.hit_events.len();
        match a.actor.action {
            1..=4 => self.battle_action(roster, data, stage, player, m, timer)?,
            5..=7 => self.patrol_action(data, stage, player, m, timer)?,
            8 if a.actor.definition == 6 => a.bs04_crouch(data)?,
            0xb..=0xe => self.battle_step(roster, data, player)?,
            0x1e | 0x37 if a.actor.definition == 6 => {
                if a.actor.step == 0 {
                    a.actor.action_flags = 0x10;
                }
                let motion = if a.actor.action == 0x1e { 0xa0 } else { 0x59 };
                a.fixed_attack(data, motion, 0, 9)?
            }
            0x35 if a.actor.definition == 8 => a.melee(data, stage, control, m, timer)?,
            0x33 if a.actor.definition == 6
                && a.actor.guard.mode != 5
                && a.actor.step == 0
                && player.actor.action_flags & 0x10 != 0 =>
            {
                a.actor.change_action(0x37)
            }
            0x33 if !data.character(&a.actor).enemy_chains[0].is_empty() => {
                a.combo(data, stage, control, m, timer)?
            }
            0x34 if a.actor.definition == 35 => a.combo(data, stage, control, m, timer)?,
            0x35 if matches!(a.actor.definition, 15 | 19 | 29 | 30 | 55 | 56) => {
                a.combo(data, stage, control, m, timer)?
            }
            0x34 if matches!(a.actor.definition,3..=6|8|10..=15|19|22..=31|34|55..=57) => {
                a.fixed_attack(data, 0x5e, 0, 10)?
            }
            0x32 if a.actor.definition == 6 => a.bs04_jump_attack(data, m)?,
            0x32 => a.jump_attack(data)?,
            0x35 if a.actor.definition == 6 => a.jump(data, stage, m, timer)?,
            0x37 if matches!(a.actor.definition, 8 | 22..=27) => a.jump(data, stage, m, timer)?,
            0x39 if matches!(a.actor.definition, 11 | 13 | 14) => a.jump(data, stage, m, timer)?,
            0x38 if matches!(a.actor.definition, 23 | 26) => {
                a.roll(data, stage, control, m, timer)?
            }
            0x33 | 0x34 if matches!(a.actor.definition, 16 | 20 | 37) => {
                self.ranged(roster, data, player, m, timer)?
            }
            0x42 | 0x46
                if a.actor.definition == 6
                    && (a.actor.alternate_grab || a.actor.action == 0x46) =>
            {
                a.hold_player(roster, data, player, m)?
            }
            0x44 if a.actor.definition == 25 => a.mask_grab(data, m)?,
            0x41 if a.actor.life < 1. && matches!(a.actor.damage.target_motions, Some(0 | 1)) => {
                a.carried(data, m, player, timer)?
            }
            0x41 if a.actor.definition == 6 => a.bs04_event(data, player, other, m)?,
            0x41 if matches!(a.actor.definition, 25 | 26) => {
                self.special_throw(roster, data, player, m)?
            }
            0x38 if a.actor.definition == 27 => self.special_throw(roster, data, player, m)?,
            0x33..=0x41 => self.strike_action(roster, data, stage, player, m, timer)?,
            0x61 => (),
            0x4c | 0x4e | 0x50 | 0x52 | 0x54 | 0x56
                if matches!(a.actor.damage.target_motions, Some(0 | 1)) =>
            {
                a.stealth_victim(data, m, player)?
            }
            0x58 | 0x5a if matches!(a.actor.damage.target_motions, Some(0 | 1)) => {
                a.double_victim(data, m, player)?
            }
            0x59 if a.actor.definition == 9 => a.intimidate(data, m)?,
            0x59 => a.win_pose(data, m, timer)?,
            0x63 => self.eat(data, m, timer)?,
            0x69 => a.paralysis_victim(data, m, self.state.noise_group)?,
            _ => a.shared_action(data, stage, control, m, timer)?,
        }
        let a = &mut self.unit;
        // CmnJob_NinguSelectProcess also runs the selected item on the
        // field where an enemy changes from patrol, combat or a roll.
        if a.actor.action == 0x61 {
            a.use_item(data, stage, control, m, timer)?;
        }
        a.play_whistle(m, timer);
        a.sequence(data, stage, m, timer)?;
        m.respond_to(player, action_events);
        roster.apply_responses(data, m, action_events)?;
        a.advance_motion(data, m)?;
        a.set_world_position(data);
        a.actor.flags &= 0xfcffefef;
        if self.can_move(false, 1000.0) {
            self.unit
                .actor
                .enemy_bodies(&mut m.combat, self.unit.model.rotation.y);
        }
        self.look_at_target(roster, m, player);
        let movement = m.practice.keep_active || self.can_move(true, 3500.0);
        let a = &mut self.unit;
        if a.actor.action_flags2 & 0x800 != 0 {
            a.model.set_direction(a.actor.rotation);
        }
        a.falling_into_abyss(data, m, timer);
        // A shared EP2 warp can leave the guard airborne. Its death
        // callback needs the ground check even outside the AI radius.
        if movement || self.state.finish_defeat || a.actor.action_flags2 & 0x10000000 != 0 {
            let start = m.hit_events.len();
            a.resolve_movement(data, stage, control, m, self.state.placement)?;
            m.respond_to(player, start);
            roster.apply_responses(data, m, start)?;
        }
        a.model.set_position(a.actor.position);
        a.weapons.finish_action(&mut a.actor, &mut a.model);
        a.model.finish_pose(true);
        a.check_offset();
        a.actor.update_contact(&mut m.combat, false);
        a.store_pose(data, m);
        m.enemy_signals(first);
        Ok(())
    }
}
