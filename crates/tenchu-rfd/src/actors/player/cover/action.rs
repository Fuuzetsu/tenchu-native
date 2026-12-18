//! Wall stance changes the meaning of both sides. The camera can keep a
//! side view while the character returns to the central animation.
use super::super::*;
use super::{FRAC_PI_2, FRAC_PI_4, PI, Wall};

const TURN: u32 = 864;
const VIEW: u32 = 1188;
const ALIGN_TIME: u32 = 1212;
const COMBAT: u32 = 1228;
const USING_CLOTH: u32 = 1246;
const RENDER: u32 = MODEL + 212;
const FRAME: u32 = MODEL + 96;
const SIDE: u32 = WORK + 70;
const ITEM_CLIP: u32 = WORK + 80;
const RESUME_CLIP: u32 = WORK + 82;
const RESUME_STATE: u32 = WORK + 92;

const ON_WALL: u32 = 8;
const SCRIPTED: u32 = 0x2000;
const CAMOUFLAGE: u32 = 0x200000;
const CONCEALED: u32 = 0x80000000;
const SLIDE_ANGLE: f32 = 1.2217305;

// Callbacks in the shared movement dispatcher.
const ZONE: u32 = 15;
const CAMERA_TURN: u32 = 16;
const REFRESH: u32 = 17;
const ALERT: u32 = 18;

const REST: i16 = 0;
const SLIDE: i16 = 1;
const PEEK: i16 = 3;
const PASSAGE: i16 = 5;
const BLEND: i16 = 6;
const WAIT: i16 = 7;
const REVERSE: i16 = 8;
const CALL: i16 = 20;
const CALLING: i16 = 21;
const FINISH_CALL: i16 = 22;
const RESUME_CALL: i16 = 23;
const RAISE: i16 = 30;
const HIDE: i16 = 31;
const HIDDEN: i16 = 32;
const LOWER: i16 = 33;
const FOLD: i16 = 34;
const LEAVE: i16 = 35;
const RESUME: i16 = 36;

impl Wall {
    fn face(&mut self, direction: i16) {
        self.direction = direction;
        (self.animation, self.turn) = match direction {
            1 => (147, -FRAC_PI_2),
            2 => (148, FRAC_PI_2),
            _ => (146, PI),
        };
        self.delay = 30;
    }

    fn turn_from_camera(&mut self, camera: u32) {
        match camera {
            22 | 23 | 27 | 28 | 32 | 33 => self.face(0),
            24 | 29 | 34 => self.face(1),
            25 | 30 | 35 => self.face(2),
            _ => {}
        }
    }

    fn camera(&mut self, mode: u32, stick: i8) -> u32 {
        match mode {
            25 | 30 if stick <= 0 => mode - 2,
            32 if stick <= 0 => 34,
            23 | 28 if stick >= 7 => mode + 2,
            34 if stick >= 7 => 32,
            22 | 27 if stick <= 0 => mode + 2,
            35 if stick <= 0 => 33,
            24 | 29 if stick >= 7 => mode - 2,
            33 if stick >= 7 => 35,
            22..=25 | 27..=30 | 32..=35 => mode,
            _ => {
                if self.delay <= 0 && (self.state < PEEK || self.state == HIDDEN) {
                    match (self.direction, stick) {
                        (0, ..=0) => self.face(1),
                        (0, 7..) => self.face(2),
                        (2, ..=0) | (1, 7..) => self.face(0),
                        _ => {}
                    }
                } else {
                    self.delay = self.delay.wrapping_sub(1);
                }
                mode
            }
        }
    }
}

fn jump(angle: f32) -> u32 {
    if angle > -FRAC_PI_4 && angle < FRAC_PI_4 {
        65
    } else if (FRAC_PI_4..2.3561945).contains(&angle) {
        67
    } else if angle > -2.3561945 && angle <= -FRAC_PI_4 {
        66
    } else {
        64
    }
}

impl Player<'_, '_> {
    fn view(&self, wall: &Wall) -> Result<WallView> {
        self.views
            .get(wall.direction as usize)
            .copied()
            .ok_or_else(|| "Invalid RFD wall facing".into())
    }

    fn face_wall(&mut self, wall: &mut Wall) -> Result<()> {
        actions::behavior(self.ram, self.actor, 6)?;
        self.change(STATE, 2, 0)?;
        self.change(FLAGS, 0x60, 0x100)?;
        self.change(MOTION, 1, 0)?;
        wall.choose(self.read(HEADING)?);
        self.play(wall.animation, 12)?;
        wall.entry = self.read(HEADING)?;
        self.write(TURN, wrap(wall.entry - wall.heading) / 12.)?;
        self.write(ALIGN_TIME, 12i16)?;
        self.write(VIEW, wrap(wall.heading + wall.turn))?;
        self.write(CAMERA, self.view(wall)?.center)?;
        wall.edge_delay = 0;
        self.phase(1)?;
        self.write(FRAMES, 0i16)?;
        wall.missing = 0;
        wall.time = 0;
        wall.state = REST;
        wall.ahead = 1;
        wall.delay = 0;
        wall.last = wall.direction;
        Ok(())
    }

