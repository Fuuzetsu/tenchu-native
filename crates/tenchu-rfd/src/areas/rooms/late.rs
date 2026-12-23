//! Late story missions, fixed maps, prologue and bonus rooms.
use super::*;

pub(super) const START_SWAP: u32 = 15;
const LOAD_SWAP: u32 = 16;
const BOSS: u32 = 17;
const EXIT: u32 = 18;
const CHECK_EXIT: u32 = 19;
const LEAVE: u32 = 20;
pub(super) const DIRECT: u32 = 21;
const PAUSED: u32 = 0x80000000;
const LOCKED: u32 = 0x1800000;

fn bonus_gate(area: i8) -> Option<(u32, u32)> {
    if !(40..=45).contains(&area) {
        return None;
    }
    let n = (area - 40) as u32;
    Some((1 - n % 2, 0x10 << n))
}

fn swap_delay(delay: u16, paused: bool) -> (u16, bool) {
    if delay == 0 {
        (0, true)
    } else {
        (delay - u16::from(!paused), false)
    }
}

impl<S: ReadAt> Room<'_, '_, S> {
    fn numbered(&mut self, mask: u32, count: u32) -> Result<u32> {
        for i in 0..count {
            self.slots(mask, &[(i, 0)])?;
        }
        Ok(DONE)
    }
    fn lock(&mut self, locked: bool) -> Result<()> {
        let f = self.frame;
        self.host.request(
            self.ram,
            op::ControlLock,
            [f.locks, f.player_lock, locked as u32, 0],
        )?;
        Ok(())
    }
    fn stage9_scene(&mut self) -> Result<u32> {
        let f = self.frame;
        let scenes = &self.host.files.regions.stage9_scenes;
        let mask = match f.layout {
            0 => scenes[0],
            1 => *scenes
                .get((f.event + 1) as usize)
                .ok_or("Invalid RFD Stage 9 scene")?,
            _ => !0,
        };
        self.numbered(mask, 8)
    }
    fn dismiss(&mut self) -> Result<()> {
        let f = self.frame;
        if f.player == 0 {
            return Ok(());
        }
        let list = *self
            .host
            .files
            .regions
            .stage9_remove
            .get(f.layout as usize)
            .ok_or("Invalid RFD Stage 9 route")?;
        // Both routes use the actor count from the first layout.
        for id in list.into_iter().take(6).take_while(|&v| v >= 0) {
            for i in 0..f.capacity.clamp(1, 128) as u32 {
                let actor = self.get::<u32>(f.actors + 4 * i)?;
                if actor == 0 {
                    continue;
                }
                let kind = self.get::<u32>(actor + 816)?;
                if i32::from(self.get::<u8>(kind)?) == id {
                    self.put(actor + 1347, 1u8)?;
                }
            }
        }
        Ok(())
    }
    fn stage9_swap(&mut self) -> Result<u32> {
        let f = self.frame;
        let step = self.get::<i8>(f.slot)?;
        let game = self.get::<u32>(f.game)?;
        if step == 8 {
            return self.stage9_scene();
        }
        if game & PAUSED != 0 {
            return Ok(DONE);
        }
        match step {
            0 => {
                self.put(f.game, game | LOCKED)?;
                self.put(f.controller, 1u16)?;
                self.dismiss()?;
            }
            1..=5 => {}
            6 => {
                self.put(f.ready, 0i8)?;
                return Ok(LOAD_SWAP);
            }
            7 if self.get::<i8>(f.ready)? != 0 => {
                self.put(f.game, game & !LOCKED)?;
                self.put(f.flags, self.get::<u16>(f.flags)? | 0x100)?;
            }
            _ => return Ok(DONE),
        }
        self.put(f.slot, step + 1)?;
        Ok(DONE)
    }
    fn swap_pending(&mut self) -> Result<bool> {
        let f = self.frame;
        if f.layout == 0 && f.route != 1 {
            return Ok(f.event == 4 && f.state == 2);
        }
        let gate = if f.layout == 0 { 8 } else { 2 };
        if self.get::<u16>(f.flags)? & gate == 0 {
            return Ok(false);
        }
        self.lock(true)?;
        let (delay, ready) = swap_delay(self.get(f.delay)?, self.get::<u32>(f.game)? & PAUSED != 0);
        self.put(f.delay, delay)?;
        Ok(ready)
    }

