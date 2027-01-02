//! Return from Darkness simulation and platform-independent device state.
//! One call to Game::tick runs the game's update and task list exactly once.

mod actors;
mod animals;
mod application;
mod areas;
pub mod arena;
mod audio;
mod blood;
pub mod waves;
pub use blood::{BloodPatch, CutDroplet, Separation, SeveredSpray, Wound};
pub use model::skin::{Deformation, Deformations, JointWeights, Skin};
pub use tenchu_assets::darkness::characters::{WEAPON_CHOICES, weapon_label};
mod bodies;
mod camera;
pub use camera::{OrbitView, PlayerView};
pub mod campaign;
mod cascade;
pub mod challenge;
pub mod checkpoint;
mod collision;
mod effects;
mod enemy;
pub use enemy::sight::{SightField, SightResult, Sighting};
mod events;
pub use events::{EventRegion, EventState};
pub mod extra;
mod failure;
mod files;
#[cfg(any(test, feature = "fixtures"))]
pub mod fixtures;
mod flames;
pub use files::verify;
pub mod save;
pub use save::valid_save;
#[cfg(feature = "gpu")]
pub mod gpu;
mod graphics;
mod host;
mod input;
pub use input::Pulse;
mod items;
mod lighting;
pub use lighting::PointLight;
mod doors;
mod lightning;
mod map;
mod math;
mod menu;
mod model;
pub use model::outfit::{
    imported::fit_body,
    playstation::{playstation_artwork, playstation_character},
};
mod movie;
mod pool;
mod rain;
mod random;
mod results;
pub mod retarget;
mod revolving;
mod river;
mod scenery;
mod sky;
mod tasks;
mod terrain;
mod tools;
mod trapdoors;
mod weather;
mod wind;
mod wounds;
pub use model::motion::{
    AnimationClock,
    styles::{FightingStyle, PlayerMotion},
};
pub use movie::Xmv;
pub use tenchu_assets::darkness::layout::ACTOR_SLOTS;
pub use tools::{
    Actor, Character, EQUIPMENT, Foot, Gunfire, Loadout, Tweaks, WaterContact, Weapon,
};
mod runtime;

pub use audio::ambient::{SoundKind, SoundTrigger};
use bytemuck::{Pod, Zeroable};
pub use graphics::{Command, Device, Draw, EffectLayer, Frame, Texture};
use host::Host;
use tenchu_assets::{ReadAt, Result, disc::Disc};

pub const TICKS_PER_SECOND: u32 = 60;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Pad {
    pub buttons: u16,
    /// X increases rightwards and Y increases upwards.
    pub left: [i16; 2],
    pub right: [i16; 2],
}

impl Pad {
    pub const UP: u16 = 1;
    pub const DOWN: u16 = 2;
    pub const LEFT: u16 = 4;
    pub const RIGHT: u16 = 8;
    pub const START: u16 = 16;
    pub const BACK: u16 = 32;
    pub const LEFT_THUMB: u16 = 64;
    pub const RIGHT_THUMB: u16 = 128;
    pub const A: u16 = 256;
    pub const B: u16 = 512;
    pub const X: u16 = 1024;
    pub const Y: u16 = 2048;
    pub const BLACK: u16 = 4096;
    pub const WHITE: u16 = 8192;
    pub const LEFT_TRIGGER: u16 = 16384;
    pub const RIGHT_TRIGGER: u16 = 32768;
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Player {
    pub position: [f32; 3],
    pub heading: f32,
    pub health: f32,
    pub maximum: f32,
    pub action: i32,
    pub animation: i32,
    pub phase: i32,
    /// Action phase timer. See [Game::player_animation] for the clip frame.
    pub frame: i32,
    pub stick_speed: i32,
    pub buttons: u32,
    pub radius: f32,
    pub height: f32,
    pub armor: i32,
    pub selected: i32,
    pub model: i32,
    pub state: u32,
    pub combat: u32,
    #[serde(with = "serde_big_array::BigArray")]
    pub items: [u8; 60],
}

impl Default for Player {
    fn default() -> Self {
        Self::zeroed()
    }
}

#[repr(C)]
#[derive(Debug, Default, Clone, Copy, Pod, Zeroable, PartialEq, serde::Serialize)]
pub struct State {
    pub total: u32,
    pub mission_time: u32,
    pub unpaused: u32,
    pub mode: u32,
    pub previous_mode: u32,
    pub stage: i32,
    pub flags: u32,
    pub mission_flags: u32,
    pub phase: u32,
    pub substep: u32,
    pub choice: u32,
    pub rng: u32,
    pub tasks: u32,
    pub actors: i32,
    pub player_ports: [i32; 2],
    pub movie: i32,
    pub movie_frame: i32,
    pub hero: i32,
    pub held: [u32; 2],
    pub shared: u32,
    pub pressed: u32,
    pub title_phase: i32,
    pub title_cursor: i32,
    pub players: [Player; 2],
    pub auto_load: i32,
    pub save_phase: i32,
    pub option_page: i32,
    pub option_phase: i32,
    pub option_cursor: i32,
    pub option_row: i32,
    pub difficulty: i32,
    pub tutorial_phase: i32,
    pub tutorial_category: i32,
    pub tutorial_lesson: i32,
    pub tutorial_clip: i32,
    pub alert: i32,
}

impl State {
    /// Disc preparation and the route animation in campaign/process/load.
    /// The mission introduction also uses mode 2, with its own phases 0–4.
    pub fn loading_stage(&self) -> bool {
        self.mode == 2 && (10..=17).contains(&self.phase)
    }

