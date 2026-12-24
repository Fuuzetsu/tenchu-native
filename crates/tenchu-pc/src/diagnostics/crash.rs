//! Sample on a healthy frame. Never walk the live world from a panic hook.
#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use native::*;
#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(target_arch = "wasm32")]
pub(crate) use browser::install;

use serde_json::{Value, json};
use std::{
    cell::Cell,
    hash::{Hash, Hasher},
    path::Path,
    time::Duration,
};
use web_time::Instant;

thread_local! {
    static PREVIOUS: Cell<Option<(u64,Instant)>> = const {Cell::new(None)};
    static SAMPLING: Cell<bool> = const {Cell::new(false)};
}

pub(crate) fn frame<T: serde::Serialize + Send + 'static>(
    scene: impl Hash,
    tick: u64,
    settings: &crate::settings::Settings,
    store: &Path,
    make: impl FnOnce() -> (Value, T),
) {
    #[cfg(not(target_arch = "wasm32"))]
    if !native::ready(tick) {
        return;
    }
    #[cfg(target_arch = "wasm32")]
    let _ = tick;
    let mut hasher = std::hash::DefaultHasher::new();
    scene.hash(&mut hasher);
    let key = hasher.finish();
    let now = Instant::now();
    if PREVIOUS.get().is_some_and(|(before, time)| {
        now.duration_since(time)
            < if before == key {
                Duration::from_secs(5)
            } else {
                Duration::from_millis(200)
            }
    }) {
        return;
    }
    PREVIOUS.set(Some((key, now)));
    // An incomplete frame can lack state required by a manual report. Leave
    // the last successful sample intact if automatic collection fails.
    SAMPLING.set(true);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(make));
    SAMPLING.set(false);
    if let Ok((state, inputs)) = result {
        let settings = settings.clone();
        let directory = store.parent().map(Path::to_owned);
        let created = web_time::SystemTime::now()
            .duration_since(web_time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        submit(Box::new(move || {
            let mut report = minimum();
            report["created_unix_ms"] = created.into();
            report["snapshot_kind"] = "rolling".into();
            report["settings"] = super::report::settings_value(&settings);
            report["recent_inputs"] = serde_json::to_value(inputs).unwrap_or_default();
            if let Value::Object(state) = state {
                report.as_object_mut().unwrap().extend(state);
            }
            let paths = super::report::paths(settings.model_directory, directory);
            super::redact_paths(&mut report, &paths);
            report
        }));
    }
}

type Sample = Box<dyn FnOnce() -> Value + Send>;

#[cfg(target_arch = "wasm32")]
use browser::submit;
#[cfg(not(target_arch = "wasm32"))]
use native::submit;

fn minimum() -> Value {
    json!({"format":super::FORMAT,"schema_version":super::VERSION,
        "build":super::build(), "platform":super::environment::platform(),"engine":"startup","snapshot_kind":"startup"})
}

fn compressed(report: &Value) -> std::io::Result<Vec<u8>> {
    let mut gzip = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    serde_json::to_writer(&mut gzip, report)?;
    gzip.finish()
}
