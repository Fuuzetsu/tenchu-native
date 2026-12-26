use tenchu_assets::{
    Result,
    disc::{Disc, SectorFormat},
    game::GameAssets,
};
use tenchu_console::{
    audio::{Audio, Command, RATE},
    campaign::{Campaign, Screen},
    menu::Menu,
    render::Frame,
    storage::{Source, Track},
};
use tenchu_core::{TICKS_PER_SECOND, input::START, progress::save::Save};

const SAMPLES: usize = (RATE / TICKS_PER_SECOND) as usize;
const _: () =
    assert!(SAMPLES == 1600 && tenchu_console::WIDTH == 360 && tenchu_console::HEIGHT == 270);

unsafe extern "C" {
    fn ps5_read(offset: u64, data: *mut u8, size: usize) -> bool;
}

struct Bin;

impl Source for Bin {
    fn read_block(&mut self, offset: u64, dest: &mut [u8]) -> Result<()> {
        if unsafe { ps5_read(offset, dest.as_mut_ptr(), dest.len()) } {
            Ok(())
        } else {
            Err(format!("Disc read failed at byte {offset}"))
        }
    }
}

struct Session {
    campaign: Campaign<Track<Bin>>,
    audio: Audio<Track<Bin>>,
    previous: u16,
    suppress: u16,
    loading: bool,
}

impl Session {
    fn new(length: u64, save: Save, held: u16) -> Result<Self> {
        let open = || Disc::detect(Track::buffered(Bin, length));
        let disc = open()?;
        if disc.format() != SectorFormat::Mode2 {
            return Err("Expected raw MODE2/2352 Track 1".into());
        }
        Ok(Self {
            campaign: Campaign::new(GameAssets::open(disc)?, save)?,
            audio: Audio::new(open()?),
            previous: held,
            suppress: held,
            loading: false,
        })
    }

    fn step(&mut self, held: u16, menu: &Menu, frame: &mut Frame, ram: &mut [u8]) -> Result<()> {
        let pressed = held & !self.previous;
        self.previous = held;
        self.suppress &= held;
        let persist = |save: &Save| {
            ram.copy_from_slice(&save.encode());
            Ok(())
        };
        let campaign = &mut self.campaign;
        let audio = &mut self.audio;
        let playing = matches!(campaign.screen, Screen::Playing);
        if self.loading {
            self.loading = false;
            audio.command(Command::Bank(campaign.launch(persist)?))?;
        } else {
            let paused = matches!(campaign.screen, Screen::Paused);
            if pressed != 0 && campaign.menu(pressed) {
                self.loading = true;
                menu.message(
                    frame,
                    "Loading mission",
                    &campaign.stage().name,
                    "Reading the disc",
                );
                return Ok(());
            }
            if paused && campaign.game.is_none() {
                audio.command(Command::Stop)?;
            }
            if playing && matches!(campaign.screen, Screen::Playing) {
                let mut sound = Ok(());
                campaign.tick(held & !(self.suppress | START), persist, |cmd| {
                    if sound.is_ok() {
                        sound = audio.command(cmd);
                    }
                })?;
                sound?;
            }
        }
        if matches!(campaign.screen, Screen::Playing) {
            if !playing {
                self.suppress = held;
                audio.command(Command::Pause(false))?;
            }
            frame.draw(campaign.game.as_ref().unwrap())?;
        } else {
            if playing && matches!(campaign.screen, Screen::Paused) {
                audio.command(Command::Pause(true))?;
            }
            menu.draw(frame, campaign);
        }
        Ok(())
    }
}

struct Core {
    length: u64,
    ram: Box<[u8]>,
    session: Option<Session>,
    frame: Frame,
    menu: Menu,
}

impl Core {
    fn start(&mut self, held: u16) -> Result<()> {
        self.session = None;
        let save = if self.ram.iter().all(|&byte| byte == 0) {
            Save::default()
        } else {
            Save::decode(&self.ram)?
        };
        let session = Session::new(self.length, save, held)?;
        self.menu.load(&session.campaign)?;
        self.session = Some(session);
        Ok(())
    }

    fn run(&mut self, held: u16, reset: bool, pcm: &mut [[i16; 2]; SAMPLES]) -> Result<()> {
        if reset {
            self.start(held)?;
        }
        if let Some(session) = &mut self.session {
            session.step(held, &self.menu, &mut self.frame, &mut self.ram)?;
            session.audio.fill(pcm)?;
        }
        Ok(())
    }
}

// retro.c owns one opaque handle from load to unload. RetroArch populates
// save RAM after load, before the first retro_run, and retains its address.
#[unsafe(no_mangle)]
unsafe extern "C" fn tenchu_load(length: u64, ram: *mut *mut u8, size: *mut usize) -> *mut Core {
    let mut core = Box::new(Core {
        length,
        ram: Save::default().encode().into_boxed_slice(),
        session: None,
        frame: Frame::default(),
        menu: Menu::new([
            "Left stick or D-pad   Move       L2 / R2   Items",
            "L1   Look       R1   Crouch       Touchpad   Map",
        ]),
    });
    unsafe {
        *ram = core.ram.as_mut_ptr();
        *size = core.ram.len();
    }
    Box::into_raw(core)
}

#[unsafe(no_mangle)]
unsafe extern "C" fn tenchu_run(
    core: *mut Core,
    buttons: u16,
    x: i16,
    y: i16,
    reset: bool,
    samples: *mut [[i16; 2]; SAMPLES],
) -> *const u32 {
    let core = unsafe { &mut *core };
    let pcm = unsafe { &mut *samples };
    pcm.fill([0; 2]);
    if let Err(error) = core.run(super::controls(buttons, [x, y]), reset, pcm) {
        core.session = None;
        pcm.fill([0; 2]);
        core.menu.message(
            &mut core.frame,
            "Cannot continue",
            &error,
            "Check disc and save, then restart content",
        );
    }
    core.frame.pixels.as_ptr()
}

#[unsafe(no_mangle)]
unsafe extern "C" fn tenchu_unload(core: *mut Core) {
    if !core.is_null() {
        drop(unsafe { Box::from_raw(core) });
    }
}