    pub(super) fn late_start(&mut self) -> Result<Option<u32>> {
        let f = self.frame;
        let scene = self.flags & 1 != 0;
        let result = match f.stage {
            8 | 9 => {
                self.put(f.view, 1u16)?;
                if f.stage == 9 && f.alternate != 0 {
                    self.stage9_swap()?
                } else if f.stage == 8 && scene {
                    self.numbered(!0, 4)?
                } else if scene {
                    self.stage9_scene()?
                } else if f.stage == 9 && self.swap_pending()? {
                    self.put(f.slot, 0i8)?;
                    self.host.terrain.scene.alternate = true;
                    START_SWAP
                } else {
                    return Ok(None);
                }
            }
            10 | 12 => {
                if f.stage == 12 {
                    self.host.request(self.ram, op::RoomFixed, [12, 10, 0, 0])?;
                }
                self.draw_slots(!0, &[(0, 0)], false)?;
                DONE
            }
            16 => {
                self.put(f.area, self.lookup(f.leader + 32, 0)?)?;
                self.draw_slots(!0, &[(0, 0), (1, SPECIAL)], false)?;
                let view = self.tower_view()?;
                self.put(f.mode, view as u16)?;
                self.lamps(0, Some(0), true)?;
                DONE
            }
            26 => self.prologue()?,
            29 | 30 if scene => DIRECT,
            _ => return Ok(None),
        };
        Ok(Some(result))
    }
    pub(super) fn late_resume(&mut self, action: u32, result: u32) -> Result<u32> {
        let f = self.frame;
        match action {
            START_SWAP => self.put(f.swaps, self.get::<i8>(f.swaps)?.wrapping_add(1))?,
            LOAD_SWAP => self.put(f.slot, 7i8)?,
            BOSS => {
                self.host
                    .request(self.ram, op::SelectSky, [f.stage, f.layout, 3, 0])?;
                self.put(f.flags, self.get::<u16>(f.flags)? | 0x200)?;
            }
            EXIT | LEAVE => self.draw_slots(!0, &[(0, 0)], false)?,
            CHECK_EXIT if result != 0 => {
                self.put(f.progress, self.get::<u8>(f.progress)? | 2)?;
                self.put(f.flags, self.get::<u16>(f.flags)? | 0x800)?;
                return Ok(LEAVE);
            }
            CHECK_EXIT => self.draw_slots(!0, &[(0, 0)], false)?,
            DIRECT if f.stage == 18 => {
                self.put(f.mode, 0u16)?;
                return Ok(22);
            }
            DIRECT => self.flames()?,
            _ => unreachable!(),
        }
        Ok(DONE)
    }
    pub(super) fn late_arrive(&mut self) -> Result<u32> {
        let f = self.frame;
        match f.stage {
            8 => {
                self.place(f.args[0] as usize)?;
                self.put(f.flags, 0u16)?;
                self.lock(false)?;
                self.put(f.controller, 1u16)?;
                self.put(f.flags, 0x200u16)?;
            }
            9 | 17 => return Ok(early::ARRIVE),
            29 => self.put(f.mission, (self.flags | HEIGHT) & !FADE)?,
            _ => unreachable!(),
        }
        Ok(DONE)
    }
    pub(super) fn late_arrived(&mut self) -> Result<u32> {
        if self.frame.stage == 9 {
            self.put(self.frame.controller, 1u16)?;
            return Ok(BOSS);
        }
        Ok(DONE)
    }
    pub(super) fn bonus_arrive(&mut self) -> Result<u32> {
        let mask = self.get::<u16>(self.frame.flags)? & !15;
        let index = (mask >> 4).trailing_zeros();
        let valid = mask.is_power_of_two() && index < 6;
        if valid {
            self.place(index as usize)?;
        }
        let frames = if self.frame.pal != 0 { 25 } else { 29 };
        self.frame.args = [valid as u32, 0, frames, 0, 0, 0];
        Ok(6)
    }

