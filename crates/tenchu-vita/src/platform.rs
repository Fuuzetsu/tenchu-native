use std::{
    ffi::{c_char, c_void},
    path::Path,
    ptr, slice,
    sync::mpsc::{self, Receiver, Sender},
    time::Duration,
};
use tenchu_assets::{
    Result,
    disc::{Disc, SectorFormat},
};
use tenchu_core::{
    clock::GameClock,
    input::{CROSS, START},
};
use tenchu_vita::{
    HEIGHT, WIDTH,
    audio::{Audio, Command, RATE},
    campaign::{Campaign, Screen},
    controls,
    menu::Menu,
    render::Frame,
    storage::{self, Track},
};

const ROOT: &str = "ux0:data/tenchu";
const BIN: &str = "ux0:data/tenchu/gaisen.bin";
const PITCH: usize = 512;
const ROWS: usize = 272;

#[unsafe(no_mangle)]
static _newlib_heap_size_user: u32 = 160 * 1024 * 1024;
#[unsafe(no_mangle)]
static sceUserMainThreadStackSize: u32 = 2 * 1024 * 1024;

// ABI from the VitaSDK psp2common display and controller headers.
#[repr(C)]
struct Display {
    size: u32,
    base: *mut u32,
    pitch: u32,
    format: u32,
    width: u32,
    height: u32,
}

#[derive(Default)]
#[repr(C)]
struct Pad {
    timestamp: u64,
    buttons: u32,
    sticks: [u8; 4],
    pressure: [u8; 16],
}

const _: () = assert!(size_of::<Display>() == 24 && size_of::<Pad>() == 32);

#[link(name = "SceDisplay_stub")]
#[link(name = "SceSysmem_stub")]
#[link(name = "SceLibKernel_stub")]
#[link(name = "SceCtrl_stub")]
#[link(name = "SceProcessmgr_stub")]
#[link(name = "SceAudio_stub")]
#[link(name = "ScePower_stub")]
unsafe extern "C" {
    fn sceKernelAllocMemBlock(name: *const c_char, kind: u32, size: u32, opt: *const c_void)
    -> i32;
    fn sceKernelGetMemBlockBase(block: i32, base: *mut *mut u32) -> i32;
    fn sceDisplaySetFrameBuf(frame: *const Display, sync: i32) -> i32;
    fn sceDisplayWaitVblankStart() -> i32;
    fn sceKernelGetProcessTimeWide() -> u64;
    fn scePowerSetArmClockFrequency(mhz: i32) -> i32;
    fn sceCtrlSetSamplingMode(mode: i32) -> i32;
    fn sceCtrlPeekBufferPositive(port: i32, pad: *mut Pad, count: i32) -> i32;
    fn sceAudioOutOpenPort(kind: i32, len: i32, freq: i32, mode: i32) -> i32;
    fn sceAudioOutOutput(port: i32, data: *const i16) -> i32;
    fn sceAudioOutReleasePort(port: i32) -> i32;
}

struct Video {
    buffers: *mut u32,
    back: usize,
}

impl Video {
    fn new() -> Option<Self> {
        let mut buffers = ptr::null_mut();
        // Two 512-pitch scanout buffers, rounded up to 256 KiB CDRAM blocks.
        let bytes = (2 * PITCH * ROWS * size_of::<u32>()).next_multiple_of(256 * 1024);
        unsafe {
            let id =
                sceKernelAllocMemBlock(c"Tenchu".as_ptr(), 0x09408060, bytes as u32, ptr::null());
            if id < 0 || sceKernelGetMemBlockBase(id, &mut buffers) < 0 {
                return None;
            }
            ptr::write_bytes(buffers, 0, 2 * PITCH * ROWS);
        }
        Some(Self { buffers, back: 0 })
    }

    fn show(&mut self, frame: &Frame) {
        // Only write the back buffer. Keep the block alive for the entire
        // process, including the vblank after the last display submission.
        unsafe {
            let base = self.buffers.add(self.back * PITCH * ROWS);
            for (y, row) in frame.pixels.chunks_exact(WIDTH).enumerate() {
                let at = (y + (ROWS - HEIGHT) / 2) * PITCH + (480 - WIDTH) / 2;
                slice::from_raw_parts_mut(base.add(at), WIDTH).copy_from_slice(row);
            }
            let display = Display {
                size: size_of::<Display>() as u32,
                base,
                pitch: PITCH as u32,
                format: 0,
                width: 480,
                height: ROWS as u32,
            };
            sceDisplaySetFrameBuf(&display, 1);
            self.back ^= 1;
        }
        vblank();
    }
}

fn vblank() {
    unsafe {
        sceDisplayWaitVblankStart();
    }
}

fn sample() -> u16 {
    let mut pad = Pad::default();
    if unsafe { sceCtrlPeekBufferPositive(0, &mut pad, 1) } > 0 {
        controls(pad.buttons, pad.sticks)
    } else {
        0
    }
}

