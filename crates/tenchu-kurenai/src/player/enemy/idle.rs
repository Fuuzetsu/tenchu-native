use super::{Actor, Enemy, Mission, Resources, Result, Stage};
use crate::{math::wrap, mission::blocked};
use std::f32::consts::{FRAC_PI_2, PI};
use tenchu_assets::kurenai::sequence::Event;

pub(super) fn jump(buttons: u32) -> Option<i32> {
    if buttons & 0x40 == 0 {
        return None;
    }
    Some(if buttons & 2 != 0 {
        if buttons & 0x1000 != 0 {
            0xb
        } else if buttons & 0x8000 != 0 {
            0xd
        } else if buttons & 0x2000 != 0 {
            0xe
        } else if buttons & 0x4000 != 0 {
            0xc
        } else {
            0x15
        }
    } else if buttons & 0x1000 != 0 {
        0x14
    } else if buttons & 0x4000 != 0 {
        0x17
    } else if buttons & 4 != 0 {
        0x16
    } else {
        0x13
    })
}

impl Enemy {
    pub(super) fn stealth(
        &mut self,
        data: &Resources,
        stage: &Stage,
        player: &mut Actor,
        m: &mut Mission,
    ) -> Result<bool> {
        let c = &mut self.unit.actor;
        let t = &mut player.actor;
        if m.master.grace <= 0
            || !(22..=31).contains(&c.definition)
            || (c.definition <= 24 && m.difficulty < 2)
            || t.action_flags & 0xa00de3a4 != 0
            || t.invisibility() != 0
        {
            return Ok(false);
        }
        let d = t.stage_position - c.stage_position;
        if d.y.abs() >= 10.
            || d.x * d.x + d.z * d.z > 30625.
            || wrap(crate::math::atan2(-d.x, -d.z) - (PI + c.rotation.y)).abs() <= FRAC_PI_2
            || wrap(crate::math::atan2(d.x, d.z) - (PI + t.rotation.y)).abs() >= FRAC_PI_2
            || blocked(stage, c.stage_position, c.radius, &player.model)
        {
            return Ok(false);
        }
        c.action_flags |= 0x200;
        c.action_flags2 = (c.action_flags2 & !0x200100) | 0x18;
        c.flags = (c.flags & !0x80000400) | 0x38040;
        self.unit.model.bone10 = Default::default();
        c.change_action(0x4d);
        c.think(6);
        m.alert(data, c, 17, 5)?;
        c.behavior_state = 17;
        t.action_flags |= 0x4000;
        t.action_flags2 = (t.action_flags2 | 0x18) & !0x200000;
        for (channel, animation) in [(1, 2), (0, 0)] {
            player
                .events
                .push(Event::AnimateShape { channel, animation });
        }
        t.damage.target_motions = Some(c.definition);
        t.set_action(0x4e);
        t.flags |= 0x40;
        let (source, target) = (c.id, t.id);
        c.end_pair(m, false);
        for actor in [&mut *c, &mut *t] {
            actor.disguise_time = 0;
            actor.offset_release = 0;
            actor.pair_with(source, target);
        }
        t.update_contact(&mut m.combat, true);
        Ok(true)
    }

