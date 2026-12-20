use super::*;
use crate::math::wrap;

impl<S: ReadAt> Props<'_, '_, S> {
    pub(super) fn damage(&mut self, w: &World, t: u32, step: u32) -> Result<Command> {
        if w.collision == 0 {
            self.ram.write(t, bytes_of(&[w.drop, 0]))?;
            return Ok(Done);
        }
        if step == 0 {
            let mut delay = self.ram.read::<i32>(t + COOLDOWN)?;
            if delay > 0 {
                delay -= 1;
                self.ram.write(t + COOLDOWN, bytes_of(&delay))?;
            }
            if self.ram.read::<u32>(t + SOURCE)? != 0 {
                self.ram.write(t + SOURCE, &[0; 4])?;
                if self.ram.read::<u8>(t + CONTACT)? != 0 && delay == 0 {
                    let life = self.ram.read::<u16>(t + LIFE)?.wrapping_sub(1);
                    self.phase(t + LIFE, life)?;
                    self.ram.write(t + CONTACT, &[0])?;
                    self.ram.write(t + COOLDOWN, bytes_of(&30i32))?;
                    return Ok(if life == 0 {
                        Unregister(t)
                    } else {
                        Sound(t, 55)
                    });
                }
            }
        } else if self.ram.read::<u16>(t + LIFE)? == 0 {
            let group = self.ram.read::<u32>(t + GEOM)?;
            if step == 1 {
                self.disable(group, true)?;
                return Ok(Sound(t, 35));
            }
            self.shatter(w, t, group)?;
            self.ram.write(t, bytes_of(&[w.drop, 0]))?;
            return Ok(Done);
        } else {
            self.impact(w, t)?;
        }
        self.draw_item(t)
    }

    fn shatter(&mut self, w: &World, t: u32, g: u32) -> Result<()> {
        let variant = self.ram.read::<u16>(g + 4)?;
        let count = self.material(w)?.shards[usize::from(variant)].count;
        let transform = self.ram.read::<[u8; 32]>(t + 32)?;
        for i in 0..count {
            let Some((address, mut slot)) = self.free(w)? else {
                break;
            };
            slot.flags |= ACTIVE | START;
            slot.prop = variant as u8;
            slot.piece = i as u8;
            slot.mode = 0;
            self.ram.write(address, bytes_of(&slot))?;
            let part = slot.task;
            self.ram.write(part + 32, &transform)?;
            Contacts::init_body(self.ram, part, 1., 1., 25000)?;
            let x = (self.host.rng.unit() - 0.5) * 4.;
            let z = (self.host.rng.unit() - 0.5) * 4.;
            let y = -(self.host.rng.unit() * 5.) - 5.;
            let launch = Vec4::new(x, y, z, 1.);
            self.put(part + LAUNCH, launch)?;
            self.put(part + VELOCITY, launch)?;
            let y = self.ram.read::<f32>(part + 36)? - y - 50.;
            self.ram.write(part + 36, bytes_of(&y))?;
        }
        Ok(())
    }
    fn impact(&mut self, w: &World, t: u32) -> Result<()> {
        let mut create = |priority, size, label, callback, alternate| {
            self.host.tasks.schedule(
                self.ram,
                &mut self.host.pool,
                Spec {
                    priority,
                    size,
                    label,
                    callback,
                    alternate,
                    group: 2,
                },
            )
        };
        let shake = create(0, 72, *b"boQu", w.shake, 0)?;
        let dust = create(23000, 2880, *b"b_du", w.dust, w.puffs)?;
        let chips = create(23000, 2376, *b"b_ha", w.chips, w.debris)?;
        self.ram.write(shake + 32, bytes_of(&(t + ITEM)))?;
        self.ram.write(shake + 68, bytes_of(&[30i16, 0]))?;
        let p = self.vec(t + 32)?;
        self.put(dust + 32, p)?;
        self.ram.write(dust + 92, &[0; 4])?;
        self.ram.write(chips + 2372, &[0; 4])?;
        for i in 0..20 {
            self.put(chips + 32 + i * 16, p)?;
        }
        Ok(())
    }
    pub(super) fn shake_item(&mut self, t: u32) -> Result<Command> {
        let model = self.ram.read::<u32>(t + 32)?;
        let frames = self.ram.read::<u16>(t + 68)?;
        if self.s.end != 0 || frames == 0 {
            self.put(model + 128, Vec4::ZERO)?;
            Tasks::destroy(self.ram, t)?;
        } else {
            if self.ram.read::<u16>(t + 70)? == 0 {
                self.put(t + 36, self.vec(model + 128)?)?;
                let z = (self.host.rng.unit() - 0.5) * 0.1;
                self.put(t + 52, Vec4::new(0.03, 0., z, 0.))?;
                self.phase(t + 70, 1)?;
            } else {
                let period = if frames > 10 { 2.5 } else { 5. };
                let angle = wrap(f32::from(frames) / period * std::f32::consts::PI);
                let amplitude = self.vec(t + 52)?;
                let mut a = self.vec(t + 36)?;
                a.x = angle.sin() * amplitude.x;
                a.z = angle.cos() * amplitude.z;
                self.put(t + 36, a)?;
                self.put(model + 128, a)?;
                let mut p = self.vec(model + POSITION)?;
                p.x += a.x * 50.;
                p.z += a.z * 50.;
                self.put(model + POSITION, p)?;
            }
            self.phase(t + 68, frames - 1)?;
        }
        Ok(Done)
    }
    fn jitter(&mut self, offset: f32) -> Vec4 {
        Vec4::new(
            self.host.rng.unit() - 0.5,
            self.host.rng.unit() - offset,
            self.host.rng.unit() - 0.5,
            0.,
        )
    }
    fn fade_particle(&mut self, alpha: u32) -> Result<()> {
        let a = self.ram.read::<u8>(alpha)?;
        if a > 2 {
            self.ram.write(alpha, &[a - 2])?;
        }
        Ok(())
    }
    fn age_particle(&mut self, at: u32) -> Result<()> {
        let time = self.ram.read::<i32>(at)?;
        if time > 0 {
            self.ram.write(at, bytes_of(&(time - 1)))?;
        }
        Ok(())
    }
    pub(super) fn puffs(&mut self, t: u32, kind: u32) -> Result<Command> {
        let live = self.ram.read::<i32>(t + 92)? != 0;
        if kind == DUST {
            for i in 0..30 {
                let p = t + i * 96;
                if live {
                    let mut v = self.vec(p + 64)?;
                    v.y += 0.4;
                    self.put(p + 64, v)?;
                    self.put(p + 48, (self.vec(p + 48)? + v).with_w(v.w))?;
                    self.fade_particle(p + 84)?;
                } else {
                    let mut point = self.vec(t + 32)?;
                    point.y -= 50.;
                    self.put(p + 48, point)?;
                    let v = self.jitter(0.8) * 20.;
                    self.put(p + 64, v)?;
                    self.ram.write(p + 88, bytes_of(&60i32))?;
                    self.ram.write(p + 84, &[128])?;
                }
            }
            if !live {
                self.ram.write(t + 92, bytes_of(&1i32))?;
            }
        }
        if live {
            let frame = self.host.cues.effects(self.ram, self.host.layout.flags)?;
            let mut view = frame.view(self.ram, 0)?;
            for i in 0..30 {
                let p = t + i * 96;
                view.prop_dust(self.vec(p + 48)?.truncate(), self.ram.read(p + 84)?);
            }
            frame.append(self.ram, &view)?;
        }
        if kind == DUST {
            for i in 0..30 {
                self.age_particle(t + 96 * i + 88)?;
            }
            if self.ram.read::<i32>(t + 96 * 29 + 88)? == 0 {
                Tasks::destroy(self.ram, t)?;
            }
        }
        Ok(Done)
    }

