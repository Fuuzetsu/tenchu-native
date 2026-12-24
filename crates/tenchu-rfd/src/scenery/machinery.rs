//! The lift, closing gears and blade segments all run on the mission clock.
//! Draw callbacks during a pause have their own visibility tests.
use super::*;
use crate::{bodies::Contacts, math::wrap};

const PHASE: u32 = 160;
const TIMER: u32 = 164;
const SLOT: u32 = 166;
const FINISHED: u32 = 168;
const SPEED: u32 = 172;
const ROTATE: u32 = 128;
const BLADE_LAYER: i32 = 6;
const GEAR_STEP: f32 = 0.017453292;
const DROP_BODY: u32 = 9;
const LIFT_CAMERA: u32 = 10;
const PAIR_CAMERA: u32 = 11;
const TRIO_CAMERA: u32 = 12;
const ARRIVE: u32 = 13;
const UNLOCK: u32 = 14;
const END_VIEW: u32 = 15;
const CLOSE: u32 = 16;
const RATTLE: u32 = 17;
const FALL: u32 = 18;

impl<S: ReadAt> Props<'_, '_, S> {
    fn machine_model(&mut self, id: u32, m: Model) -> Result<()> {
        self.load(id, m.file)?;
        self.ram.write(id + POSITION, bytes_of(&m.at))
    }

    pub(super) fn install(&mut self, kind: u32, i: u32) -> Result<u32> {
        let f = self.s;
        match kind {
            GEAR_PAIR => {
                let gears = self.host.files.regions.scenery.gears;
                for (index, pair) in gears.chunks_exact(2).enumerate() {
                    let t = self.task(*b"GEAR", 1264, f.update, f.alternate, 17)?;
                    self.machine_model(t + GROUP, pair[0])?;
                    self.machine_model(t + GROUP + SIZE, pair[1])?;
                    self.ram.write(t + 36, bytes_of(&[index as u16, 2]))?;
                }
            }
            BIG_GEAR => {
                for gear in self.host.files.regions.scenery.large {
                    let t = self.task(*b"BGEA", 448, f.update, f.alternate, 17)?;
                    self.machine_model(t + GROUP, gear.model)?;
                    self.ram
                        .write(t + 34, &[gear.axis as u8, u8::from(gear.reverse)])?;
                    self.ram.write(t + 36, bytes_of(&gear.model.mask))?;
                }
            }
            BLADE => {
                let t = self.task(*b"GIRO", 600, f.update, f.alternate, 16)?;
                if t == 0 {
                    return Ok(0);
                }
                self.ram
                    .write(t + PHASE, bytes_of(&[0u16, 0, 120 * i as u16, i as u16]))?;
                let m = t + MECHANISM;
                self.load(m, 418)?;
                let at = self.host.files.regions.scenery.blades[i as usize];
                self.ram
                    .write(m + POSITION, bytemuck::cast_slice(&at[..3]))?;
                let pose = self.ram.read::<[u8; 32]>(m + POSITION)?;
                self.ram.write(t + 32, &pose)?;
                Contacts::init_body(self.ram, t, 78., -100., 13003)?;
                self.ram.write(t + 148, bytes_of(&2u32))?;
                self.phase(t + 134, 0)?;
                self.ram.write(t + 137, &[3])?;
                self.ram.write(t + 128, bytes_of(&200f32))?;
                self.ram.write(t + 76, bytes_of(&10f32))?;
                let serial = self.host.actors.serial();
                self.phase(t + 152, serial)?;
                return Ok(t);
            }
            _ => unreachable!(),
        }
        Ok(0)
    }
    pub(super) fn castle_gate(&mut self, g: u32, run: u32, slot: u16) -> Result<()> {
        let t = self.task(*b"MON\0", 600, run, run, 16)?;
        self.ram.write(t + PHASE, bytes_of(&[0u16, 0, 0, slot]))?;
        let (file, point) = if slot == 0 {
            (422, [3025f32, -950., -4510.])
        } else {
            (423, [2140., -6980., -900.])
        };
        self.load(t + MECHANISM, file)?;
        self.ram.write(t + MECHANISM + POSITION, bytes_of(&point))?;
        self.ram.write(t + GEOMETRY, bytes_of(&g))
    }
    pub(super) fn create_lift(&mut self, g: u32, run: u32, show: u32) -> Result<u32> {
        let t = self.task(*b"TRAP", 600, run, show, 16)?;
        if t != 0 {
            self.ram.write(t + PHASE, &[0; 6])?;
            self.load(t + MECHANISM, 385)?;
            let at = self.host.files.regions.scenery.lifts[0];
            self.ram.write(t + MECHANISM + POSITION, bytes_of(&at))?;
            self.ram.write(t + GEOMETRY, bytes_of(&[g, 0]))?;
            self.disable(g, true)?;
        }
        Ok(t)
    }
    pub(super) fn crushers(&mut self, g: u32, run: u32, show: u32, trio: bool) -> Result<()> {
        self.disable(g, true)?;
        let range = if trio { 2..5 } else { 0..2 };
        for i in range.clone() {
            let t = self.task(*b"KGER", 600, run, show, 16)?;
            self.phase(t + PHASE, 0)?;
            self.phase(t + SLOT, i as u16)?;
            self.ram.write(
                t + GEOMETRY,
                bytes_of(&if i == range.start { g } else { 0 }),
            )?;
            self.machine_model(
                t + MECHANISM,
                self.host.files.regions.scenery.moving[i].model,
            )?;
        }
        Ok(())
    }
    fn rotate_gear(&mut self, m: u32, axis: u32, step: f32) -> Result<()> {
        let addr = m + ROTATE + axis * 4;
        let angle = wrap(self.ram.read::<f32>(addr)? + step);
        self.ram.write(addr, bytes_of(&angle))
    }
    fn fixed_gears(&mut self, t: u32, kind: u32, area: u32) -> Result<()> {
        let m = t + GROUP;
        if matches!(kind, GEAR_PAIR | SHOW_PAIR) {
            if kind == GEAR_PAIR {
                self.rotate_gear(m, 0, GEAR_STEP)?;
                self.rotate_gear(m + SIZE, 0, -GEAR_STEP)?;
                if area & 0x40000 == 0 {
                    return Ok(());
                }
            }
            let count = self.ram.read::<u16>(t + 38)?;
            for i in 0..count {
                self.phase(t + 34, i)?;
                self.draw(m + u32::from(i) * SIZE)?;
            }
            self.phase(t + 34, count)?;
        } else if area & self.ram.read::<u32>(t + 36)? != 0 {
            if kind == BIG_GEAR {
                let [axis, reverse] = self.ram.read::<[u8; 2]>(t + 34)?;
                self.rotate_gear(
                    m,
                    u32::from(axis),
                    if reverse == 0 { GEAR_STEP } else { -GEAR_STEP },
                )?;
            }
            self.draw(m)?;
        }
        Ok(())
    }

