use tenchu_assets::{
    Result,
    disc::{Disc, SectorFormat},
    game::GameAssets,
};
use tenchu_console::{
    Device,
    audio::{Audio, Command, RATE},
    campaign::Campaign,
    menu::Menu,
    render::Frame,
    storage::{Source, Track},
};
use tenchu_core::{
    TICKS_PER_SECOND,
    input::{CROSS, SELECT},
    progress::save::Save,
};

// Keep the EE boundary to at most four 32-bit arguments, with no floating
// point or wide returns. See the o32 to n32 stack adapter in packaging/ps2.
unsafe extern "C" {
    fn ps2_open() -> i32;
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

fn read(backup: bool) -> Result<Option<Save>> {
    let mut bytes = vec![0; Save::default().encode().len() + 1];
    let n = unsafe { ps2_load(backup.into(), bytes.as_mut_ptr(), bytes.len()) };
    match n {
        0 => Ok(None),
        ..0 => Err("Cannot read progress".into()),
        _ => Save::decode(&bytes[..n as usize]).map(Some),
    }
}

fn load() -> Result<Save> {
    match read(false) {
        Ok(Some(save)) => Ok(save),
        Ok(None) => Ok(read(true)?.unwrap_or_default()),
        Err(error) => read(true)?.ok_or(error),
    }
}

fn write(backup: bool, save: &Save) -> Result<()> {
    let bytes = save.encode();
    if unsafe { ps2_save(backup.into(), bytes.as_ptr(), bytes.len()) } != 0
        || read(backup)?.as_ref() != Some(save)
    {
        return Err("Cannot save progress. Check free space and write access.".into());
    }
    Ok(())
}

fn persist(save: &Save) -> Result<()> {
    // host: does not implement atomic rename. Keep a verified checkpoint
    // while replacing the main file, including after recovery from backup.
    if let Ok(Some(previous)) = read(false) {
        write(true, &previous)?;
    }
    write(false, save)
}

struct Ps2 {
    gs: crate::gs::Graphics,
    audio: Audio<Track<Bin>>,
}

fn sample() -> u16 {
    super::controls(unsafe { ps2_pad() })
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

fn play(frame: &mut Frame, menu: &mut Menu) -> Result<()> {
    let length = unsafe { ps2_open() };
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
    let mut campaign = Campaign::new(assets, load()?)?;
    menu.load(&campaign)?;
    let mut device = Ps2 {
        gs: crate::gs::Graphics::default(),
        audio: Audio::new(open()?),
    };
    tenchu_console::play(&mut device, &mut campaign, frame, menu, persist)
}

#[unsafe(no_mangle)]
pub extern "C" fn tenchu_main() -> ! {
    let mut frame = Frame::default();
    let mut menu = Menu::new([
        "Left stick or D-pad   Move       L2 / R2   Items",
        "L1   Look       R1   Crouch       Hold Select   Map",
    ]);
    loop {
        menu.message(
            &mut frame,
            "Tenchu Native",
            "Checking Shinobi Gaisen (SLPS-019.01)...",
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