    pub(super) fn chips(&mut self, w: &World, t: u32, kind: u32) -> Result<Command> {
        let live = self.ram.read::<i32>(t + 2372)? != 0;
        if kind == CHIPS {
            for j in 0..20 {
                let p = t + 32 + 16 * j;
                let v = t + 1312 + 16 * j;
                let d = v + 320;
                let spin = d + 320;
                if live {
                    let mut speed = self.vec(v)?;
                    speed.y += 0.4;
                    self.put(v, speed)?;
                    self.put(p, self.vec(p)? + speed)?;
                    let mut dir = self.vec(d)?;
                    let rotation = self.vec(spin)?;
                    for axis in 0..3 {
                        dir[axis] += wrap(dir[axis] + rotation[axis]);
                    }
                    self.put(d, dir)?;
                    let rotation = rotation + self.jitter(0.5) * 0.01;
                    self.put(spin, rotation)?;
                    self.fade_particle(t + 2272 + j)?;
                    self.age_particle(t + 2292 + 4 * j)?;
                } else {
                    let mut point = self.vec(p)?;
                    point.y -= 50.;
                    self.put(p, point.with_w(1.))?;
                    let mut unit = || self.host.rng.unit() * 3. + 1.;
                    let verts = [
                        [0., 0., -unit()],
                        [-unit(), 0., unit()],
                        [unit(), 0., unit()],
                    ];
                    for (i, xyz) in verts.iter().enumerate() {
                        self.ram
                            .write(t + 352 + 48 * j + 16 * i as u32, bytes_of(xyz))?;
                    }
                    let speed = self.jitter(0.8) * 15.;
                    let dir = self.jitter(0.5).with_w(1.);
                    let rotation = self.jitter(0.5) * 0.01;
                    self.put(v, speed)?;
                    self.put(d, dir)?;
                    self.put(spin, rotation)?;
                    self.ram.write(t + 2272 + j, &[128])?;
                    self.ram.write(t + 2292 + 4 * j, bytes_of(&60i32))?;
                }
            }
            if !live {
                self.ram.write(t + 2372, bytes_of(&1i32))?;
            }
        }
        if live {
            // The Xbox packet sink drops the projected triangles. Orientation
            // still clears W on each position and corner and installs the view.
            self.host.graphics.queue.blend = crate::graphics::queue::Blend::Translucent;
            for i in 0..80 {
                self.ram.write(t + 44 + i * 16, &[0; 4])?;
            }
            let projection = self.ram.read::<crate::math::Matrix>(w.view_projection)?;
            self.ram.write(w.projection, bytes_of(&projection))?;
        }
        if kind == CHIPS {
            // Even the initialization tick queues the effect for destruction.
            Tasks::destroy(self.ram, t)?;
        }
        Ok(Done)
    }
}
