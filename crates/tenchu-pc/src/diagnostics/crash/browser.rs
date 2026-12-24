use super::{Cell, Sample, compressed, json, minimum};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(module = "/web/host.js")]
extern "C" {
    #[wasm_bindgen(catch)]
    fn show_crash_report(data: &[u8]) -> Result<(), JsValue>;
    fn wasm_backtrace() -> String;
}

// There is no native writer or independent process in a browser. Defer
// serialization and compression until the hook actually needs this sample.
thread_local! {
    static LAST:Cell<Option<Sample>>=const {Cell::new(None)};
}

pub(super) fn submit(sample: Sample) {
    LAST.set(Some(sample));
}

pub(crate) fn install() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let mut report = LAST.take().map_or_else(minimum, |sample| sample());
        report["crash"] = json!({
            "kind":"panic",
            "message":info.payload_as_str().unwrap_or("Non-text panic").chars().take(4096).collect::<String>(),
            "location":info.location().map(|loc|format!("{}:{}",loc.file().rsplit('/').next().unwrap_or("unknown"),loc.line())),
            "backtrace":wasm_backtrace()
        });
        if let Ok(data) = compressed(&report) {
            let _ = show_crash_report(&data);
        }
        previous(info);
    }));
}
