use super::{
    Context,
    Trigger::{self, Fade, Immediate, Wait},
    Triggers, door,
};

pub(super) const RESET_LOCKS: u8 = 1;
pub(super) const ENABLE_CLEAR: u8 = 2;
pub(super) const DISABLE_CLEAR: u8 = 4;

pub(super) fn gate(flags: u16, index: i32) -> bool {
    match index {
        0 => flags & 0x100 == 0,
        1 => flags & 0xe00 == 0,
        2 => flags & 0x1000 == 0,
        3 => flags & 1 != 0,
        _ => false,
    }
}

#[derive(Clone, Copy)]
pub(super) enum Region {
    Area(i8),
    EstateDoor,
    BonusDoor,
    Stage3Box,
    Stage3Ledge,
    Stage6Floor,
    Stage6Boxes,
}

impl Region {
    pub(super) fn area(self, room: i8) -> bool {
        match self {
            Self::Area(id) => id == room,
            Self::EstateDoor => room == 54,
            Self::BonusDoor => room == 50,
            Self::Stage3Box => matches!(room, 53 | 74 | 75),
            Self::Stage3Ledge => room == 52,
            Self::Stage6Floor | Self::Stage6Boxes => room == 45,
        }
    }

    fn contains(self, c: &Context, zones: &Triggers) -> bool {
        if !self.area(c.area) {
            return false;
        }
        let p = c.position;
        match self {
            Self::Area(_) => true,
            Self::EstateDoor => p[1] > -200. && door::approach(zones.estate, p, c.yaw, c.wall != 0),
            Self::BonusDoor => door::approach(zones.bonus, p, c.yaw, c.wall != 0),
            Self::Stage3Box => zones.stage3.contains(p),
            Self::Stage3Ledge => p[1] >= -500.,
            Self::Stage6Floor => p[1] == -4598.,
            Self::Stage6Boxes => zones.stage6.iter().any(|bounds| bounds.contains(p)),
        }
    }
}

impl<S> crate::host::Host<S> {
    // Select a single, complete spatial sample before the script runs. Calling
    // trigger per player would consume signals and advance delays more than once.
    pub(crate) fn story_event(
        &self,
        ram: &mut crate::host::Memory<'_>,
        frame: u32,
    ) -> tenchu_assets::Result<()> {
        let mut partners = self.story_partners(ram)?.peekable();
        if partners.peek().is_none() {
            return Ok(());
        }
        let mut c: Context = ram.read(frame)?;
        let zones = &self.files.events.triggers;
        let Some(region) = c.region() else {
            return Ok(());
        };
        if !region.contains(&c, zones) {
            for actor in partners {
                c.area = self.story_area(ram, actor)?;
                c.position = ram.read(actor + 32)?;
                c.yaw = ram.read(actor + 292)?;
                c.wall = u8::from(ram.read::<u32>(actor + 800)? & 8 != 0);
                if region.contains(&c, zones) {
                    ram.write(frame, bytemuck::bytes_of(&c))?;
                    break;
                }
            }
        }
        Ok(())
    }
}

impl Context {
    pub(super) fn region(&self) -> Option<Region> {
        use Region::*;
        Some(match (self.stage, self.layout, self.index) {
            (0, 0, 0) | (4, 2, 0) | (7, 1, 0) => Area(45),
            (0, 0, 1) => Area(35),
            (0, 1 | 2, 0) | (16, 0, 2) => EstateDoor,
            (0, 2, 1) | (29, 2, 0) => Area(49),
            (1 | 2, 0, 0) | (5, 0, 2) => Area(42),
            (2, 0, 1) | (4 | 5 | 7, 0, 0) => Area(40),
            (3, 0, 0) => Area(50),
            (3, 0, 1) | (3, 1, 2) => Area(51),
            (3, 0, 2) | (3, 1, 0) | (3, 2, 1) => Stage3Ledge,
            (3, 2, 0) => Stage3Box,
            (4, 1, 0) => Area(0),
            (4, 1, 1) => Area(43),
            (4, 1, 2) => Area(44),
            (5, 0, 1) => Area(41),
            (5, 1, 0) | (7, 1, 2) | (16 | 29, 0, 0) | (30, 1 | 2, 0) => Area(46),
            (5, 2, 0) => Area(48),
            (6, 0, 0) => Stage6Floor,
            (6, 1, 1) => Stage6Boxes,
            (6, 2, 1) | (16, 0, 1) | (29, 0 | 1, 1) => Area(47),
            (17, 0, 0) => BonusDoor,
            (26, 0, 0) => Area(1),
            (26, 0, 1) | (26, 1 | 2, 0) => Area(2),
            _ => return None,
        })
    }

    fn consume(&mut self, mask: u16, action: Trigger) -> Trigger {
        if self.flags & mask == 0 {
            return Wait;
        }
        self.flags &= !mask;
        action
    }

    fn countdown(&mut self) -> Trigger {
        if self.delay == 0 {
            self.delay = -1;
            Fade
        } else {
            self.delay = self.delay.wrapping_sub(1);
            Wait
        }
    }

