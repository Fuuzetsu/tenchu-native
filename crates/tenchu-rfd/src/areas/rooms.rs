//! Active terrain, draw slots, lighting and streaming decisions for each room.
//! A streaming request can immediately replace a slot. Test readiness only
//! once the loader has returned.
use super::READY;
mod early;
mod late;
mod stage3;
use crate::{
    actors,
    host::{Host, Memory, op},
    math::wrap,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{ReadAt, Result};

const DONE: u32 = 0;
const FINISH: u32 = 1;
const REPLACE: u32 = 2;
const BEGIN: u32 = 3;
const STREAM: u32 = 4;
const UNLOCK: u32 = 5;
const SPECIAL: u32 = 0x7001;
const AREA: u32 = 0x8000;
const HEIGHT: u32 = 0x4000;
const FADE: u32 = 0x1000;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Frame {
    stage: u32,
    layout: u32,
    event: i32,
    mission: u32,
    focus: u32,
    leader: u32,
    player: u32,
    area: u32,
    sector: u32,
    last: u32,
    entered: u32,
    latch: u32,
    effects: u32,
    mask: u32,
    events: u32,
    garden: u32,
    view: u32,
    zone: u32,
    mode: u32,
    delay: u32,
    index: u32,
    flags: u32,
    layer: u32,
    lights: u32,
    loaded: u32,
    modes: u32,
    meshes: u32,
    bindings: u32,
    suspended: u32,
    pal: u32,
    slot: u32,
    state: u32,
    alternate: u32,
    controller: u32,
    nearby: u32,
    game: u32,
    route: u32,
    swaps: u32,
    ready: u32,
    actors: u32,
    capacity: i32,
    cut: i32,
    overlay: u32,
    progress: u32,
    locks: u32,
    player_lock: u32,
    environment: u32,
    stats: u32,
    frames: u32,
    selector: u32,
    visible: u32,
    count: u32,
    args: [u32; 6],
    draws: [u32; 8],
}

struct Room<'a, 'm, S> {
    host: &'a mut Host<S>,
    ram: &'a mut Memory<'m>,
    frame: Frame,
    flags: u32,
    scratch: u32,
}
pub(crate) fn reset_draws(ram: &mut Memory<'_>, meshes: u32, stride: u32) -> Result<u32> {
    for i in 0..8 {
        ram.write(meshes + i * stride + 8, &[0; 4])?;
    }
    Ok(0)
}
pub(crate) fn request<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [address, action, result, _]: [u32; 4],
) -> Result<u32> {
    let mut frame: Frame = ram.read(address)?;
    if action == DONE {
        frame.alternate = host.terrain.scene.alternate as u32;
    }
    let flags = ram.read(frame.mission)?;
    let scratch = address + std::mem::offset_of!(Frame, args) as u32;
    let mut room = Room {
        host,
        ram,
        frame,
        flags,
        scratch,
    };
    let next = room.advance(action, result)?;
    room.ram.write(address, bytes_of(&room.frame))?;
    Ok(next)
}

pub(crate) fn estate_area(area: i8, half: usize, layout: u32, event: i32) -> i8 {
    if half == 1 && area == 82 && matches!((layout, event), (0, 1) | (1, 2)) {
        51
    } else {
        area
    }
}

pub(crate) fn stage6_floor(area: i8, y: f32) -> i8 {
    match area {
        11 if (-3889.0..=-3318.).contains(&y) => 7,
        12 if (-3200.0..=-2700.).contains(&y) => 9,
        13 if (-4500.0..=-3899.).contains(&y) => 4,
        40 if !(-5600.0..=-5500.).contains(&y) => 0,
        _ => area,
    }
}

const STAGE7_EFFECTS: u32 = 0x1f9ec00;

fn stage7_triggers(area: i8, y: f32, mut latch: u32, mut effects: u32) -> [u32; 2] {
    effects &= !STAGE7_EFFECTS;
    for (a, b, flag, height) in [
        (70, -1, 0x400, -650.),
        (74, -1, 0x4000, -1600.),
        (75, 86, 0x8000, -3750.),
        (76, 85, 0x10000, -3750.),
    ] {
        if area == a || area == b {
            if y != height {
                latch &= !flag;
            } else if latch & flag == 0 {
                effects |= flag;
                latch = effects;
            }
            return [latch, effects];
        }
        latch &= !flag;
    }
    if (70..=77).contains(&area) {
        effects |= 1 << (area - 60);
    }
    [latch, effects]
}

