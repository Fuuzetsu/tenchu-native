//! Host side of the PS2 process transitions. Keep the loadout that entered
//! gameplay until results have returned spare items to the character's rack.
use super::graphics::Graphics;
use crate::{kurenai::save::Storage, source::DiscSource};
use std::sync::Arc;
use tenchu_assets::{
    Result,
    kurenai::{
        input::InputTables,
        menu::{Art, Screen as Page},
        player::Hero,
        save::Tables,
    },
};
#[cfg(test)]
use tenchu_kurenai::save::mission_number;
use tenchu_kurenai::{
    Assets,
    audio::{self, Audio, Music},
    game::{Exit, Screen},
    input::{Context, Pads, Port},
    menu::{self, Action, Menu, Request, Tick},
    mission::{GameMode, Mission},
    movie::{Launch, Part, Sequence},
    pause::{self, Pause},
    player::Control,
    practice::SupplyBag,
    random::Random,
    results::{Destination, Results, RoundChoice, RoundResult},
    save::{Loadout, Save},
    world::{Playhouse, World},
};

#[path = "challenge.rs"]
mod challenge;
#[path = "checkpoint.rs"]
mod checkpoint;
#[path = "patrols.rs"]
mod patrols;
use super::tracks::Tracks;
#[path = "loading.rs"]
mod loading;
pub(super) use checkpoint::{Checkpoint, View};

pub(super) type Disc = Assets<DiscSource>;

struct Run {
    guards: crate::enemy_replacements::Lineup,
    request: Request,
    loadout: Loadout,
    world: Box<World>,
    pause: Pause,
    tracks: Tracks,
    result: Option<RoundResult>,
    story_after_tutorial: bool,
    loading: Option<menu::Loading>,
}

enum Process {
    Menu(Box<Menu>),
    Loading(Box<loading::Pending>),
    Game(Box<Run>),
    Results(Box<Results>, u8),
}

impl Process {
    fn page(&self) -> Option<Page> {
        match self {
            Self::Menu(menu) => Some(menu.screen()),
            Self::Results(score, costume) => Some(score.screen(*costume)),
            Self::Loading(job) => Some(Page::Loading(job.request.episode)),
            Self::Game(run) => run
                .loading
                .as_ref()
                .map(|_| Page::Loading(run.request.episode)),
        }
    }
}

pub(super) struct Campaign {
    patrols: crate::enemy_replacements::Saved,
    pub(super) assets: Arc<Disc>,
    storage: Storage,
    pub(super) challenge: Option<Box<challenge::Challenge>>,
    save: Save,
    backup: Option<Box<Save>>,
    pub(super) coop: bool,
    process: Process,
    after_card: Option<Launch>,
    movie: Option<Sequence>,
    playhouse: Option<Box<Playhouse>>,
    disconnected: bool,
    round_dirty: bool,
    pub generation: u64,
    art: Option<Art>,
    tables: Tables,
    inputs: InputTables,
    random: Random,
    flags: u32,
    audio: Audio,
    events: Vec<menu::Event>,
}

fn hero(episode: u8) -> Result<Hero> {
    Hero::for_episode(episode).ok_or_else(|| "Unknown Kurenai story episode".into())
}

impl Campaign {
    pub fn open(
        assets: Disc,
        storage: Storage,
        quick: Option<(u8, u8)>,
        coop: bool,
    ) -> Result<Self> {
        Self::with_disc(Arc::new(assets), storage, quick, coop)
    }

    pub(super) fn benchmark(&self, episode: u8, layout: u8) -> Result<Self> {
        let mut game = Self::with_disc(Arc::clone(&self.assets), Storage::volatile(), None, false)?;
        game.launch(
            Request {
                mode: GameMode::Direct,
                episode,
                layout,
                hero: hero(episode)?,
                ..Default::default()
            },
            false,
        )?;
        Ok(game)
    }

    pub(super) fn for_network(
        &self,
        request: Request,
        equipment: crate::netplay::protocol::KurenaiEquipment,
    ) -> Result<Self> {
        let mut room = Self::with_disc(Arc::clone(&self.assets), Storage::volatile(), None, true)?;
        let outfits = equipment.outfits.map(|n| (n != 0).then_some(n));
        room.launch_practice(request, true, outfits, equipment.bags)?;
        Ok(room)
    }

    fn with_disc(
        assets: Arc<Disc>,
        storage: Storage,
        quick: Option<(u8, u8)>,
        coop: bool,
    ) -> Result<Self> {
        let save = storage.initial();
        let mut game = Self {
            tables: assets.save_tables()?,
            inputs: assets.input_tables()?,
            audio: Audio::load(&assets)?,
            assets,
            storage,
            patrols: Default::default(),
            challenge: None,
            backup: quick.map(|_| Box::new(save.clone())),
            coop,
            save,
            process: Process::Menu(Box::new(Menu::startup())),
            after_card: None,
            art: None,
            movie: None,
            playhouse: None,
            disconnected: false,
            round_dirty: false,
            generation: 0,
            random: Random::default(),
            flags: 0,
            events: Vec::new(),
        };
        game.configure_audio();
        if let Some((episode, layout)) = quick {
            let request = Request::quick(episode, layout, None)?;
            game.start(request, game.save.loadout(request.hero))?;
        }
        game.load_art()?;
        Ok(game)
    }

    pub(super) fn set_custom_audio(
        &mut self,
        clips: audio::CustomAudio,
        fallback: Option<std::sync::Arc<tenchu_assets::audio::stream::Clip>>,
        library: Option<tenchu_audio::library::Shared>,
        voices: [Hero; 2],
    ) -> Result<()> {
        if let Some(shared) = library {
            self.audio.set_sound_library(shared);
        }
        self.audio.set_custom_audio(clips);
        self.audio.set_music_fallback(fallback);
        self.audio.set_player_voices(&self.assets, voices)
    }

    fn configure_audio(&mut self) {
        let s = &self.save.settings;
        self.audio
            .configure(s.effects_volume, s.music_volume, s.surround);
    }

    fn load_art(&mut self) -> Result<()> {
        let page = self.process.page();
        if page == Some(Page::Title)
            && let Some(save) = self.backup.take()
        {
            self.save = *save;
            self.configure_audio();
        }
        if page != self.art.as_ref().map(|a| a.screen) {
            self.art = page
                .map(|page| {
                    self.assets
                        .menu_art_with_costumes(page, self.save.game.costumes())
                })
                .transpose()?;
        }
        Ok(())
    }

    fn load_world(
        &self,
        request: Request,
        loadout: &Loadout,
        save: &Save,
        coop: bool,
    ) -> Result<Box<World>> {
        let mut world = loading::world(&self.assets, self.random, request, loadout, save, coop)?;
        if let Some(seed) = &self.challenge {
            if seed.request != request || coop != self.coop {
                return Err("The mission does not match the active Kurenai seed.".into());
            }
            seed.apply(&mut world)?;
        }
        Ok(world)
    }