    pub(super) fn machine(&mut self, kind: u32, t: u32, prev: u32) -> Result<u32> {
        let m = t + MECHANISM;
        let f = self.s;
        let area = 1u32.wrapping_shl(f.sector as u32);
        if matches!(kind, SHOW_BLADE | SHOW_LIFT | SHOW_CRUSHER) {
            if kind == SHOW_BLADE && self.ram.read::<f32>(f.leader + 36)? < -5500. {
                return Ok(0);
            }
            if kind == SHOW_CRUSHER || self.visible(m)? {
                self.draw(m)?;
            }
            return Ok(0);
        }
        if f.end != 0 && !matches!(kind, SHOW_PAIR | SHOW_BIG) {
            self.phase(
                t + if matches!(kind, GEAR_PAIR | BIG_GEAR) {
                    32
                } else {
                    PHASE
                },
                0,
            )?;
            self.ram.write(t, bytes_of(&[f.drop, 0]))?;
            return Ok(if kind == BLADE { DROP_BODY } else { 0 });
        }
        if f.active == 0 {
            return Ok(0);
        }
        if matches!(kind, GEAR_PAIR | SHOW_PAIR | BIG_GEAR | SHOW_BIG) {
            self.fixed_gears(t, kind, area)?;
            return Ok(0);
        }
        let slot = usize::from(self.ram.read::<u16>(t + SLOT)?);
        let state = self.ram.read::<u16>(t + PHASE)?;
        match kind {
            BLADE => return self.blade(t, state, slot, area, prev),
            CASTLE_GATE => {
                let open = f.mission & 2 != 0
                    || if f.layout == 1 {
                        f.event == if slot == 0 { 3 } else { 1 }
                    } else {
                        slot == 0 || f.event == 1 && f.mission & 1 == 0
                    };
                self.disable(self.ram.read(t + GEOMETRY)?, !open)?;
                if !open {
                    return Ok(0);
                }
            }
            LIFT => {
                let action = self.lift(t, state, prev)?;
                if action != 0 {
                    return Ok(action);
                }
            }
            CRUSHER => {
                let action = self.crush(t, state, slot, prev)?;
                if action != 0 {
                    return Ok(action);
                }
                let step = if matches!(slot, 0 | 2) {
                    0.02617994
                } else {
                    -0.02617994
                };
                self.rotate_gear(m, 1, step)?;
                if area & 0x40200 != 0 {
                    self.draw_mode(m, 0x802)?;
                }
                return Ok(0);
            }
            _ => unreachable!(),
        }
        if self.visible(m)? {
            self.draw(m)?;
        }
        Ok(0)
    }

