use super::*;

const PAIR: u32 = 1;
const MOVE_SECOND: u32 = 2;
const REPORT: u32 = 4;

impl Door {
    fn pair(&self) -> u32 {
        u32::from(self.kind < 6)
    }
    fn stacked(&self) -> bool {
        (2..=5).contains(&self.kind)
    }
    fn horizontal(&self) -> bool {
        matches!(self.kind, 1 | 4 | 5 | 7 | 9)
    }
    fn shift(&mut self, travel: f32, opening: bool) {
        let negative = matches!(self.kind, 8 | 9);
        let slide = if self.horizontal() {
            &mut self.x
        } else {
            &mut self.z
        };
        if opening {
            if negative && *slide > travel {
                *slide = (*slide - 15.).max(travel);
            } else if !negative && *slide < travel {
                *slide = (*slide + 15.).min(travel);
            }
        } else if negative && *slide < 0. {
            *slide = (*slide + 15.).min(0.);
        } else if !negative && *slide > 0. {
            *slide = (*slide - 15.).max(0.);
        }
    }

    fn stack(&self, ram: &mut Memory<'_>, addr: u32, p: Opening, opening: bool) -> Result<()> {
        let (at, slide, first, second) = if self.horizontal() {
            (addr + POSITION, self.x, p.first.x, p.second.x)
        } else {
            (addr + POSITION + 8, self.z, p.first.z, p.second.z)
        };
        let half = p.travel / 2.;
        if matches!(self.kind, 2 | 4) {
            ram.write(at + OTHER, bytes_of(&(second + slide)))?;
            if slide >= half {
                ram.write(at + MODEL, bytes_of(&(first + (slide - half))))?;
            } else if !opening {
                ram.write(at + MODEL, bytes_of(&first))?;
            }
        } else {
            ram.write(at + MODEL, bytes_of(&(first - slide)))?;
            if slide >= half {
                ram.write(at + OTHER, bytes_of(&(second - (slide - half))))?;
            } else if !opening {
                ram.write(at + OTHER, bytes_of(&second))?;
            }
        }
        Ok(())
    }
}

fn position(ram: &mut Memory<'_>, model: u32, p: Panel, x: f32, z: f32) -> Result<()> {
    ram.write(model + POSITION, bytes_of(&(p.x + x)))?;
    ram.write(model + POSITION + 8, bytes_of(&(p.z + z)))
}

impl<S: ReadAt> Pass<'_, '_, S> {
    fn visible(&self, model: u32) -> Result<bool> {
        let pos: Vec3 = Vec3::from_array(self.ram.read(model + POSITION)?);
        Ok(self
            .s
            .view
            .visible(pos, &self.host.terrain, &self.host.files.regions))
    }

    // The source suppresses a pair before it publishes the second panel's
    // position. Mirror that movement only in the optional presentation.
    fn distant(&mut self, addr: u32, d: &Door, p: Opening) {
        let panels = &mut self.host.graphics.distant_doors;
        panels.push(DistantPanel {
            door: d.definition,
            address: addr + MODEL,
            xz: None,
        });
        if d.pair() != 0 {
            let override_xz = if self.s.mission & 2 != 0 {
                Some([p.second.x, p.second.z])
            } else if !d.stacked() && d.locked == 0 && p.flags & 4 == 0 {
                Some([p.second.x - d.x, p.second.z - d.z])
            } else {
                None
            };
            panels.push(DistantPanel {
                door: d.definition,
                address: addr + OTHER,
                xz: override_xz,
            });
        }
    }

