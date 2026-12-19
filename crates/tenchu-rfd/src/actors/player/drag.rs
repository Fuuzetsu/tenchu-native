//! The holder and body have separate phases. The body follows hand six
//! until the drop, then restores its old defeat action after landing.
use super::*;
use crate::{
    actors::stealth,
    collision::Stage,
    enemy::{self, Roster},
    terrain::Terrain,
};
use tenchu_assets::darkness::areas::Regions;

const PARTNER: u32 = 1760;
const COMBAT: u32 = 1228;
const POSITION: u32 = MODEL + 112;
const DEGREE: f32 = 0.017453292;

fn approach_turn(mut goal: f32, input: i8) -> f32 {
    if input == 0 {
        return if goal > 0. {
            (goal - DEGREE).max(0.)
        } else {
            (goal + DEGREE).min(0.)
        };
    }
    let angle = f32::from(input) * std::f32::consts::FRAC_PI_8;
    if input > 0 {
        if goal <= angle {
            goal += DEGREE;
            if goal < 0. {
                goal += DEGREE;
            }
            goal = goal.min(angle);
        } else {
            goal -= DEGREE;
        }
    } else if goal >= angle {
        goal -= DEGREE;
        if goal > 0. {
            goal -= DEGREE;
        }
        goal = goal.max(angle);
    } else {
        goal += DEGREE;
    }
    goal
}

impl Player<'_, '_> {
    fn dragging(&self) -> Result<bool> {
        Ok(self.read::<i16>(STICK_SPEED)? != 0 && self.read::<i8>(843)? <= 6)
    }

    pub(super) fn drag_body(
        &mut self,
        resume: u32,
        collision: &mut Stage,
        terrain: &Terrain,
    ) -> Result<u32> {
        let phase = self.read::<i16>(PHASE)?;
        match phase {
            0 => {
                actions::behavior(self.ram, self.actor, 6)?;
                self.write(STATE, 0x4000000u32)?;
                if self.has(FLAGS, 16)? {
                    actions::release(self.ram, self.actor, false)?;
                }
                strikes::end(self.ram, self.actor)?;
                self.change(FLAGS, 0, 32)?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.play(225, 4)?;
                self.phase(1)?;
                return Ok(0);
            }
            1 => {
                if resume == 0 {
                    return self.events(self.scene.scripts[55]);
                }
                if self.has(FLAGS, ENDED)? {
                    self.play(227, 0)?;
                    actions::release(self.ram, self.actor, false)?;
                    self.phase(2)?;
                }
                return Ok(0);
            }
            2 if self.dragging()? => {
                self.play(228, 0)?;
                self.phase(4)?;
                return self.events(self.scene.scripts[56]);
            }
            4 => {
                if resume == 0 {
                    return self.events(self.scene.scripts[56]);
                }
                if self.dragging()? {
                    let turn = self.read::<i8>(842)?.wrapping_sub(4);
                    self.turn(f32::from(turn) * DEGREE)?;
                    strikes::movement(self.ram, self.actor, self.read(HEADING)?, 2.8)?;
                } else {
                    self.play(227, 0)?;
                    self.phase(2)?;
                }
            }
            5..=7 => {
                if phase == 5 && self.read::<i32>(MODEL + 96)? >= 33 {
                    if resume == 0 {
                        return self.call_out(standing::SOUND, 48);
                    }
                    stealth::unpair(self.ram, self.actor)?;
                    self.change(COMBAT, 64, 0)?;
                    self.phase(6)?;
                }
                if phase != 7 && !self.has(FLAGS, ENDED)? {
                    return Ok(0);
                }
                self.phase(7)?;
                self.change(COMBAT, 64, 0)?;
                actions::release(self.ram, self.actor, false)?;
                self.finish(59)?;
                return Ok(0);
            }
            _ => {}
        }
        self.change(HELD, 0, RIGHT)?;
        let point = glam::Vec3::from_array(self.read(POSITION)?);
        let (_, normal, hit, _) = collision.effect_ground(terrain, point);
        if let Some(hit) = hit {
            self.ram.write(self.scene.args[0], bytes_of(&hit))?;
        }
        if self.read::<u32>(HELD)? & (B | LEFT) != (B | LEFT) || normal.y < 0.99 {
            actions::anchor(self.ram, self.actor, self.scene.projection)?;
            self.play(226, 0)?;
            self.phase(5)?;
        }
        Ok(0)
    }

    fn shared(&mut self, clip: u32, blend: u32) -> Result<()> {
        motion::play_clip(
            self.ram,
            self.rig,
            self.scene.bank,
            self.actor,
            clip,
            blend,
            true,
        )
    }

