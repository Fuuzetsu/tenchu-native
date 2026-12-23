use super::*;

const HEIGHT: u32 = 1780;
const DELAY: u32 = 1212;
const LEFT_TRIGGER: u32 = 0x4000;

impl Air<'_, '_> {
    fn start_drop(&mut self, scene: &Scene, a: u32, player: bool) -> Result<()> {
        let ram = &mut *self.ram;
        if player {
            flags(ram, a + FLAGS, 0x2000000, 0)?;
            visibility(ram, a)?;
            if ram.read::<u32>(a + STATE)? & 32 != 0 {
                flags(ram, a + STATE, 32, 0)?;
                ram.write(a + PITCH, &[0; 4])?;
            }
        } else if ram.read::<u32>(a + FLAGS)? & ACTIVE != 0 {
            strikes::visibility(ram, a + MODEL, true, false)?;
        }
        let blend = if ram.read::<u32>(a + FLAGS)? & 0x400000 != 0 {
            let yaw = math::wrap(ram.read::<f32>(a + HEADING)? + std::f32::consts::PI);
            ram.write(a + HEADING, bytes_of(&yaw))?;
            flags(ram, a + FLAGS, 0x400000, 0)?;
            0
        } else {
            8
        };
        actions::behavior(ram, a, 2)?;
        strikes::end(ram, a)?;
        strikes::guard(ram, a, false)?;
        ram.write(a + STATE, bytes_of(&0x200u32))?;
        let pitch = ram.read::<f32>(a + PITCH)?;
        if pitch != 0. {
            ram.write(a + 860, bytes_of(&[pitch, 0.27925268]))?;
            ram.write(a + 776, bytes_of(&scene.level))?;
        }
        let ledge = ram.read::<u32>(a + 808)? == 27;
        let at = ram.read::<[f32; 4]>(a + 600)?;
        if ledge {
            actions::release(ram, a, false)?;
        } else {
            ram.write(a + POSITION, bytes_of(&at))?;
        }
        ram.write(a + HEIGHT, bytes_of(&at[1]))?;
        let state = ram.read::<u32>(a + FLAGS)?;
        if state & 0x40 != 0 {
            fall::offset(ram, a, a + POSITION)?;
        }
        if state & 0x400 == 0 {
            ram.write(a + 888, bytes_of(&7.7f32))?;
            ram.write(a + 880, bytes_of(&0.2f32))?;
        }
        flags(ram, a + MOTION, 1, 0)?;
        let clear = if ledge { 0x40 } else { 0xc0 };
        flags(ram, a + FLAGS, !0x7fefdaaf | clear, 0x20)?;
        self.play(scene, a, 63, blend)?;
        let ram = &mut *self.ram;
        flags(ram, a + 1228, 64, 0)?;
        ram.write(a + PHASE, bytes_of(&1i16))?;
        if crate::arena::is_player(ram.read::<u8>(a + 915)?) {
            let ground = self.stage.probe(ram, self.terrain, a, 300.)?;
            let mode = if ground.is_some() { 11u32 } else { 12 };
            ram.write(a + 768, bytes_of(&mode))?;
        }
        ram.write(a + 884, &[0; 4])?;
        let (delay, post) = if ram.read::<u32>(a + FLAGS)? & 0x200000 == 0 {
            (-1i16, scene.advance)
        } else {
            (10, scene.delay)
        };
        ram.write(a + DELAY, bytes_of(&delay))?;
        ram.write(a + 784, bytes_of(&post))
    }

    fn land(&mut self, scene: &Scene, a: u32) -> Result<u32> {
        flags(self.ram, a + FLAGS, 0x260000, 0)?;
        flags(self.ram, a + STATE, 0x200, 0)?;
        let start = self.ram.read::<f32>(a + HEIGHT)?;
        self.landing_events(scene, a, start)?;
        let ground = self.ram.read::<f32>(a + 684)?;
        self.ram.write(a + POSITION + 4, bytes_of(&ground))?;
        self.ram.write(a + 784, bytes_of(&scene.idle))?;
        let hard = self.ram.read::<u32>(a + 824)? & LEFT_TRIGGER == 0 && start - ground < -600.;
        if hard {
            actions::anchor(self.ram, a, scene.projection)?;
            self.play(scene, a, 84, 0)?;
            self.ram.write(a + 913, &[68])?;
            flags(self.ram, a + STATE, 0, 0x800000)?;
            if crate::arena::is_player(self.ram.read::<u8>(a + 915)?) {
                return Ok(if scene.difficulty > 1 { NOISE } else { VIBRATE });
            }
        } else {
            self.play(scene, a, 70, 0)?;
            self.ram.write(a + 913, &[10])?;
        }
        self.ram.write(a + PHASE, bytes_of(&2i16))?;
        Ok(0)
    }

    fn landed(&mut self, scene: &Scene, a: u32, player: bool) -> Result<u32> {
        if player
            && self.ram.read::<u32>(a + 792)? != 84
            && self.ram.read::<u16>(a + MODEL + 216)? != 43
            && self.ram.read::<u32>(a + 824)? & LEFT_TRIGGER != 0
        {
            self.play(scene, a, 135, 4)?;
            actions::set(self.ram, a, 16)?;
            return Ok(0);
        }
        let state = self.ram.read::<u32>(a + FLAGS)?;
        if state & ENDED == 0 {
            return Ok(PLAY_EVENTS);
        }
        if state & 16 != 0 {
            actions::release(self.ram, a, false)?;
        }
        flags(self.ram, a + STATE, 0x200, 0)?;
        flags(self.ram, a + FLAGS, 0x80, 0)?;
        self.finish(scene, a, self.ram.read(a + 913)?)?;
        Ok(0)
    }

    pub(super) fn falling(
        &mut self,
        scene: &Scene,
        a: u32,
        player: bool,
        resume: u32,
    ) -> Result<u32> {
        match resume {
            VIBRATE | NOISE => {
                self.ram.write(a + PHASE, bytes_of(&2i16))?;
                return Ok(0);
            }
            AIR_ATTACK => {
                actions::set(self.ram, a, 54)?;
                return Ok(0);
            }
            PLAY_EVENTS => return Ok(0),
            _ => {}
        }
        match self.ram.read::<i16>(a + PHASE)? {
            0 => self.start_drop(scene, a, player)?,
            1 => {}
            2 => return self.landed(scene, a, player),
            _ => return Ok(0),
        }
        // Check for a landing or attack on the entry tick too.
        if self.ram.read::<u32>(a + FLAGS)? & LANDED != 0 {
            return self.land(scene, a);
        }
        if self.ram.read::<i16>(a + DELAY)? < 0 && self.ram.read::<u32>(a + 824)? & 0x400 != 0 {
            if crate::arena::is_player(self.ram.read::<u8>(a + 915)?) {
                return Ok(AIR_ATTACK);
            }
            actions::set(self.ram, a, 54)?;
        }
        Ok(0)
    }
}
