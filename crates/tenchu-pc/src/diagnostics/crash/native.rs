use super::{SAMPLING, Sample, compressed, minimum};
use crate::{
    diagnostics,
    storage::{self, UserFile},
};
use serde_json::{Value, json};
use std::{
    backtrace::Backtrace,
    cell::Cell,
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{
        OnceLock,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc,
    },
    thread,
    time::{SystemTime, UNIX_EPOCH},
};
use tenchu_assets::Result;

#[cfg(not(target_os = "android"))]
mod desktop;
mod journal;
#[cfg(not(target_os = "android"))]
pub(crate) use desktop::helper;
#[cfg(target_os = "android")]
pub(crate) use journal::recover;

const SNAPSHOT: &str = "snapshot.json.gz";
const MAX_TRACE: u64 = 256 * 1024;
static RECORDER: OnceLock<Recorder> = OnceLock::new();
static LAST_TICK: AtomicU64 = AtomicU64::new(0);
static FAILED: AtomicBool = AtomicBool::new(false);
static BUSY: AtomicBool = AtomicBool::new(false);

struct Recorder {
    dir: PathBuf,
    paths: Vec<String>,
    sender: mpsc::SyncSender<Option<Sample>>,
}

pub(crate) struct Run {
    dir: PathBuf,
    lease: File,
    writer: thread::JoinHandle<()>,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

pub(super) fn ready(tick: u64) -> bool {
    if RECORDER.get().is_none() {
        return false;
    }
    LAST_TICK.store(tick, Ordering::Relaxed);
    !BUSY.load(Ordering::Acquire)
}

pub(super) fn submit(sample: Sample) {
    if let Some(recorder) = RECORDER.get() {
        BUSY.store(true, Ordering::Release);
        if recorder.sender.try_send(Some(sample)).is_err() {
            BUSY.store(false, Ordering::Release);
        }
    }
}

pub(crate) fn start() -> Option<Run> {
    if std::env::var_os("TENCHU_CRASH_REPORTS").as_deref() == Some("0".as_ref()) {
        return None;
    }
    match Run::new() {
        Ok(run) => Some(run),
        Err(e) => {
            eprintln!("Crash reporting unavailable: {e}");
            None
        }
    }
}

impl Run {
    fn new() -> Result<Self> {
        let root = UserFile::CrashReports.path()?;
        let (dir, lease) = journal::create(&root)?;
        if storage::launcher_data().is_some() {
            let latest = root.join("tenchu.log");
            let previous = root.join("tenchu-previous.log");
            let _ = storage::replace_file(&previous, &root.join("tenchu-older.log"));
            let _ = storage::replace_file(&latest, &previous);
            let _ =
                storage::atomic_write(&latest, format!("{}\n", diagnostics::build()).as_bytes());
        }
        let path = dir.join(SNAPSHOT);
        let (sender, rx) = mpsc::sync_channel::<Option<Sample>>(1);
        let writer = thread::Builder::new()
            .name("crash snapshot".into())
            .spawn(move || {
                while let Ok(Some(sample)) = rx.recv() {
                    if let Ok(bytes) = compressed(&sample()) {
                        let _ = storage::atomic_write(&path, &bytes);
                    }
                    BUSY.store(false, Ordering::Release);
                }
            })
            .map_err(|e| e.to_string())?;
        let paths = diagnostics::report::paths(String::new(), [root]);
        RECORDER
            .set(Recorder {
                dir: dir.clone(),
                paths,
                sender,
            })
            .map_err(|_| "Already recording")?;
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if !SAMPLING.try_with(Cell::get).unwrap_or(false) {
                let message = info.payload_as_str().unwrap_or("Non-text panic");
                let location = info.location().map(|l| {
                    let name = l.file().rsplit(['/', '\\']).next().unwrap_or("unknown");
                    format!("{name}:{}:{}", l.line(), l.column())
                });
                record_fault("panic", message, location);
            }
            previous(info);
        }));
        #[cfg(not(target_os = "android"))]
        if !cfg!(test) {
            desktop::launch(&dir);
        }
        Ok(Self { dir, lease, writer })
    }

    // Explicit only. A panic during unwinding, abort, or native crash must
    // leave the recovery files in place for the other process.
    pub(crate) fn finish(self) -> bool {
        if let Some(recorder) = RECORDER.get() {
            let _ = recorder.sender.send(None);
        }
        let _ = self.writer.join();
        let failed = FAILED.load(Ordering::Acquire);
        if !failed {
            let _ = fs::remove_file(self.dir.join(SNAPSHOT));
        }
        drop(self.lease);
        if !failed {
            journal::cleanup(&self.dir);
        }
        failed
    }
}

