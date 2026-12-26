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
    storage::{Checkpoints, Source, Track},
};
use tenchu_core::{TICKS_PER_SECOND, input::CROSS};

unsafe extern "C" {
    fn ps4_open() -> i64;
    fn ps4_read(offset: u64, dest: *mut u8, size: usize) -> bool;
    fn ps4_load(backup: bool, dest: *mut u8, size: usize) -> i32;
    fn ps4_save(backup: bool, src: *const u8, size: usize) -> bool;
    fn ps4_pad() -> u32;
    fn ps4_show(pixels: *const u32);
    fn ps4_output(samples: *const i16) -> bool;
    fn sceKernelGetProcessTime() -> u64;
    fn sceKernelUsleep(micros: u32) -> i32;
}

struct DiscFile;

impl Source for DiscFile {
    fn read_block(&mut self, offset: u64, dest: &mut [u8]) -> Result<()> {
        if unsafe { ps4_read(offset, dest.as_mut_ptr(), dest.len()) } {
            Ok(())
        } else {
            Err(format!("Disc read failed at byte {offset}"))
        }
    }
}

impl Checkpoints for DiscFile {
    fn read_bytes(&self, backup: bool, bytes: &mut [u8]) -> i32 {
        unsafe { ps4_load(backup, bytes.as_mut_ptr(), bytes.len()) }
    }

    fn write_bytes(&self, backup: bool, bytes: &[u8]) -> bool {
        unsafe { ps4_save(backup, bytes.as_ptr(), bytes.len()) }
    }
}

fn sample() -> u16 {
    tenchu_console::controls(unsafe { ps4_pad() })
}

fn display(frame: &Frame) {
    const _: () = assert!(tenchu_console::WIDTH == 360 && tenchu_console::HEIGHT == 270);
    unsafe { ps4_show(frame.pixels.as_ptr()) };
}

fn wait() {
    unsafe { sceKernelUsleep(1000) };
}

struct Ps4 {
    audio: Audio<Track<DiscFile>>,
    pending: super::audio::Output,
    error: Option<String>,
}

impl Device for Ps4 {
    fn sample(&self) -> u16 {
        sample()
    }
    fn time(&self) -> u64 {
        unsafe { sceKernelGetProcessTime() }
    }
    fn wait(&self) {
        wait();
    }
    fn show(&mut self, frame: &Frame) {
        display(frame);
    }

    fn send(&mut self, command: Command) {
        if matches!(command, Command::Stop | Command::Bank(_)) {
            self.pending = super::audio::Output::default();
        }
        if let Err(error) = self.audio.command(command) {
            self.error = Some(error);
        }
    }

    fn audio_tick(&mut self) -> Result<()> {
        if let Some(error) = self.error.take() {
            return Err(error);
        }
        let mut samples = [[0; 2]; (RATE / TICKS_PER_SECOND) as usize];
        self.audio.fill(&mut samples)?;
        self.pending.push(&samples, |block| unsafe {
            ps4_output(block.as_ptr().cast())
        })
    }
}

fn play(frame: &mut Frame, menu: &mut Menu) -> Result<()> {
    let length = unsafe { ps4_open() };
    if length <= 0 {
        return Err("Place your Track 1 BIN at /data/tenchu/gaisen.bin".into());
    }
    let open = || Disc::detect(Track::buffered(DiscFile, length as u64));
    let disc = open()?;
    if disc.format() != SectorFormat::Mode2 {
        return Err("Use the raw MODE2/2352 Track 1 BIN for disc audio.".into());
    }
    let mut campaign = Campaign::new(GameAssets::open(disc)?, DiscFile.load()?)?;
    menu.load(&campaign)?;
    let mut device = Ps4 {
        audio: Audio::new(open()?),
        pending: super::audio::Output::default(),
        error: None,
    };
    tenchu_console::play(&mut device, &mut campaign, frame, menu, |save| {
        DiscFile.persist(save)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn tenchu_main() -> ! {
    let mut frame = Frame::default();
    let mut menu = Menu::new([
        "Left stick or D-pad   Move       L2 / R2   Items",
        "L1   Look       R1   Crouch       Touchpad   Map",
    ]);
    loop {
        menu.message(
            &mut frame,
            "Tenchu Native",
            "Checking Shinobi Gaisen (SLPS-019.01)...",
            "PlayStation 4",
        );
        display(&frame);
        if let Err(error) = play(&mut frame, &mut menu) {
            menu.message(&mut frame, "Cannot continue", &error, "X   Retry");
            display(&frame);
            while sample() & CROSS != 0 {
                wait();
            }
            while sample() & CROSS == 0 {
                wait();
            }
        }
    }
}