    pub fn playing(&self) -> bool {
        self.mode == 3 && self.phase == 5 && self.players[0].maximum > 0.
    }
}

/// The host supplies the movie decoder. Each result is a full RGBA picture
/// at the indicated time, or None at the end of the stream.
pub trait Movies {
    fn open(&mut self, name: &str, data: Vec<u8>, repeat: bool) -> Result<()>;
    fn frame(&mut self, index: u32) -> Result<Option<Vec<u8>>>;
    fn levels(&mut self, _db: [i32; 2]) {}
    fn mix(&mut self, _output: &mut [[f32; 2]]) {}
    fn close(&mut self);
}

#[repr(u32)]
#[derive(Clone, Copy)]
pub(crate) enum Operation {
    Boot,
    Poll,
    Movie,
    Prepare,
    Console,
    Task,
    Draw,
    Campaign,
}

pub struct Game<S> {
    runtime: runtime::Runtime,
    // Room launches and retries pass games through several nested callbacks
    // on the window thread. Keep the large disc and simulation state in place.
    host: Box<Host<S>>,
    state: State,
    failed: bool,
}

impl<S: ReadAt> Game<S> {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn open(disc: Disc<S>, save: Option<Vec<u8>>, movies: Box<dyn Movies>) -> Result<Self> {
        Self::boot(Host::new(disc, save, movies)?, runtime::Runtime::new())
    }

    #[cfg(target_arch = "wasm32")]
    pub async fn open(
        disc: Disc<S>,
        save: Option<Vec<u8>>,
        movies: Box<dyn Movies>,
    ) -> Result<Self> {
        Self::boot(Host::new(disc, save, movies)?, runtime::Runtime::new())
    }

    pub fn executable_sha256(&self) -> &str {
        &self.host.files.executable_sha256
    }

    fn boot(mut host: Box<Host<S>>, mut runtime: runtime::Runtime) -> Result<Self> {
        runtime.invoke(&mut host, Operation::Boot, 0, 0)?;
        let state = host.inspect(&runtime.memory())?;
        Ok(Self {
            runtime,
            host,
            state,
            failed: false,
        })
    }

    /// For an explicit title launch, let the source movie controller
    /// observe end of stream and finish the normal startup sequence.
    pub fn advance_to_title(&mut self) -> Result<()> {
        self.host.playback.skip = true;
        let result = (|| {
            for _ in 0..1800 {
                if self.state.mode == 1 && self.state.title_phase == 1 {
                    return Ok(());
                }
                self.tick([Some(Pad::default()), None, None, None])?;
            }
            Err("RFD did not enter the title screen".into())
        })();
        self.host.playback.skip = false;
        result
    }