    fn follow_hand(&mut self, holder: u32) -> Result<()> {
        let mut point = crate::model::joint_point(self.ram, holder + MODEL, 6)?;
        point[1] = self.ram.read(holder + POSITION + 4)?;
        self.write(POSITION, point)
    }

    fn drag_interrupted(&mut self, holder: u32) -> Result<bool> {
        if self.ram.read::<i32>(holder + 808)? == 100 {
            return Ok(false);
        }
        actions::anchor(self.ram, self.actor, self.scene.projection)?;
        self.change(MOTION, 0, 1)?;
        self.shared(230, 0)?;
        self.phase(5)?;
        Ok(true)
    }

    fn turn_body(&mut self, holder: u32) -> Result<()> {
        let input = self.ram.read::<i8>(holder + 842)?.wrapping_sub(4);
        let goal = approach_turn(self.read(860)?, input);
        self.write(860, goal)?;
        let model = self.read(MODEL + 384)?;
        motion::rotate(
            self.ram,
            model,
            self.rig.bone(20),
            [0., 0., goal],
            self.scene.args[0],
        )
    }

    pub(super) fn dragged_body(
        &mut self,
        resume: u32,
        fallen: &mut Roster<64>,
        terrain: &Terrain,
        regions: &Regions,
    ) -> Result<u32> {
        let holder = self.read::<u32>(PARTNER)?;
        let phase = self.read::<i16>(PHASE)?;
        match phase {
            0 => {
                fallen.unregister(self.actor);
                stealth::link(self.ram, holder, self.actor)?;
                self.follow_hand(holder)?;
                self.write(HEADING, wrap(self.ram.read::<f32>(holder + 52)? + 0.))?;
                actions::anchor(self.ram, self.actor, self.scene.projection)?;
                self.change(MOTION, 0, 0x100)?;
                self.shared(229, 3)?;
                self.write(860, 0f32)?;
                self.write(868, 0f32)?;
                self.change(MOTION, 0, 1)?;
                self.phase(1)?;
            }
            1 => {
                if self.drag_interrupted(holder)? {
                    return Ok(0);
                }
                self.follow_hand(holder)?;
                self.write(HEADING, wrap(self.ram.read::<f32>(holder + 52)? + 0.))?;
                if self.ram.read::<i16>(holder + PHASE)? != phase {
                    self.shared(231, 0)?;
                    self.change(MOTION, 1, 0)?;
                    self.phase(2)?;
                }
            }
            2..=4 => {
                if phase == 4 {
                    self.turn_body(holder)?;
                }
                self.write(HEADING, wrap(self.ram.read::<f32>(holder + 52)? + 0.))?;
                if self.drag_interrupted(holder)? {
                    return Ok(0);
                }
                self.follow_hand(holder)?;
                let next = self.ram.read::<i16>(holder + PHASE)?;
                self.phase(next)?;
                let clip = match next {
                    2 => 231,
                    4 => {
                        self.change(MOTION, 1, 0)?;
                        232
                    }
                    5 => {
                        actions::anchor(self.ram, self.actor, self.scene.projection)?;
                        self.change(MOTION, 0, 1)?;
                        230
                    }
                    _ => return Ok(0),
                };
                if self.read::<u32>(ANIMATION)? != clip {
                    self.shared(clip, 0)?;
                }
            }
            5..=7 => {
                self.stop_motion()?;
                self.change(STATE, 0, 0x200)?;
                self.phase(8)?;
                actions::start(self.ram, self.actor)?;
            }
            8..=10 => {
                if phase == 8 {
                    if resume == 0 {
                        return self.events(self.scene.scripts[57]);
                    }
                    if actions::step(
                        self.ram,
                        self.actor,
                        op::ActorDrop,
                        0.77,
                        0.2,
                        self.scene.pal != 0,
                    )? == 0
                    {
                        return Ok(0);
                    }
                    actions::finish(self.ram, self.actor)?;
                    self.write(FRAMES, 0i16)?;
                }
                self.phase(10)?;
                let point = self.read(600)?;
                let layer = enemy::layer(self.scene.args[1], point, self.read(1348)?, |map| {
                    terrain.area(point, map)
                });
                self.write(1348, layer)?;
                if terrain.in_fall_zone(regions, self.scene.args[2], point, layer) {
                    self.change(COMBAT, 0, 0x10000000)?;
                }
                self.action(self.read(812)?)?;
                match self.read::<u32>(808)? {
                    23 => self.phase(4)?,
                    24 => self.phase(1)?,
                    _ => {}
                }
                self.write(FRAMES, 100i16)?;
                fallen.register(self.actor);
            }
            _ => {}
        }
        Ok(0)
    }
}