impl<S: ReadAt> Room<'_, '_, S> {
    fn put<T: Pod>(&mut self, ptr: u32, value: T) -> Result<()> {
        self.ram.write(ptr, bytes_of(&value))
    }
    fn get<T: Pod>(&self, ptr: u32) -> Result<T> {
        self.ram.read(ptr)
    }
    fn lookup(&self, p: u32, map: u32) -> Result<i8> {
        Ok(self.host.terrain.room(self.get(p)?, map as usize))
    }
    // The map changes once for the entire party. Resolve simultaneous
    // entrances in player order and keep the camera's room on the leader.
    fn party_exit(
        &self,
        area: i8,
        check: impl Fn(i8, f32, u8, bool) -> Option<(u32, u32)>,
    ) -> Result<Option<(u32, u32)>> {
        let f = self.frame;
        let test = |room, actor, body| -> Result<_> {
            Ok(check(
                room,
                self.get(body + 36)?,
                actors::facing(self.get(actor + 52)?),
                self.get::<u32>(actor + 800)? & 0x20000000 != 0,
            ))
        };
        if let Some(exit) = test(area, f.player, f.leader)? {
            return Ok(Some(exit));
        }
        for actor in self.host.story_partners(self.ram)? {
            if let Some(exit) = test(self.host.story_area(self.ram, actor)?, actor, actor)? {
                return Ok(Some(exit));
            }
        }
        Ok(None)
    }