    /// Enter the disc's mode picker via the normal title and pad callbacks.
    pub fn advance_to_multiplayer(&mut self) -> Result<()> {
        self.advance_to_title()?;
        for tick in 0..600 {
            let s = self.state();
            if s.mode == 1 && s.title_phase == 11 {
                return Ok(());
            }
            let buttons = match (tick % 20, s.title_phase) {
                (0, 1) => Pad::START,
                (0, 4) if s.title_cursor == 0 => Pad::DOWN,
                (0, 3 | 4) => Pad::A,
                _ => 0,
            };
            self.tick([
                Some(Pad {
                    buttons,
                    ..Default::default()
                }),
                Some(Pad::default()),
                None,
                None,
            ])?;
        }
        Err("RFD did not enter the multiplayer menu".into())
    }

    pub fn state(&self) -> &State {
        &self.state
    }
    pub fn frame(&self) -> &Frame {
        &self.host.graphics.frame
    }
    pub fn textures(&self) -> impl Iterator<Item = (u32, &Texture)> {
        self.host.graphics.textures.iter().map(|(&id, t)| (id, t))
    }
    /// Mute the original weather voices without changing playback or channel allocation.
    pub fn replace_thunder(&mut self, replace: bool) {
        self.host.audio.replace_thunder = replace;
    }
    pub fn effects_volume(&self) -> f32 {
        self.host.audio.effects_volume()
    }
    pub fn samples(&self) -> &[[f32; 2]] {
        &self.host.audio.output
    }
    pub fn music_samples(&self) -> &[[f32; 2]] {
        &self.host.audio.music[..]
    }
    pub fn has_mission_music(&self) -> bool {
        self.state.playing() && self.host.audio.looping() && !self.failed && !self.exited()
    }

    /// Produce one chunk of a looping mission track without polling input,
    /// servicing effects, advancing any task or changing the current frame.
    pub fn advance_paused_music(&mut self) -> Result<()> {
        if self.has_mission_music() {
            self.host.audio.advance_music(&self.host.files)?;
        }
        Ok(())
    }
    pub fn motors(&self) -> &[[u16; 2]; 4] {
        &self.host.motors
    }
    /// Source of the last motor command on each physical port. The Xbox
    /// may replace a pulse without changing either motor's raw strength.
    pub fn pulses(&self) -> [Pulse; 4] {
        self.host.input.pulses
    }
    pub fn exited(&self) -> bool {
        self.host.exit
    }
    pub fn save(&self) -> Option<&[u8]> {
        self.host.save.bytes.as_deref()
    }
    pub fn take_save_change(&mut self) -> bool {
        std::mem::take(&mut self.host.save.changed)
    }

    pub fn tick(&mut self, pads: [Option<Pad>; 4]) -> Result<()> {
        if self.failed {
            return Err("RFD stopped after a failed update".into());
        }
        if self.exited() {
            return Err("RFD has exited".into());
        }
        self.host.graphics.begin_frame();
        self.host.navigation.begin_frame();
        self.host.blood.wounds.clear();
        self.host.impacts.clear();
        self.host.gunfire.clear();
        self.host.water_contacts.clear();
        self.host.audio.refresh_sounds();
        self.host.audio.output.fill([0.0; 2]);
        self.host.audio.music.fill([0.; 2]);
        for (motor, pad) in self.host.motors.iter_mut().zip(pads) {
            if pad.is_none() {
                *motor = [0; 2];
            }
        }
        let prior = self.state.unpaused;
        self.host.input.pads = pads;
        self.state = self.advance().inspect_err(|_| self.failed = true)?;
        if self.state.mode == 1 && self.state.title_phase == 1 {
            self.host.tools.waves = None;
            self.host.tools.roster = [None; 2];
        }
        for stance in &mut self.host.tools.stances {
            stance.finish();
        }
        if let Some(options) = &self.host.options {
            options.snapshot(&mut self.state);
        }
        if let Some(tutorial) = &self.host.tutorial {
            tutorial.snapshot(&mut self.state);
        }
        if prior != self.state.unpaused {
            self.update_calls()?;
        }
        self.host.playback.mix(&mut self.host.audio.output);
        Ok(())
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;
