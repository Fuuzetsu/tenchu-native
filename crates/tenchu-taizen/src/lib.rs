//! Native game tasks for Tenchu Shinobi Taizen (ULJS-00018).
use glam::{Mat4, Vec4};
use std::cell::{Cell, RefCell};
use tenchu_assets::Result;
mod assets;
mod checkpoint;
pub use checkpoint::Checkpoint;
mod exchange;
mod link;
mod memory;
pub mod practice;
pub use assets::JP_HASH as EXECUTABLE;
mod platform;
mod retail;
mod sound;
mod vector;
mod wardrobe;
pub use wardrobe::Wardrobe;
mod saves;
pub use saves::{SaveRequest, Saves};
mod display;
pub mod render;
pub use assets::{Assets, Language, Localization};
use retail::{data, field};

#[derive(Debug, Clone, Copy, serde::Serialize)]
pub struct Input {
    pub buttons: u16,
    pub x: u8,
    pub y: u8,
}
impl Default for Input {
    fn default() -> Self {
        Self {
            buttons: 0,
            x: 128,
            y: 128,
        }
    }
}
pub const TICK_RATE: u32 = 30;

pub struct Game {
    practice: practice::Practice,
    link: link::Link,
    imported: Option<tenchu_assets::darkness::characters::Character>,
    wardrobe: Wardrobe,
    assets: Assets,
    language: Language,
    memory: RefCell<Vec<u8>>,
    top: Cell<i32>,
    map_sphere: Cell<Vec4>,
    transform: Cell<Mat4>,
    bounds: Cell<Mat4>,
    particles: Cell<vector::EffectRng>,
    rng: Cell<u64>,
    input: Cell<Input>,
    error: RefCell<Option<String>>,
    drive: Cell<bool>,
    display: display::Display,
    textures: RefCell<render::Cache>,
    saves: RefCell<Saves>,
    dialog: Cell<Option<SaveRequest>>,
    dirty: Cell<bool>,
    movie: Cell<Option<u8>>,
    music: RefCell<Option<String>>,
    volume: Cell<u8>,
    mixer: RefCell<sound::Mixer>,
    looping: Cell<bool>,
}

impl Game {
    pub fn new(assets: Assets, language: Language) -> Result<Self> {
        let mut memory = vec![0; 32 * 1024 * 1024];
        assets.initialize(&mut memory, language)?;
        let game = Self {
            practice: Default::default(),
            imported: None,
            link: link::Link::default(),
            wardrobe: Wardrobe::default(),
            assets,
            language,
            memory: RefCell::new(memory),
            top: Cell::new(0x1800000),
            map_sphere: Cell::default(),
            transform: Cell::default(),
            bounds: Cell::default(),
            particles: Cell::default(),
            rng: Cell::new(1),
            input: Cell::default(),
            error: RefCell::default(),
            drive: Cell::default(),
            display: display::Display::default(),
            textures: RefCell::default(),
            saves: RefCell::default(),
            dialog: Cell::default(),
            dirty: Cell::default(),
            movie: Cell::default(),
            music: RefCell::default(),
            volume: Cell::new(80),
            mixer: RefCell::default(),
            looping: Cell::default(),
        };
        game.start();
        Ok(game)
    }
    fn start(&self) {
        self.initDisplayLists();
        self.put_i32(data::drawBuffer, 1);
        self.put_i32(data::otherBufferOffset, 0x88000);
        self.initViews();
        self.initInput();
        self.init_link();
        self.initSoundBanks();
        self.initGameHeap(0x800000, 16_064_000 - 8192);
        self.put_i32(data::terrainTrace, 0x10000);
        self.initSineTable();
        self.initTasks();
        self.startPauseMenu();
        self.startScreenManager();
        self.initTextures();
        self.initFont();
        self.initSceneQueue();
        self.initModelResources();
        self.resetHeapSlots();
        self.startGameClock();
        self.resetMapCommands();
    }
    pub fn frame(&self) -> u32 {
        self.u32(data::frameCounter)
    }
    pub fn language(&self) -> Language {
        self.language
    }
    pub fn assets(&self) -> &Assets {
        &self.assets
    }
    pub fn tick(&mut self, input: Input) -> Result<()> {
        self.display.blood.get_mut().clear();
        self.display.models.get_mut().clear();
        self.display.contacts.get_mut().clear();
        self.display.shadow.set((0, 0));
        self.display.water.set((0, 0));
        if self.dialog.get().is_some() {
            return Ok(());
        }
        self.pump_link();
        if self.wait_for_peer() {
            return Ok(());
        }
        self.input.set(input);
        self.drive.set(false);
        let request = self.i8(data::movieRequest);
        if request != 0 {
            self.movie.set(Some(request as u8));
            self.put_i8(data::movieRequest, 0);
            self.buildMapLists();
        }
        self.readInput();
        self.resetTextureCache();
        self.resetVertices();
        self.beginFrameLists();
        self.beginOverlayList();
        self.commitMapView();
        self.applyView();
        const PAUSED: u32 = 1 << 31;
        const RESUME: u32 = 1 << 30;
        const EXIT: u32 = 1 << 28;
        let flags = || self.u32(data::gameFlags);
        if flags() & (PAUSED | RESUME) == PAUSED | RESUME {
            self.pauseIdle();
            self.put_u32(data::gameFlags, flags() & !(PAUSED | RESUME));
        }
        if flags() & PAUSED == 0 {
            self.checkPause();
            self.pauseIdle();
        } else {
            self.checkResume();
        }
        if flags() & EXIT != 0 {
            self.put_u32(data::gameFlags, (flags() & !EXIT) | (1 << 29));
            self.startTaskExit();
        }
        self.runTasks((flags() & PAUSED) as i32);
        self.drawSceneQueue();
        self.drawFrameEffects();
        self.drawLoadingScreen();
        self.finishSceneList();
        self.mixer.borrow_mut().render();
        self.updateVoiceMask();
        self.updateNetwork();
        self.updateNetworkDialogs();
        self.submitFrame();
        self.put_i32(data::drawBuffer, 1 - self.i32(data::drawBuffer));
        self.put_i32(data::frameBufferOffset, self.i32(data::otherBufferOffset));
        self.put_i32(
            data::otherBufferOffset,
            0x88000 - self.i32(data::frameBufferOffset),
        );
        if flags() & (EXIT | 1 << 29) != 0 {
            let tmp = self.locals(16);
            self.taskTransitionStatus(tmp.at(0));
            if self.i8(tmp.at(0)) == 0 && flags() & EXIT == 0 {
                self.put_u32(data::gameFlags, flags() & !0x20400000);
            }
        }
        let frame = self.frame().wrapping_add(1);
        self.put_u32(data::frameCounter, frame);
        self.put_u32(data::gameFrame, self.u32(data::gameFrame).wrapping_add(1));
        if frame.is_multiple_of(3) {
            self.tickGameClock(0);
        }
        if let Some(err) = self.error.take() {
            return Err(err);
        }
        Ok(())
    }
    pub fn take_movie(&self) -> Option<u8> {
        self.movie.take()
    }
    pub fn music(&self) -> Option<String> {
        self.music.borrow().clone()
    }
}

