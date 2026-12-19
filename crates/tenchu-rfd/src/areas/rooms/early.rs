//! Stage 0 swaps geometry and height maps separately. Stage 2 installs
//! a different room callback when the storm starts.
use super::*;

const ALTERNATE: u32 = 7;
pub(super) const SWAP: u32 = 8;
const DRY: u32 = 9;
pub(super) const ARRIVE: u32 = 10;
const BAMBOO: u32 = 11;
const SKY: u32 = 12;
const STORM: u32 = 13;
pub(super) const CONTROL: u32 = 14;

fn entrance(area: i8, facing: u8, low: bool) -> Option<(u32, u32)> {
    Some(match area {
        40 => (0, 0x10),
        41 => (1, 0x20),
        42 if facing == 3 => (2, 0x40),
        43 if facing == 1 => (1, 0x80),
        37 if low => (3, 0x200),
        38 if facing == 0 => (3, 0x400),
        39 if facing == 2 => (2, 0x800),
        36 if low => (2, 0x1000),
        _ => return None,
    })
}

fn draw_mode(stage: u32, mode: u16) -> Option<u32> {
    match mode {
        0 => Some(0),
        2 if stage == 2 => Some(0),
        1 | 2 => Some(0x7000),
        3 => Some(SPECIAL),
        _ => None,
    }
}

impl<S: ReadAt> Room<'_, '_, S> {
    fn alternate(&mut self) -> Result<u32> {
        let f = self.frame;
        self.put(f.mode, 1u16)?;
        self.put(f.view, 0u16)?;
        match self.get::<i8>(f.slot)? {
            0 | 1 => {
                self.put(f.slot, 1i8)?;
                self.frame.args[0] = 4;
                return Ok(REPLACE);
            }
            2 => self.slots(!0, &[(0, 0)])?,
            _ => {}
        }
        Ok(DONE)
    }

    fn storm(&mut self) -> Result<u32> {
        let f = self.frame;
        self.put(f.mode, 0u16)?;
        self.put(f.events, 1u32.wrapping_shl(f.event as u32))?;
        if self.flags & 1 != 0 {
            self.put(f.mask, 0x1000u32)?;
        } else {
            let set = self.lookup(f.leader + 32, 1)? as u32;
            self.masks(set)?;
            self.lamps(0, Some(set), true)?;
        }
        self.flames()?;
        let flash = self.host.request(self.ram, op::Flashing, [0; 4])?;
        self.draw_slots(!0, &[(1 + flash, 0), (0, 0)], false)?;
        Ok(DONE)
    }

    pub(super) fn early_start(&mut self) -> Result<Option<u32>> {
        let f = self.frame;
        match f.stage {
            0 if f.alternate != 0 => return self.alternate().map(Some),
            0 if (f.layout, f.event, f.state) == (2, 4, 2) => {
                self.put(f.slot, 0i8)?;
                return Ok(Some(ALTERNATE));
            }
            1 => {
                self.put(f.view, 0u16)?;
                self.put(f.mode, 0u16)?;
                if self.flags & 1 != 0 {
                    self.slots(!0, &[(0, 0), (1, 0), (2, 0)])?;
                    return Ok(Some(DONE));
                }
            }
            2 if f.alternate != 0 => return self.storm().map(Some),
            2 if self.flags & 1 != 0 => {
                let slots = if f.layout == 0 && f.event == 0 {
                    [(0, 0), (1, 0), (6, 0), (7, 0)]
                } else {
                    [(1, 0), (2, 0), (3, 0), (6, 0)]
                };
                self.slots(!0, &slots)?;
                return Ok(Some(DONE));
            }
            _ => {}
        }
        Ok(None)
    }

