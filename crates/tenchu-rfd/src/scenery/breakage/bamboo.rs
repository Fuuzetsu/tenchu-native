use super::*;

const FULL: u8 = 1;
const SHORT: u8 = 2;
const STUMP: u8 = 3;
const DRAW: u8 = 64;
const FORM: u32 = 164;
const ROOT: u32 = 496;
const HEIGHT: u32 = 512;

impl<S: ReadAt> Props<'_, '_, S> {
    pub(super) fn stalk(&mut self, w: &World, g: u32, i: usize, ty: u8) -> Result<Command> {
        let row = self.host.files.regions.breakables.stalks[i];
        let j = i as u32;
        let b = w.stalks + j * 520;
        if self.ram.read::<i32>(w.stalk_count)? <= j as i32 {
            self.ram.write(w.stalk_count, bytes_of(&(j + 1)))?;
        }
        let p = Vec4::from_array(row.position).with_w(1.);
        self.put(b + ROOT, p)?;
        self.ram.write(b + 516, bytes_of(&row.variety))?;
        let body = b + 4 + FORM * u32::from(ty.min(2));
        if ty == 0 {
            self.ram.write(b + HEIGHT, &[FULL, DRAW, 0, 0])?;
        } else {
            self.ram.write(b + HEIGHT + 1, &[DRAW])?;
            self.disable(g, true)?;
        }
        self.ram.write(body + GEOM, bytes_of(&g))?;
        let span = self.vec(g + 32)? - self.vec(g + 16)?;
        self.put(body + 32, p)?;
        self.put(body + 48, Vec4::W)?;
        Contacts::init_body(self.ram, body, span.z / 2., -span.y, 20000)?;
        self.ram.write(body + 26, &[16])?;
        Ok(Register(body))
    }

    fn cut(&mut self, w: &World, b: u32, state: u8, flags: u8) -> Result<Option<u32>> {
        if !matches!(state, FULL | SHORT) || self.ram.read::<u16>(b + 514)? != 0 {
            return Ok(None);
        }
        let full = b + 4;
        let body = full + FORM * u32::from(state - 1);
        let source = self.ram.read::<u32>(body + SOURCE)?;
        if source == 0 {
            return Ok(None);
        }
        // A second cut tests the category of the original full-height contact.
        let first = self.ram.read::<u32>(full + SOURCE)?;
        let category = self.ram.read::<i16>(first + 132)?;
        if category > 4 && category != 1100 || self.ram.read::<u8>(body + CONTACT)? == 0 {
            return Ok(None);
        }
        let g = self.ram.read::<u32>(body + GEOM)?;
        let height = self.ram.read::<f32>(source + 36)? - self.ram.read::<f32>(g + 68)?;
        let (next, mode) = if height >= -300. {
            (STUMP, state - 1)
        } else if state == FULL {
            (SHORT, 2)
        } else {
            return Ok(None);
        };
        if let Some((at, mut slot)) = self.free(w)? {
            slot.flags |= ACTIVE | START;
            slot.prop = self.ram.read::<u32>(b + 516)? as u8;
            slot.mode = mode;
            self.ram.write(at, bytes_of(&slot))?;
            self.put(slot.task + LAUNCH, self.vec(b + ROOT)?)?;
        }
        self.ram.write(b + HEIGHT, &[next, flags | DRAW, 30, 0])?;
        Ok(Some(body))
    }

    pub(super) fn bamboo(&mut self, w: &World, step: &mut u32) -> Result<Command> {
        let count = self.ram.read::<i32>(w.stalk_count)?.clamp(0, 10) as u32;
        while *step / 2 < count {
            let j = *step / 2;
            let b = w.stalks + j * 520;
            let [state, flags] = self.ram.read::<[u8; 2]>(b + HEIGHT)?;
            if *step & 1 == 0 {
                if let Some(body) = self.cut(w, b, state, flags)? {
                    *step += 1;
                    return Ok(Sound(body, 3069));
                }
            } else {
                for i in 0..3 {
                    let g = self.ram.read::<u32>(b + 4 + i * FORM + GEOM)?;
                    self.disable(g, i + 1 != u32::from(state))?;
                }
            }
            if flags & DRAW != 0 && matches!(state, FULL | SHORT | STUMP) {
                let n = state - 1;
                let row = self.host.files.regions.breakables.stalks[j as usize];
                let model = w.models + SIZE * (3 * j + u32::from(n));
                self.ram
                    .write(b, bytes_of(&(w.data + row.offsets[usize::from(n)])))?;
                self.put(model + POSITION, self.vec(b + ROOT)?)?;
                self.draw(model)?;
            }
            *step = 2 * (j + 1);
        }
        Ok(Done)
    }

    pub(super) fn splinter(&mut self, w: &World, mut slot: Slot, at: u32) -> Result<Command> {
        let t = slot.task;
        let model = t + PIECE;
        if slot.flags & START != 0 {
            let i = usize::from(slot.prop) * 3 + usize::from(slot.mode);
            let rows = &self.host.files.regions.breakables;
            let local = Vec4::from_array(rows.local[i]);
            let data = w.data + rows.splinter_offsets[i];
            self.phase(t + STATE, 210)?;
            let launch = self.vec(t + LAUNCH)?;
            self.put(model + POSITION, (launch + local).with_w(1.))?;
            self.ram.write(model + 128, bytes_of(&[0., launch.w]))?;
            let spin = if w.frame & 1 != 0 {
                -0.0019198622f32
            } else {
                0.0019198622
            };
            self.ram.write(t + SPIN + 4, bytes_of(&spin))?;
            self.ram.write(model + 36, bytes_of(&data))?;
            slot.flags &= !START;
            self.ram.write(at, &[slot.flags])?;
            self.put(t + VELOCITY, Vec4::new(0., 0.12, -0.24, 0.))?;
            self.put(t + LAUNCH, local)?;
        }
        let phase = self.ram.read::<u16>(t + STATE)?;
        if phase < 180 {
            let mut height = self.ram.read::<f32>(t + LAUNCH + 4)?;
            let mut v = self.vec(t + VELOCITY)?;
            if height < 0. {
                self.put(model + POSITION, self.vec(model + POSITION)? + v)?;
                height += v.y;
                if phase < 126 {
                    v.y += 0.4;
                }
            } else {
                if v.y > 0. {
                    v = (v * -0.3).with_w(v.w);
                }
                if height > 0. {
                    self.put(model + POSITION, self.vec(model + POSITION)? + v)?;
                    height += v.y;
                }
            }
            self.ram.write(t + LAUNCH + 4, bytes_of(&height))?;
            self.put(t + VELOCITY, v)?;
        }
        if phase < 120 {
            let spin = self.ram.read::<f32>(t + SPIN + 4)?;
            let mut angles = self.vec(model + 128)?;
            angles.x += spin;
            angles.z += (self.host.rng.unit() - 0.5) * 2.;
            self.put(model + 128, angles)?;
            self.ram.write(t + SPIN + 4, bytes_of(&(spin * 1.018)))?;
        }
        if phase == 0 {
            self.ram.write(at, &[slot.flags & !ACTIVE])?;
            self.ram.write(model + ALPHA, bytes_of(&128f32))?;
            return Ok(Done);
        }
        self.phase(t + STATE, phase - 1)?;
        if phase <= 31 {
            let opacity = self.ram.read::<f32>(model + ALPHA)? - 4.;
            self.ram.write(model + ALPHA, bytes_of(&opacity))?;
        }
        self.base_motion(model)?;
        self.submit(model, 0, false)?;
        Ok(Done)
    }
}
