use tenchu_assets::{
    Result,
    disc::{Disc, SectorFormat},
};
use tenchu_console::{
    Device,
    audio::{Audio, Command, RATE},
    menu::Menu,
    render::Frame,
    storage::{Checkpoints, Source, Track},
};
use tenchu_core::{TICKS_PER_SECOND, input::CROSS};

// Keep the EE boundary to at most four 32-bit arguments, with no floating
// point or wide returns. See the o32 to n32 stack adapter in packaging/ps2.
unsafe extern "C" {
    fn ps2_open(second: i32) -> i32;
    fn ps2_read(offset: u32, dest: *mut u8, size: usize) -> i32;
    fn ps2_load(backup: i32, dest: *mut u8, size: usize) -> i32;
    fn ps2_save(backup: i32, src: *const u8, size: usize) -> i32;
    fn ps2_pad() -> u32;
    fn ps2_time(micros: *mut u64);
    fn ps2_wait();
    fn ps2_show(pixels: *const u32);
    fn ps2_audio(samples: *const i16, size: usize);
}

struct Bin;

impl Source for Bin {
    fn read_block(&mut self, offset: u64, dest: &mut [u8]) -> Result<()> {
        if unsafe { ps2_read(offset as u32, dest.as_mut_ptr(), dest.len()) } != 0 {
            return Err(format!("Disc read failed at byte {offset}"));
        }
        Ok(())
    }
}

#[cfg(feature = "tenchu2")]
mod sequel;
#[cfg(not(feature = "tenchu2"))]
use tenchu_core::progress::save::Save as Checkpoint;
#[cfg(feature = "tenchu2")]
use {sequel::play, tenchu_core::tenchu2::progress::Progress as Checkpoint};

impl Checkpoints<Checkpoint> for Bin {
    fn read_bytes(&self, backup: bool, bytes: &mut [u8]) -> i32 {
        unsafe { ps2_load(backup.into(), bytes.as_mut_ptr(), bytes.len()) }
    }
    fn write_bytes(&self, backup: bool, bytes: &[u8]) -> bool {
        unsafe { ps2_save(backup.into(), bytes.as_ptr(), bytes.len()) == 0 }
    }
}

struct Ps2 {
    gs: crate::gs::Graphics,
    audio: Audio<Track<Bin>>,
}

fn sample() -> u16 {
    tenchu_console::controls(unsafe { ps2_pad() })
}

fn display(frame: &Frame) {
    const _: () = assert!(tenchu_console::WIDTH == 360 && tenchu_console::HEIGHT == 270);
    unsafe { ps2_show(frame.pixels.as_ptr()) };
}

impl Device for Ps2 {
    fn sample(&self) -> u16 {
        sample()
    }
    fn time(&self) -> u64 {
        let mut now = 0;
        unsafe { ps2_time(&mut now) };
        now
    }
    fn wait(&self) {
        unsafe { ps2_wait() }
    }
    fn show(&mut self, frame: &Frame) {
        display(frame);
    }
    fn draw(&mut self, _: &mut Frame, game: &tenchu_core::game::Game) -> Result<()> {
        self.gs.draw(game)
    }
    fn send(&mut self, command: Command) {
        if matches!(command, Command::Bank(_)) {
            self.gs.invalidate();
        }
        if self.audio.command(command).is_err() {
            let _ = self.audio.command(Command::Track(None));
        }
    }
    fn audio_tick(&mut self) -> Result<()> {
        let mut samples = [[0i16; 2]; (RATE / TICKS_PER_SECOND) as usize];
        self.audio.fill(&mut samples)?;
        unsafe { ps2_audio(samples.as_ptr().cast(), size_of_val(&samples)) };
        Ok(())
    }
}

#[cfg(not(feature = "tenchu2"))]
fn play(frame: &mut Frame, menu: &mut Menu) -> Result<()> {
    use tenchu_assets::game::GameAssets;
    use tenchu_console::campaign::Campaign;
    use tenchu_core::input::SELECT;
    let length = unsafe { ps2_open(0) };
    if length <= 0 {
        return Err("Place gaisen.bin in mass:/tenchu/ or on the emulator's host: drive.".into());
    }
    let open = || Disc::detect(Track::buffered(Bin, length as u64));
    let disc = open()?;
    if disc.format() != SectorFormat::Mode2 {
        return Err("Use the raw MODE2/2352 Track 1 BIN for disc audio.".into());
    }
    let assets = GameAssets::open(disc)?;
    if sample() & SELECT != 0 {
        menu.message(
            frame,
            "Verifying disc",
            "Checking all base artwork",
            "This can take several minutes over USB",
        );
        display(frame);
        assets.verify_contents()?;
    }
    let mut campaign = Campaign::new(assets, Bin.load()?)?;
    menu.load(&campaign)?;
    let mut device = Ps2 {
        gs: crate::gs::Graphics::default(),
        audio: Audio::new(open()?),
    };
    tenchu_console::play(&mut device, &mut campaign, frame, menu, |save| {
        Bin.persist(save)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn tenchu_main() -> ! {
    let mut frame = Frame::menu();
    let mut menu = Menu::new([
        "Left stick or D-pad   Move       L2 / R2   Items",
        "L1   Look       R1   Crouch       Hold Select   Map",
    ]);
    loop {
        menu.message(
            &mut frame,
            "Tenchu Native",
            #[cfg(feature = "tenchu2")]
            "Checking Tenchu 2 (SLPS-030.40)...",
            #[cfg(not(feature = "tenchu2"))]
            "Checking Shinobi Gaisen (SLPS-019.01)...",
            #[cfg(feature = "tenchu2")]
            "PlayStation 2   /   Japanese edition",
            #[cfg(not(feature = "tenchu2"))]
            "PlayStation 2   /   Hold Select for full verification",
        );
        display(&frame);
        if let Err(error) = play(&mut frame, &mut menu) {
            menu.message(&mut frame, "Cannot continue", &error, "X   Retry");
            display(&frame);
            while sample() & CROSS != 0 {
                unsafe { ps2_wait() }
            }
            while sample() & CROSS == 0 {
                unsafe { ps2_wait() }
            }
        }
    }
}