    fn blade(&mut self, t: u32, state: u16, slot: usize, area: u32, prev: u32) -> Result<u32> {
        if self.s.layout == 1 && self.s.event < 2 {
            return Ok(0);
        }
        let m = t + MECHANISM;
        let timer = self.ram.read::<u16>(t + TIMER)?;
        let limits = self.host.files.regions.scenery.blades[slot];
        let mut p = self.vec(m + POSITION)?;
        match state {
            0 | 2 if timer != 0 => self.phase(t + TIMER, timer - 1)?,
            0 => {
                if prev == 0 {
                    return Ok(FALL);
                }
                self.ram.write(t + SPEED, &[0; 4])?;
                self.phase(t + PHASE, 1)?;
            }
            1 => {
                let speed = self.ram.read::<f32>(t + SPEED)?;
                p.y += 3. + speed;
                self.ram.write(t + SPEED, bytes_of(&(speed + 1.5)))?;
                if p.y >= limits[3] {
                    self.phase(t + TIMER, 60)?;
                    p.y = limits[3];
                    self.phase(t + PHASE, 2)?;
                }
            }
            2 => {
                let serial = self.host.actors.serial();
                self.phase(t + 152, serial)?;
                self.phase(t + PHASE, 3)?;
            }
            3 => {
                p.y -= 4.;
                if p.y <= limits[1] {
                    p.y = limits[1];
                    self.phase(t + TIMER, 120)?;
                    self.phase(t + PHASE, 0)?;
                }
            }
            _ => {}
        }
        self.put(m + POSITION, p)?;
        // The blade keeps moving off this floor, but its damage segment stays behind.
        if self
            .visitor_on_layer(|_| true, Some(BLADE_LAYER))?
            .is_some()
        {
            self.ram
                .write(t + 96, bytes_of(&[p.x - 200., p.y + 300., p.z + 20.]))?;
            self.ram
                .write(t + 112, bytes_of(&[p.x + 200., p.y + 100., p.z + 20.]))?;
            if area & 0x50400 != 0 {
                self.draw_mode(m, 0x802)?;
            }
            self.put(t + 32, p)?;
        }
        Ok(0)
    }

    fn lift(&mut self, t: u32, mut state: u16, prev: u32) -> Result<u32> {
        let f = self.s;
        let [top, bottom] = self.host.files.regions.scenery.lifts.map(|m| m[1]);
        let [a, b] = self.ram.read::<[u32; 2]>(t + GEOMETRY)?;
        let y = t + MECHANISM + POSITION + 4;
        if state == 0 {
            if self.visitor_on_layer(|area| area == 32, Some(5))?.is_none() {
                return Ok(0);
            }
            if prev == 0 {
                self.ram.write(t + FINISHED, &[0])?;
                return Ok(LIFT_CAMERA);
            }
            self.disable(a, false)?;
            self.disable(b, true)?;
            self.ram.write(t + SPEED, &[0; 4])?;
            state = 1;
            self.phase(t + PHASE, state)?;
        }
        if state == 1 {
            if prev != ARRIVE {
                let speed = self.ram.read::<f32>(t + SPEED)?;
                let pos = self.ram.read::<f32>(y)? + (2. + speed);
                self.ram.write(t + SPEED, bytes_of(&(speed + 1.)))?;
                self.ram.write(y, bytes_of(&pos.min(bottom)))?;
                return Ok(if pos >= bottom { ARRIVE } else { 0 });
            }
            state = 2;
            self.phase(t + PHASE, state)?;
        }
        if state == 2 {
            if prev != END_VIEW {
                if self.ram.read::<u8>(t + FINISHED)? == 0 {
                    return Ok(0);
                }
                if prev != UNLOCK {
                    return Ok(UNLOCK);
                }
                let flags = self.ram.read::<u32>(f.signals)? | 0x1000;
                self.ram.write(f.signals, bytes_of(&flags))?;
                return Ok(END_VIEW);
            }
            state = 3;
            self.phase(t + PHASE, state)?;
        }
        if state == 3 {
            if self.visitor(|area| area == 73)?.is_none() {
                return Ok(0);
            }
            let flags = self.ram.read::<u32>(f.signals)? & !0x1000;
            self.ram.write(f.signals, bytes_of(&flags))?;
            self.disable(a, true)?;
            self.disable(b, false)?;
            self.ram.write(t + SPEED, &[0; 4])?;
            state = 4;
            self.phase(t + PHASE, state)?;
        }
        if state == 4 {
            if prev == ARRIVE {
                self.ram.write(y, bytes_of(&top))?;
                self.phase(t + PHASE, 0)?;
            } else {
                let speed = self.ram.read::<f32>(t + SPEED)?;
                let pos = self.ram.read::<f32>(y)? - (2. + speed);
                self.ram.write(y, bytes_of(&pos))?;
                self.ram.write(t + SPEED, bytes_of(&(speed + 1.)))?;
                if pos <= top {
                    return Ok(ARRIVE);
                }
            }
        }
        Ok(0)
    }