fn time() -> u64 {
    unsafe { sceKernelGetProcessTimeWide() }
}

fn output(disc: Disc<Track>, receiver: Receiver<Command>) {
    let mut audio = Audio::new(disc);
    let mut samples = [[0i16; 2]; 1024];
    // SceAudio main port, signed 16-bit interleaved stereo at 48 kHz.
    let port = unsafe { sceAudioOutOpenPort(0, samples.len() as i32, RATE as i32, 1) };
    if port < 0 {
        return;
    }
    'output: loop {
        loop {
            match receiver.try_recv() {
                Ok(command) => {
                    if let Err(e) = audio.command(command) {
                        eprintln!("{e}");
                    }
                }
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => break 'output,
            }
        }
        if let Err(e) = audio.fill(&mut samples) {
            eprintln!("{e}");
            let _ = audio.command(Command::Stop);
            samples.fill([0; 2]);
        }
        if unsafe { sceAudioOutOutput(port, samples.as_ptr().cast()) } < 0 {
            break;
        }
    }
    unsafe {
        sceAudioOutReleasePort(port);
    }
}

fn start_audio() -> Result<Sender<Command>> {
    let disc = Disc::detect(Track::open(Path::new(BIN))?)?;
    let (sender, receiver) = mpsc::channel();
    std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(move || output(disc, receiver))
        .map_err(|e| e.to_string())?;
    Ok(sender)
}

fn play(video: &mut Video, frame: &mut Frame, menu: &mut Menu) -> Result<()> {
    let dir = Path::new(ROOT);
    let _ = std::fs::create_dir_all(dir);
    let assets = storage::open(Path::new(BIN))?;
    if assets.disc.format() != SectorFormat::Mode2 {
        return Err("Use a raw MODE2/2352 Track 1 BIN for disc audio.".into());
    }
    assets.verify_contents()?;
    let mut campaign = Campaign::new(assets, storage::read_save(dir)?)?;
    menu.load(&campaign)?;
    let audio = start_audio()?;
    let send = |cmd| {
        let _ = audio.send(cmd);
    };
    let mut previous = sample();
    let mut clock = GameClock::default();
    let mut last = time();
    let mut redraw = true;
    let mut latched = 0;
    let mut suppress = 0;
    loop {
        let now = time();
        let held = sample();
        let pressed = held & !previous;
        previous = held;
        suppress &= held;
        let playing = matches!(campaign.screen, Screen::Playing);
        if pressed != 0 {
            let paused = matches!(campaign.screen, Screen::Paused);
            if campaign.menu(pressed) {
                menu.message(
                    frame,
                    "Loading mission",
                    &campaign.stage().name,
                    "Reading the disc",
                );
                video.show(frame);
                send(Command::Bank(campaign.launch(dir)?));
            }
            let active = matches!(campaign.screen, Screen::Playing);
            if playing != active {
                if active {
                    send(Command::Pause(false));
                    clock.discard_host_backlog();
                    last = time();
                    // A held menu confirmation should not become a jump.
                    suppress = held;
                    latched = 0;
                    continue;
                }
                send(Command::Pause(true));
            } else if paused && campaign.game.is_none() {
                send(Command::Stop);
            }
            redraw = true;
        }
        if matches!(campaign.screen, Screen::Playing) {
            latched |= pressed;
            let elapsed = now.saturating_sub(last);
            last = now;
            // A system suspend must not become hours of unattended play.
            if elapsed < 1_000_000 {
                clock.elapse(Duration::from_micros(elapsed));
            }
            if clock.step().is_none() {
                vblank();
                continue;
            }
            loop {
                campaign.tick((held | latched) & !(START | suppress), dir, send)?;
                latched = 0;
                if campaign.game.is_none() || clock.step().is_none() {
                    break;
                }
            }
            if let Some(game) = &campaign.game {
                frame.draw(game)?;
                video.show(frame);
                continue;
            }
            redraw = true;
        }
        if redraw {
            menu.draw(frame, &campaign);
            video.show(frame);
            redraw = false;
        } else {
            vblank();
        }
    }
}

pub fn run() {
    let Some(mut video) = Video::new() else {
        return;
    };
    unsafe {
        scePowerSetArmClockFrequency(444);
        sceCtrlSetSamplingMode(1);
    }
    let mut menu = Menu::default();
    let mut frame = Frame::default();
    loop {
        menu.message(
            &mut frame,
            "Tenchu Native",
            "Checking Shinobi Gaisen (SLPS-019.01)...",
            BIN,
        );
        video.show(&frame);
        if let Err(e) = play(&mut video, &mut frame, &mut menu) {
            menu.message(
                &mut frame,
                "Cannot continue",
                &e,
                "X   Retry       Track 1   ux0:data/tenchu/gaisen.bin",
            );
            video.show(&frame);
            while sample() & CROSS != 0 {
                vblank();
            }
            while sample() & CROSS == 0 {
                vblank();
            }
        }
    }
}