    fn relative_stick(&self, angle: f32) -> Result<f32> {
        if self.read::<i16>(STICK_SPEED)? == 0 {
            return Ok(PI);
        }
        let facing = wrap(self.read::<f32>(HEADING)? + angle);
        Ok(wrap(self.read::<f32>(STICK)? - facing).abs())
    }

    fn start_slide(&mut self, wall: &mut Wall, view: WallView, side: usize) -> Result<()> {
        self.play(view.slide[side], 8)?;
        wall.turn_from_camera(self.read(CAMERA)?);
        self.write(CAMERA, view.center)?;
        if wall.state == REST {
            wall.missing = 0;
        } else {
            wall.edge_delay = 0;
        }
        wall.state = SLIDE + side as i16;
        Ok(())
    }

    fn slide(&mut self, wall: &mut Wall, view: WallView, resume: u32) -> Result<u32> {
        let side = (wall.state - SLIDE) as usize;
        let angle = view.angles[side];
        if resume == PLAY {
            let yaw = wrap(self.read::<f32>(HEADING)? + angle);
            strikes::movement(self.ram, self.actor, yaw, 1.5)?;
            return Ok(0);
        }
        if wall.ahead == 0 && wall.missing >= 3 {
            self.write(CAMERA, view.cameras[side])?;
            wall.ahead = 1;
        }
        if wall.edge_delay >= 3 {
            let clip = if self.read::<u32>(ANIMATION)? == 150 {
                148
            } else {
                147
            };
            self.play(clip, 8)?;
            self.write(CAMERA, view.cameras[side])?;
            wall.state = PEEK + side as i16;
        } else if self.relative_stick(angle)? > SLIDE_ANGLE {
            let clip = match self.read::<u32>(CAMERA)? {
                22 | 27 | 32 => 148,
                23 | 28 | 33 => 147,
                _ => wall.animation,
            };
            self.play(clip, 8)?;
            wall.state = REST;
        } else {
            return self.events(self.scene.scripts[12 + side]);
        }
        Ok(0)
    }
}

impl Player<'_, '_> {
    fn passage_turn(&mut self, wall: &mut Wall, resume: u32) -> Result<u32> {
        match wall.state {
            PASSAGE => {
                self.play(146, 8)?;
                wall.face(0);
                self.change(FLAGS, 0, SCRIPTED)?;
                self.change(COMBAT, 0, 64)?;
                wall.state = BLEND;
            }
            BLEND if !self.has(FLAGS, BLENDING)? => {
                flags(self.ram, self.scene.effects, 0, 0x80000000)?;
                wall.state = WAIT;
            }
            WAIT if resume == CAMERA_TURN => {
                wall.heading = wrap(wall.heading + PI);
                wall.target = wall.heading;
                self.write(VIEW, wrap(wall.heading + wall.turn))?;
                wall.direction = 0;
                wall.last = 0;
                wall.state = REVERSE;
            }
            WAIT if self.ram.read::<u32>(self.scene.effects)? & 0x80000000 == 0 => {
                self.change(FLAGS, SCRIPTED, 0)?;
                self.change(COMBAT, 64, 0)?;
                wall.entry = self.read(HEADING)?;
                self.write(TURN, 0f32)?;
                self.approach(wrap(wall.entry + PI))?;
                return Ok(CAMERA_TURN);
            }
            REVERSE => {
                if resume == REFRESH {
                    self.write(CAMERA, 21u32)?;
                } else if self.has(HELD, LEFT)? {
                    return Ok(REFRESH);
                }
                wall.state = REST;
            }
            _ => {}
        }
        Ok(0)
    }

    fn resume_cover(&mut self, wall: &mut Wall) -> Result<()> {
        self.play(u32::from(self.read::<u16>(RESUME_CLIP)?), 4)?;
        wall.state = self.read(RESUME_STATE)?;
        Ok(())
    }

    fn mimic(&mut self, wall: &mut Wall, resume: u32) -> Result<u32> {
        match wall.state {
            CALL => {
                self.play(129, 4)?;
                wall.state = CALLING;
            }
            CALLING if resume == ALERT => wall.state = FINISH_CALL,
            CALLING if self.read::<i32>(FRAME)? > 32 => return Ok(ALERT),
            CALLING if !self.has(HELD, LEFT)? => wall.state = RESUME_CALL,
            CALLING | FINISH_CALL if self.has(FLAGS, ENDED)? => wall.state = RESUME_CALL,
            RESUME_CALL => self.resume_cover(wall)?,
            _ => {}
        }
        Ok(0)
    }