    fn start(&mut self, request: Request, loadout: Loadout) -> Result<()> {
        let world = self.load_world(request, &loadout, &self.save, self.coop)?;
        self.enter(request, loadout, world, None)
    }

    fn enter(
        &mut self,
        request: Request,
        loadout: Loadout,
        mut world: Box<World>,
        loading: Option<menu::Loading>,
    ) -> Result<()> {
        let guards = self.saved_patrols(&mut world, request);
        self.activate(request, loadout, world, loading, guards)
    }

    fn activate(
        &mut self,
        request: Request,
        loadout: Loadout,
        mut world: Box<World>,
        loading: Option<menu::Loading>,
        guards: crate::enemy_replacements::Lineup,
    ) -> Result<()> {
        let mut story_after_tutorial = false;
        if let Some(tutorial) = &mut world.tutorial {
            if let Process::Game(run) = &self.process
                && let Some(previous) = &run.world.tutorial
            {
                tutorial.retry_from(previous);
                story_after_tutorial = run.story_after_tutorial;
            } else {
                tutorial.configure(&self.save.game);
                story_after_tutorial = self.process.page() == Some(Page::Missions);
            }
        }
        self.audio.begin_world(&self.assets, &world)?;
        self.generation = self.generation.wrapping_add(1);
        self.process = Process::Game(Box::new(Run {
            guards,
            request,
            loadout,
            world,
            pause: Default::default(),
            tracks: Tracks::default(),
            result: None,
            story_after_tutorial,
            loading,
        }));
        if self.process.page().is_none() {
            self.art = None;
        }
        self.after_card = None;
        self.movie = None;
        self.playhouse = None;
        Ok(())
    }

    pub(super) fn mixer(&self) -> &Audio {
        &self.audio
    }

    pub(super) fn weather_scene(&self) -> Option<&World> {
        let Process::Game(run) = &self.process else {
            return None;
        };
        let w = &run.world;
        let g = &w.mission.game;
        (!self.playing_movie()
            && run.loading.is_none()
            && run.result.is_none()
            && !w.streaming.load_pause
            && !w.story.as_ref().is_some_and(|s| s.reading())
            && !g.hidden
            && !g.paused
            && !g.event_active
            && g.player_pauses == 0
            && (w.playing()
                || w.mission.in_cutscene && w.phase() == tenchu_kurenai::world::Phase::Running))
            .then_some(w)
    }

    pub(super) fn has_mission_music(&self) -> bool {
        let Process::Game(run) = &self.process else {
            return false;
        };
        let w = &run.world;
        let g = &w.mission.game;
        self.movie.is_none()
            && self.playhouse.is_none()
            && run.loading.is_none()
            && run.result.is_none()
            && w.playing()
            && !w.streaming.load_pause
            && !w.story.as_ref().is_some_and(|s| s.reading())
            && w.round
                .as_ref()
                .is_none_or(|r| r.status == tenchu_kurenai::results::RoundStatus::Fighting)
            && w.tutorial.as_ref().is_none_or(|t| t.playing())
            && !g.paused
            && !g.event_active
            && g.cutscene_status & 0x131 == 0
            && g.stage_read_status & 4 == 0
            && self.audio.has_mission_music()
    }

    pub(super) fn advance_paused_music(&mut self) -> Result<[[i16; 2]; audio::FRAMES]> {
        self.audio.advance_paused_music(&self.assets)
    }

    #[cfg(test)]
    fn menu_guide(&self, online: bool) -> Option<menu::Guide> {
        self.guide_with_keys(online, None)
    }

    pub(super) fn guide_with_keys(
        &self,
        online: bool,
        keyboard: Option<&crate::controls::Controls>,
    ) -> Option<menu::Guide> {
        if self.playing_movie() || (online && self.world().is_none()) {
            return None;
        }
        match &self.process {
            Process::Menu(menu) => menu.guide(&self.save, self.coop),
            Process::Results(score, _) => score.guide(),
            Process::Game(run) if run.loading.is_none() => menu::Guide::game(
                &run.world,
                &run.pause,
                run.result.as_ref(),
                self.disconnected,
                online,
                self.save.settings.controls(),
                |button| keyboard?.kurenai_guide_key(button),
            ),
            _ => None,
        }
    }

    pub fn world(&self) -> Option<&World> {
        if let Process::Game(run) = &self.process {
            Some(&run.world)
        } else {
            None
        }
    }

    pub(super) fn world_mut(&mut self) -> Option<&mut World> {
        if let Process::Game(run) = &mut self.process {
            Some(&mut run.world)
        } else {
            None
        }
    }

    pub fn quick_request(&self) -> Request {
        match &self.process {
            Process::Game(run) => run.request,
            Process::Loading(job) => job.request,
            Process::Menu(menu) => menu.request,
            _ => Request::default(),
        }
    }

    pub(super) fn skill_unlocks(&self) -> [u32; 2] {
        self.save.game.characters.each_ref().map(|c| c.unlocks)
    }

    pub(super) fn practice_bags(&self) -> [SupplyBag; 2] {
        if let Process::Game(run) = &self.process
            && self.backup.is_some()
            && self.challenge.is_none()
            && run.request.episode < 18
        {
            [Hero::Rin, Hero::Ayame].map(|hero| run.loadout.practice_bag(hero))
        } else {
            Default::default()
        }
    }

    pub(super) fn practice_costumes(&self) -> [Option<u8>; 2] {
        match &self.process {
            Process::Game(run) => run.loadout.practice_costumes,
            _ => [None; 2],
        }
    }

    fn launch(&mut self, request: Request, coop: bool) -> Result<()> {
        self.launch_with_costumes(request, coop, [None; 2])
    }

    pub(super) fn launch_with_costumes(
        &mut self,
        request: Request,
        coop: bool,
        costumes: [Option<u8>; 2],
    ) -> Result<()> {
        self.launch_practice(request, coop, costumes, Default::default())
    }

    pub(super) fn launch_practice(
        &mut self,
        request: Request,
        coop: bool,
        costumes: [Option<u8>; 2],
        bags: [SupplyBag; 2],
    ) -> Result<()> {
        let mut lead = self.save.loadout(request.hero);
        lead.practice_costumes = costumes;
        if request.episode < 18 {
            let menu = &self.tables.item_menu;
            bags[request.hero as usize].pack(&mut lead, menu)?;
            let partner = bags[request.hero.other() as usize];
            if coop && !partner.items().is_empty() {
                let mut other = self.save.loadout(request.hero.other());
                partner.pack(&mut other, menu)?;
                lead.add_partner(&other);
            }
        }
        self.launch_with_items(request, coop, lead)
    }

    fn launch_with_items(&mut self, request: Request, coop: bool, loadout: Loadout) -> Result<()> {
        let old = self.coop;
        self.coop = coop;
        if let Err(e) = self.start(request, loadout) {
            self.coop = old;
            return Err(e);
        }
        // A fresh quick launch can replace Story's Training visit.
        // It always returns to Title and owns no pending card request.
        if let Process::Game(run) = &mut self.process
            && let Some(tutorial) = &mut run.world.tutorial
        {
            run.story_after_tutorial = false;
            tutorial.configure(&self.save.game);
        }
        if self.backup.is_none() {
            self.backup = Some(Box::new(self.save.clone()));
        }
        Ok(())
    }