pub(crate) fn launcher_log(message: &str) {
    if let Some(recorder) = RECORDER.get()
        && storage::launcher_data().is_some()
        && let Some(root) = recorder.dir.parent()
        && let Ok(mut log) = fs::OpenOptions::new()
            .append(true)
            .open(root.join("tenchu.log"))
    {
        let mut text = Value::String(message.chars().take(4096).collect());
        diagnostics::redact_paths(&mut text, &recorder.paths);
        let _ = writeln!(log, "{}", text.as_str().unwrap_or_default());
    }
}

fn fatal(error: &str) {
    if RECORDER.get().is_some() && !FAILED.swap(true, Ordering::AcqRel) {
        record_fault("game-error", error, None);
    }
}

fn record_fault(kind: &str, message: &str, location: Option<String>) {
    let Some(recorder) = RECORDER.get() else {
        return;
    };
    // An independent file needs no game locks or cooperation from the writer.
    // Commit the reason first. Stack walking or symbol resolution can fail.
    let Ok(mut file) = File::create_new(recorder.dir.join(kind)) else {
        return;
    };
    let mut cause = json!({
        "kind":kind,"unix_ms":now(),"tick":LAST_TICK.load(Ordering::Relaxed),
        "message":message.chars().take(4096).collect::<String>(),
        "thread":thread::current().name(),"location":location
    });
    diagnostics::redact_paths(&mut cause, &recorder.paths);
    let _ = writeln!(file, "{cause}");
    let _ = file.sync_all();
    launcher_log(&cause.to_string());
    let trace = Backtrace::force_capture().to_string();
    let mut trace = Value::String(trace.chars().take(MAX_TRACE as usize).collect());
    diagnostics::redact_paths(&mut trace, &recorder.paths);
    let _ = file.write_all(trace.as_str().unwrap_or_default().as_bytes());
    let _ = file.sync_all();
}

/// Only ask the real F1 exporter to walk the world after the event loop has
/// failed. A failed export still leaves a separate, previously good snapshot.
pub(crate) fn run_app<T>(
    app: &mut T,
    run: impl FnOnce(&mut T) -> Result<()>,
    report: impl FnOnce(&T) -> Result<Vec<u8>>,
) -> Result<()> {
    use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
    let Some(recorder) = RECORDER.get() else {
        return run(app);
    };
    let result = catch_unwind(AssertUnwindSafe(|| run(app)));
    if let Ok(Err(error)) = &result {
        if error == "Video export cancelled" {
            return Err(error.clone());
        }
        fatal(error);
    }
    if !matches!(&result, Ok(Ok(()))) {
        SAMPLING.set(true);
        let _ = catch_unwind(AssertUnwindSafe(|| {
            if let Ok(bytes) = report(app)
                && let Ok(full) = diagnostics::decode(&bytes)
                && let Ok(compressed) = compressed(&full)
            {
                let _ = storage::atomic_write(&recorder.dir.join("full.json.gz"), &compressed);
            }
        }));
        SAMPLING.set(false);
    }
    result.unwrap_or_else(|panic| resume_unwind(panic))
}

#[cfg(all(test, not(target_os = "android")))]
mod tests;