    fn follow(&mut self) -> Result<()> {
        let f = self.frame;
        let mut group = 0;
        for actor in self.get::<[u32; 3]>(f.nearby)? {
            if actor == 0 || self.get::<u16>(actor + 0x4c8)? != 8 {
                continue;
            }
            // Only a pursuer in the chase state advances the group.
            // The third position of each group is never sampled.
            let index = group + self.host.rng.below(2) as usize;
            let mut pos = *self
                .host
                .files
                .areas(f.stage)?
                .maps
                .pursuers
                .get(index)
                .ok_or("Missing RFD pursuer arrival")?;
            self.put(actor + 292, wrap(pos[3]))?;
            pos[3] = 1.;
            for d in [600, 616, 272, 32] {
                self.put(actor + d, pos)?;
            }
            group += 3;
        }
        Ok(())
    }

    pub(super) fn early_arrive(&mut self) -> Result<u32> {
        let f = self.frame;
        match f.stage {
            0 if f.alternate != 0 => {
                self.put(f.mission, self.flags & !(0x2000 | FADE))?;
                Ok(DRY)
            }
            0 => {
                self.put(f.mission, (self.flags | HEIGHT) & !FADE)?;
                self.host.request(self.ram, op::SetAlternate, [0; 4])?;
                Ok(DONE)
            }
            1 => {
                self.place(0)?;
                self.put(f.flags, 0x20u16)?;
                self.put(f.controller, 1u16)?;
                Ok(CONTROL)
            }
            2 if f.args[0] == 0 => Ok(SKY),
            2 => {
                self.frame.args[0] -= 1;
                Ok(ARRIVE)
            }
            _ => unreachable!(),
        }
    }

    pub(super) fn early_resume(&mut self, action: u32, result: u32) -> Result<u32> {
        let f = self.frame;
        match action {
            SWAP if result != 0 => {
                self.host
                    .request(self.ram, op::SetAlternate, [1, 0, 0, 0])?;
                self.frame.args[0] = 0;
                return Ok(ARRIVE);
            }
            SWAP => {}
            DRY => {
                self.put(f.flags, self.get::<u16>(f.flags)? | 0x100)?;
                self.put(f.slot, 2i8)?;
                self.slots(!0, &[(0, 0)])?;
            }
            ARRIVE if f.stage == 0 => self.put(f.mission, (self.flags & !HEIGHT) | FADE)?,
            ARRIVE if f.layout == 0 => self.put(f.flags, self.get::<u16>(f.flags)? | 16)?,
            ARRIVE => {}
            BAMBOO => return self.early_draw(),
            SKY => {
                self.host.request(self.ram, op::RoomFixed, [2, 1, 0, 0])?;
                return Ok(STORM);
            }
            STORM => {
                self.put(f.flags, self.get::<u16>(f.flags)? | 0x100)?;
                self.put(f.controller, 1u16)?;
                return Ok(CONTROL);
            }
            CONTROL => {
                if f.stage == 1 || f.layout != 0 {
                    self.follow()?;
                }
            }
            _ => unreachable!(),
        }
        Ok(DONE)
    }

    pub(super) fn early_select(&mut self) -> Result<u32> {
        let f = self.frame;
        let mut map = 0;
        if f.stage == 2 {
            let upper = self.get::<i32>(f.player + 1348)? == 1;
            self.put(f.view, upper as u16)?;
            map = if upper { 0 } else { 2 };
        }
        let area = self.lookup(f.focus, map)?;
        self.put(f.area, area)?;
        if f.stage == 2 {
            self.masks(self.lookup(f.focus, map + 1)? as u32)?;
        }
        let facing = actors::facing(self.get(f.player + 52)?);
        let frames = if f.pal != 0 { 25 } else { 30 };
        let exit = match f.stage {
            0 if self.flags & 2 == 0 => entrance(
                area,
                facing,
                self.get::<u32>(f.player + 800)? & 0x20000000 != 0,
            ),
            1 if area == 41 && facing == 3 => Some((0, 2)),
            2 if area == 41 && facing == 3 && (f.layout != 0 || f.event == 2) => Some((0, 0)),
            _ => None,
        };
        if let Some((index, flags)) = exit {
            self.frame.args = [
                if f.stage == 1 { 30 } else { frames },
                index,
                flags,
                0,
                0,
                0,
            ];
            return Ok(BEGIN);
        }
        self.early_stream(true)
    }