    pub(super) fn trigger(&mut self, zones: &Triggers) -> Trigger {
        let entered = self
            .region()
            .is_some_and(|region| region.contains(self, zones));
        let signal = self.flags;
        match (self.stage, self.layout, self.index) {
            (0 | 2 | 3, 0, 0) | (4, 1, 0) | (26, _, 0) if entered => Immediate,
            (0, 1, 1) | (4, 1, 3) | (6, 0, 1) | (6, 1 | 2, 0) => self.consume(1, Fade),
            (0, 1, 3) | (6, 0, 2) => self.consume(2, Fade),
            (0, 1, 2) => {
                if self.delay == -1 {
                    self.delay = if self.pal != 0 { 250 } else { 300 };
                    Wait
                } else {
                    self.countdown()
                }
            }
            (0, 2, 1) if signal & 0x2000 != 0 => Fade,
            // Tesshu falls through to later signals if the earlier one is absent.
            (0, 2, 2) if signal & 1 != 0 => self.consume(1, Fade),
            (0, 2, 2 | 3) if signal & 2 != 0 => self.consume(2, Fade),
            (0, 2, 2..=4) => self.consume(0x100, Immediate),
            (1, 0, _) if self.area != 42 => {
                self.consume(if signal & 0x20 != 0 { 0x20 } else { 0x40 }, Immediate)
            }
            (1, 1, _) => self.consume(0x20, Immediate),
            (2, 0, 1) => {
                if (entered || signal & 0x400 != 0) && self.pending == 0 {
                    self.flags |= 0x10;
                    Fade
                } else {
                    Wait
                }
            }
            (2, 0, 2) | (2, 1 | 2, 0) if signal & 0x100 != 0 => Immediate,
            (2, 2, 1) | (4, 0, 1) if signal & 1 != 0 => Immediate,
            (3, 0 | 1, _) if entered => Fade,
            (3, 0, 2) if self.area == 52 => Wait,
            (3, 0, 3) if signal == 0 && self.delay == -1 => {
                self.delay = 480;
                Wait
            }
            (3, 1, 1) if signal & 2 != 0 && self.delay == -1 => {
                self.delay = 480;
                self.effects |= RESET_LOCKS;
                Wait
            }
            (3, 1, 2) => Wait,
            (3, 0 | 1, _) if self.delay >= 0 => self.countdown(),
            (4, 0, 0) if entered => {
                self.flags = 0;
                Fade
            }
            (4, 0, 2) if signal & 2 != 0 => Immediate,
            (5, 0, _) if matches!(self.area, 40 | 41) => {
                if entered {
                    Immediate
                } else {
                    Wait
                }
            }
            (5, 0, _) => {
                if entered {
                    self.transition = if self.pal != 0 { 25 } else { 30 };
                }
                if signal & 0x40 != 0 { Immediate } else { Wait }
            }
            (5, 1, 0) if !gate(signal, 2) => Wait,
            (7, 0, i) if i != 0 => self.consume(2, Fade),
            (7, 1, 2) => {
                if self.swaps == 0 {
                    self.effects |= ENABLE_CLEAR;
                    self.swaps = 1;
                }
                if entered && self.cutscene == 0 {
                    self.effects |= DISABLE_CLEAR;
                    Fade
                } else {
                    Wait
                }
            }
            (7, 1, 1 | 3)
                if !matches!(self.area, 45 | 46)
                    && signal & (if self.index == 1 { 2 } else { 4 }) != 0 =>
            {
                Fade
            }
            (8 | 9, 0 | 1, 0) => self.consume(0x200, Immediate),
            (8 | 9, 0 | 1, 1) => self.consume(1, Fade),
            (9, 0, 2) => self.consume(2, Fade),
            (9, 0, 3) => self.consume(4, Fade),
            (9, 0, _) | (9, 1, 2) => self.consume(0x100, Fade),
            (9, 1, _) if signal & 0x100 == 0 && self.state == 2 => {
                self.flags |= 0x100;
                Immediate
            }
            (16, 0, 3) | (17, 0, 1) if signal & 1 != 0 => Fade,
            (29, 1, 0) | (30, 0, 0) => {
                self.flags &= !1;
                Immediate
            }
            (29 | 30, _, _) if entered => {
                self.flags &= !1;
                Fade
            }
            (29, 0 | 1, 2) | (29, 2, 1) | (30, 1 | 2, 1) => self.consume(1, Fade),
            _ if entered => Fade,
            _ => Wait,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tesshu_consumes_only_the_first_pending_signal() {
        let zones = Triggers::default();
        let mut event = Context {
            layout: 2,
            index: 2,
            flags: 0x103,
            ..Default::default()
        };
        assert_eq!(event.trigger(&zones), Fade);
        assert_eq!(event.flags, 0x102);
        assert_eq!(event.trigger(&zones), Fade);
        assert_eq!(event.flags, 0x100);
        assert_eq!(event.trigger(&zones), Immediate);
        assert_eq!(event.flags, 0);
    }

    #[test]
    fn entering_the_low_side_of_the_ledge_pauses_the_countdown() {
        let zones = Triggers::default();
        let mut event = Context {
            stage: 3,
            index: 2,
            area: 52,
            position: [0., -501., 0.],
            delay: 1,
            ..Default::default()
        };
        assert_eq!(event.trigger(&zones), Wait);
        assert_eq!(event.delay, 1);
        event.area = 0;
        assert_eq!(event.trigger(&zones), Wait);
        assert_eq!(event.delay, 0);
        assert_eq!(event.trigger(&zones), Fade);
        assert_eq!(event.delay, -1);
    }

    #[test]
    fn clear_task_is_enabled_even_if_ayame_is_still_in_a_cutscene() {
        let zones = Triggers::default();
        let mut event = Context {
            stage: 7,
            layout: 1,
            index: 2,
            area: 46,
            cutscene: 1,
            ..Default::default()
        };
        assert_eq!(event.trigger(&zones), Wait);
        assert_eq!(event.effects, ENABLE_CLEAR);
        event.cutscene = 0;
        event.effects = 0;
        assert_eq!(event.trigger(&zones), Fade);
        assert_eq!(event.effects, DISABLE_CLEAR);
    }
}