    fn idle_key(
        &mut self,
        data: &Resources,
        stage: &Stage,
        player: &mut Actor,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<bool> {
        let buttons = self.state.buttons;
        if buttons & 0x4000000 != 0 && self.stealth(data, stage, player, m)? {
            let a = &mut self.unit;
            if a.weapons.restore & 1 == 0 {
                a.weapons.event(Event::Weapon(true), &a.actor, &mut a.model);
            }
            return Ok(true);
        }
        let a = &mut self.unit;
        let motions = &data.character(&a.actor).motions;
        if buttons & 0x4000200 != 0 {
            a.actor.change_action(1);
            a.actor.flags |= 0x30000;
        } else {
            let step = if buttons & 0x2000000 != 0 {
                80
            } else if buttons & 0x100000 != 0 && motions[14].is_some() {
                a.change_motion(data, 14, 8)?;
                5
            } else if buttons & 0x80000 != 0 && motions[143].is_some() {
                a.change_motion(data, 143, 12)?;
                let voice = if m.random.draw(timer()) & 1 != 0 {
                    12
                } else {
                    13
                };
                a.voice(data, m, voice, timer);
                5
            } else if buttons & 0x800000 != 0 {
                100
            } else if buttons & 0x1000000 != 0 {
                120
            } else if buttons & 0x10000000 != 0 {
                if a.actor.animal() { 150 } else { 140 }
            } else if buttons & 0x200000 != 0 {
                160
            } else {
                return Ok(false);
            };
            a.actor.change_action(5);
            a.actor.flags |= 0x10000;
            a.actor.step = step;
        }
        Ok(true)
    }

    fn active_key(&mut self, data: &Resources) -> Result<bool> {
        let buttons = self.state.buttons;
        let a = &mut self.unit;
        if let Some(action) = jump(buttons) {
            a.actor.change_action(action);
        } else if buttons & 0x1000 != 0 {
            a.actor.change_action(6);
        } else if buttons & 0xa000 != 0 {
            a.actor.status_delay = 4;
            a.actor.change_action(7);
        } else {
            return self.enemy_item(data);
        }
        Ok(true)
    }

    pub(super) fn enemy_item(&mut self, data: &Resources) -> Result<bool> {
        if self.state.buttons & 0x10 != 0
            && let Some(profile) = self.state.profile.as_mut()
            && let Some(tick) = profile.request.take()
        {
            if self.unit.select_item(10003) {
                profile.remaining -= 1;
                profile.last_throw = Some(tick);
                return Ok(true);
            }
            return Ok(false);
        }
        let id = self.state.selected_item;
        if self.state.buttons & 0x10 != 0 && (10000..10100).contains(&id) {
            return self.use_inventory(data, id);
        }
        Ok(false)
    }

    pub(super) fn use_inventory(&mut self, data: &Resources, id: i16) -> Result<bool> {
        let a = &mut self.unit;
        if !a.actor.inventory.enemy_use(&data.items, id)? {
            return Ok(false);
        }
        self.state.selected_item = if id == 0x276b {
            data.character(&a.actor).secret.item
        } else {
            id
        };
        Ok(a.select_item(self.state.selected_item))
    }

    pub fn patrol_action(
        &mut self,
        data: &Resources,
        stage: &Stage,
        player: &mut Actor,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let buttons = self.state.buttons;
        let a = &mut self.unit;
        if a.actor.action == 5 {
            a.idle(data, m, buttons)?;
            if matches!(a.actor.step, 4 | 5) && !self.idle_key(data, stage, player, m, timer)? {
                if self.unit.actor.step == 4 {
                    if self.active_key(data)? {
                        self.unit.actor.flags |= 0x20000;
                    }
                } else if self.unit.motion_end() {
                    self.unit.change_motion(data, 8, 8)?;
                    self.unit.actor.step = 2;
                }
            }
            return Ok(());
        }
        let walk = a.actor.action == 6;
        let motion = if walk {
            if buttons & 4 != 0 { 9 } else { 10 }
        } else if buttons & 0x2000 != 0 {
            13
        } else {
            12
        };
        if a.actor.step == 0 || a.move_mode != motion {
            a.move_mode = motion;
            a.change_motion(data, motion.into(), 4)?;
            let def = data.character(&a.actor);
            if walk {
                a.move_speed = if motion == 9 { def.run } else { def.walk };
                a.action_facing = def.turn;
            } else {
                a.action_facing = if motion == 12 {
                    -0.66 * def.turn
                } else {
                    0.66 * def.turn
                };
            }
            a.actor.step = 1;
        }
        if self.idle_key(data, stage, player, m, timer)? {
            return Ok(());
        }
        let a = &mut self.unit;
        if walk {
            if let Some(action) = jump(buttons) {
                a.actor.change_action(action);
                return Ok(());
            }
            if buttons & 0x8000 != 0 {
                a.turn(-a.action_facing);
            } else if buttons & 0x2000 != 0 {
                a.turn(a.action_facing);
            }
            a.add_movement(a.actor.rotation.y, a.move_speed);
            if buttons & 0x1000 == 0 {
                a.return_neutral(data, 5)?;
            }
        } else if buttons & 0xa000 == 0 {
            a.return_neutral(data, 0)?;
        } else {
            a.turn(a.action_facing);
        }
        Ok(())
    }
}

impl Actor {
    fn face(&mut self, target: i16) {
        self.events.push(Event::Shape {
            channel: 0,
            target,
            blend: 5,
        });
    }

    pub(super) fn face_ready(&mut self, expression: i16) {
        for (channel, animation) in [(0, expression), (1, 2)] {
            self.events.push(Event::AnimateShape { channel, animation });
        }
        for channel in [2, 3] {
            self.events.push(Event::Shape {
                channel,
                target: 0,
                blend: 1,
            });
        }
    }