    fn move_gear(&mut self, t: u32, slot: usize, back: bool) -> Result<()> {
        let path = self.host.files.regions.scenery.moving[slot];
        let axis = t + MECHANISM + POSITION + 4 * path.axis as u32;
        let reverse = back != path.reverse;
        let stop = if back {
            path.model.at[path.axis]
        } else {
            path.stop
        };
        let mut next = self.ram.read::<f32>(axis)?;
        if reverse {
            next -= path.speed;
        } else {
            next += path.speed;
        }
        let reached = if reverse { next <= stop } else { next >= stop };
        if reached {
            next = stop;
            self.phase(t + PHASE, if back { 0 } else { 2 })?;
        }
        self.ram.write(axis, bytes_of(&next))
    }

    fn crush(&mut self, t: u32, state: u16, slot: usize, prev: u32) -> Result<u32> {
        let f = self.s;
        let g = self.ram.read::<u32>(t + GEOMETRY)?;
        let mut flags = self.ram.read::<u32>(f.signals)?;
        // Each cluster shares a trigger, a camera latch and a damage flag.
        let (trigger, camera, damage, view) = if slot < 2 {
            (0x20000, 0x2000000, 0x10000000, PAIR_CAMERA)
        } else {
            (0x40000, 0x4000000, 0x8000000, TRIO_CAMERA)
        };
        match state {
            0 => {
                if prev == 0 {
                    if g != 0 {
                        self.disable(g, true)?;
                    }
                    if flags & trigger == 0 {
                        return Ok(0);
                    }
                    if g != 0 {
                        self.disable(g, false)?;
                    }
                    self.ram.write(t + FINISHED, &[0])?;
                    if flags & camera != 0 {
                        return Ok(view);
                    }
                }
                self.phase(t + TIMER, 180)?;
                self.ram.write(t + SPEED, &[0; 4])?;
                self.phase(t + PHASE, 1)?;
            }
            1 => self.move_gear(t, slot, false)?,
            2 | 3 => {
                if state == 2 {
                    if g != 0 && prev == 0 {
                        return Ok(if flags & camera != 0 { RATTLE } else { CLOSE });
                    }
                    self.phase(t + PHASE, 3)?;
                }
                let timer = self.ram.read::<u16>(t + TIMER)?;
                if timer > 0 {
                    flags |= damage;
                    self.ram.write(f.signals, bytes_of(&flags))?;
                    if f.difficulty <= 0 && self.ram.read::<f32>(f.player + 72)? == 0. {
                        if f.state & 16 == 0 {
                            return Ok(0);
                        }
                        self.phase(t + TIMER, 0)?;
                    } else {
                        self.phase(t + TIMER, timer - 1)?;
                        return Ok(0);
                    }
                } else if prev == END_VIEW || self.ram.read::<u8>(t + FINISHED)? != 0 {
                    return Ok(if prev == END_VIEW { 0 } else { END_VIEW });
                }
                flags &= !(trigger | camera | damage);
                self.ram.write(f.signals, bytes_of(&flags))?;
                self.phase(t + PHASE, 4)?;
            }
            4 => {
                if g != 0 {
                    self.disable(g, true)?;
                }
                self.move_gear(t, slot, true)?;
            }
            _ => {}
        }
        Ok(0)
    }
}
