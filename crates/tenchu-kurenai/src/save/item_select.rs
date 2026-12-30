//! ItemSelectMake and iselMain with the select scene resident.
use super::{CarryError, Loadout};
use crate::{
    game::Fade,
    input::{CIRCLE, CROSS, DOWN, LEFT, Port, RIGHT, START, TRIANGLE, UP},
    math::wrap,
    random::Random,
};
use std::f32::consts::PI;
use tenchu_assets::{
    Result,
    kurenai::{items::BASE, save::ItemMenu},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemChoice {
    MissionSelect,
    Play,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Strip {
    pub scale: f32,
    pub speed: i32,
    pub alpha: u8,
    pub(crate) v: u16,
    age: i32,
    duration: i32,
}

impl Strip {
    fn start(&mut self, random: &mut Random, timer: &mut impl FnMut() -> u16) {
        self.scale = random.fraction(timer()) + 0.5;
        self.speed = random.integer(4, timer()) - 1;
        self.duration = random.integer(135, timer()) + 45;
        self.age = 0;
        self.alpha = 0;
    }

    fn tick(&mut self, odd: bool, random: &mut Random, timer: &mut impl FnMut() -> u16) {
        let delta = (128 / self.duration) as u8;
        self.alpha = if self.age <= self.duration / 2 {
            self.alpha.wrapping_add(delta)
        } else {
            self.alpha.wrapping_sub(delta)
        };
        self.age += 1;
        if self.age >= self.duration {
            self.start(random, timer);
        }
        if odd {
            self.v = if self.speed > 0 {
                let v = self.v + self.speed as u16;
                if v >= 512 { 0 } else { v }
            } else if self.v == 0 {
                512
            } else {
                self.v - 1
            };
        }
        if self.scale < 1.2 {
            self.scale -= 0.002;
        }
    }
}

/// The game submits the cursor at the preceding selection, and advances
/// strip animation and the pulse only after submitting the frame.
pub(crate) struct Frame {
    pub strips: [Strip; 16],
    pub angle: f32,
    pub pulse: u8,
    pub cursor: u8,
    pub wave: [f32; 2],
}

pub struct ItemSelect {
    pub loadout: Loadout,
    pub cursor: usize,
    pub item: u8,
    pub stock: [i8; 36],
    pub unlocked: [bool; 36],
    pub pulse: u8,
    pub error: Option<CarryError>,
    pub error_ticks: u8,
    pub fade: Fade,
    pub strips: [Strip; 16],
    pub title_alpha: [u8; 2],
    pub cursor_angle: f32,
    pub sounds: Vec<u8>,
    pub(crate) step: u8,
    pub(crate) frame: Option<Frame>,
    previous_item: u8,
    wave: [f32; 2],
    ticks: u32,
    read: u8,
    repeat: u8,
    choice: ItemChoice,
}

impl ItemSelect {
    pub fn new(loadout: Loadout) -> Self {
        Self {
            // Scene 6 reads both gtex_tbl and isel_tex_tbl0. Step 1
            // starts the fade on the last poll.
            read: crate::menu::scene_read_fields(6 + 11) - 1,
            ..Self::resident(loadout)
        }
    }

    /// Local bag exchanges keep the same scene resident.
    pub(crate) fn resident(loadout: Loadout) -> Self {
        Self {
            read: 0,
            loadout,
            cursor: 31,
            item: 1,
            stock: [0; 36],
            unlocked: [false; 36],
            pulse: 0,
            error: None,
            error_ticks: 0,
            fade: Fade::default(),
            strips: [Strip::default(); 16],
            title_alpha: [0; 2],
            cursor_angle: 0.,
            sounds: Vec::new(),
            step: 0,
            frame: None,
            previous_item: 0,
            wave: [0., PI],
            ticks: 0,
            repeat: 0,
            choice: ItemChoice::MissionSelect,
        }
    }

    pub fn active(&self) -> bool {
        self.step == 100
    }

    /// Follow one column of the cursor table through locked or unused cells.
    fn follow(
        &self,
        links: &[[u8; 4]; 36],
        status: &[u8; 36],
        column: usize,
        fallback: bool,
    ) -> Option<usize> {
        let mut seen = 0u64;
        let mut cell = links[self.cursor][column] as usize;
        while seen & (1 << cell) == 0 && cell != self.cursor {
            if status[cell] != 255 && self.unlocked[cell] {
                return Some(cell);
            }
            seen |= 1 << cell;
            cell = links[cell][column] as usize;
            if fallback && cell == self.cursor {
                return Some(cell);
            }
        }
        None
    }

    fn move_cursor(&mut self, menu: &ItemMenu, buttons: u16) {
        let hero = self.loadout.hero as usize;
        let status = &menu.status[hero];
        let diagonal = [UP | RIGHT, DOWN | RIGHT, DOWN | LEFT, UP | LEFT]
            .iter()
            .rposition(|&mask| buttons & mask == mask);
        let (links, column) = if let Some(i) = diagonal {
            (&menu.diagonal, i)
        } else {
            (
                &menu.links,
                [UP, DOWN, LEFT, RIGHT]
                    .iter()
                    .position(|&mask| buttons & mask != 0)
                    .unwrap_or(0),
            )
        };
        let mut next = self.follow(links, status, column, false);
        if next.is_none() && diagonal.is_none() {
            next = self.follow(&menu.fallback, status, column, true);
        }
        if next.is_none() {
            next = self.follow(&menu.fallback, status, 3, true);
        }
        self.cursor = next.unwrap_or(links[self.cursor][column] as usize);
        self.item = next.map_or(0, |i| menu.cells[hero][i]);
    }

    fn commands(&mut self, menu: &ItemMenu, flags: &mut u32) -> Result<()> {
        let cells = &menu.cells[self.loadout.hero as usize];
        if *flags & 0x20 != 0 {
            self.unlocked.fill(true);
            for (stock, &item) in self.stock.iter_mut().zip(cells) {
                if *stock < 0 {
                    *stock = 0;
                    if item != 0 {
                        self.loadout.rack.add(item.into(), 0)?;
                    }
                }
            }
            *flags &= !0x20;
        }
        if *flags & 0x40 != 0 {
            for (cell, &item) in cells.iter().enumerate() {
                if self.unlocked[cell] {
                    let max = menu.limits[item as usize][1] as i8;
                    self.stock[cell] = self.stock[cell].wrapping_add(10).min(max);
                    if item != 0 {
                        self.loadout.rack.add(item.into(), 10)?;
                    }
                }
            }
            *flags &= !0x40;
        }
        self.loadout.unlimited = *flags & 0x80 != 0;
        if self.loadout.unlimited {
            self.loadout.remaining = 0x7ff8;
        }
        Ok(())
    }

    fn select(&mut self, menu: &ItemMenu, port: &Port, partner: Option<&Port>) {
        // iselMain tests fresh presses. Only tnItemCsrMove consults the
        // six-field rings. On the shared bag, resolve each independently
        // so an old press on one pad cannot swallow a new one on the other.
        const DIRECTIONS: u16 = UP | DOWN | LEFT | RIGHT;
        if self.repeat > 0 {
            self.repeat += 1;
        }
        if self.repeat >= 5 {
            self.repeat = 0;
            let directions = |p: &Port| (p.digital.buffered | p.analog.buffered) & DIRECTIONS;
            let buttons = partner
                .map(directions)
                .filter(|&mask| mask != 0)
                .unwrap_or_else(|| directions(port));
            self.move_cursor(menu, buttons);
        }
        let command = |p: &Port| {
            (p.digital.pressed & (CIRCLE | CROSS | TRIANGLE | START | DIRECTIONS))
                | (p.analog.pressed & DIRECTIONS)
        };
        let pressed = partner
            .map(command)
            .filter(|&mask| mask != 0)
            .unwrap_or_else(|| command(port));
        if pressed & DIRECTIONS != 0 {
            self.repeat = self.repeat.max(1);
            self.sounds.push(21);
            self.error_ticks = 0;
        } else if pressed & START != 0 {
            self.sounds.push(22);
            self.choice = ItemChoice::Play;
            self.step = 200;
            return;
        } else if pressed & TRIANGLE != 0 {
            self.sounds.push(23);
            self.choice = ItemChoice::MissionSelect;
            self.step = 200;
        }
        if self.item == 0 || menu.status[self.loadout.hero as usize][self.cursor] != 1 {
            return;
        }
        let code = BASE + i16::from(self.item);
        if pressed & CIRCLE != 0 {
            match self.loadout.take(menu, code) {
                Ok(()) => {
                    self.stock[self.cursor] -= 1;
                    self.pulse = 20;
                    self.sounds.push(30);
                }
                Err(error) => {
                    if error != CarryError::Unavailable {
                        self.error = Some(error);
                        self.error_ticks = 80;
                    }
                    self.sounds.push(24);
                }
            }
        } else if pressed & CROSS != 0 {
            if self.loadout.put_back(code) {
                self.stock[self.cursor] += 1;
                self.sounds.push(23);
            }
            self.error_ticks = 0;
        }
    }

    pub fn tick(
        &mut self,
        menu: &ItemMenu,
        port: &Port,
        flags: &mut u32,
        random: &mut Random,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<Option<ItemChoice>> {
        let (choice, draw) = self.advance(menu, port, None, flags, random, timer)?;
        if draw {
            self.animate(menu, random, timer);
        }
        Ok(choice)
    }

    pub(crate) fn advance(
        &mut self,
        menu: &ItemMenu,
        port: &Port,
        partner: Option<&Port>,
        flags: &mut u32,
        random: &mut Random,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<(Option<ItemChoice>, bool)> {
        self.sounds.clear();
        self.ticks = self.ticks.wrapping_add(1);
        // At fade completion iselMain hands its task to tnTaskItemReset.
        if self.step < 202 {
            self.commands(menu, flags)?;
        }
        let mut draw = false;
        match self.step {
            0 => self.step = 1,
            1 if self.read != 0 => self.read -= 1,
            1 => {
                self.fade.start(60, 0x20000000, 0);
                self.step = 2;
            }
            2 => {
                for (i, &id) in menu.cells[self.loadout.hero as usize].iter().enumerate() {
                    self.stock[i] =
                        self.loadout
                            .rack
                            .get(id.into())
                            .ok_or("Invalid Kurenai menu item")? as i8;
                    self.unlocked[i] |= self.stock[i] >= 0;
                }
                self.step = 4;
            }
            4 => self.step = 11,
            11 => {
                for strip in &mut self.strips {
                    strip.start(random, timer);
                }
                self.step = 12;
            }
            12 => self.step = 13,
            13 => self.step = 100,
            100 => {
                draw = true;
                self.select(menu, port, partner);
            }
            200 | 201 => {
                if self.step == 200 {
                    self.fade.start(60, 0x40000000, 0);
                    self.step = 201;
                }
                draw = true;
                if self.fade.finished() {
                    self.step = 202;
                }
            }
            202 => self.step = 203,
            _ => return Ok((Some(self.choice), false)),
        }
        self.fade.tick(false);
        Ok((None, draw))
    }

    pub(crate) fn animate(
        &mut self,
        menu: &ItemMenu,
        random: &mut Random,
        timer: &mut impl FnMut() -> u16,
    ) {
        for alpha in &mut self.title_alpha {
            *alpha = random.integer(24, timer()) as u8 + 56;
        }
        self.frame = Some(Frame {
            strips: self.strips,
            angle: self.cursor_angle,
            pulse: self.pulse,
            cursor: self.previous_item,
            wave: self.wave,
        });
        if self.item != 0
            && menu.status[self.loadout.hero as usize][self.cursor] == 1
            && self.unlocked[self.cursor]
        {
            self.previous_item = self.item;
        }
        for angle in &mut self.wave {
            *angle = wrap(PI / 90. + *angle);
        }
        self.pulse = self.pulse.saturating_sub(1);
        self.cursor_angle = wrap(self.cursor_angle + PI * (8. / 180.));
        for strip in &mut self.strips {
            strip.tick(self.ticks & 1 != 0, random, timer);
        }
        if self.error_ticks == 0 {
            self.error = None;
        } else {
            self.error_ticks -= 1;
        }
    }
}
