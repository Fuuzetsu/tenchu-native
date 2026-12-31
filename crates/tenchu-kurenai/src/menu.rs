//! Front-end updates with resident textures. The host clocks and presents these
//! separately, including any requested sound or movie.
mod card;
pub use card::{CardReply, CardRequest};
mod english;
mod gallery;
mod guide;
pub use english::Label;
pub(crate) use english::pause_text;
pub use guide::{Guide, stage_label};
mod items;
mod loading;
pub use loading::Loading;
mod missions;
mod mist;
mod options;
mod players;
pub(crate) mod preview;
pub use preview::{Preview, PreviewActor};
mod round;
pub use round::SURVIVAL_STAGES;
mod title;
use crate::{
    game::Fade,
    input::{Context, Port},
    mission::GameMode,
    motion::Model,
    projection::Projection,
    random::Random,
    save::{ItemChoice, ItemSelect, Loadout, Save},
};
use missions::Missions;
use options::{Options, Outcome};
use players::Players;
use round::RoundSelector;
use tenchu_assets::Result;
use tenchu_assets::kurenai::{
    menu::{Art, Screen, Sprite},
    player::Hero,
    save::Tables,
    ui::{Blend, Quad},
};
pub use title::{Choice, Title};

/// From sceneFileRead to the ready poll. The loader at priority 4096
/// starts next field, then submits and finishes each sheet separately.
/// The completed table and the two final callbacks take one field each.
pub(crate) const fn scene_read_fields(sheets: u8) -> u8 {
    2 * sheets + 3
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Event {
    Music { id: u8, repeat: bool },
    StopMusic,
    PlayerBank(u8),
    AbilityVoice(u8),
    StopVoice,
    Sound(u16, u8),
    Vibration(i16, i16, i32),
    MaxMusicVolume,
    AutoSound(u16),
    SetSoundOption,
}

pub struct Tick<'a> {
    pub save: &'a mut Save,
    pub music: crate::audio::Status,
    pub tables: &'a Tables,
    pub art: &'a Art,
    pub port: &'a Port,
    pub flags: &'a mut u32,
    pub random: &'a mut Random,
    pub timer: &'a mut dyn FnMut() -> u16,
    pub events: &'a mut Vec<Event>,
}

impl Tick<'_> {
    fn sound(&mut self, id: u16) {
        self.events.push(Event::Sound(id, 2));
    }

    fn fraction(&mut self) -> f32 {
        self.random.fraction((self.timer)())
    }

    fn integer(&mut self, n: i32) -> i32 {
        self.random.integer(n, (self.timer)())
    }
}

fn region(mut q: Quad, [l, t, r, b]: [f32; 4]) -> Quad {
    q.uv = [[l, t], [r, t], [l, b], [r, b]];
    q
}

fn moved(mut q: Quad, x: f32, y: f32) -> Quad {
    for v in &mut q.xy {
        v[0] += x;
        v[1] += y;
    }
    q
}

fn alpha(mut q: Quad, a: u8) -> Quad {
    for c in &mut q.color {
        c[3] = a;
    }
    q
}

fn fixed(v: f32) -> f32 {
    (v * 16.).trunc() / 16.
}

fn pulse(phase: f32) -> u8 {
    (128. * crate::math::trig::sin(phase)).abs() as u8
}

fn tint(alpha: f32) -> [u8; 4] {
    [128, 128, 128, alpha as u8]
}

