//! A corpse finishes falling before it releases inventory. The revival
//! check follows the drops and the post-defeat delay.
use super::*;
use crate::{
    actors::{Actors, pit},
    blood::impacts,
    enemy::Roster,
    items, model,
};

const DETACH: u32 = 24;
const GAUGE: u32 = 60;
const BLOOD: u32 = 61;
const EQUIPMENT: u32 = 62;
const VANISH: u32 = 63;
const SIGNAL: u32 = 64;
const AURA: u32 = 65;
const MODEL_ID: u32 = MODEL + 216;
const LIGHT: u32 = MODEL + 160;

fn vanishes(id: u16) -> bool {
    matches!(id,40..=42|55..=57)
}

impl Player<'_, '_> {
    pub(in crate::actors::player) fn stealth_defeat(&mut self, resume: u32) -> Result<u32> {
        match (self.read::<i16>(PHASE)?, resume) {
            (_, DETACH) => self.phase(1)?,
            (_, AURA) => self.write(1347, 1u8)?,
            (0, _) => {
                actions::behavior(self.ram, self.actor, 6)?;
                self.write(1224, 0u16)?;
                self.write(FRAMES, 0i16)?;
                actions::start(self.ram, self.actor)?;
                if !crate::arena::is_player(self.read::<u8>(915)?) {
                    if self.read::<u16>(1408)? & 4 == 0 {
                        pit::count_defeat(self.ram, self.scene.args[0])?;
                    }
                    if self.read::<u16>(MODEL_ID)? == 44 {
                        self.write(84, 0f32)?;
                        return Ok(AURA);
                    }
                }
                self.change(COMBAT, 0, 64)?;
                return Ok(DETACH);
            }
            (1, _) => return Ok(lethal::STEP_DEFEAT),
            _ => {}
        }
        Ok(0)
    }

    fn fade_defeat(&mut self) -> Result<u32> {
        if self.read::<i16>(FRAMES)? >= 2 && vanishes(self.read(MODEL_ID)?) {
            let mut light =
                self.read::<f32>(LIGHT)? - 128. / if self.scene.pal != 0 { 16. } else { 20. };
            if light < 0. {
                light = 0.;
            }
            self.write(LIGHT, [light; 3])?;
        }
        Ok(0)
    }

    fn death_effect(&mut self, category: i16) -> Result<()> {
        let mut position = model::joint_point(
            self.ram,
            self.actor + MODEL,
            if category == 3400 { 10 } else { 20 },
        )?;
        if category != 3400 {
            position[1] = self.read(POSITION + 4)?;
        }
        position[3] = 1.;
        self.ram.write(
            self.world + std::mem::offset_of!(Scene, point) as u32,
            bytes_of(&position),
        )
    }

    fn defeat_drop(&mut self, resume: u32, fallen: &mut Roster<64>) -> Result<u32> {
        let pal = self.scene.pal != 0;
        let category = self.read::<i16>(132)?;
        if resume != BLOOD {
            if actions::step(self.ram, self.actor, op::ActorDrop, 5., 0.2, pal)? == 0 {
                return Ok(0);
            }
            actions::finish(self.ram, self.actor)?;
            if impacts::allows_cut(self.read(MODEL_ID)?) {
                self.death_effect(category)?;
                return Ok(BLOOD);
            }
        }
        self.write(POST, self.scene.idle)?;
        self.mark_fallen()?;
        if !crate::arena::is_player(self.read::<u8>(915)?)
            && category < 9000
            && !(3000..=3400).contains(&category)
        {
            fallen.register(self.actor);
        }
        self.write(DELAY, if pal { 50i16 } else { 60 })?;
        self.write(FRAMES, 2i16)?;
        self.write(STATE, 0x8000u32)?;
        self.write(WORK + 12, 0i32)?;
        self.channel(0, 2, 0)?;
        self.channel(1, 2, 1)?;
        self.change(COMBAT, 0, 64)?;
        Ok(DETACH)
    }