    fn idle(&mut self, data: &Resources, m: &Mission, buttons: u32) -> Result<()> {
        if self.actor.step == 0 {
            self.clear_state();
            self.actor.think(0);
            self.actor.flags |= 0x30000;
            self.actor.action_flags = 0;
            self.actor.step = 1;
        }
        if self.actor.step == 1 {
            if self.actor.flags & 0x8000 != 0 {
                self.model.hold(true);
                self.change_motion(data, 7, 10)?;
                self.actor.step = 50;
                return Ok(());
            }
            self.actor.step = 2;
        }
        if self.actor.step == 2 {
            self.face_ready(0);
            self.actor.step = 3;
        }
        if self.actor.step == 3 && !self.model.blending() {
            self.model.hold(false);
            self.actor.flags &= !0x30000;
            self.actor.step = 4;
        }
        if self.actor.step == 50 && self.motion_event < 0 {
            self.actor.flags &= !0x8000;
            self.actor.step = 51;
        }
        if matches!(self.actor.step, 50 | 51) && self.motion_end() {
            self.actor.flags &= !0x8000;
            self.change_motion(data, 8, 8)?;
            self.actor.step = 2;
        }
        if self.actor.step < 80 {
            return Ok(());
        }
        match self.actor.step {
            80 => {
                self.change_motion(data, 141, 8)?;
                self.actor.flags |= 0x30000;
                self.model.hold(false);
                self.actor.step = 81;
            }
            100 => {
                self.actor.action_flags |= 0x2000000000000;
                self.face(1);
                self.actor.flags |= 0x30000;
                self.change_motion(data, 148, 4)?;
                self.model.hold(false);
                self.actor.step = 101;
                return Ok(());
            }
            120 => {
                self.actor.action_flags |= 0x2000000000000;
                self.model.hold(true);
                self.change_motion(data, 150, 4)?;
                self.actor.step = 121;
            }
            140 | 150 => {
                self.change_motion(data, 230, 0)?;
                self.model.hold(true);
                self.actor.time = 0;
                self.actor.step += 1;
                if self.actor.step == 151 {
                    self.actor.flags |= 0x30000;
                    return Ok(());
                }
            }
            160 => {
                self.change_motion(data, 144, 0)?;
                self.model.hold(false);
                self.actor.step = 161;
            }
            _ => (),
        }
        if buttons & 0x200 != 0 && !matches!(self.actor.step, 102 | 145) {
            if self.actor.step != 151 {
                self.actor.flags |= 0x30000;
            }
            if self.actor.step == 123 {
                self.actor.action_flags &= !0x2000000000000;
            }
            self.actor.change_action(1);
            return Ok(());
        }
        if self.actor.step == 81 && m.items.fireworks_frames == 0 {
            self.model.hold(true);
            self.change_motion(data, 142, 4)?;
            self.actor.step = 82;
        }
        let step = self.actor.step;
        match step {
            82 if self.motion_end() => {
                self.change_motion(data, 8, 4)?;
                self.actor.flags &= !0x30000;
                self.model.hold(false);
                self.actor.step = 2;
            }
            101 if buttons & 0x800000 != 0 => {
                self.change_motion(data, 149, 0)?;
                self.model.hold(true);
                self.actor.step = 102;
            }
            102 | 123 if self.motion_end() => {
                self.change_motion(data, 8, 0)?;
                self.actor.action_flags &= !0x2000000000000;
                self.model.hold(false);
                self.face(0);
                self.actor.step = if step == 102 { 3 } else { 2 };
            }
            121 if self.motion_end() => {
                self.change_motion(data, 152, 0)?;
                self.model.hold(false);
                self.face(1);
                self.actor.flags &= !0x30000;
                self.actor.step = 122;
            }
            122 if buttons & 0x1000000 != 0 => {
                self.change_motion(data, 153, 0)?;
                self.model.hold(true);
                self.actor.step = 123;
            }
            122 if buttons & 0x100000 != 0 => {
                self.change_motion(data, 151, 0)?;
                self.model.hold(true);
                self.actor.step = 121;
            }
            141 if self.motion_end() => {
                self.change_motion(data, 231, 0)?;
                self.actor.step = 142;
            }
            142 if self.motion_end() => {
                let old = self.actor.time;
                self.actor.time = old.wrapping_add(1);
                if old < 2 {
                    self.actor.step = 141;
                } else {
                    self.actor.time = 0;
                    self.actor.step = 143;
                }
            }
            143 if self.motion_end() => {
                self.change_motion(data, 232, 0)?;
                self.model.hold(true);
                self.actor.step = 144;
            }
            144 if self.motion_end() => {
                let old = self.actor.time;
                self.actor.time = old.wrapping_add(1);
                if old < 5 {
                    self.actor.step = 143;
                } else {
                    self.change_motion(data, 233, 0)?;
                    self.actor.step = 145;
                }
            }
            145 | 151 if self.motion_end() => self.actor.step = 2,
            161 if buttons & 0x1000000 != 0 => self.actor.step = 2,
            81 | 82 | 101 | 102 | 121..=123 | 141..=145 | 151 | 161 => (),
            _ => self.actor.step = 0,
        }
        Ok(())
    }
}