    pub fn intro(&mut self) {
        if self.process.page() == Some(Page::Startup) {
            self.after_card = Some(Launch::Startup);
        } else {
            self.play_movie(Part::Company);
        }
    }

    fn offer_save(&mut self, movie: Option<Launch>) {
        if self.backup.is_none() && self.storage.auto_save_enabled(&self.save) {
            let Process::Menu(menu) = &mut self.process else {
                unreachable!()
            };
            self.save.game.check_gallery(&self.tables);
            menu.begin_save();
            self.after_card = movie;
        } else if let Some(launch) = movie {
            // ProcessGame has already polled its exit word. With no
            // card task it enters the title process immediately.
            self.movie = Some(match launch {
                Launch::Title => Sequence::new(Part::Title),
                _ => Sequence::after_task(launch),
            });
        }
    }

    fn play_movie(&mut self, part: Part) {
        // A direct intro request can interrupt the title's queued music.
        if matches!(part, Part::Company | Part::Title) {
            self.audio.music(Music::Stop);
        }
        self.movie = Some(Sequence::new(part));
    }

    pub fn playing_movie(&self) -> bool {
        self.movie.is_some() || self.playhouse.is_some()
    }

    pub fn main_menu(&mut self) -> Result<()> {
        if let Process::Game(run) = &self.process
            && self.backup.is_none()
        {
            self.random = run.world.mission.random;
            self.save.game.collect(&run.world.mission);
            return self.title(true);
        }
        self.title(false)
    }

    fn title(&mut self, resume: bool) -> Result<()> {
        self.after_card = None;
        self.movie = None;
        self.playhouse = None;
        self.round_dirty = false;
        self.audio.end_world();
        self.audio.music(Music::Stop);
        self.process = Process::Menu(Box::new(Menu::title(resume)));
        self.load_art()
    }

    pub fn switch(&mut self, manager: &mut crate::campaign_saves::Manager, id: u64) -> Result<()> {
        if self.challenge.is_some() {
            return Err("End the practice run before switching campaigns.".into());
        }
        let storage = Storage::at(manager.path(id)?);
        let save = storage.load()?.unwrap_or_default();
        manager.activate(id)?;
        self.backup = None;
        self.save = save;
        self.storage = storage;
        self.configure_audio();
        self.title(false)
    }

    pub fn retry(&mut self) -> Result<()> {
        if let Some(seed) = self.challenge.as_deref() {
            *self = self.for_challenge(seed.clone())?;
            return Ok(());
        }
        if let Process::Game(run) = &self.process {
            self.random = run.world.mission.random;
            self.save.game.collect(&run.world.mission);
            self.prepare(run.request, run.loadout.clone())?;
        }
        Ok(())
    }

    pub fn at_title(&self) -> bool {
        !self.playing_movie() && self.process.page() == Some(Page::Title)
    }

    pub fn diagnostic(&self) -> serde_json::Value {
        use serde_json::json;
        if let Some(p) = &self.playhouse {
            let d = &p.world.story.as_ref().unwrap().director;
            return json!({"gallery":true, "episode":p.world.stage.episode, "scene":d.scene,
                "cut":d.playback.cut, "frame":d.playback.frame});
        }
        if let Some(sequence) = &self.movie {
            return json!({"movie":sequence.part.number(),"frame":sequence.movie.as_ref().map(|m|m.frame())});
        }
        match &self.process {
            Process::Loading(job) => json!({"loading": job.request.episode}),
            Process::Menu(m) => json!({"page": format!("{:?}",m.screen())}),
            Process::Results(r, _) => {
                json!({"results": format!("{:?}",r.phase()),"episode":r.episode,"rank":r.score.rank()})
            }
            Process::Game(run) => {
                let w = &run.world;
                let m = &w.mission;
                json!({"episode":run.request.episode,"hero":format!("{:?}",run.request.hero),
                    "layout":run.request.layout,"difficulty":run.request.difficulty,
                    "quick":self.backup.is_some(),"total":m.total_count,"ticks":m.stage_ticks,
                    "judgment":m.game.judgment,"screen":format!("{:?}",m.game.screen),
                    "scene":m.in_cutscene,"cut":w.story.as_ref().map(|s|s.director.playback.cut),
                    "position":w.player.actor.position.to_array(),"life":w.player.actor.life,
                    "action":w.player.actor.action,"alive":m.enemies.alive})
            }
        }
    }

    pub(super) fn menu_buttons(
        &self,
        preference: crate::settings::MenuButtons,
    ) -> crate::settings::MenuButtons {
        let selecting = match &self.process {
            Process::Menu(_) | Process::Results(..) => true,
            Process::Loading(_) => false,
            Process::Game(run) => {
                let w = &run.world;
                let game = &w.mission.game;
                game.paused
                    || matches!(game.screen, Screen::Continue | Screen::GameOver)
                    || run.result.is_some()
                    || w.round.as_ref().is_some_and(|r| r.awaiting_retry())
                    || w.tutorial.as_ref().is_some_and(|lesson| !lesson.playing())
            }
        };
        if selecting && self.movie.is_none() && self.playhouse.is_none() {
            preference
        } else {
            crate::settings::MenuButtons::CircleCross
        }
    }

    pub fn caption(&self, buttons: crate::settings::MenuButtons) -> String {
        let title = "Tenchu Native · Kurenai";
        if self.playhouse.is_some() {
            return format!("{title} · Gallery · Start to skip");
        }
        if self.movie.is_some() {
            return format!("{title} · Movie · Start to skip");
        }
        match &self.process {
            Process::Menu(_) => title.into(),
            Process::Loading(job) => format!("{title} · Loading episode {}", job.request.episode),
            Process::Results(..) => format!("{title} · Results"),
            Process::Game(run) => {
                if run.world.mission.game.paused {
                    return format!("{title} · Paused");
                }
                if run.world.tutorial.is_some() {
                    return format!("{title} · Tutorial · {:?}", run.request.hero);
                }
                if let Some(round) = &run.world.round {
                    let mode = if round.request.mode == GameMode::BossPractice {
                        "Boss Practice"
                    } else {
                        "Survival"
                    };
                    if run.world.partner.is_some() {
                        return format!("{title} · {mode} · Co-op · Unranked");
                    }
                    return format!("{title} · {mode} · {:?}", round.request.hero);
                }
                let (confirm, back) = buttons.names();
                let state = match run.world.mission.game.screen {
                    Screen::GameOver => format!(" · Game over · Start to retry / {back} to quit"),
                    Screen::Continue => format!(" · Continue? {confirm} / {back}"),
                    _ => String::new(),
                };
                format!(
                    "{title} · {} · Layout {}{state}",
                    menu::stage_label(run.request.episode),
                    run.request.layout + 1
                )
            }
        }
    }

