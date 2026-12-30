//! MapManTutorialCtrl and the STG50 lesson tasks. The 7000 and 23000
//! priority tasks run after the stage controller, even without a renderer.
mod display;
mod leaves;
mod lessons;
use crate::{
    audio::Event,
    coop::Partner,
    enemy::Roster,
    game::{Exit, Request, Screen},
    hud::Hud,
    input::{CIRCLE, CROSS, DOWN, Port, START, UP},
    mission::Mission,
    player::{Player, Resources, Warp},
    projection::Projection,
    save::Progress,
    streaming::Streaming,
};
use tenchu_assets::{
    Result,
    kurenai::{tutorial::Tables, ui::Quad},
};

pub(crate) struct Tick<'a> {
    pub m: &'a mut Mission,
    pub player: &'a mut Player,
    pub partner: Option<&'a mut Partner>,
    pub roster: &'a mut Roster,
    pub data: &'a Resources,
    pub streaming: &'a mut Streaming,
    pub port: &'a Port,
    pub hud: &'a mut Hud,
    pub maps: &'a mut [Option<Box<crate::minimap::Map>>; 2],
    pub projection: Projection,
}

impl Tick<'_> {
    fn each(&mut self, mut run: impl FnMut(&mut Mission, &mut Player, &Resources, &mut Hud)) {
        run(self.m, self.player, self.data, self.hud);
        if let Some(other) = &mut self.partner {
            other.selected(self.m, |p, m| run(m, &mut p.player, &p.data, &mut p.hud));
        }
    }
}

fn can_shift(m: &Mission, p: &Player, partner: Option<&Partner>) -> bool {
    m.game.cutscene_shift(&p.actor) == 1
        && partner.is_none_or(|p| !p.visible || m.game.cutscene_shift(&p.player.actor) == 1)
}

const SELECTOR: u16 = 1;
const EXPLAIN: u16 = 2;
const PLAY: u16 = 4;
const EXIT: u16 = 8;
const REWARD: u16 = 0x10;
const MUSIC: u16 = 0x200;
const REPLACING: u16 = 0x400;
const CLEANUP: u16 = 0x800;
const SETUP: u16 = 0x1000;
const NEXT_LINE: u16 = 0x2000;
const TRANSITION: u16 = 0x4000;
const LOADING: u16 = 0x8000;

#[derive(serde::Serialize)]
pub struct Tutorial {
    #[serde(skip)]
    tables: Tables,
    progress: Progress,
    save_required: bool,
    status: u16,
    state: u8,
    lesson: usize,
    lesson_state: u8,
    first_menu: bool,
    offsets: [f32; 4],
    menu_timer: usize,
    leaves: Option<leaves::Leaves>,
    reading: bool,
    page: usize,
    texture: usize,
    line: usize,
    lines: Vec<display::Line>,
    pulse_falling: bool,
    pulse_alpha: i16,
    sensor_status: i16,
    marker_bounce: f32,
    marker_alpha: u8,
    hit_position: glam::Vec3,
    effect_timer: u8,
    show_hud: bool,
    quads: Vec<Quad>,
}

#[derive(serde::Deserialize)]
pub(crate) struct TutorialSnapshot {
    progress: Progress,
    save_required: bool,
    status: u16,
    state: u8,
    pub(crate) lesson: usize,
    lesson_state: u8,
    first_menu: bool,
    offsets: [f32; 4],
    menu_timer: usize,
    leaves: Option<leaves::Leaves>,
    reading: bool,
    page: usize,
    texture: usize,
    line: usize,
    lines: Vec<display::Line>,
    pulse_falling: bool,
    pulse_alpha: i16,
    sensor_status: i16,
    marker_bounce: f32,
    marker_alpha: u8,
    hit_position: glam::Vec3,
    effect_timer: u8,
    show_hud: bool,
    quads: Vec<Quad>,
}

impl Tutorial {
    pub(crate) fn restore(&mut self, state: TutorialSnapshot) {
        self.progress = state.progress;
        self.save_required = state.save_required;
        self.status = state.status;
        self.state = state.state;
        self.lesson = state.lesson;
        self.lesson_state = state.lesson_state;
        self.first_menu = state.first_menu;
        self.offsets = state.offsets;
        self.menu_timer = state.menu_timer;
        self.leaves = state.leaves;
        self.reading = state.reading;
        self.page = state.page;
        self.texture = state.texture;
        self.line = state.line;
        self.lines = state.lines;
        self.pulse_falling = state.pulse_falling;
        self.pulse_alpha = state.pulse_alpha;
        self.sensor_status = state.sensor_status;
        self.marker_bounce = state.marker_bounce;
        self.marker_alpha = state.marker_alpha;
        self.hit_position = state.hit_position;
        self.effect_timer = state.effect_timer;
        self.show_hud = state.show_hud;
        self.quads = state.quads;
    }
}