pub(crate) fn sprite(page: usize, s: Sprite, at: [i16; 2], color: [u8; 4]) -> Quad {
    let [x, y] = at.map(f32::from);
    let [u, v] = s.uv.map(f32::from);
    let [w, h] = s.size.map(f32::from);
    Quad::rect(
        page,
        [x, y * 0.5, x + w, (y + h) * 0.5],
        [u + 0.5, v + 0.5, u + w - 1., v + h - 1.],
        color,
        Blend::Alpha,
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Request {
    pub mode: GameMode,
    pub episode: u8,
    pub difficulty: i16,
    pub layout: u8,
    pub hero: Hero,
}

impl Request {
    /// Direct practice starts use the same numbered stages as the selectors.
    /// Layout is zero-based, and only the story maps have alternatives.
    pub fn quick(episode: u8, layout: u8, lead: Option<Hero>) -> Result<Self> {
        let mode = match episode {
            0..=17 if lead.is_some() && lead != Hero::for_episode(episode) => GameMode::AllMissions,
            0..=17 => GameMode::Story,
            21..=31 => GameMode::BossPractice,
            32 => GameMode::Tutorial,
            33..=39 => GameMode::Survival,
            _ => return Err("Choose Kurenai episode 0–17 or 21–39.".into()),
        };
        if layout >= 3 || episode >= 21 && layout != 0 {
            return Err("Choose layout 1–3 for missions or 1 for extra modes.".into());
        }
        let hero = lead.unwrap_or_else(|| {
            if episode < 18 {
                Hero::for_episode(episode).unwrap()
            } else {
                Hero::Rin
            }
        });
        Ok(Self {
            mode,
            hero,
            episode,
            layout,
            ..Self::default()
        })
    }
}

impl Default for Request {
    fn default() -> Self {
        Self {
            mode: GameMode::Story,
            episode: 0,
            difficulty: 1,
            layout: 0,
            hero: Hero::Ayame,
        }
    }
}

#[derive(Debug)]
pub enum Action {
    Play(Request, Box<Loadout>),
    Narration(u8),
    TitleMovie,
    Tutorial,
    Gallery,
    Movie(i16),
    Cutscene(u8),
    Practice,
    Save,
}

enum Destination {
    Title,
    Options(Choice),
    Players,
    Missions,
    Items,
    Gallery,
    Practice,
    Survival,
    Tutorial { story: bool },
    Play(Box<Loadout>),
}

enum State {
    Card(card::Card, Fade, Option<Box<State>>),
    Title(Box<Title>),
    Options(Options, Choice),
    Transition {
        from: Screen,
        next: Option<Destination>,
        remaining: u8,
        fade: Fade,
    },
    Players(Players),
    Missions(Missions),
    Items(Box<ItemSelect>, Option<Box<Loadout>>),
    Round(RoundSelector),
    Gallery(Box<gallery::Gallery>),
}

impl State {
    fn transition(from: Screen, next: Destination) -> Self {
        // Process* polls the result next field and runs setup on the
        // following field. A menu can change its art at setup, before
        // its first task runs. directgame_init itself runs a field later.
        let remaining = match (from, &next) {
            // The round menu first reports to gameSavivalGame or
            // gameBsPracticeGame. The process observes it a field later.
            (Screen::Practice | Screen::Survival, _) => 3,
            (_, Destination::Tutorial { .. } | Destination::Play(_)) => 2,
            // The round wrappers start their scene reads in step 0.
            (_, Destination::Practice | Destination::Survival) => 0,
            _ => 1,
        };
        Self::Transition {
            from,
            next: Some(next),
            remaining,
            fade: Fade::default(),
        }
    }
}

pub struct Menu {
    pub request: Request,
    state: State,
}

impl Menu {
    pub fn startup() -> Self {
        Self {
            request: Request::default(),
            state: State::Card(
                card::Card::new(card::Operation::Startup),
                Fade::default(),
                None,
            ),
        }
    }

    /// ProMemCardSaveOpen waits for scene 10 while the gallery or destination
    /// menu stays idle. Resume that menu after a save or confirmed cancellation.
    pub fn begin_save(&mut self) {
        let mut fade = Fade::default();
        fade.start(5, 0x20000000, 0);
        // Only ProcessGallery keeps this fade. The other callers run
        // ProcessScreenInit immediately, forcing scEffectFadeEnd(1).
        if !matches!(self.state, State::Gallery(_)) {
            fade.remaining = 0;
            fade.mode = 0x20000001;
        }
        let dialog = State::Card(card::Card::new(card::Operation::Save), fade, None);
        let previous = std::mem::replace(&mut self.state, dialog);
        if let State::Card(_, _, resume) = &mut self.state {
            *resume = Some(Box::new(previous));
        }
    }

    pub fn title(resume: bool) -> Self {
        Self {
            request: Request::default(),
            state: State::Title(Box::new(Title::new(resume))),
        }
    }

    pub fn players(request: Request) -> Self {
        Self {
            request,
            state: State::Players(Players::default()),
        }
    }

    pub fn missions(request: Request) -> Self {
        Self {
            request,
            state: State::Missions(Missions::default()),
        }
    }

    pub fn items(request: Request, save: &Save) -> Self {
        Self {
            request,
            state: State::Items(Box::new(ItemSelect::new(save.loadout(request.hero))), None),
        }
    }

    /// On Action::Gallery, pass true if the previous screen was Survival.
    pub fn gallery(from_survival: bool) -> Self {
        Self {
            request: Request::default(),
            state: State::Gallery(Box::new(gallery::Gallery::new(from_survival))),
        }
    }

    pub fn practice() -> Self {
        let request = Request {
            mode: GameMode::BossPractice,
            episode: 21,
            hero: Hero::Rin,
            ..Default::default()
        };
        Self {
            request,
            state: State::Round(RoundSelector::new(request, true)),
        }
    }

    pub fn survival() -> Self {
        Self::round(Request {
            mode: GameMode::Survival,
            episode: 34,
            hero: Hero::Rin,
            ..Default::default()
        })
    }

    /// Reopen the selector at the retained episode and hero after RoundChoice::Selector.
    pub fn round(mut request: Request) -> Self {
        request.layout = 0;
        if request.mode == GameMode::Survival {
            request.difficulty = 1;
        }
        Self {
            request,
            state: State::Round(RoundSelector::new(request, false)),
        }
    }

    pub fn screen(&self) -> Screen {
        match self.state {
            State::Card(_, _, None) => Screen::Startup,
            State::Card(_, _, Some(_)) => Screen::AutoSave,
            State::Title(_) => Screen::Title,
            State::Players(_) => Screen::Players,
            State::Options(..) => Screen::Options,
            State::Transition { from, .. } => from,
            State::Missions(_) => Screen::Missions,
            State::Items(..) => Screen::Items,
            State::Round(_) if self.request.mode == GameMode::BossPractice => Screen::Practice,
            State::Round(_) => Screen::Survival,
            State::Gallery(ref page) => Screen::Gallery(page.screen()),
        }
    }

    /// PadRead runs before Process* changes the application state.
    /// The two game launches enter APP_GAME_SETUP one field before
    /// handing control to the host.
    pub fn input_context(&self) -> Context {
        if matches!(
            self.state,
            State::Transition {
                remaining: 0,
                next: Some(Destination::Play(_) | Destination::Tutorial { .. }),
                ..
            }
        ) {
            return Context::Other;
        }
        // ProcessBsPractice still has APP_TITLE before its first dispatch.
        if let State::Round(page) = &self.state
            && page.from_title
        {
            return Context::Title;
        }
        match self.screen() {
            Screen::Title => Context::Title,
            Screen::Items => Context::ItemSelect,
            Screen::Missions => Context::MissionSelect,
            _ => Context::Other,
        }
    }

    pub fn fade(&self) -> &Fade {
        match &self.state {
            State::Card(_, fade, _) | State::Transition { fade, .. } => fade,
            State::Title(page) => &page.fade,
            State::Players(page) => &page.fade,
            State::Options(page, _) => &page.fade,
            State::Missions(page) => &page.fade,
            State::Items(page, _) => &page.fade,
            State::Round(page) => &page.fade,
            State::Gallery(page) => &page.fade,
        }
    }

    pub fn selected_player(&self) -> Option<(Hero, &Model, Projection)> {
        match &self.state {
            State::Players(page) => page.scene(),
            _ => None,
        }
    }

    pub fn draw(&self, save: &Save, art: &Art) -> Vec<Quad> {
        self.draw_labels(save, art, None)
    }

    fn draw_labels(&self, save: &Save, art: &Art, english: Option<&mut Vec<Label>>) -> Vec<Quad> {
        let mut out = Vec::new();
        if art.screen == self.screen() {
            match &self.state {
                State::Card(card, ..) => card.draw(&mut out, art),
                State::Transition { .. } => {}
                State::Title(page) => page.draw(&mut out, save, art),
                State::Players(page) => page.draw(&mut out, art),
                State::Options(page, _) => page.draw(&mut out, save, art),
                State::Missions(page) => page.draw(&mut out, &self.request, save, art, english),
                State::Items(page, _) => items::draw(&mut out, art, page, english.is_some()),
                State::Gallery(page) => page.draw(&mut out, save, art, english),
                State::Round(page) => page.draw(&mut out, &self.request, save, art, english),
            }
        }
        out
    }

    /// extraCutScene continues to animate its arrows during museum
    /// playback. Return true to run the full selector on the release field.
    pub fn tick_playhouse(&mut self, finished: bool) -> bool {
        let State::Gallery(page) = &mut self.state else {
            return false;
        };
        if page.screen() != tenchu_assets::kurenai::menu::GalleryPage::Cutscenes {
            return false;
        }
        if !finished {
            page.advance_arrow();
        }
        finished
    }

    /// Resume with this same menu after host-side actions (e.g. a movie).
    /// When a screen changes, replace Tick::art before the following update.
    pub fn tick(&mut self, tick: &mut Tick) -> Result<Option<Action>> {
        self.tick_with_partner(tick, None)
    }

    pub fn tick_with_partner(
        &mut self,
        tick: &mut Tick,
        second: Option<&Port>,
    ) -> Result<Option<Action>> {
        self.tick_with_tasks(tick, second, |_| Ok(()))
    }

    pub(crate) fn tick_with_tasks(
        &mut self,
        tick: &mut Tick,
        second: Option<&Port>,
        issue: impl FnOnce(&mut Tick) -> Result<()>,
    ) -> Result<Option<Action>> {
        tick.events.clear();
        if tick.art.screen != self.screen() {
            return Err("Missing Kurenai selector art".into());
        }
        let mut draw_items = false;
        let action = self.advance(tick, second, &mut draw_items)?;
        // K2SE_VoiceOn_Vol rolls pitch at submission. Item strips,
        // option petals and modelListDisplay use the same random stream.
        issue(tick)?;
        match &mut self.state {
            State::Items(page, _) if draw_items => {
                page.animate(&tick.tables.item_menu, tick.random, &mut tick.timer)
            }
            State::Options(page, _) => page.animate(tick),
            _ => {}
        }
        tick.random.weapon_highlights(tick.timer);
        if let State::Players(page) = &mut self.state {
            page.display(tick);
        }
        Ok(action)
    }

    fn advance(
        &mut self,
        tick: &mut Tick,
        second: Option<&Port>,
        draw_items: &mut bool,
    ) -> Result<Option<Action>> {
        match &mut self.state {
            State::Card(card, fade, resume) => {
                if resume.is_some() {
                    fade.tick(false);
                }
                if card.tick(tick) {
                    if let Some(previous) = resume.take() {
                        self.state = *previous;
                    } else {
                        tick.events.push(Event::SetSoundOption);
                        *self = Self::title(false);
                    }
                }
            }
            State::Title(page) => {
                if let Some(choice) = page.tick(tick) {
                    let next = match choice {
                        Choice::Story | Choice::Tutorial
                            if tick.save.settings.show_initial_options =>
                        {
                            Destination::Options(choice)
                        }
                        Choice::Options => Destination::Options(choice),
                        Choice::Story => Destination::Missions,
                        Choice::AllMissions => {
                            self.request.mode = GameMode::AllMissions;
                            Destination::Players
                        }
                        Choice::Tutorial => Destination::Tutorial { story: false },
                        Choice::Practice => Destination::Practice,
                        Choice::Gallery => Destination::Gallery,
                        Choice::Movie => {
                            *self = Self::title(false);
                            return Ok(Some(Action::TitleMovie));
                        }
                    };
                    self.state = State::transition(Screen::Title, next);
                }
            }
            State::Options(page, choice) => {
                if let Some(outcome) = page.tick(tick) {
                    match outcome {
                        Outcome::Save | Outcome::Load => {
                            page.card = Some(card::Card::new(if outcome == Outcome::Save {
                                card::Operation::Save
                            } else {
                                card::Operation::Load
                            }));
                        }
                        _ => {
                            let story = *choice == Choice::Story;
                            let next =
                                if outcome == Outcome::Tutorial || *choice == Choice::Tutorial {
                                    Destination::Tutorial { story }
                                } else if story {
                                    Destination::Missions
                                } else {
                                    Destination::Title
                                };
                            self.state = State::transition(Screen::Options, next);
                        }
                    }
                }
            }
            State::Transition {
                next, remaining, ..
            } => {
                if *remaining != 0 {
                    *remaining -= 1;
                } else if let Some(next) = next.take() {
                    match next {
                        Destination::Title => *self = Self::title(true),
                        Destination::Options(choice) => {
                            self.state =
                                State::Options(Options::new(choice != Choice::Tutorial), choice);
                        }
                        Destination::Players => *self = Self::players(self.request),
                        Destination::Gallery | Destination::Practice => {
                            *self = Self::title(true);
                            return Ok(Some(if matches!(next, Destination::Gallery) {
                                Action::Gallery
                            } else {
                                Action::Practice
                            }));
                        }
                        Destination::Survival => *self = Self::survival(),
                        Destination::Missions => *self = Self::missions(self.request),
                        Destination::Items => *self = Self::items(self.request, tick.save),
                        Destination::Tutorial { story } => {
                            *self = if story {
                                Self::missions(Request::default())
                            } else {
                                Self::title(true)
                            };
                            return Ok(Some(Action::Tutorial));
                        }
                        Destination::Play(bag) => return Ok(Some(Action::Play(self.request, bag))),
                    }
                }
            }
            State::Players(page) => {
                if let Some(confirmed) = page.tick(tick) {
                    let next = if let Some(hero) = confirmed {
                        self.request.hero = hero;
                        Destination::Missions
                    } else {
                        Destination::Title
                    };
                    self.state = State::transition(Screen::Players, next);
                }
            }
            State::Missions(page) => {
                if self.request.episode >= 18
                    || !(0..=2).contains(&self.request.difficulty)
                    || self.request.layout > 2
                {
                    return Err("Invalid Kurenai mission selector request".into());
                }
                if let Some(confirmed) = page.tick(&mut self.request, tick) {
                    let story = self.request.mode == GameMode::Story;
                    let next = match (confirmed, story) {
                        (false, true) => Destination::Title,
                        (false, false) => Destination::Players,
                        (true, false) => Destination::Items,
                        (true, true) => {
                            // The narration sequence already polls this result.
                            *self = Self::items(self.request, tick.save);
                            return Ok(Some(Action::Narration(self.request.episode)));
                        }
                    };
                    self.state = State::transition(Screen::Missions, next);
                }
            }
            State::Gallery(page) => match page.tick(tick) {
                Some(gallery::Exit::Survival) => {
                    self.state = State::transition(tick.art.screen, Destination::Survival)
                }
                Some(gallery::Exit::Title) => {
                    self.state = State::transition(tick.art.screen, Destination::Title)
                }
                Some(gallery::Exit::Host(action)) => return Ok(Some(action)),
                None => (),
            },
            State::Round(page) => {
                if let Some(confirmed) = page.tick(&mut self.request, tick)? {
                    let next = if confirmed {
                        Destination::Play(Box::new(tick.save.loadout(self.request.hero)))
                    } else if self.request.mode == GameMode::Survival {
                        Destination::Gallery
                    } else {
                        Destination::Title
                    };
                    self.state = State::transition(tick.art.screen, next);
                }
            }
            State::Items(page, lead) => {
                match page.step {
                    12 => tick.events.push(Event::Music {
                        id: 4,
                        repeat: true,
                    }),
                    203 => tick.events.push(Event::StopMusic),
                    _ => (),
                }
                let (choice, draw) = page.advance(
                    &tick.tables.item_menu,
                    tick.port,
                    second.filter(|_| lead.is_some()),
                    tick.flags,
                    tick.random,
                    &mut tick.timer,
                )?;
                *draw_items = draw;
                tick.events
                    .extend(page.sounds.iter().map(|&id| Event::AutoSound(id.into())));
                match choice {
                    Some(ItemChoice::MissionSelect) => {
                        if let Some(bag) = lead.take() {
                            **page = ItemSelect::resident(*bag);
                        } else {
                            self.state = State::transition(Screen::Items, Destination::Missions);
                        }
                    }
                    Some(ItemChoice::Play) if second.is_some() && lead.is_none() => {
                        *lead = Some(Box::new(page.loadout.clone()));
                        **page = ItemSelect::resident(tick.save.loadout(self.request.hero.other()));
                    }
                    Some(ItemChoice::Play) => {
                        let bag = if let Some(mut bag) = lead.take() {
                            bag.add_partner(&page.loadout);
                            bag
                        } else {
                            Box::new(page.loadout.clone())
                        };
                        self.state = State::transition(Screen::Items, Destination::Play(bag));
                    }
                    None => (),
                }
            }
        }
        Ok(None)
    }
}