    fn defeat_items(&mut self, actors: &mut Actors) -> Result<Option<u32>> {
        let [factory, players, split] = self.scene.args;
        let factory = self.ram.read(factory)?;
        if !items::loss::defeated(self.ram, self.rng, actors, &factory, self.actor)? {
            return Ok(Some(self.fade_defeat()?));
        }
        if crate::arena::is_player(self.read::<u8>(915)?) {
            return Ok(None);
        }
        let attachment = self.read::<u32>(876)?;
        let id = self.ram.read::<u16>(attachment + 164)?;
        let code = match id {
            24 if self.read::<u16>(MODEL_ID)? != 40 => 10033,
            17 | 21 => {
                let [first, second] = self.ram.read::<[u32; 2]>(players)?;
                if first == 0 && (split == 0 || second == 0) {
                    return Ok(None);
                }
                if id == 17 { 10032 } else { 10047 }
            }
            _ => return Ok(None),
        };
        let origin = model::joint_point(self.ram, self.actor + MODEL, 1)?;
        let item = factory.drop_weapon(self.ram, actors, attachment, origin, code)?;
        if item == 0 {
            return Ok(None);
        }
        Ok(Some(self.call_out(EQUIPMENT, item)?))
    }

    fn track_defeat(&mut self, actors: &mut Actors) -> Result<()> {
        if !self.has(FLAGS, 0x20000000)? {
            return self.write(FRAMES, 100i16);
        }
        if actors
            .deaths
            .as_mut()
            .is_some_and(|slots| slots.track(self.actor))
        {
            self.change(FLAGS, 0, 0x40000000)?;
        }
        self.write(FRAMES, self.read::<i16>(FRAMES)?.wrapping_add(1))
    }

    fn falling_corpse(&mut self) -> Result<()> {
        self.write(1280, 0i32)?;
        if self.has(FLAGS, LANDED)? {
            self.change(FLAGS, 0x40060000, 0)?;
            self.change(STATE, 0x200, 0)?;
            self.write(FRAMES, 5i16)?;
        } else {
            let speed =
                self.read::<f32>(DROP_SPEED)? + if self.scene.pal != 0 { 0.96000004 } else { 0.8 };
            self.write(DROP_SPEED, speed)?;
            self.write(636, self.read::<f32>(636)? + speed)?;
        }
        Ok(())
    }

    pub(in crate::actors::player) fn step_defeat(
        &mut self,
        resume: u32,
        actors: &mut Actors,
        fallen: &mut Roster<64>,
    ) -> Result<u32> {
        if resume == DETACH {
            return self.fade_defeat();
        }
        let mut frame = self.read::<i16>(FRAMES)?;
        if frame == 0 {
            let attacker = self.read::<u32>(1168)?;
            if resume != GAUGE
                && attacker != 0
                && (1..=4).contains(&self.ram.read::<i16>(attacker + 132)?)
                && (100..=500).contains(&self.read::<i16>(132)?)
            {
                return Ok(GAUGE);
            }
            self.write(STATE, 0x80u32)?;
            self.write(FRAMES, 1i16)?;
            frame = 1;
        }
        if frame == 1 {
            return self.defeat_drop(resume, fallen);
        }
        if frame == 2 {
            if resume == 0
                && let Some(next) = self.defeat_items(actors)?
            {
                return Ok(next);
            }
            if resume != VANISH && vanishes(self.read(MODEL_ID)?) {
                return Ok(VANISH);
            }
            self.write(FRAMES, 3i16)?;
            frame = 3;
        }
        if frame == 3 {
            let delay = self.read::<i16>(DELAY)?;
            self.write(DELAY, delay.wrapping_sub(1))?;
            if delay > 0 {
                return self.fade_defeat();
            }
            self.write(FRAMES, 4i16)?;
            frame = 4;
        }
        if frame == 4 || resume == SIGNAL {
            if resume != SIGNAL {
                self.change(COMBAT, !0x7cfcffff, 0)?;
                self.write(FRAMES, 5i16)?;
                if !actions::try_revival(self.ram, self.actor)? && self.scene.mission & 2 == 0 {
                    let value = if self.scene.args[2] != 0 { 4 } else { 1 };
                    self.write(760, self.read::<u16>(760)? | value)?;
                    if self.scene.online != 0 {
                        return self
                            .call_out(SIGNAL, 64u32.wrapping_shl(self.read::<u8>(915)?.into()));
                    }
                }
            }
            let id = self.read(MODEL_ID)?;
            if vanishes(id) {
                self.write(1347, 1u8)?;
                return Ok(0);
            }
            if id == 54 {
                model::detached::start(self.ram, self.actor + MODEL, 0, self.rng)?;
            }
            frame = 5;
        }
        match frame {
            5 => self.track_defeat(actors)?,
            6 if self.has(STATE, 0x200)? => {
                self.change(FLAGS, 0x20000000, DESCENDING)?;
                self.write(DROP_SPEED, 0f32)?;
                self.write(FRAMES, 7i16)?;
                self.falling_corpse()?;
            }
            7 => self.falling_corpse()?,
            _ => {}
        }
        self.fade_defeat()
    }
}