impl Tutorial {
    pub(crate) fn new(tables: Tables) -> Self {
        Self {
            tables,
            progress: Progress::default(),
            save_required: false,
            status: SELECTOR,
            state: 0,
            lesson: 0,
            lesson_state: 0,
            first_menu: true,
            offsets: [0.; 4],
            menu_timer: 0,
            leaves: None,
            reading: false,
            page: 0,
            texture: 0,
            line: 0,
            lines: Vec::new(),
            pulse_falling: false,
            pulse_alpha: 0,
            sensor_status: 1,
            marker_bounce: 0.,
            marker_alpha: 0,
            hit_position: glam::Vec3::ZERO,
            effect_timer: 0,
            show_hud: false,
            quads: Vec::new(),
        }
    }

    pub fn configure(&mut self, progress: &Progress) {
        self.progress.clone_from(progress);
        self.save_required = false;
    }

    /// Keep the course's completion flags and pending card request on a
    /// retry. Lesson actors, prompts and the selector start over.
    pub fn retry_from(&mut self, previous: &Self) {
        self.progress.clone_from(&previous.progress);
        self.save_required = previous.save_required;
    }

    /// Copy only the tutorial completion and reward fields back to the card.
    /// CheckTutorialSaveFlag reflects new lessons, not receipt of Utusemi.
    pub fn apply(&self, progress: &mut Progress) -> bool {
        progress.tutorial = self.progress.tutorial;
        for (target, source) in progress
            .characters
            .iter_mut()
            .zip(&self.progress.characters)
        {
            target.stock[36] = source.stock[36];
        }
        self.save_required
    }

    pub fn finished(&self) -> bool {
        self.status & EXIT != 0 && self.state == 3
    }

    pub fn playing(&self) -> bool {
        self.status & PLAY != 0 && self.state == 2
    }

    pub(crate) fn in_area(&self) -> bool {
        self.status & PLAY != 0 && matches!(self.state, 2 | 3)
    }

    pub(crate) fn guide(&self) -> Option<crate::menu::Guide> {
        use crate::menu::Guide;
        let name = [
            "Basic controls",
            "Special movement",
            "Ninja tools",
            "Stealth kills",
            "Combat",
            "Camera",
            "Swimming",
            "Other techniques",
        ][self.lesson];
        let number = self.lesson + 1;
        if self.status & SELECTOR != 0 {
            return match self.state {
                6 => Some(Guide::new(
                    "Resurrection unlocked for both ninjas",
                    &["Cross  Continue"],
                )),
                10 => {
                    let done = if self.progress.tutorial[self.lesson] == 1 {
                        "   /   Complete"
                    } else {
                        ""
                    };
                    Some(Guide::new(
                        format!("Lesson {number}   /   {name}{done}"),
                        &[
                            "Up / Down  Choose",
                            "Circle  Instructions",
                            "Cross  Leave training",
                        ],
                    ))
                }
                _ => None,
            };
        }
        if self.status & EXPLAIN != 0 && self.state == 2 {
            let pages = self.tables.lessons[self.lesson].pages;
            let current = self.page + 1;
            let controls: &[&str] = if current == pages {
                &["Circle  Practice", "Cross  Back", "Start  Practice"]
            } else {
                &["Circle  Next page", "Cross  Back", "Start  Practice"]
            };
            return Some(Guide::new(
                format!("{name}   /   Page {current} of {pages}"),
                controls,
            ));
        }
        None
    }

    pub fn lesson(&self) -> usize {
        self.lesson
    }

    pub fn quads(&self) -> &[Quad] {
        &self.quads
    }

    pub(crate) fn map_visible(&self) -> bool {
        self.status & PLAY != 0 && self.lesson == 7
    }

    pub(crate) fn show_hud(&self) -> bool {
        self.show_hud
    }

    pub(crate) fn sensor(&self, m: &mut Mission, partner: Option<&mut Partner>) {
        if self.sensor_status != 1 {
            m.master.status = self.sensor_status;
            m.master.distance = 1000.;
            // Both cockpits read the lesson's simulated range. The second
            // swaps in its own distance immediately before its sensor tick.
            if let Some(p) = partner {
                p.enemy_distance = m.master.distance;
            }
        }
    }