    fn cloth(&mut self, show: bool) -> Result<()> {
        let model = self.read::<u32>(MODEL + 384)?;
        crate::model::cloth::enable(self.ram, self.rng, self.scene.cloth, model, u32::from(show))?;
        if show {
            self.change(RENDER, 0, CONCEALED)?;
            self.write(908, 0i16)
        } else {
            self.change(RENDER, CONCEALED, 0)
        }
    }

    fn camouflage(&mut self, wall: &mut Wall, resume: u32) -> Result<u32> {
        let ayame = self.kind::<u8>(0)? == 1;
        match wall.state {
            RAISE => {
                self.write(USING_CLOTH, 1u16)?;
                self.play(233, 4)?;
                self.write(EVENTS, self.scene.scripts[14 + usize::from(ayame)])?;
                wall.state = HIDE;
            }
            HIDE | LOWER | LEAVE if resume != PLAY => return self.events(self.read(EVENTS)?),
            HIDE => {
                let frame = self.read::<i32>(FRAME)?;
                if frame > if ayame { 53 } else { 78 } {
                    self.cloth(true)?;
                }
                if frame > 115 {
                    self.change(STATE, 0, CAMOUFLAGE)?;
                }
                if self.has(FLAGS, ENDED)? {
                    self.play(234, 0)?;
                    wall.state = HIDDEN;
                }
            }
            HIDDEN => {
                let leave = !self.has(HELD, LEFT)?;
                if leave || self.has(832, 64)? {
                    self.play(235, 4)?;
                    self.write(EVENTS, self.scene.scripts[16 + usize::from(ayame)])?;
                    wall.state = if leave { LEAVE } else { LOWER };
                }
            }
            LOWER | LEAVE => {
                let frame = self.read::<i32>(FRAME)?;
                if frame > 6 {
                    self.change(STATE, CAMOUFLAGE, 0)?;
                }
                if frame > if ayame { 8 } else { 10 } {
                    self.cloth(false)?;
                }
                if self.has(FLAGS, ENDED)? {
                    if wall.state == LOWER {
                        self.play(236, 4)?;
                        wall.state = FOLD;
                    } else {
                        wall.state = RESUME;
                    }
                }
            }
            FOLD if self.has(FLAGS, ENDED)? => wall.state = RESUME,
            RESUME => {
                self.write(USING_CLOTH, 0u16)?;
                self.resume_cover(wall)?;
            }
            _ => {}
        }
        Ok(0)
    }

    fn wall_camera(&mut self, wall: &mut Wall) -> Result<()> {
        let mode = self.read(CAMERA)?;
        let camera = wall.camera(mode, self.read(840)?);
        self.write(CAMERA, camera)
    }

    fn push_off(&mut self, wall: &mut Wall) -> Result<()> {
        if self.read::<i16>(STICK_SPEED)? > 0
            && self.relative_stick(self.view(wall)?.push)? < 0.69813174
        {
            // The push count survives pauses and changes of direction.
            wall.time = wall.time.wrapping_add(1);
            if wall.time > 20 {
                strikes::movement(self.ram, self.actor, self.read(HEADING)?, 20.)?;
                self.play(135, 4)?;
                self.action(16)?;
                self.write(HEADING, self.read::<f32>(VIEW)?)?;
                self.change(FLAGS, 0x100, 0)?;
                self.change(STATE, ON_WALL, 0)?;
            }
        }
        Ok(())
    }

    fn wall_input(&mut self, wall: &mut Wall) -> Result<u32> {
        if !self.has(HELD, LEFT)? {
            let [_, frames, _] = actions::rest_blend(self.ram, self.actor, Some(55))?;
            self.play(0, frames)?;
            self.change(STATE, ON_WALL, 0)?;
            self.phase(3)?;
            return Ok(0);
        }
        if self.has(RECENT, A)? {
            self.action(jump(self.read(928)?))?;
            return Ok(0);
        }
        if self.read::<i16>(PHASE)? < 2 {
            return Ok(0);
        }
        let cloak = self.skill(0x2000)? && self.has(832, 64)?;
        if cloak || self.animal_call()? {
            self.write(RESUME_CLIP, self.read::<u16>(ANIMATION)?)?;
            self.write(RESUME_STATE, wall.state)?;
            wall.state = if cloak { RAISE } else { CALL };
            return Ok(0);
        }
        let view = self.view(wall)?;
        let mode = self.read::<u32>(CAMERA)?;
        if mode != view.center && self.has(RECENT, Y)? {
            let side = usize::from(mode != view.cameras[0]);
            self.write(
                ITEM_CLIP,
                [view.items[side] as u16, self.read::<u16>(ANIMATION)?, 63],
            )?;
            self.write(SIDE, view.sides[side])?;
            self.write(RESUME_STATE, 2i16)?;
            return Ok(ITEM);
        }
        self.push_off(wall)?;
        Ok(0)
    }
}