    fn open(&self, d: &Door, p: Opening, first: u32) -> Result<bool> {
        let matches = |area| area == i32::from(p.area) || area == i32::from(p.other);
        if matches(self.s.area) && self.approaching(d, p, first, self.s.player, self.s.hero)? {
            return Ok(true);
        }
        for actor in self.host.story_partners(self.ram)? {
            if matches(i32::from(self.host.story_area(self.ram, actor)?))
                && self.approaching(d, p, first, actor, actor)?
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn approaching(
        &self,
        d: &Door,
        p: Opening,
        first: u32,
        player: u32,
        hero: u32,
    ) -> Result<bool> {
        if d.kind > 9 {
            return Ok(true);
        }
        let pos: [f32; 3] = self.ram.read(player + 32)?;
        let wall = self.ram.read::<u32>(hero + 800)? & 8 != 0;
        let closed = if d.horizontal() { d.x == 0. } else { d.z == 0. };
        if !closed {
            return Ok(p.zone.is_none_or(|zone| door::inside(zone, pos, wall)));
        }
        if let Some(zone) = p.zone
            && !door::approach(zone, pos, self.ram.read(hero + 292)?, wall)
        {
            return Ok(false);
        }
        Ok(self.ram.read::<f32>(first + POSITION + 4)? + -100. <= pos[1])
    }

    fn slide(&mut self, d: &mut Door, addr: u32, p: Opening) -> Result<()> {
        let opening = self.open(d, p, addr + MODEL)?;
        if opening {
            d.shift(p.travel, true);
            if d.stacked() {
                d.stack(self.ram, addr, p, true)?;
            }
            self.host
                .collision
                .set_group_disabled(self.ram, d.geometry, true)?;
            d.block = self.ram.read::<f32>(self.task + 36)? as i32;
            d.close = self.ram.read::<f32>(self.task + 40)? as i32;
            d.open = 1;
        } else if d.block != 0 {
            d.block -= 1;
            if d.block == 0 {
                self.host
                    .collision
                    .request(self.ram, op::SetSurface, [d.geometry, 4, 0, 0])?;
                self.host
                    .collision
                    .set_group_disabled(self.ram, d.geometry, false)?;
            }
        } else if d.close != 0 {
            d.close -= 1;
            if d.close == 0 {
                self.host
                    .collision
                    .request(self.ram, op::SetSurface, [d.geometry, 4, 1, 0])?;
            }
        } else {
            d.open = 0;
            d.shift(p.travel, false);
            if d.stacked() {
                d.stack(self.ram, addr, p, false)?;
            }
        }
        if !d.stacked() {
            position(self.ram, addr + MODEL, p.first, d.x, d.z)?;
        }
        self.ram.write(addr, bytes_of(d))
    }

    fn process(&mut self, addr: u32, d: &mut Door, p: Opening, redraw: bool) -> Result<u32> {
        let first = addr + MODEL;
        if redraw {
            if !self.visible(first)? {
                if self.s.mission & 2 == 0 || p.flags & 1 != 0 {
                    self.distant(addr, d, p);
                }
                return Ok(0);
            }
            return self.call(DRAW, [first, 0, 0, d.pair()]);
        }
        let mut next = d.pair();
        if self.s.mission & 1 != 0 {
            self.ram.write(addr + 2, &[0])?;
            if p.flags & 2 == 0 {
                return Ok(0);
            }
            self.host
                .collision
                .set_group_disabled(self.ram, d.geometry, false)?;
            position(self.ram, first, p.first, 0., 0.)?;
            next |= MOVE_SECOND;
        } else if self.s.mission & 2 != 0 {
            position(self.ram, first, p.first, 0., 0.)?;
            self.ram.write(addr + 2, &[0])?;
            self.host
                .collision
                .set_group_disabled(self.ram, d.geometry, p.flags & 1 == 0)?;
            if p.flags & 1 == 0 {
                return Ok(0);
            }
            if !self.visible(first)? {
                self.distant(addr, d, p);
                return Ok(0);
            }
            next |= MOVE_SECOND;
        } else {
            let gated = p.layouts & 16 != 0
                && p.layouts & !16 != 0
                && p.layouts & (1 << self.s.layout) != 0
                && self.s.events & u32::from(p.required) == 0;
            if d.locked == 0 && p.flags & 4 == 0 && !gated {
                self.slide(d, addr, p)?;
                if !self.visible(first)? {
                    self.distant(addr, d, p);
                    return self.report(d, p);
                }
                next |= REPORT;
                if !d.stacked() {
                    next |= MOVE_SECOND;
                }
            }
        }
        self.call(ANIMATE, [first, 0, 0, next])
    }

    fn report(&mut self, d: &Door, p: Opening) -> Result<u32> {
        if p.sound == 0 || d.open == d.previous {
            return Ok(0);
        }
        self.call(SOUND, [d.geometry + 64, u32::from(p.sound), 0, 0])
    }

    pub(super) fn step(&mut self, redraw: bool, mut prev: u32) -> Result<u32> {
        let m = self.task;
        if prev == 0 {
            if redraw {
                if self.s.mission & 1 != 0 {
                    return Ok(0);
                }
            } else {
                if self.ram.read::<u16>(m + 32)? == 0 {
                    if self.s.active == 0 {
                        return Ok(0);
                    }
                    self.ram.write(m + 32, bytes_of(&1u16))?;
                }
                if self.s.end != 0 {
                    return release(self.ram, m, self.s.release);
                }
            }
            self.ram.write(m + 35, &[0])?;
        }
        let count = self.ram.read::<u8>(m + 34)?;
        let mut i = self.ram.read::<u8>(m + 35)?;
        while i < count {
            let addr = m + BASE + u32::from(i) * STRIDE;
            let mut d: Door = self.ram.read(addr)?;
            let p = self.lookup(u32::from(d.definition))?;
            let next = self.s.args[3];
            let cmd = match prev {
                0 => self.process(addr, &mut d, p, redraw)?,
                SOUND => {
                    self.ram.write(addr + 3, &[d.open])?;
                    0
                }
                _ if next & PAIR != 0 => {
                    if next & MOVE_SECOND != 0 {
                        let (x, z) = if next & REPORT != 0 {
                            (-d.x, -d.z)
                        } else {
                            (0., 0.)
                        };
                        position(self.ram, addr + OTHER, p.second, x, z)?;
                    }
                    return self.call(prev, [addr + OTHER, 0, 0, next & !PAIR]);
                }
                _ if next & REPORT != 0 => self.report(&d, p)?,
                _ => 0,
            };
            if cmd != 0 {
                return Ok(cmd);
            }
            prev = 0;
            i += 1;
            self.ram.write(m + 35, &[i])?;
        }
        Ok(0)
    }
}