    pub(super) fn rearm_movie_input(&mut self) {
        if let Some(sequence) = &mut self.movie {
            sequence.rearm_after_suppression();
        }
    }

    /// Benchmarks and offscreen captures share a fixed timer sample. Mix all
    /// voices without sending the samples to a host audio device.
    pub(super) fn idle_tick(&mut self, pads: &mut Pads) -> Result<()> {
        self.read(
            pads,
            [Some(Default::default()), self.coop.then(Default::default)],
        );
        std::hint::black_box(self.tick(&mut pads.ports, &mut || 7)?);
        Ok(())
    }

    pub fn read(&mut self, pads: &mut Pads, samples: [Option<tenchu_kurenai::input::Pad>; 2]) {
        if let Some(sequence) = &mut self.movie
            && sequence.read_controller(samples[0].map_or(0, |sample| sample.buttons))
        {
            return;
        }
        let context = match &self.process {
            Process::Game(run) => {
                let m = &run.world.mission;
                let g = &m.game;
                if g.cutscene_status & 0x30 != 0
                    || g.stage_read_status & 4 != 0
                    || run.world.streaming.load_pause
                {
                    None
                } else if !run.world.gameplay() {
                    Some(Context::Other)
                } else if g.paused {
                    Some(Context::Paused)
                } else {
                    Some(Context::Gameplay)
                }
            }
            Process::Menu(menu) => Some(menu.input_context()),
            Process::Loading(_) | Process::Results(..) => Some(Context::Other),
        };
        self.disconnected = samples[0].is_none();
        pads.read(samples, context, &self.inputs);
        if let Process::Game(run) = &mut self.process {
            run.world.read_score_display(pads.show_score);
        }
    }

    fn action(&mut self, action: Action, held: u16) -> Result<()> {
        match action {
            Action::Play(request, loadout) => self.prepare(request, *loadout)?,
            Action::Save => self.offer_save(None),
            Action::Narration(episode) => {
                self.movie = Some(Sequence::after_task(Launch::Narration(episode)))
            }
            Action::TitleMovie => self.movie = Some(Sequence::after_task(Launch::Title)),
            Action::Practice => self.process = Process::Menu(Box::new(Menu::practice())),
            Action::Tutorial => {
                let request = Request {
                    mode: GameMode::Tutorial,
                    episode: 32,
                    hero: if held & tenchu_kurenai::input::L1 != 0 {
                        Hero::Ayame
                    } else {
                        Hero::Rin
                    },
                    ..Default::default()
                };
                self.start(request, self.save.loadout(request.hero))?;
            }
            Action::Gallery => {
                let survival = self
                    .art
                    .as_ref()
                    .is_some_and(|a| a.screen == Page::Survival);
                self.process = Process::Menu(Box::new(Menu::gallery(survival)));
            }
            Action::Movie(code) => self.play_movie(Part::Gallery(
                code.try_into()
                    .map_err(|_| "Invalid Kurenai gallery movie")?,
            )),
            Action::Cutscene(unlock) => {
                let p = Playhouse::load(&self.assets, &self.save, unlock, held, self.random)?;
                // extraCutScene stopped the stream on acceptance. CUTMAN
                // replaces only the cut bank, leaving the gallery player bank.
                self.playhouse = Some(Box::new(p));
            }
        }
        Ok(())
    }

    fn restart_round(&mut self, from_pause: bool) -> Result<()> {
        let Process::Game(run) = &mut self.process else {
            return Err("No active Kurenai round".into());
        };
        run.world.restart_round(from_pause)?;
        self.generation = self.generation.wrapping_add(1);
        run.world.mission.game.paused = false;
        run.pause = Pause::default();
        run.tracks = Tracks::default();
        run.result = None;
        Ok(())
    }

    fn choose_round(&mut self, choice: RoundChoice) -> Result<()> {
        if choice == RoundChoice::Retry {
            return self.restart_round(false);
        }
        let Process::Game(run) = &mut self.process else {
            unreachable!()
        };
        run.result = None;
        run.world.leave_round()
    }

    fn pause_action(&mut self, action: pause::Action) -> Result<()> {
        let exit = match action {
            pause::Action::Restart => Exit::Restart,
            pause::Action::ItemSelect => Exit::ItemSelect,
            pause::Action::RestartRound => return self.restart_round(true),
            pause::Action::Title => return self.main_menu(),
            pause::Action::TutorialSelect => Exit::TutorialSelect,
            pause::Action::BossSelect => Exit::BossSelect,
            pause::Action::SurvivalSelect => Exit::SurvivalSelect,
        };
        let Process::Game(run) = &mut self.process else {
            unreachable!()
        };
        run.world.mission.game.screen = Screen::Leaving(exit);
        Ok(())
    }

    fn leave(&mut self, exit: Exit) -> Result<()> {
        let Process::Game(run) = &mut self.process else {
            unreachable!()
        };
        self.random = run.world.mission.random;
        if run.world.mission.game.completed_exit().is_none() {
            self.audio.end_world();
            self.audio.music(Music::Stop);
        }
        let mut save = false;
        self.process = match exit {
            Exit::Restart => return self.retry(),
            Exit::BossSelect | Exit::BossFinished | Exit::SurvivalSelect => {
                save = std::mem::take(&mut self.round_dirty);
                Process::Menu(Box::new(Menu::round(run.request)))
            }
            Exit::TutorialSelect => {
                let tutorial = run
                    .world
                    .tutorial
                    .as_ref()
                    .ok_or("No active Kurenai tutorial")?;
                save = tutorial.apply(&mut self.save.game);
                Process::Menu(Box::new(if run.story_after_tutorial {
                    Menu::missions(Request::default())
                } else {
                    Menu::title(true)
                }))
            }
            Exit::Results => {
                let costume = run.world.mission.selection.current_costume;
                let results = Results::new(
                    &mut run.world,
                    run.request.layout,
                    run.loadout.clone(),
                    &mut self.save,
                )?;
                if results.mode == GameMode::Story && results.next_episode == 100 {
                    self.play_movie(Part::StaffRoll);
                }
                Process::Results(Box::new(results), costume)
            }
            Exit::ItemSelect => {
                self.save.game.collect(&run.world.mission);
                Process::Menu(Box::new(Menu::items(run.request, &self.save)))
            }
            Exit::GameOver => {
                self.save.game.collect(&run.world.mission);
                Process::Menu(Box::new(Menu::title(false)))
            }
        };
        if exit == Exit::GameOver {
            self.offer_save(Some(Launch::Title));
        } else if save {
            self.offer_save(None);
        }
        Ok(())
    }