impl Player<'_, '_> {
    fn stationary(&mut self, wall: &mut Wall, view: WallView) -> Result<()> {
        if self.read::<i16>(STICK_SPEED)? > 0 {
            for (side, angle) in view.angles.into_iter().enumerate() {
                if self.relative_stick(angle)? <= SLIDE_ANGLE {
                    return self.start_slide(wall, view, side);
                }
            }
        }
        if wall.direction != wall.last {
            wall.last = wall.direction;
            self.write(CAMERA, view.center)?;
            if self.read::<u32>(ANIMATION)? != wall.animation {
                self.play(wall.animation, 8)?;
            }
        }
        Ok(())
    }

    fn on_wall(&mut self, wall: &mut Wall, resume: u32, success: bool) -> Result<u32> {
        if resume == ITEM {
            if !success {
                self.push_off(wall)?;
            }
            return Ok(0);
        }
        if resume == 0 {
            self.write(VIEW, wrap(wall.heading + wall.turn))?;
            if wall.state < PASSAGE {
                return Ok(ZONE);
            }
        } else if resume == ZONE && success {
            wall.state = PASSAGE;
        }
        match wall.state {
            REST => self.stationary(wall, self.view(wall)?)?,
            SLIDE..=2 => {
                let result = self.slide(wall, self.view(wall)?, resume)?;
                if result != 0 {
                    return Ok(result);
                }
            }
            PEEK..=4 => {
                let view = self.view(wall)?;
                let side = usize::from(wall.state == PEEK);
                if self.read::<i16>(STICK_SPEED)? > 0
                    && self.relative_stick(view.angles[side])? <= SLIDE_ANGLE
                {
                    self.start_slide(wall, view, side)?;
                    return Ok(0);
                }
            }
            PASSAGE..=REVERSE => return self.passage_turn(wall, resume),
            CALL..=RESUME_CALL => return self.mimic(wall, resume),
            RAISE..=RESUME => {
                let previous = wall.state;
                let result = self.camouflage(wall, resume)?;
                if previous == HIDDEN && wall.state == HIDDEN {
                    self.wall_camera(wall)?;
                }
                return Ok(result);
            }
            _ => {}
        }
        self.wall_camera(wall)?;
        self.wall_input(wall)
    }

    pub(in crate::actors::player) fn wall_action(
        &mut self,
        resume: u32,
        success: bool,
    ) -> Result<u32> {
        let mut wall: Wall = self.read(WORK)?;
        let result = match self.read::<i16>(PHASE)? {
            0 => {
                self.face_wall(&mut wall)?;
                0
            }
            1 => {
                let time = self.read::<i16>(ALIGN_TIME)?;
                self.write(ALIGN_TIME, time.wrapping_sub(1))?;
                if time > 0 {
                    self.turn(-self.read::<f32>(TURN)?)?;
                } else {
                    self.write(HEADING, wall.heading)?;
                    self.change(STATE, 0, ON_WALL)?;
                    self.phase(2)?;
                }
                0
            }
            2 => self.on_wall(&mut wall, resume, success)?,
            3 => {
                self.turn(self.read(TURN)?)?;
                let time = self.read::<i16>(ALIGN_TIME)?;
                self.write(ALIGN_TIME, time.wrapping_add(1))?;
                if time >= 12 {
                    self.write(HEADING, wall.entry)?;
                    self.change(STATE, ON_WALL, 0)?;
                    self.change(FLAGS, 0x100, 0)?;
                    self.write(CAMERA, 0u32)?;
                    self.action(if self.has(COMBAT, 0x8000)? { 0 } else { 3 })?;
                }
                0
            }
            _ => self.wall_input(&mut wall)?,
        };
        self.write(WORK, wall)?;
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peeking_rotates_the_camera_without_changing_the_pose() {
        let mut wall = Wall {
            state: PEEK,
            delay: 4,
            ..Default::default()
        };
        assert_eq!(wall.camera(32, 0), 34);
        assert_eq!(wall.camera(34, 7), 32);
        assert_eq!(wall.delay, 4);
        assert_eq!(wall.direction, 0);
        wall.turn_from_camera(34);
        assert_eq!((wall.direction, wall.animation, wall.delay), (1, 147, 30));
    }

    #[test]
    fn wall_jump_boundaries_assign_both_forward_diagonals_to_sides() {
        assert_eq!(jump(-FRAC_PI_4), 66);
        assert_eq!(jump(FRAC_PI_4), 67);
        assert_eq!(jump(FRAC_PI_4.next_down()), 65);
        assert_eq!(jump(-2.3561945), 64);
        assert_eq!(jump(2.3561945), 64);
    }
}
