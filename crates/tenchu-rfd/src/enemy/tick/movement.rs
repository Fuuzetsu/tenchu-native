use super::*;
use crate::math::wrap;

impl<S> Tick<'_, '_, S> {
    pub(super) fn distances(&mut self) -> Result<()> {
        let position = glam::Vec3::from_array(self.read(POSITION)?);
        let distance = |actor| -> Result<f32> {
            if actor == 0 {
                return Ok(10000000.);
            }
            Ok(position.distance(glam::Vec3::from_array(self.ram.read(actor + POSITION)?)))
        };
        let mut first = distance(self.scene.players[0])?;
        if self
            .host
            .tools
            .arena
            .as_ref()
            .is_some_and(|a| a.config.mission.is_some())
        {
            for player in self.host.bodies.roster().0.into_iter().filter(|&p| p != 0) {
                first = first.min(distance(player)?);
            }
        }
        let second = if self.scene.split != 0 {
            distance(self.scene.players[1])?
        } else {
            first
        };
        self.write(DISTANCE, [first, second])
    }

    pub(super) fn movement(&mut self) -> Result<u32> {
        shape::update(self.ram, self.actor)?;
        let state = self.read::<u32>(STATE)?;
        if state & 0x8000 != 0 {
            if self
                .host
                .actors
                .death_active(self.actor, self.read(FLAGS)?, state)
                || self.read::<i32>(ACTION)? == 101
            {
                return Ok(TERRAIN);
            }
            return self.observe();
        }
        if self.read::<u32>(COMBAT)? & 0x800 != 0 {
            let mut offset = self.read::<f32>(1352)?;
            if state & 0x80 != 0 {
                offset -= 1.97;
                if offset < 1. {
                    offset = 0.;
                }
                self.write(1352, offset)?;
            }
            let height = self.read::<f32>(1312)? - self.read::<f32>(POSITION + 4)? - offset;
            let delta = height * 0.08 + self.read::<f32>(MOVEMENT + 4)?;
            self.write(MOVEMENT + 4, delta)?;
        }
        Ok(AMBIENT)
    }

    pub(super) fn fall(&mut self) -> Result<u32> {
        if self.read::<u32>(FLAGS)? & 0x800 != 0 {
            self.change(STATE, 0, 1)?;
            let delta = self.read::<[f32; 4]>(MOVEMENT)?;
            for offset in [MODEL + 112, STAGE_POS] {
                let mut position = self.read::<[f32; 4]>(offset)?;
                for i in 0..3 {
                    position[i] += delta[i];
                }
                position[3] = delta[3];
                self.write(offset, position)?;
            }
        } else {
            self.change(STATE, 1, 0)?;
            if self.in_range(3500., true)? {
                return Ok(TERRAIN);
            }
        }
        self.observe()
    }

    pub(super) fn observe(&mut self) -> Result<u32> {
        if self.read::<u16>(ALERT)? != 16 {
            if self.event()? {
                self.change(COMBAT, VISIBLE, 0)?;
            } else {
                let time = self.read::<i16>(1328)?;
                if time > 0 {
                    self.write(1328, time - 1)?;
                }
                let index = u32::from(self.read::<u16>(1220)?);
                if index.wrapping_add(self.scene.frame) & 15 == 0 {
                    return Ok(SIGHT);
                }
            }
        }
        self.pose()
    }

    pub(super) fn pose(&mut self) -> Result<u32> {
        let alert = self.read::<u16>(ALERT)?;
        let combat = self.read::<u32>(COMBAT)?;
        if alert != 16 && combat & 0x400 != 0 {
            let point = self.read::<u32>(TARGET)? + POSITION;
            attention::aim(self.ram, self.actor, point, self.scene.mode as u32)?;
        }
        self.write(MODEL + 124, 1f32)?;
        self.write(MODEL + 132, wrap(self.read(MODEL + 132)?))?;
        let action = self.read::<i32>(ACTION)?;
        match self.read::<u16>(MODEL_ID)? {
            15 if !matches!(action, 54 | 59) => {
                visibility(self.ram, self.actor + MODEL, false, false)?
            }
            20 if !matches!(action, 38 | 58..=60) => {
                let show = action == 29 || action == 87 && self.read::<i32>(MODEL + 96)? < 73;
                visibility(self.ram, self.actor + MODEL, show, false)?;
            }
            _ => {}
        }
        if self.scene.remote == 0 && combat & VISIBLE == 0 && alert & 8 != 0 {
            let lost = self.read::<i16>(1340)?;
            self.write(1340, lost.wrapping_add(1))?;
        }
        if self.event()? {
            visibility(self.ram, self.actor + MODEL, false, false)?;
            return self.finish();
        }
        Ok(DRAW)
    }

    pub(super) fn finish(&mut self) -> Result<u32> {
        let local = self.scene.remote == 0;
        if local {
            controls::effect(self.ram, self.actor, self.scene.pal != 0)?;
            if self.read::<u32>(FLAGS)? & 0x100 == 0 {
                self.write(1188, self.read::<f32>(MODEL + 132)?)?;
            }
        }
        self.write(POSITION, self.read::<[f32; 4]>(STAGE_POS)?)?;
        self.write(POSITION + 16, self.read::<[f32; 4]>(MODEL + 128)?)?;
        Ok(if local { 0 } else { TIMERS })
    }
}