    fn finish(&mut self, destination: Destination) -> Result<()> {
        let Process::Results(score, _) = &self.process else {
            unreachable!()
        };
        self.random = score.random;
        let mut request = Request {
            episode: score.episode,
            layout: score.layout,
            mode: score.mode,
            hero: score.hero,
            difficulty: score.difficulty,
        };
        let (menu, movie) = match destination {
            Destination::NextEpisode(episode) => {
                request.episode = episode;
                request.hero = hero(episode)?;
                (
                    Menu::items(request, &self.save),
                    Some(Part::Preview(episode)),
                )
            }
            Destination::ItemSelect => (Menu::items(request, &self.save), None),
            Destination::MissionSelect => (Menu::missions(request), None),
            Destination::PlayerSelect => (Menu::players(request), None),
            Destination::TitleMovie => (Menu::title(false), Some(Part::Title)),
        };
        self.process = Process::Menu(Box::new(menu));
        self.offer_save(movie.map(Launch::Result));
        Ok(())
    }

    pub(super) fn observe_death(
        &mut self,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<[[i16; 2]; audio::FRAMES]> {
        let Process::Game(run) = &mut self.process else {
            return Err("No Kurenai mission to observe.".into());
        };
        if !run.world.mission.game.death_waiting() {
            return Err("No Kurenai defeat to observe.".into());
        }
        let input = Control {
            observe_death: true,
            pad: self.save.settings.controls(),
            ..Default::default()
        };
        let pause = self.audio.tick_world(
            &self.assets,
            &mut run.world,
            [&Port::default(), &Port::default()],
            [input; 2],
            timer,
        )?;
        self.audio.tick_after_tasks(&self.assets, pause, false)
    }

    pub fn tick(
        &mut self,
        [port, second]: &mut [Port; 2],
        timer: &mut impl FnMut() -> u16,
    ) -> Result<[[i16; 2]; audio::FRAMES]> {
        if let Some(sequence) = &mut self.movie {
            let pcm = sequence.tick(
                &self.assets,
                port.digital.held,
                &mut self.save,
                &mut self.audio,
            )?;
            // main2 dispatches the model list during waits and on the
            // field returning from MPEG, but readMpeg owns the decoder loop.
            if sequence.movie.is_none() {
                let random = match &mut self.process {
                    Process::Results(score, _) => &mut score.random,
                    _ => &mut self.random,
                };
                random.weapon_highlights(timer);
            }
            if sequence.finished() {
                self.movie = None;
            }
            return Ok(pcm);
        }
        if let Some(p) = &mut self.playhouse {
            p.world.mission.game.music_busy = self.audio.music_busy();
            let done = p.tick(&self.assets, port, timer)?;
            self.audio.world(&self.assets, &mut p.world, timer)?;
            p.world
                .mission
                .actuate([port, second], self.save.settings.vibration);
            let flags = p.world.mission.game.flags;
            if done {
                self.random = p.world.mission.random;
                self.audio.end_world();
                self.playhouse = None;
            }
            // The priority-60 selector releases the museum before the
            // gallery's 15000 task restarts its music on this same field.
            let resume = match &mut self.process {
                Process::Menu(menu) => menu.tick_playhouse(done),
                _ => false,
            };
            if !resume {
                return self.audio.tick_with_flags(&self.assets, false, flags);
            }
        }
        let connected = !self.disconnected;
        if let Process::Game(run) = &mut self.process {
            if let Some(exit) = run.world.mission.game.completed_exit() {
                // ProcessGame observes the session result before the new
                // process starts. main2 still draws its empty model list.
                run.world.mission.random.weapon_highlights(timer);
                self.leave(exit)?;
                self.load_art()?;
                return self.audio.tick_with_flags(&self.assets, false, 0);
            }
            let action = run.pause.tick(&mut run.world, port, connected);
            if let Some(id) = run.pause.sound {
                self.audio.pause_sound(id);
            }
            if let Some(action) = action {
                self.pause_action(action)?;
                if !matches!(self.process, Process::Game(_))
                    || action == pause::Action::RestartRound
                {
                    self.load_art()?;
                    return self.audio.tick_with_flags(&self.assets, false, 0);
                }
            }
        }
        let mut paused = false;
        let mut pause = audio::PauseState::default();
        match &mut self.process {
            Process::Loading(job) => {
                if let Some((loadout, world)) = job.poll()? {
                    let request = job.request;
                    let screen = std::mem::take(&mut job.screen);
                    self.enter(request, loadout, world, Some(screen))?;
                }
            }
            Process::Menu(menu) => {
                let page = menu.screen();
                let action = self.audio.tick_menu(
                    &self.assets,
                    menu,
                    &mut Tick {
                        save: &mut self.save,
                        music: self.audio.music_status(),
                        tables: &self.tables,
                        art: self.art.as_ref().unwrap(),
                        port,
                        flags: &mut self.flags,
                        random: &mut self.random,
                        timer,
                        events: &mut self.events,
                    },
                    self.coop.then_some(&*second),
                )?;
                self.storage
                    .service_card(menu, &mut self.save, self.backup.is_none());
                if matches!(page, Page::Startup | Page::AutoSave)
                    && menu.screen() != page
                    && let Some(launch) = self.after_card.take()
                {
                    self.movie = Some(Sequence::after_task(launch));
                }
                for event in self.events.iter().copied() {
                    // The options preview calls PadActuateSet2 before the flag is stored.
                    if let menu::Event::Vibration(s, l, n) = event {
                        port.vibration
                            .request(tenchu_kurenai::input::Pulse::Options, s, l, n);
                    }
                }
                if let Some(action) = action {
                    self.action(action, port.digital.held)?;
                }
            }
            Process::Game(run) => {
                let control = Control {
                    pad: self.save.settings.controls(),
                    ..Default::default()
                };
                pause = self.audio.tick_world(
                    &self.assets,
                    &mut run.world,
                    [port, second],
                    [control; 2],
                    timer,
                )?;
                if run.world.phase() == tenchu_kurenai::world::Phase::Running {
                    run.loading = None;
                } else if let Some(loading) = &mut run.loading {
                    loading.tick(true);
                }
                // TutorialGame records each completed lesson immediately.
                // ProcessTutorial defers only the card prompt until exit.
                if let Some(tutorial) = &run.world.tutorial {
                    tutorial.apply(&mut self.save.game);
                }
                let m = &run.world.mission;
                m.actuate([port, second], self.save.settings.vibration);
                paused = m.game.paused;
                if !matches!(m.game.screen, Screen::Leaving(_))
                    && let Some(round) = run.world.round.as_deref()
                {
                    if round.record_ready() && run.result.is_none() {
                        let before = run.world.partner.is_some().then(|| self.save.game.clone());
                        let result = RoundResult::new(round, &run.world, &mut self.save)?;
                        self.round_dirty |= result.rank.is_some()
                            || before.is_some_and(|game| game != self.save.game);
                        run.result = Some(result);
                    }
                    let mut choice = round.loss_choice(m);
                    if !paused && let Some(result) = run.result.as_mut() {
                        choice = result.tick(port);
                        self.audio.events(
                            &self.assets,
                            result.events.iter().copied(),
                            &mut run.world.mission.random,
                            timer,
                        )?;
                    }
                    if let Some(choice) = choice {
                        self.choose_round(choice)?;
                    }
                }
            }
            Process::Results(score, _) => {
                let destination = score.tick(
                    &mut self.save,
                    &self.tables,
                    self.art.as_ref().unwrap(),
                    port,
                    timer,
                )?;
                self.audio.events(
                    &self.assets,
                    score.events.iter().copied(),
                    &mut score.random,
                    timer,
                )?;
                if let Some(destination) = destination {
                    self.finish(destination)?;
                }
            }
        }
        self.load_art()?;
        self.audio.tick_after_tasks(&self.assets, pause, paused)
    }

    pub(super) fn preview_weather(&mut self, seconds: u16) -> Result<()> {
        let Process::Game(run) = &mut self.process else {
            return Err("Start a Kurenai mission to preview the weather.".into());
        };
        run.tracks.preview(&run.world, seconds);
        Ok(())
    }

    pub(super) fn weather_fields(&self) -> Option<u32> {
        let Process::Game(run) = &self.process else {
            return None;
        };
        Some(Tracks::weather_fields(&run.world, Some(&run.tracks)))
    }

    pub fn advance_tracks(
        &mut self,
        settings: &crate::settings::Graphics,
        wardrobe: &super::wardrobe::Wardrobe,
    ) {
        if let Process::Game(run) = &mut self.process {
            run.tracks
                .advance(&run.world, &settings.weather, settings.effects.scatter);
            run.tracks.stains.advance(&run.world, &settings.blood);
            run.tracks
                .spray
                .advance(&run.world, &settings.blood, wardrobe);
        }
    }

    pub fn clear_blood(&mut self) {
        if let Process::Game(run) = &mut self.process {
            run.tracks.stains.clear();
            run.tracks.spray.clear();
        }
    }

    pub fn clear_tracks(&mut self) {
        if let Process::Game(run) = &mut self.process {
            run.tracks.clear();
        }
    }

    pub fn draw(&self, graphics: &mut Graphics, target: &wgpu::Texture) -> Result<()> {
        if let Some(sequence) = &self.movie {
            graphics.movie(sequence, target);
            return Ok(());
        }
        if let Some(p) = &self.playhouse {
            return graphics.play(
                &self.assets,
                &p.world,
                super::graphics::Interface {
                    pause: &Pause::default(),
                    tracks: None,
                    subtitles: self.save.settings.subtitles,
                    result: None,
                },
                target,
            );
        }
        let loading = |graphics: &mut Graphics, screen: &menu::Loading, hero| {
            let art = self.art.as_ref().ok_or("Missing Kurenai loading screen")?;
            graphics.menu(
                art,
                &screen.draw(art, hero),
                &Default::default(),
                None,
                target,
            )
        };
        match &self.process {
            Process::Loading(job) => loading(graphics, &job.screen, job.request.hero),
            Process::Game(run) => {
                if let Some(screen) = &run.loading {
                    return loading(graphics, screen, run.request.hero);
                }
                graphics.play(
                    &self.assets,
                    &run.world,
                    super::graphics::Interface {
                        pause: &run.pause,
                        tracks: Some(&run.tracks),
                        subtitles: self.save.settings.subtitles,
                        result: run.result.as_ref(),
                    },
                    target,
                )
            }
            Process::Menu(menu) => {
                let art = self.art.as_ref().unwrap();
                let (quads, labels) = if graphics.options.english_menus {
                    menu.draw_english(&self.save, art, self.coop)
                } else {
                    (menu.draw(&self.save, art), Vec::new())
                };
                graphics.menu_text(art, &quads, &labels, menu.fade(), menu.preview(), target)
            }
            Process::Results(score, _) => {
                let art = self.art.as_ref().unwrap();
                graphics.menu(art, &score.draw(art), &score.fade, score.preview(), target)
            }
        }
    }
}

#[cfg(test)]
#[path = "startup_tests.rs"]
mod startup_tests;
#[cfg(test)]
#[path = "story_tests.rs"]
mod story_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use tenchu_kurenai::{
        input::{CIRCLE, START},
        save::CARD_FILE,
    };

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_campaign_save_and_direct_start() {
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let root = std::env::temp_dir().join(format!("tenchu-krn-route-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let file = root.join(CARD_FILE);
        let open = |quick| {
            let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
            Campaign::open(assets, Storage::at(file.clone()), quick, false).unwrap()
        };
        let mut c = open(None);
        let mut p = [Port::default(), Port::default()];
        let mut audible = false;
        for _ in 0..450 {
            let out = c.tick(&mut p, &mut || 7).unwrap();
            audible |= out.iter().any(|pair| *pair != [0, 0]);
        }
        assert!(audible);
        let cancelled = Request {
            episode: 1,
            hero: Hero::Rin,
            ..Default::default()
        };
        c.prepare(cancelled, c.save.loadout(cancelled.hero))
            .unwrap();
        assert_eq!(c.process.page(), Some(Page::Loading(1)));
        c.main_menu().unwrap();
        assert!(c.at_title());
        let request = Request::default();
        let mut loadout = c.save.loadout(request.hero);
        loadout.take(&c.tables.item_menu, 10008).unwrap();
        c.action(Action::Play(request, Box::new(loadout)), 0)
            .unwrap();
        assert_eq!(c.process.page(), Some(Page::Loading(0)));
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while matches!(c.process, Process::Loading(_)) {
            assert!(std::time::Instant::now() < deadline);
            c.tick(&mut p, &mut || 7).unwrap();
            std::thread::yield_now();
        }
        assert_eq!(c.world().unwrap().mission.total_count, 0);
        for _ in 0..3 {
            c.tick(&mut p, &mut || 7).unwrap();
        }
        assert!(c.art.is_none());
        let Process::Game(run) = &mut c.process else {
            panic!()
        };
        assert_eq!(run.world.data.definition.hero, Hero::Ayame);
        run.world.mission.game.next_episode = Some(1);
        run.world.mission.score.scrolls = [1, 2, 2, 1, 3];
        c.leave(Exit::Results).unwrap();
        c.load_art().unwrap();
        assert!(!file.exists());
        for _ in 0..1600 {
            p[0].digital.pressed = CIRCLE;
            c.tick(&mut p, &mut || 7).unwrap();
            if let Process::Menu(menu) = &c.process
                && menu.screen() != Page::AutoSave
            {
                assert_eq!(menu.request.hero, Hero::Rin);
                assert_eq!(menu.request.episode, 1);
                break;
            }
        }
        assert_eq!(c.process.page(), Some(Page::Items));
        assert_eq!(c.movie.as_ref().unwrap().part, Part::Preview(1));
        // resultScoreSet unlocks the preview before auto-save. Narration
        // is unlocked separately by the subsequent movie process.
        assert_eq!(c.save.game.movies[13], 0);
        let narration = usize::from(mission_number(1));
        assert_eq!(c.save.game.movies[narration], -1);
        for expected in [Part::Preview(1), Part::Narration(1)] {
            story_tests::skip_movie(&mut c, expected).unwrap();
            assert_eq!(c.process.page(), Some(Page::Items));
        }
        assert!(c.movie.is_none());
        assert_eq!(c.save.game.movies[narration], 0);
        let before = std::fs::read(&file).unwrap();
        let progress = Save::decode(&before).unwrap().game;
        assert_eq!(progress.missions[0].available, 1);
        assert_eq!(progress.missions[1].available, 0);
        drop(c);

        let mut quick = open(Some((3, 1)));
        quick.save.game.characters[1].stock[31] = 9;
        quick.retry().unwrap();
        quick.leave(Exit::GameOver).unwrap();
        quick.load_art().unwrap();
        assert_eq!(quick.process.page(), Some(Page::Title));
        assert_eq!(quick.save.game, progress);
        assert_eq!(std::fs::read(&file).unwrap(), before);
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_gallery_resume() -> Result<()> {
        use tenchu_kurenai::input::L2;
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let file = std::env::temp_dir()
            .join(format!("tenchu-krn-gallery-{}", std::process::id()))
            .join(CARD_FILE);
        let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
        let mut c = Campaign::open(assets, Storage::at(file.clone()), None, true)?;
        c.action(Action::Gallery, 0)?;
        c.load_art()?;
        let page = c.process.page();
        assert!(matches!(page, Some(Page::Gallery(_))));
        c.save.settings.auto_save = false;
        c.action(Action::Save, 0)?;
        assert!(!file.exists());
        let mut pads = [Port::default(), Port::default()];
        c.save.game.characters[1].selected_costume = 2;
        // extraMain loaded Player(0) once. Entering an Ayame preview must
        // not perform a gameplay bank switch or post another BGM stop.
        c.audio
            .event(&c.assets, audio::Event::Player(0), &mut c.random, &mut || 7)?;
        let sound_state = |audio: &Audio| -> Result<Vec<u8>> {
            let mut capture = crate::rewind::Recorder::default();
            audio.capture(&mut capture)?;
            capture.finish()?.bytes()
        };
        for (id, stock, archive) in [(0, -1, 8), (0, 0, 7), (13, 0, 2), (39, 0, 2), (40, 0, 2)] {
            c.save.game.characters[0].stock[34] = stock;
            c.save.game.characters[1].stock[35] = stock;
            let save = c.save.clone();
            let before = sound_state(&c.audio)?;
            c.action(Action::Cutscene(id), L2)?;
            assert_eq!(sound_state(&c.audio)?, before);
            let w = &c.playhouse.as_ref().unwrap().world;
            assert_eq!(w.display.player_archive, archive);
            assert!(w.partner.is_none());

            for i in 0..160 {
                pads[0].digital.held = if i % 2 == 0 { START } else { 0 };
                pads[0].released = if i % 2 == 0 { 0 } else { START };
                c.tick(&mut pads, &mut || 7)?;
                let Some(p) = &c.playhouse else { break };
                if id == 13 {
                    // START jumps to cut 49, bypassing the chain to scene 6.
                    assert_eq!(p.world.story.as_ref().unwrap().director.scene, 2);
                }
            }
            assert!(!c.playing_movie());
            assert!(!c.audio.music_busy());
            assert_eq!(c.process.page(), page);
            assert_eq!(c.save, save);
            assert!(!file.exists());
        }
        let r = Request {
            hero: Hero::Rin,
            episode: 1,
            ..Default::default()
        };
        c.start(r, c.save.loadout(r.hero))?;
        assert_eq!(c.world().unwrap().partner.as_ref().unwrap().archive(), 8);
        Ok(())
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_tutorial_return_paths() -> Result<()> {
        use tenchu_kurenai::input::{CROSS, L1};
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let root = std::env::temp_dir().join(format!("tenchu-krn-lessons-{}", std::process::id()));
        let file = root.join(CARD_FILE);
        let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
        let mut c = Campaign::open(assets, Storage::at(file.clone()), None, true)?;
        for (held, hero, page) in [
            (0, Hero::Rin, Page::Title),
            (L1, Hero::Ayame, Page::Missions),
        ] {
            if page == Page::Missions {
                c.process = Process::Menu(Box::new(Menu::missions(Request::default())));
            }
            c.action(Action::Tutorial, held)?;
            let w = c.world().unwrap();
            assert_eq!(w.data.definition.hero, hero);
            assert_eq!(
                w.partner.as_ref().unwrap().data.definition.hero,
                hero.other()
            );
            let mut pads = [Port::default(), Port::default()];
            let mut request = None;
            for step in 0..140 {
                pads[0].digital.pressed = if step == 48 { CROSS } else { 0 };
                c.tick(&mut pads, &mut || 7)?;
                // Track 26 also plays over the selector and instructions.
                assert!(!c.has_mission_music());
                let Some(w) = c.world() else {
                    assert_eq!(request, Some(step - 66));
                    break;
                };
                if w.tutorial.as_ref().unwrap().finished() {
                    assert_eq!(w.mission.game.screen, Screen::Leaving(Exit::TutorialSelect));
                    request.get_or_insert(step);
                }
            }
            assert_eq!(c.process.page(), Some(page));
            assert!(!file.exists());
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_round_selectors_wait_for_exit_and_retire_bosses() -> Result<()> {
        use tenchu_kurenai::results::RoundStatus;
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
        let mut c = Campaign::open(assets, Storage::volatile(), None, false)?;
        let boss = Request {
            episode: 33,
            ..Menu::survival().request
        };
        let mut ports = [Port::default(), Port::default()];
        for (request, pause, exit, page) in [
            (
                Menu::practice().request,
                None,
                Exit::BossFinished,
                Page::Practice,
            ),
            (boss, None, Exit::SurvivalSelect, Page::Survival),
            (
                Menu::practice().request,
                Some(pause::Action::BossSelect),
                Exit::BossSelect,
                Page::Practice,
            ),
            (
                Menu::survival().request,
                Some(pause::Action::SurvivalSelect),
                Exit::SurvivalSelect,
                Page::Survival,
            ),
        ] {
            c.start(request, c.save.loadout(request.hero))?;
            for _ in 0..1200 {
                c.tick(&mut ports, &mut || 7)?;
                if c.world().unwrap().round.as_ref().unwrap().status == RoundStatus::Fighting {
                    break;
                }
            }
            let w = c.world_mut().unwrap();
            assert_eq!(w.round.as_ref().unwrap().status, RoundStatus::Fighting);
            if let Some(action) = pause {
                c.pause_action(action)?;
            } else {
                if request.episode == 33 {
                    assert!(w.roster.active_count() > 0 && !w.player.actor.can_carry);
                    w.mission.game.mode_timer.start(1);
                } else {
                    // The practice death animation has completed.
                    w.mission.game.episode_step = 300;
                }
                ports[0].digital.pressed = CIRCLE;
                for _ in 0..400 {
                    c.tick(&mut ports, &mut || 7)?;
                    if matches!(c.world().unwrap().mission.game.screen, Screen::Leaving(_)) {
                        break;
                    }
                }
                ports[0].digital.pressed = 0;
            }
            let w = c.world().unwrap();
            assert_eq!(w.mission.game.screen, Screen::Leaving(exit));
            if request.episode == 33 {
                assert_eq!(w.roster.active_count(), 0);
                assert!(w.player.actor.can_carry);
            }
            for _ in 0..65 {
                c.tick(&mut ports, &mut || 7)?;
            }
            assert_eq!(c.world().unwrap().mission.game.completed_exit(), Some(exit));
            c.tick(&mut ports, &mut || 7)?;
            assert_eq!(c.process.page(), Some(page));
        }
        assert!(c.storage.load()?.is_none());
        Ok(())
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_round_pause_and_save() -> Result<()> {
        round_pause_and_save(false)
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_coop_round_pause_and_save() -> Result<()> {
        round_pause_and_save(true)
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_quick_survival_without_unlocks() -> Result<()> {
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
        let mut c = Campaign::open(assets, Storage::volatile(), Some((34, 0)), true)?;
        let before = c.save.clone();
        assert_eq!(before.game.survival[1].status, -1);
        let mut pads = [Port::default(), Port::default()];
        for _ in 0..1200 {
            c.tick(&mut pads, &mut || 7)?;
            if c.world().unwrap().mission.game.episode_step == 14 {
                break;
            }
        }
        let w = c.world_mut().unwrap();
        assert_eq!(w.mission.game.episode_step, 14);
        w.mission.game.mode_timer.start(1);
        for _ in 0..300 {
            c.tick(&mut pads, &mut || 7)?;
            if c.round_dirty {
                break;
            }
        }
        assert_eq!(c.save.game.survival[1].status, 1);
        c.retry()?;
        assert_eq!(c.quick_request().episode, 34);
        assert!(c.world().unwrap().partner.is_some());
        c.main_menu()?;
        assert!(c.at_title());
        assert_eq!(c.save, before);
        Ok(())
    }

    fn round_pause_and_save(coop: bool) -> Result<()> {
        use tenchu_kurenai::results::RoundStatus;
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let root =
            std::env::temp_dir().join(format!("tenchu-krn-round-{coop}-{}", std::process::id()));
        std::fs::create_dir(&root).map_err(|e| e.to_string())?;
        let file = root.join(CARD_FILE);
        let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
        let mut c = Campaign::open(assets, Storage::at(file.clone()), None, coop)?;
        c.action(Action::Practice, 0)?;
        c.load_art()?;
        assert_eq!(c.process.page(), Some(Page::Practice));

        let r = Menu::survival().request;
        if coop {
            c.coop = false;
            c.start(r, c.save.loadout(r.hero))?;
            c.coop = true;
            let old = c.checkpoint(
                &Pads::default(),
                &Default::default(),
                &mut Default::default(),
            )?;
            c.restore(old.decode()?, false, false)?;
            assert!(c.coop && c.world().unwrap().partner.is_none());
        }
        let initial = c.save.game.survival[1].scores;
        c.start(r, c.save.loadout(r.hero))?;
        let mut pads = [Port::default(), Port::default()];
        let mut timer = || 7;
        for _ in 0..1200 {
            c.tick(&mut pads, &mut timer)?;
            if c.world().unwrap().round.as_ref().unwrap().status == RoundStatus::Fighting {
                break;
            }
        }
        let w = c.world().unwrap();
        assert_eq!(w.round.as_ref().unwrap().status, RoundStatus::Fighting);
        let time = w.mission.game.mode_timer.tenths;
        if coop {
            assert!(c.caption(Default::default()).contains("Unranked"));
            let p = c.world_mut().unwrap().partner.as_mut().unwrap();
            assert!(p.player.actor.inventory.scatter(10001));
            let state = c.checkpoint(
                &Pads::default(),
                &Default::default(),
                &mut Default::default(),
            )?;
            c.restore(state.decode()?, false, false)?;
            let p = c.world().unwrap().partner.as_ref().unwrap();
            assert_eq!(p.player.actor.inventory.count(10001), 4);
        }
        pads[0].digital.pressed = START;
        c.tick(&mut pads, &mut timer)?;
        pads[0].digital.pressed = 0;
        for _ in 0..10 {
            c.tick(&mut pads, &mut timer)?;
        }
        let w = c.world().unwrap();
        assert!(w.mission.game.paused);
        assert!(!c.has_mission_music());
        assert_eq!(w.mission.game.mode_timer.tenths, time);
        let ticks = w.mission.total_count;
        c.pause_action(pause::Action::RestartRound)?;
        assert_eq!(c.world().unwrap().mission.total_count, ticks);
        for _ in 0..1200 {
            c.tick(&mut pads, &mut timer)?;
            if c.world().unwrap().round.as_ref().unwrap().status == RoundStatus::Fighting {
                break;
            }
        }
        assert_eq!(
            c.world().unwrap().round.as_ref().unwrap().status,
            RoundStatus::Fighting
        );
        let Process::Game(run) = &mut c.process else {
            unreachable!()
        };
        assert!(!run.world.mission.game.paused);
        if coop {
            let p = run.world.partner.as_ref().unwrap();
            assert_eq!(p.player.actor.inventory.count(10001), 5);
        }
        run.world.mission.game.mode_timer.start(1);
        run.world.round.as_mut().unwrap().score = 15000;
        for _ in 0..205 {
            c.tick(&mut pads, &mut timer)?;
        }
        let Process::Game(run) = &c.process else {
            unreachable!()
        };
        let results = run.result.as_ref().unwrap();
        assert!(!c.has_mission_music());
        if coop {
            assert_eq!(results.rank, None);
            assert_eq!(results.items, 6200);
        } else {
            assert_eq!(results.rank, Some(0));
            assert_eq!(results.items, 3100);
        }
        assert!(results.total >= 15000 && !file.exists());
        pads[0].digital.pressed = CIRCLE;
        let mut prompted = false;
        let mut request = None;
        for step in 0..550 {
            c.tick(&mut pads, &mut timer)?;
            if let Some(w) = c.world()
                && w.mission.game.screen == Screen::Leaving(Exit::SurvivalSelect)
            {
                request.get_or_insert(step);
            }
            if !prompted && c.process.page() == Some(Page::AutoSave) {
                assert_eq!(request, Some(step - 66));
                prompted = true;
            }
            if c.process.page() == Some(Page::Survival) {
                break;
            }
        }
        assert!(prompted);
        assert_eq!(c.process.page(), Some(Page::Survival));
        let record = Save::decode(&std::fs::read(&file).map_err(|e| e.to_string())?)?;
        assert_eq!(record.game.survival[1], c.save.game.survival[1]);
        assert_eq!(record.game.survival[1].status, 1);
        if coop {
            assert_eq!(record.game.survival[1].scores, initial);
        }
        std::fs::remove_dir_all(root).map_err(|e| e.to_string())
    }
}