    fn masks(&mut self, set: u32) -> Result<()> {
        let s = &mut self.frame;
        let &[visible, active] = self
            .host
            .files
            .areas(s.stage)?
            .maps
            .room_masks
            .get(set as usize)
            .ok_or("Invalid RFD room mask")?;
        s.selector = set;
        s.visible = visible;
        self.ram.write(s.mask, bytes_of(&active))
    }
    fn slots(&mut self, mask: u32, slots: &[(u32, u32)]) -> Result<()> {
        self.draw_slots(mask, slots, true)
    }
    fn draw_slots(&mut self, mask: u32, slots: &[(u32, u32)], require_ready: bool) -> Result<()> {
        let f = &mut self.frame;
        for &(i, mode) in slots {
            if mask & (1 << i) != 0
                && (!require_ready || self.ram.read::<u8>(f.loaded + i)? & READY != 0)
                && self.ram.read::<u32>(f.meshes + 4 * i)? != 0
            {
                *f.draws
                    .get_mut(f.count as usize)
                    .ok_or("Too many RFD room draws")? = (i << 16) | mode;
                f.count += 1;
            }
        }
        Ok(())
    }
    fn stream(&mut self, check: Option<i8>, load: Option<i8>) -> u32 {
        self.frame.args = [
            u32::from(check.is_some()),
            check.unwrap_or(0) as u32,
            u32::from(load.is_some()),
            load.unwrap_or(0) as u32,
            0,
            0,
        ];
        STREAM
    }
    fn light(&mut self, apply: bool) -> Result<()> {
        self.lamps(0, apply.then_some(self.frame.selector), false)
    }
    fn lamps(&mut self, group: u32, set: Option<u32>, first: bool) -> Result<()> {
        let f = &self.frame;
        self.host
            .request(self.ram, op::RoomBegin, [group, 0, 0, 0])?;
        if let Some(set) = set {
            self.host.request(
                self.ram,
                op::RoomSelect,
                [f.stage, set, f.focus, first as u32],
            )?;
        }
        if group != 0 || set.is_some() {
            self.host
                .request(self.ram, op::RoomApply, [f.lights, 0, 0, 0])?;
        }
        Ok(())
    }
    fn flames(&mut self) -> Result<()> {
        let f = &self.frame;
        let scene = [
            f.stage,
            self.get(f.mask)?,
            f.layout,
            self.flags,
            f.event as u32,
            if f.stage == 17 {
                f.selector
            } else {
                f.alternate
            },
        ];
        self.put(self.scratch, scene)?;
        self.host
            .request(self.ram, op::VisibleFlames, [self.scratch, 0, 0, 0])?;
        Ok(())
    }
    fn advance(&mut self, action: u32, result: u32) -> Result<u32> {
        let f = self.frame;
        match action {
            6 => {
                self.put(f.flags, self.get::<u16>(f.flags)? & 15)?;
                self.put(f.mission, AREA | FADE)?;
                return Ok(DONE);
            }
            DONE => {
                if f.stage == 18 {
                    return Ok(late::DIRECT);
                }
                if f.stage <= 2 {
                    if let Some(next) = self.early_start()? {
                        return Ok(next);
                    }
                } else if f.stage != 6 {
                    self.put(f.mode, 0u16)?;
                }
                if f.stage >= 8
                    && let Some(next) = self.late_start()?
                {
                    return Ok(next);
                }
                if f.stage == 7 {
                    self.put(f.view, 1u16)?;
                    self.put(f.zone, 0u16)?;
                }
                if self.flags & 1 != 0 && f.stage == 3 {
                    return self.stage3_scene();
                }
                if self.flags & 1 != 0 && matches!(f.stage, 6 | 7) {
                    return self.scene();
                }
                let replacing = match f.stage {
                    2 | 5 | 8 | 9 => self.flags & AREA != 0,
                    0 | 1 | 3 | 6 | 7 | 17 | 29 => self.flags & (HEIGHT | AREA) != 0,
                    _ => false,
                };
                if replacing {
                    if self.flags & FADE != 0 {
                        return Ok(FINISH);
                    }
                    if let Some(n) = self.get::<u16>(f.delay)?.checked_sub(1) {
                        self.put(f.delay, n)?;
                    } else {
                        self.frame.args[0] = if f.stage == 5 {
                            0
                        } else {
                            u32::from(self.get::<u16>(f.index)?)
                        };
                        if f.stage == 29 && self.flags & HEIGHT != 0 {
                            return self.bonus_arrive();
                        }
                        if f.stage == 0 && self.flags & HEIGHT != 0 {
                            return Ok(early::SWAP);
                        }
                        if f.stage == 3 && self.flags & HEIGHT == 0 {
                            return self.shift_bindings(self.frame.args[0]);
                        }
                        return Ok(REPLACE);
                    }
                }
            }
            REPLACE => return if result == 0 { Ok(DONE) } else { self.arrive() },
            BEGIN | STREAM if f.stage <= 2 => {
                return self.early_stream(action == BEGIN && result == 0);
            }
            BEGIN | STREAM if f.stage >= 8 => {
                return self.late_stream(action == BEGIN && result == 0);
            }
            early::ARRIVE if f.stage >= 8 => return self.late_arrived(),
            late::START_SWAP..=late::DIRECT => return self.late_resume(action, result),
            early::SWAP..=early::CONTROL => return self.early_resume(action, result),
            BEGIN if result == 0 => {
                let area = self.get::<i8>(f.area)?;
                return Ok(self.stream(Some(area), Some(area.wrapping_sub(1))));
            }
            BEGIN | STREAM => return self.render(),
            FINISH => {}
            _ => unreachable!(),
        }
        self.select()
    }
    fn scene(&mut self) -> Result<u32> {
        let f = self.frame;
        if f.stage == 6 {
            self.slots(!0, &[(0, 0)])?;
            if matches!((f.layout, f.event), (1, 0)) || f.layout > 1 && f.event != 0 {
                self.slots(!0, &[(6, SPECIAL)])?;
            }
        } else {
            self.put(f.mask, 0u32)?;
            match (f.layout, f.event) {
                (1, 2 | 3) => {
                    self.slots(!0, &[(3, 0), (6, SPECIAL)])?;
                    self.put(f.mask, 0x1000u32)?;
                }
                (0, _) => self.slots(!0, &[(0, 0), (3, 0)])?,
                _ => self.slots(!0, &[(0, 0), (1, 0), (2, 0), (3, 0)])?,
            }
            self.flames()?;
        }
        Ok(DONE)
    }
    fn place(&mut self, i: usize) -> Result<()> {
        let f = self.frame;
        let point = *self
            .host
            .files
            .areas(f.stage)?
            .maps
            .arrivals
            .get(i)
            .ok_or("Missing RFD room arrival")?;
        let mut pos = self.get::<[f32; 4]>(f.leader + 600)?;
        pos[..3].copy_from_slice(&point[..3]);
        if matches!(f.stage, 3 | 29) {
            pos[3] = 1.;
        }
        self.put(f.leader + 768, 48i32)?;
        self.put(f.leader + 600, pos)?;
        self.put(f.leader + 292, wrap(point[3]))?;
        for d in [616, 272, 32] {
            self.put(f.leader + d, pos)?;
        }
        self.host.regroup(self.ram, f.leader)
    }
    fn arrive(&mut self) -> Result<u32> {
        let f = self.frame;
        if f.stage <= 2 {
            return self.early_arrive();
        }
        if f.stage >= 8 {
            return self.late_arrive();
        }
        if f.stage == 3 {
            return self.stage3_arrive();
        }
        if f.stage == 5 {
            self.put(f.flags, self.get::<u16>(f.flags)? | 0x40)?;
        } else {
            let i = f.args[0] as usize;
            self.place(i)?;
            self.put(f.flags, 0u16)?;
        }
        self.frame.args[0] = if f.stage == 6 { 30 } else { 0 };
        Ok(UNLOCK)
    }
    fn select(&mut self) -> Result<u32> {
        let f = self.frame;
        if f.stage <= 2 {
            return self.early_select();
        }
        if f.stage >= 8 {
            return self.late_select();
        }
        if f.stage == 3 {
            return self.stage3_select();
        }
        let mut current = self.lookup(
            if matches!(f.stage, 5 | 6) {
                f.leader + 32
            } else {
                f.focus
            },
            if f.stage == 5 { f.layer } else { 0 },
        )?;
        let mut check = current;
        match f.stage {
            4 => {
                self.put(f.area, current)?;
                self.masks(self.lookup(f.focus, 1)? as u32)?;
                if self.flags & 1 == 0 {
                    self.light(true)?;
                }
            }
            5 => {
                self.put(f.area, current)?;
                let entered = if self.get::<i8>(f.last)? == current {
                    0
                } else {
                    current
                };
                self.put(f.last, current)?;
                self.put(f.entered, entered)?;
                let room = self.lookup(f.leader + 32, 1)? as u32;
                self.frame.selector = room;
                let open = matches!(room, 4 | 5)
                    && match f.layout {
                        0 => self.flags & 2 != 0 && f.event > 1,
                        1 => f.event > 0,
                        _ => false,
                    };
                self.frame.visible = if open {
                    0x11
                } else {
                    self.get(f.garden + room * 4)?
                };
                check = self.lookup(f.focus, if f.layout == 0 { 4 } else { 5 })?;
            }
            6 => {
                current = stage6_floor(current, self.get(f.leader + 36)?);
                self.put(f.area, current)?;
                check = current;
                if self.flags != 2
                    && let Some((exit, flag)) = self.party_exit(current, |room, _, facing, _| {
                        if !(40..=43).contains(&room) {
                            return None;
                        }
                        let exit = (room - 40) as u32;
                        (u32::from(facing) == (exit + 1) % 4).then_some((exit, 4 << exit))
                    })?
                {
                    self.frame.args = [30, exit, flag, 0, 0, 0];
                    return Ok(BEGIN);
                }
            }
            7 => {
                let layer = f.player + 1348;
                let set = self
                    .host
                    .request(self.ram, op::StairArea, [f.focus, layer, 0, 0])?;
                for actor in self.host.story_partners(self.ram)? {
                    self.host
                        .request(self.ram, op::StairArea, [actor + 32, actor + 1348, 0, 0])?;
                }
                self.put(f.sector, set as i8)?;
                self.masks(set)?;
                if self.flags & 2 != 0 {
                    if f.layout == 0 && f.event > 0 || f.layout == 1 && f.event < 2 {
                        self.put(f.mask, 0x800u32)?;
                    } else if f.event == 3 {
                        self.put(f.mask, 0x1000u32)?;
                        self.frame.visible = 0x48;
                    }
                } else if f.layout == 1 && f.event >= 3 {
                    self.frame.visible |= 0x40;
                }
                let level = self.get::<i32>(layer)?.wrapping_sub(4) as i8;
                current = self.lookup(f.focus, level as u32)?;
                self.put(f.area, current)?;
                return Ok(self.stream(
                    (f.layout != 0 || current != 100).then_some(current),
                    (f.layout != 0 || current != 25).then_some(current.wrapping_sub(25)),
                ));
            }
            _ => unreachable!(),
        }
        Ok(self.stream(Some(check), Some(current.wrapping_sub(1))))
    }
    fn render(&mut self) -> Result<u32> {
        let f = self.frame;
        let special = self.flags & 2 != 0;
        match f.stage {
            3 => return self.stage3_render(),
            4 if special => self.slots(!0, &[(2, 0), (7, SPECIAL)])?,
            4 | 6 => {
                if f.stage == 6 {
                    let set = self
                        .host
                        .request(self.ram, op::HighArea, [f.focus, 0, 0, 0])?;
                    self.masks(set)?;
                    self.light(true)?;
                    self.flames()?;
                }
                for i in 0..if f.stage == 4 { 4 } else { 8 } {
                    let mode = match self.get::<u16>(f.modes + 2 * i)? {
                        0 => 0,
                        3 => SPECIAL,
                        _ if f.stage == 4 => 0x7000,
                        _ => 0,
                    };
                    self.slots(self.frame.visible, &[(i, mode)])?;
                }
            }
            5 => {
                self.light(self.flags & 1 == 0)?;
                // The fixed flame counts use the previous room's active set.
                self.flames()?;
                self.put(f.events, 1u32.wrapping_shl(f.event as u32))?;
                let active = self
                    .host
                    .request(self.ram, op::GardenMask, [f.selector, 0, 0, 0])?;
                self.put(f.mask, if special { 0x30 } else { active })?;
                if special {
                    self.slots(!0, &[(0, 0), (4, SPECIAL)])?;
                } else if self.flags & 1 != 0 && f.layout == 0 && f.event == 2 {
                    self.slots(!0, &[(1, 0)])?;
                } else {
                    self.slots(
                        f.visible,
                        &[(0, 0), (1, 0), (2, 0), (3, 0), (4, SPECIAL), (5, SPECIAL)],
                    )?;
                }
            }
            7 => {
                let previous = self.get::<u32>(f.latch)?;
                let effects = self.get::<u32>(f.effects)?;
                let [latch, effects] = if self.host.story_room() {
                    // A pressure plate fires once until everyone steps off.
                    // Resolve all contacts before changing the shared latch.
                    let mut held = 0;
                    let mut active = 0;
                    for actor in self.host.story_players(self.ram, f.leader)? {
                        let area = self.host.story_area(self.ram, actor)?;
                        let [plate, flags] = stage7_triggers(area, self.get(actor + 36)?, 0, 0);
                        held |= plate;
                        active |= flags;
                    }
                    [held, (effects & !STAGE7_EFFECTS) | (active & !previous)]
                } else {
                    stage7_triggers(
                        self.get(f.area)?,
                        self.get(f.leader + 36)?,
                        previous,
                        effects,
                    )
                };
                self.put(f.latch, latch)?;
                self.put(f.effects, effects)?;
                self.light(true)?;
                self.flames()?;
                self.slots(
                    f.visible,
                    &[(4, 1), (5, 1), (0, 0), (1, 0), (2, 0), (3, 0), (6, SPECIAL)],
                )?;
            }
            _ => unreachable!(),
        }
        Ok(DONE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn floor_gates_keep_their_exact_endpoints() {
        for (area, lo, hi, inside, outside) in [
            (11, -3889., -3318., 7, 11),
            (12, -3200., -2700., 9, 12),
            (13, -4500., -3899., 4, 13),
            (40, -5600., -5500., 40, 0),
        ] {
            for y in [lo, hi] {
                assert_eq!(stage6_floor(area, y), inside);
            }
            for y in [lo - 0.5, hi + 0.5] {
                assert_eq!(stage6_floor(area, y), outside);
            }
        }
    }
    #[test]
    fn adjacent_trigger_rooms_share_a_latch_and_rearm_after_a_height_change() {
        let [latch, fx] = stage7_triggers(75, -3750., 0, 0x20000000);
        assert_eq!(fx, 0x20008000);
        let [held, fx] = stage7_triggers(86, -3750., latch, fx);
        assert_eq!(fx, 0x20000000);
        let [reset, fx] = stage7_triggers(75, -3749.5, held, fx);
        assert_eq!(fx, 0x20000000);
        assert_eq!(stage7_triggers(75, -3750., reset, fx)[1], 0x20008000);
    }
}
