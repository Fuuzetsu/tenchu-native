//! Investigation and return movement share steering and obstruction
//! timers. Their exit flags and response to contact differ.
use super::*;
mod reaction;
const LIGHT: u32 = 4;
const ITEM: u32 = 16;
use crate::actors::target;
use tenchu_assets::ReadAt;

const OBJECT: u32 = 0x800000;
const FALLEN: u32 = 0x400000;
const RETURN: u32 = 0x200000;
const FOLLOW: u32 = 32;
const RESTRICTED: u32 = 0x100000;
const RECOVER: u32 = 0x80000;
const CONTACT: u32 = 0x1000000;
const WALK: u32 = Pad::UP as u32;
const RUN: u32 = WALK | Pad::BLACK as u32;
const RAISE: u32 = Pad::LEFT_THUMB as u32;

struct Search {
    reason: u32,
    combat: u32,
    phase: u16,
    blocked: i16,
    recovery: i16,
    alert: u16,
    timer: i32,
    pal: bool,
}

impl Search {
    fn read(ram: &Memory<'_>, actor: u32, reason: u32, pal: u32) -> Result<Self> {
        Ok(Search {
            reason,
            combat: ram.read(actor + COMBAT)?,
            phase: ram.read(actor + PHASE)?,
            blocked: ram.read(actor + 1330)?,
            recovery: ram.read(actor + 1332)?,
            alert: ram.read(actor + ALERT)?,
            timer: ram.read(actor + TIMER)?,
            pal: pal != 0,
        })
    }
    fn wall_time(&self) -> i16 {
        if self.pal { 75 } else { 90 }
    }

    fn abandon(&mut self) {
        self.blocked = 0;
        self.combat = (self.combat | RECOVER) & !self.reason;
        self.recovery = if self.pal { 25 } else { 30 };
    }

    fn timeout(&mut self, limit: i16) -> bool {
        let old = self.blocked;
        self.blocked = old.wrapping_add(1);
        old > limit
    }

    fn on_restricted_floor(&mut self) -> bool {
        if self.reason == RETURN || self.combat & RESTRICTED == 0 {
            return false;
        }
        if self.timeout(if self.pal { 50 } else { 60 }) {
            self.abandon()
        }
        true
    }

    fn respond(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        level: u32,
        buttons: u32,
    ) -> Result<u32> {
        if self.reason == FOLLOW
            || (!matches!(self.reason, FALLEN | LIGHT) && self.combat & 0x20000 != 0)
        {
            return Ok(buttons);
        }
        // Returning to a point clears the fallen flag on contact, but
        // clears the object flag on sight or alert. Neither ends RETURN.
        if self.combat & CONTACT != 0 {
            target::turn_toward(ram, actor, self.pal)?;
            ram.write(actor + 1260, bytes_of(&500f32))?;
            self.phase = 0;
            if self.reason == OBJECT {
                self.alert = 4;
                self.combat = (self.combat | 0x80) & !OBJECT;
                return Ok(buttons);
            }
            self.alert = 8;
            match self.reason {
                // The light contact path keeps only the light bit.
                LIGHT => self.combat &= LIGHT,
                ITEM => self.combat &= !(SEARCH_POINT | ITEM),
                _ => self.combat &= !(SEARCH_POINT | FALLEN),
            }
            return Ok(RAISE);
        }
        if self.reason == ITEM {
            return Ok(buttons);
        }
        let clear = if self.reason == RETURN {
            OBJECT
        } else {
            self.reason
        };
        if level == 8 && ram.read::<f32>(actor + 1264)? < 2000. {
            if self.combat & VISIBLE != 0 {
                self.alert = 8;
                self.combat &= !SEARCH_POINT;
            } else {
                self.alert = 2
            }
            self.timer = 0;
            self.phase = 0;
            self.combat &= !clear;
            return Ok(RAISE);
        }
        if self.combat & VISIBLE != 0 {
            self.alert = 4;
            self.combat &= !clear;
            self.phase = 0;
        }
        Ok(buttons)
    }

