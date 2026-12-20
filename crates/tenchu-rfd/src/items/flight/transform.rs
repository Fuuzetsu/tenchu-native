//! Two items replace their meshes on contact. The closed trap follows
//! joint 24 of its victim. The broken egg remains at the point of impact.
use super::*;

impl Flight<'_, '_> {
    fn fade_mesh(&mut self, egg: bool) -> Result<()> {
        let alpha = self.read::<f32>(MODEL + 172)? - if self.pal() { 1.68 } else { 1.4 };
        self.write(MODEL + 172, alpha)?;
        if alpha < 10. {
            retire(self.ram, self.item)?;
            if egg {
                return Ok(());
            }
        }
        let tick = self.read::<i16>(TIME)?.wrapping_add(1);
        self.write(TIME, tick)?;
        if tick % 4 != 0 {
            self.effects |= DRAW;
        }
        Ok(())
    }

    fn swap_mesh(&mut self, release: bool) -> Result<()> {
        if release {
            self.flags(0, CULLED)?;
            self.write(PHASE, self.read::<i16>(PHASE)?.wrapping_add(1))?;
            self.effects |= RELEASE_MESH;
        }
        self.effects |= NEW_MESH;
        Ok(())
    }

    fn mesh_ready(&mut self) -> Result<()> {
        self.write(MODEL + 380, [128u8; 2])?;
        self.write(MODEL + 358, 30u16)?;
        self.write(PHASE, self.read::<i16>(PHASE)?.wrapping_add(1))?;
        self.flags(CULLED, 0)
    }

    pub(super) fn egg(&mut self, phase: i16, loaded: bool) -> Result<()> {
        match phase {
            0 => {
                self.write(POSITION, self.read::<[f32; 4]>(HEAD)?)?;
                return self.write(PHASE, 1i16);
            }
            1 | 2 if !loaded => return self.swap_mesh(phase == 1),
            2 | 3 => {
                if phase == 2 {
                    self.mesh_ready()?;
                    self.write(HEAD, self.read::<[f32; 4]>(POSITION)?)?;
                    self.write(TIME, if self.pal() { 116i16 } else { 140 })?;
                }
                let time = self.read::<i16>(TIME)?.wrapping_sub(1);
                self.write(TIME, time)?;
                if time < 0 {
                    self.write(PHASE, 4i16)?;
                }
            }
            4 => return self.fade_mesh(true),
            _ => {}
        }
        self.effects |= DRAW;
        Ok(())
    }

    fn set_trap(&mut self) -> Result<()> {
        self.damage_body(0xa0000)?;
        self.write(64, 10f32)?;
        self.write(76, 10f32)?;
        self.write(HIT_BODY, 0u32)?;
        self.copy_head()?;
        self.register()?;
        self.write(PHASE, 1i16)
    }

    pub(super) fn trap(&mut self, phase: i16, loaded: bool) -> Result<()> {
        let victim = self.read::<u32>(HIT_BODY)?;
        if phase >= 1 && victim != 0 && self.ram.read::<u32>(victim + 160 + 212)? & 0x400 != 0 {
            return retire(self.ram, self.item);
        }
        match phase {
            0..=2 => {
                if phase == 0 {
                    self.set_trap()?;
                    if self.effects & REGISTER != 0 {
                        return Ok(());
                    }
                }
                if phase <= 1 {
                    self.check_support(self.frame.throw_item)?;
                    self.stagger(0, 2)?;
                    if self.read::<u32>(FLAGS)? & TRIGGERED == 0 {
                        self.effects |= DRAW;
                        return Ok(());
                    }
                    self.write(PHASE, self.read::<i16>(PHASE)?.wrapping_add(1))?;
                }
                if lifetime::register(self.ram, self.actors, self.item, false)? {
                    self.effects |= UNREGISTER;
                }
                self.effects |= TRAP_SOUND;
                return self.write(PHASE, self.read::<i16>(PHASE)?.wrapping_add(1));
            }
            3 | 4 if !loaded => return self.swap_mesh(phase == 3),
            4 | 5 => {
                if phase == 4 {
                    self.mesh_ready()?;
                    self.write(ROTATION, [0f32; 4])?;
                    self.write(HEAD, [0f32, 0., 0., 1.])?;
                    crate::model::submit::attach(self.ram, self.item + MODEL, victim + 160, 24, 0)?;
                    self.flags(0, ATTACHED)?;
                }
                if self.ram.read::<i32>(victim + 808)? != 89 {
                    self.write(TIME, 0i16)?;
                    self.write(PHASE, 6i16)?;
                }
            }
            6 => return self.fade_mesh(false),
            _ => {}
        }
        self.effects |= DRAW;
        Ok(())
    }
}