    pub(super) fn late_select(&mut self) -> Result<u32> {
        let f = self.frame;
        if matches!(f.stage, 29 | 30) {
            let area = self.host.request(
                self.ram,
                op::BonusRoom,
                [f.stage, f.layout, f.event as u32, f.focus],
            )? as i8;
            self.put(f.area, area)?;
            if f.stage == 29
                && self.flags & 2 == 0
                && let Some((index, flags)) =
                    self.party_exit(area, |room, _, _, _| bonus_gate(room))?
            {
                self.frame.args = [if f.pal != 0 { 25 } else { 30 }, index, flags, 0, 0, 0];
                return Ok(BEGIN);
            }
            return self.bonus_draw();
        }
        let area = self.lookup(f.focus, 0)?;
        self.put(f.area, area)?;
        if f.stage == 17 {
            self.frame.selector = self.lookup(f.focus, 1)? as u32;
        }
        let available = f.stage != 9 || self.get::<u16>(f.flags)? & 0x200 == 0;
        let Some((_, flag)) =
            self.party_exit(area, |room, _, facing, _| match (f.stage, room, facing) {
                (8, 40, 3) => Some((0, 1)),
                (9, 40, 2) if available => Some((0, 16)),
                (17, 25, 0) => Some((0, 16)),
                _ => None,
            })?
        else {
            return self.late_stream(true);
        };
        self.frame.args = [30, 0, flag, 0, 0, 0];
        Ok(BEGIN)
    }
    pub(super) fn late_stream(&mut self, load: bool) -> Result<u32> {
        let f = self.frame;
        if matches!(f.stage, 29 | 30) {
            return self.bonus_draw();
        }
        if f.stage == 17 {
            let set = f.selector;
            let mask = *self
                .host
                .files
                .regions
                .stage17_draw
                .get(set as usize)
                .ok_or("Invalid RFD Stage 17 room")?;
            self.put(f.view, (2..=5).contains(&set) as u16)?;
            self.flames()?;
            self.lamps(0, Some((set == 5) as u32), false)?;
            for i in 0..8 {
                let mode = if self.get::<u16>(f.modes + 2 * i)? == 2 {
                    0x7000
                } else {
                    0
                };
                self.slots(mask, &[(i, mode)])?;
            }
            return Ok(DONE);
        }
        if load {
            let mut area = self.get::<i8>(f.area)?;
            if f.stage == 9 && area == 6 && (f.layout != 1 || f.state != 2) {
                area = 0;
                self.put(f.area, area)?;
            }
            return Ok(self.stream(Some(area), Some(area.wrapping_sub(1))));
        }
        let upper = f.stage == 9 && self.get::<i32>(f.player + 1348)? == 1;
        let set = self.lookup(f.focus, if upper { 2 } else { 1 })? as u32;
        self.masks(set)?;
        if f.stage == 8 {
            self.light(true)?;
            self.flames()?;
            self.numbered(self.frame.visible, 4)?;
            if self.flags & 1 == 0 && f.event != 0 {
                self.slots(!0, &[(4, 0)])?;
            }
            Ok(DONE)
        } else {
            self.flames()?;
            self.lamps(if set == 9 { 3 } else { 0 }, Some(set), false)?;
            self.numbered(
                if self.flags & 2 != 0 {
                    1
                } else {
                    self.frame.visible
                },
                8,
            )
        }
    }
    fn bonus_draw(&mut self) -> Result<u32> {
        let f = self.frame;
        let area = self.get::<i8>(f.area)?;
        let (view, set) = if f.stage == 29 {
            let room = u32::from(self.get::<f32>(f.focus)? <= 6000.);
            self.put(f.mask, room)?;
            (area != 0, room)
        } else {
            (matches!(area, 46 | 60), 2)
        };
        self.put(f.view, view as u16)?;
        self.put(f.zone, 0u16)?;
        self.lamps(0, Some(set), false)?;
        self.flames()?;
        self.frame.count = 1;
        self.frame.draws[0] = 0;
        Ok(DONE)
    }
    fn prologue(&mut self) -> Result<u32> {
        let f = self.frame;
        self.put(f.overlay, 1u8)?;
        if self.flags & 1 != 0 {
            let first = f.layout == 0 && f.event == 0;
            if self.flags & 0x200 == 0 {
                self.put(f.mission, self.flags | 0x200)?;
                self.host.request(
                    self.ram,
                    op::StageEnvironment,
                    [f.environment, if first { 150 } else { 152 }, 0, 0],
                )?;
                if !first {
                    self.host
                        .request(self.ram, op::SelectSky, [26, f.layout, 1, 0])?;
                }
            }
            if first {
                self.draw_slots(!0, &[(2, 0)], false)?;
            } else {
                self.draw_slots(!0, &[(3, 0)], false)?;
                if f.layout != 0 || f.cut < 9 {
                    self.draw_slots(!0, &[(1, 0)], false)?;
                }
            }
            return Ok(DONE);
        }
        self.host
            .request(self.ram, op::StageEnvironment, [f.environment, 151, 0, 0])?;
        self.host.request(self.ram, op::ClearFlames, [2, 0, 0, 0])?;
        let area = self.lookup(f.focus, 0)?;
        self.put(f.area, area)?;
        if f.layout == 1 {
            let flags = self.get::<u16>(f.flags)?;
            if flags & 0x400 == 0 {
                if area == 1
                    && self
                        .host
                        .files
                        .regions
                        .stage26_exit
                        .contains(self.get(f.leader + 32)?)
                {
                    self.put(f.flags, flags | 0x400)?;
                    let player = u32::from(self.get::<u8>(f.player + 915)?);
                    self.put(f.stats + 28 * player, f.frames)?;
                    self.lock(true)?;
                    self.frame.args[0] = if f.pal != 0 { 25 } else { 30 };
                    return Ok(EXIT);
                }
            } else if flags & 0x800 == 0 {
                return Ok(CHECK_EXIT);
            }
        }
        self.draw_slots(!0, &[(0, 0)], false)?;
        Ok(DONE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_fade_tick_does_not_start_a_swap_until_the_next_update() {
        assert_eq!(swap_delay(1, true), (1, false));
        assert_eq!(swap_delay(1, false), (0, false));
        assert_eq!(swap_delay(0, true), (0, true));
    }

    #[test]
    fn bonus_passages_alternate_maps_and_keep_individual_return_flags() {
        let exits: Vec<_> = (39..=46).filter_map(bonus_gate).collect();
        assert_eq!(
            exits,
            [(1, 16), (0, 32), (1, 64), (0, 128), (1, 256), (0, 512)]
        );
    }

    #[test]
    fn reset_only_invalidates_the_draw_state_for_all_eight_meshes() -> Result<()> {
        let mut data = [1u32; 8 * 5];
        let mut ram = Memory(bytemuck::cast_slice_mut(&mut data));
        reset_draws(&mut ram, 0, 20)?;
        for mesh in data.chunks_exact(5) {
            assert_eq!(mesh, [1, 1, 0, 1, 1]);
        }
        Ok(())
    }
}