    fn walk(&mut self, ram: &Memory<'_>, actor: u32) -> Result<u32> {
        if self.combat & self.reason == 0 {
            return Ok(0);
        }
        let point = if self.reason == FOLLOW {
            ram.read::<u32>(actor + 1268)? + 32
        } else {
            actor + POINT
        };
        let [x, z] = target::delta(ram, point, actor + 32)?;
        let near = matches!(self.reason, OBJECT | RETURN);
        if x * x + z * z < if near { 1600. } else { 40000. } {
            if self.reason == OBJECT {
                self.abandon();
                return Ok(0);
            }
            if self.reason == FOLLOW {
                self.blocked = self.wall_time()
            }
            self.phase += 1;
            return Ok(if self.reason == RETURN { 0x8000000 } else { 0 });
        }
        let heading = wrap(x.atan2(z));
        let turn = steer(heading - ram.read::<f32>(actor + HEADING)?);
        Ok(turn | if near { WALK } else { RUN })
    }

    fn finish(&mut self) -> u32 {
        if self.reason == FOLLOW {
            self.phase = 3;
            if self.blocked != 0 {
                self.blocked = self.blocked.wrapping_sub(1);
                return 0;
            }
            self.alert = 8;
            self.combat &= !FOLLOW;
        } else {
            self.alert = 2;
            self.timer = 0;
            self.combat &= !FALLEN;
        }
        self.blocked = 0;
        self.phase = 0;
        self.combat |= RECOVER;
        RAISE
    }

    fn save(self, ram: &mut Memory<'_>, actor: u32) -> Result<()> {
        ram.write(actor + COMBAT, bytes_of(&self.combat))?;
        ram.write(actor + ALERT, bytes_of(&self.alert))?;
        ram.write(actor + TIMER, bytes_of(&self.timer))?;
        phase(ram, actor, self.phase)?;
        ram.write(actor + 1330, bytes_of(&self.blocked))?;
        ram.write(actor + 1332, bytes_of(&self.recovery))
    }
}

impl<S: ReadAt> Host<S> {
    fn search_path(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        state: &mut Search,
        frame: u32,
        trace: u32,
    ) -> Result<u32> {
        if ram.read::<u32>(actor + 796)? & 0x8000 == 0 {
            state.blocked = 0;
        } else if state.timeout(state.wall_time()) {
            let jump = state.combat & 0x1000 == 0;
            if state.reason == FOLLOW || (state.reason == FALLEN && jump) {
                let height = ram.read::<f32>(actor + 36)? - self.ground_ahead(ram, actor, 120.)?[1];
                if jump && (50.0..=340.).contains(&height) {
                    let buttons = if state.reason == FALLEN { RUN } else { 0 };
                    return Ok(buttons | u32::from(Pad::A));
                }
            }
            state.abandon()
        }
        if state.reason == OBJECT
            && frame.wrapping_add(u32::from(ram.read::<u16>(actor + 1220)?)) & 15 == 0
            && self.notice_item(ram, actor, actor + POINT, trace)? == 0
        {
            state.abandon();
        }
        state.walk(ram, actor)
    }

    pub(in crate::enemy) fn investigate(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        reason: u32,
        context: u32,
    ) -> Result<u32> {
        let [level, frame, trace, pal] = ram.read::<[u32; 4]>(context)?;
        let mut state = Search::read(ram, actor, reason, pal)?;
        let mut buttons = 0;
        if reason == OBJECT {
            if state.on_restricted_floor() {
                state.save(ram, actor)?;
                return Ok(0);
            }
            buttons = self.search_path(ram, actor, &mut state, frame, trace)?;
        } else if state.combat & 0x10000 == 0 {
            match (reason, state.phase) {
                (FALLEN | FOLLOW, 0) => {
                    state.phase = 1;
                    state.blocked = 0;
                }
                (RETURN, 0) | (FALLEN | FOLLOW, 1) if !state.on_restricted_floor() => {
                    buttons = self.search_path(ram, actor, &mut state, frame, trace)?;
                }
                (RETURN, 1) | (FALLEN, 2) | (FOLLOW, 2 | 3) => buttons = state.finish(),
                _ => {}
            }
        }
        buttons = state.respond(ram, actor, level, buttons)?;
        state.save(ram, actor)?;
        Ok(buttons)
    }
}