impl Game {
    fn task(&self, callback: i32) -> Option<i32> {
        let mut task = self.i32(data::taskHead);
        for _ in 0..self.i32(data::taskCount) {
            if task == 0 {
                break;
            }
            if self.i32(task) == callback {
                return Some(task);
            }
            task = self.i32(task + field::Task_next);
        }
        None
    }
}

impl Game {
    /// Enter the retail equipment flow with a selected story or assignment.
    pub fn quick_mission(&mut self, mission: u8, character: u8) -> Result<()> {
        if mission >= 50 || character >= 33 {
            return Err("Invalid mission or character".into());
        }
        self.ready_screen_manager()?;
        let stage = data::currentStage as usize;
        for (file, offset, stride, count) in [
            ("ARC/IS.BIN", 0, 0x800, 0x6c4),
            ("ARC/CSE.BIN", 0x6c4, 0xe000, 0xd8ce),
        ] {
            self.assets.read(
                self.language,
                file,
                u64::from(mission) * stride,
                &mut self.memory.borrow_mut()[stage + offset..][..count],
            )?;
        }
        self.put_u32(data::missionRules, if mission < 40 { 1 } else { 2 });
        self.setPlayerCharacter(0, character.into());
        let screen = self
            .task(data::updateScreenManager)
            .ok_or("Missing screen manager")?;
        self.put_i32(screen + field::ScreenManager_step, 1001);
        self.put_i32(screen + field::ScreenManager_next, 10);
        Ok(())
    }
    fn ready_screen_manager(&mut self) -> Result<()> {
        for _ in 0..240 {
            if let Some(manager) = self.task(data::updateScreenManager)
                && self.i32(manager + field::ScreenManager_step) == 100
            {
                return Ok(());
            }
            self.tick(Input::default())?;
        }
        Err("Taizen resources did not finish loading".into())
    }

    pub fn at_title(&self) -> bool {
        self.task(data::updateTitle)
            .is_some_and(|t| self.i32(t + field::Title_step) == 200)
    }
    pub fn briefing_ready(&self) -> bool {
        self.task(data::updateItemSelection)
            .is_some_and(|t| self.i32(t + field::ItemSelection_step) == 200)
    }
    pub fn in_scene(&self) -> bool {
        self.u16(data::sceneFlags) & 1 != 0
    }
    pub fn playing(&self) -> bool {
        matches!(self.u16(data::stageState), 13 | 14) && self.i32(data::primaryPlayer) != 0
    }
    pub fn quick_title(&mut self) -> Result<()> {
        for _ in 0..600 {
            self.tick(Input::default())?;
            self.take_movie();
            if self.at_title() {
                return Ok(());
            }
        }
        Err("Could not enter the title screen".into())
    }
    pub fn story_character(mission: u8) -> u8 {
        [0, 1, 2, 3, 5]
            .get((mission / 8) as usize)
            .copied()
            .unwrap_or(2)
    }

    pub fn connect(&mut self, disc: Localization) {
        self.assets.connect(disc)
    }

    pub fn menu_controls(&self) -> bool {
        !self.playing() || self.u32(data::gameFlags) & (1 << 31) != 0 || self.in_scene()
    }
    /// Localized selectors use the European button artwork. The initial
    /// profile editor and the in-game controls retain the Japanese mapping.
    pub fn european_buttons(&self) -> bool {
        self.language != Language::Japanese && self.task(data::updateOptions).is_none()
    }
}

#[cfg(test)]
mod tests;