    pub(crate) fn tick(&mut self, mut tick: Tick, timer: &mut impl FnMut() -> u16) -> Result<()> {
        self.quads.clear();
        tick.m.game.hidden = false;
        if self.status & MUSIC == 0 {
            self.status |= MUSIC;
            tick.m.game.requests.push(Request::LoopMusic(26));
        }
        if self.status & SELECTOR != 0 {
            self.selector(&mut tick);
        } else if self.status & EXPLAIN != 0 {
            self.explanation(&mut tick);
        } else if self.status & PLAY != 0 {
            self.play(&mut tick, timer)?;
        } else {
            self.show_hud = false;
            if self.state == 0 {
                self.offsets = [0.; 4];
                tick.m.game.fade.start(15, 0x20000000, 0);
                tick.m.game.screen = Screen::Leaving(Exit::TutorialSelect);
                self.state = 3;
            }
            self.background();
            self.title();
        }
        if self.status & TRANSITION != 0 {
            self.status &= !TRANSITION;
            self.state = 0;
            tick.m.particles.kill_practice_blood();
            tick.m.items.delete_timer = 10;
            tick.each(|m, p, _, hud| {
                hud.scrolls.kill();
                m.selection.acquired.clear();
                hud.reset_enemies(m);
                p.release_lock_button();
            });
            self.sensor_status = 1;
            if self.status & SELECTOR != 0 && self.progress.tutorial_reward() {
                self.status |= REWARD;
            }
        }
        Ok(())
    }

    pub(crate) fn late(
        &mut self,
        m: &mut Mission,
        player: &Player,
        partner: Option<&Partner>,
        timer: &mut impl FnMut() -> u16,
    ) {
        self.scroll(can_shift(m, player, partner), m.game.paused);
        if let Some(leaves) = &mut self.leaves {
            leaves.tick(&mut m.random, timer, &mut self.quads);
        }
    }

    fn selector(&mut self, tick: &mut Tick) {
        let m = &mut *tick.m;
        let buttons = tick.port.digital.pressed;
        let mut title = true;
        let mut reward = false;
        if self.state == 0 {
            m.map_control(true);
            m.game.fade.start(15, 0x20000000, 0);
            m.game.judgment = 0;
            if self.first_menu {
                self.first_menu = false;
                self.offsets = [-255., 256., -640., 640.];
                self.menu_timer = 0;
            } else {
                self.offsets = [0.; 4];
                self.menu_timer = 30;
            }
            self.state = 1;
        }
        if self.state == 5 {
            self.status &= !REWARD;
            m.game.sound(Event::Voice(20, 2));
            m.game.fade.start(15, 0x20000001, 0xffffff);
            self.state = 6;
        }
        match self.state {
            1 => {
                title = false;
                self.menu_timer += 1;
                self.offsets[0] = (self.offsets[0] + 12.8).min(0.);
                self.offsets[1] = (self.offsets[1] - 12.8).max(0.);
                if self.menu_timer > 20 {
                    self.offsets[2] += 640. / 12.;
                    self.offsets[3] -= 640. / 12.;
                    if self.offsets[2] > 0. {
                        self.offsets[2..].fill(0.);
                        self.state = if self.status & REWARD != 0 { 5 } else { 10 };
                        self.leaves = Some(Default::default());
                    }
                }
            }
            6 => {
                title = false;
                reward = true;
                if buttons & CROSS != 0 {
                    m.game.sound(Event::Voice(3, 2));
                    self.state = 10;
                }
            }
            10 => {
                self.offsets = [0.; 4];
                if !m.game.paused {
                    if buttons & CIRCLE != 0 {
                        m.game.fade.start(15, 0x40000000, 0);
                        m.game.sound(Event::Voice(22, 2));
                        self.state = 11;
                    } else if buttons & CROSS != 0 {
                        self.status = TRANSITION | MUSIC | EXIT;
                        m.game.sound(Event::Voice(3, 2));
                    } else {
                        if tick.port.menu_repeat & DOWN != 0 && self.lesson < 7 {
                            self.lesson += 1;
                            m.game.sound(Event::Voice(21, 2));
                        }
                        if tick.port.menu_repeat & UP != 0 && self.lesson != 0 {
                            self.lesson -= 1;
                            m.game.sound(Event::Voice(21, 2));
                        }
                    }
                }
            }
            _ if m.game.fade.finished() => self.status = TRANSITION | MUSIC | EXPLAIN,
            _ => (),
        }
        self.show_hud = false;
        self.background();
        if reward {
            self.tile(2, 40);
            self.tile(2, 41);
        }
        if title {
            self.title();
        }
    }