    pub(super) fn early_stream(&mut self, load: bool) -> Result<u32> {
        let f = self.frame;
        if f.stage == 0 {
            return self.stage0_draw();
        }
        if load {
            let area = self.get::<i8>(f.area)?;
            return Ok(self.stream(
                Some(area),
                Some(area.wrapping_sub(if f.stage == 1 { 25 } else { 1 })),
            ));
        }
        if f.stage == 1 {
            self.frame.selector = self.lookup(f.leader + 32, 2)? as u32;
            return Ok(BAMBOO);
        }
        self.early_draw()
    }

    fn early_draw(&mut self) -> Result<u32> {
        let f = self.frame;
        if f.stage == 1 {
            let special = self.flags & 2 != 0;
            if special {
                self.put(f.mask, !0u32)?;
                self.frame.visible = 1;
            } else {
                self.masks(f.selector)?;
                if f.selector == 5
                    && self
                        .host
                        .files
                        .regions
                        .stage1_draw_box
                        .contains(self.get(f.leader + 32)?)
                {
                    self.frame.visible = 0x2e;
                }
            }
            self.lamps(0, Some(special as u32), false)?;
        } else {
            self.light(true)?;
            self.flames()?;
            self.put(f.mode, 0u16)?;
            self.put(f.events, 1u32.wrapping_shl(f.event as u32))?;
        }
        for i in 0..8 {
            if let Some(mode) = draw_mode(f.stage, self.get(f.modes + 2 * i)?) {
                self.slots(self.frame.visible, &[(i, mode)])?;
            }
        }
        Ok(DONE)
    }

    pub(super) fn tower_view(&mut self) -> Result<bool> {
        let f = self.frame;
        let view = if matches!(self.get::<i8>(f.area)?, 54 | 69) {
            self.put(f.zone, 4u16)?;
            let [x, y, z] = self.get::<[f32; 3]>(f.leader + 32)?;
            let [x0, x1, y0, z1, z0] = self.host.files.ambient.smoke_regions[4];
            y >= y0 && x >= x0 && x <= x1 && z <= z1 && z >= z0
        } else {
            false
        };
        self.put(f.view, view as u16)?;
        Ok(view)
    }

    fn stage0_draw(&mut self) -> Result<u32> {
        let f = self.frame;
        let mesh = u32::from(self.get::<u8>(f.loaded)? & !READY);
        self.masks(mesh)?;
        let view = self.tower_view()?;
        let scene = self.flags & 1 != 0;
        let extra = scene && f.layout != 0 && f.event == 0;
        self.put(f.mode, if scene { extra as u16 } else { view as u16 })?;
        if !scene {
            if mesh < 2 {
                self.lamps(1 + mesh, None, false)?;
            } else {
                self.lamps(0, Some(0), true)?;
            }
        }
        self.slots(self.frame.visible, &[(0, 0), (1, SPECIAL), (3, 0)])?;
        if scene && (f.layout == 1 && f.event < 1 || f.layout == 2 && f.event == 0) {
            self.slots(!0, &[(2, 0)])?;
        }
        Ok(DONE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_destination_keeps_the_entrance_for_the_second_load() {
        assert_eq!(entrance(43, 1, false), Some((1, 0x80)));
        assert_eq!(entrance(41, 1, false), Some((1, 0x20)));
        assert_eq!(entrance(43, 3, false), None);
        assert_eq!(entrance(36, 0, false), None);
        assert_eq!(entrance(36, 0, true), Some((2, 0x1000)));
        assert_eq!(entrance(39, 2, false), Some((2, 0x800)));
        assert_eq!(entrance(42, 3, false), Some((2, 0x40)));
        assert_eq!(entrance(37, 2, true), Some((3, 0x200)));
        assert_eq!(entrance(38, 0, false), Some((3, 0x400)));
    }

    #[test]
    fn second_draw_mode_changes_at_the_stage_boundary() {
        assert_eq!(draw_mode(1, 2), Some(0x7000));
        assert_eq!(draw_mode(2, 2), Some(0));
        assert_eq!(draw_mode(2, 3), Some(0x7001));
        assert_eq!(draw_mode(1, 4), None);
    }
}