    fn explanation(&mut self, tick: &mut Tick) {
        let g = &mut tick.m.game;
        let lesson = self.tables.lessons[self.lesson];
        if self.state == 0 {
            self.texture = 0;
            self.page = 0;
            self.reading = false;
            self.status |= LOADING;
            self.state = 1;
        }
        match self.state {
            1 => {
                // Keep submission and completion as separate task invocations
                // even when every EXTRA.BIN image is already resident.
                self.reading = !self.reading;
                if self.reading {
                    return;
                }
                if self.texture < lesson.pages {
                    self.texture += 1;
                    return;
                }
                g.fade.start(15, 0x20000000, 0);
                self.state = 2;
            }
            2 if !g.paused => {
                let buttons = tick.port.digital.pressed;
                if buttons & START != 0 {
                    g.fade.start(15, 0x40000000, 0);
                    self.state = 3;
                    g.sound(Event::Voice(22, 2));
                } else if buttons & CIRCLE != 0 {
                    self.page += 1;
                    if self.page >= lesson.pages {
                        self.page -= 1;
                        self.texture = lesson.pages;
                        g.fade.start(15, 0x40000000, 0);
                        self.state = 3;
                    }
                    g.sound(Event::Voice(21, 2));
                } else if buttons & CROSS != 0 {
                    g.sound(Event::Voice(3, 2));
                    if self.page == 0 {
                        g.fade.start(15, 0x40000000, 0);
                        self.state = 4;
                    } else {
                        self.page -= 1;
                    }
                }
            }
            3 | 4 if g.fade.finished() => {
                self.leaves = None;
                tick.m.items.delete_timer = 10;
                self.status = TRANSITION | MUSIC | if self.state == 4 { SELECTOR } else { PLAY };
            }
            _ => (),
        }
        self.background();
        self.lesson_page();
    }

    fn play(&mut self, tick: &mut Tick, timer: &mut impl FnMut() -> u16) -> Result<()> {
        let lesson = self.tables.lessons[self.lesson];
        match self.state {
            0 => {
                self.status |= LOADING | SETUP;
                tick.each(|m, p, _, hud| {
                    p.actor.abilities = 0;
                    hud.reset_enemies(m);
                });
                self.sensor_status = 1;
                self.show_hud = true;
                self.page = self.texture;
                self.texture = 0;
                self.line = 0;
                self.lesson_state = 0;
                self.pulse_alpha = 0;
                tick.m.game.judgment = self.lesson as i16 + 1;
                tick.streaming
                    .tutorial_area(lesson.area, tick.data, tick.player, tick.m)?;
                self.state = 1;
            }
            1 if tick.m.game.stage_read_status == 1 && self.status & SETUP == 0 => {
                tick.m.map_control(false);
                tick.m.game.fade.start(15, 0x20000000, 0);
                self.status = (self.status & !LOADING) | NEXT_LINE;
                self.pulse_falling = true;
                tick.m.particles.kill_practice_blood();
                self.state = 2;
            }
            2 => {
                let shift = can_shift(tick.m, tick.player, tick.partner.as_deref());
                if shift && self.status & REPLACING == 0 && tick.port.digital.pressed & START != 0 {
                    tick.m.game.sound(Event::Voice(23, 2));
                    tick.m.game.fade.start(15, 0x40000000, 0);
                    tick.each(|_, _, _, hud| hud.scrolls.kill());
                    for map in tick.maps.iter_mut().flatten() {
                        map.close();
                    }
                    tick.m.map_control(true);
                    self.state = 3;
                } else {
                    if shift {
                        self.prompt();
                    }
                    if self.status & NEXT_LINE != 0 {
                        self.status &= !NEXT_LINE;
                        self.lines
                            .push(display::Line::new(lesson.first + self.page, self.line));
                        self.line = (self.line + 1) % lesson.lines;
                    }
                }
            }
            3 if tick.m.game.fade.finished() => {
                let start = tick.streaming.plan.routes[0].warp;
                tick.player.warp(tick.data, tick.m, start, Warp::Neutral)?;
                tick.each(|_, p, _, _| p.camera_action = 0);
                tick.m.game.sound(Event::Off(0));
                self.save_required |= self.progress.complete_lesson(self.lesson);
                self.status |= CLEANUP;
                self.state = 4;
            }
            4 if self.status & CLEANUP == 0 => {
                self.status = TRANSITION | MUSIC | SELECTOR;
                return Ok(());
            }
            _ => (),
        }
        self.lesson_tick(tick, timer)
    }
}
