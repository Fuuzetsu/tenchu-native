//! One directory per game process. The exclusive lease lives in the game, not
//! the helper. The OS drops it on abort, including stack overflow.
use super::*;

const PREFIX: &str = ".playing-";

pub(super) fn create(root: &Path) -> Result<(PathBuf, File)> {
    let id = format!("{}-{}", now(), std::process::id());
    let dir = root.join(format!("{PREFIX}{id}"));
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder
        .recursive(true)
        .create(root)
        .map_err(|e| e.to_string())?;
    builder
        .recursive(false)
        .create(&dir)
        .map_err(|e| e.to_string())?;
    let lease = File::create_new(dir.join("lease")).map_err(|e| e.to_string())?;
    lease.lock().map_err(|e| e.to_string())?;
    let mut initial = minimum();
    initial["created_unix_ms"] = now().into();
    storage::atomic_write(
        &dir.join(SNAPSHOT),
        &compressed(&initial).map_err(|e| e.to_string())?,
    )?;
    Ok((dir, lease))
}

pub(super) fn cleanup(dir: &Path) {
    // An interrupted atomic write can leave a temporary file.
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let name = entry.file_name();
            if name
                .to_string_lossy()
                .strip_prefix(".tenchu-")
                .and_then(|s| s.strip_suffix(".tmp"))
                .is_some_and(valid_id)
            {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
    for name in [
        SNAPSHOT,
        "full.json.gz",
        "complete.gz",
        "panic",
        "game-error",
        "lease",
    ] {
        let _ = fs::remove_file(dir.join(name));
    }
    let _ = fs::remove_dir(dir);
}

fn fault(dir: &Path) -> Value {
    for kind in ["game-error", "panic"] {
        let mut text = Vec::new();
        if let Ok(file) = File::open(dir.join(kind)) {
            let _ = file.take(MAX_TRACE + 32 * 1024).read_to_end(&mut text);
            let text = String::from_utf8_lossy(&text);
            let (line, stack) = text.split_once('\n').unwrap_or((&text, ""));
            let mut cause: Value = serde_json::from_str(line)
                .ok()
                .filter(Value::is_object)
                .unwrap_or_else(|| json!({"kind":kind}));
            if !stack.is_empty() {
                cause["backtrace"] = stack.into();
            }
            return cause;
        }
    }
    json!({"kind":"unexpected-exit","message":"The game ended without completing shutdown. A forced quit can also cause this. No panic backtrace is available."})
}

fn valid_id(id: &str) -> bool {
    id.split_once('-')
        .is_some_and(|(a, b)| a.parse::<u64>().is_ok() && b.parse::<u64>().is_ok())
}

pub(super) fn finish(dir: &Path, wait: bool) -> Option<PathBuf> {
    let name = dir.file_name()?.to_str()?;
    if !name.strip_prefix(PREFIX).is_some_and(valid_id)
        || !dir.symlink_metadata().ok()?.is_dir()
        || !dir.join(SNAPSHOT).is_file()
    {
        return None;
    }
    let lease = File::options()
        .read(true)
        .write(true)
        .open(dir.join("lease"))
        .ok()?;
    if wait {
        lease.lock().ok()?;
    } else {
        lease.try_lock().ok()?;
    }
    // Normal shutdown removes the snapshot before releasing the lease.
    let path = dir.join(SNAPSHOT);
    if !path.is_file() {
        return None;
    }
    let mut report = diagnostics::read(&path).unwrap_or_else(|_| minimum());
    if let Ok(mut full) = diagnostics::read(&dir.join("full.json.gz")) {
        if full["renderer"].is_null() {
            full["renderer"] = report["renderer"].take();
        }
        full["snapshot_kind"] = "full".into();
        report = full;
    }
    report["crash"] = fault(dir);
    report["crash"]["recovered_unix_ms"] = now().into();
    let output = dir.parent()?.join(format!(
        "tenchu-crash-{}.json.gz",
        name.strip_prefix(PREFIX)?
    ));
    let bytes = compressed(&report).ok()?;
    // Publish from the private directory only after the file is complete.
    let publish = || -> Result<()> {
        let pending = dir.join("complete.gz");
        storage::atomic_write(&pending, &bytes)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&pending, fs::Permissions::from_mode(0o600))
                .map_err(|e| e.to_string())?;
        }
        storage::replace_file(&pending, &output).map_err(|e| e.to_string())
    };
    if let Err(error) = publish() {
        eprintln!(
            "Could not finish crash report: {error}. Recovery snapshot: {}",
            path.display()
        );
        return Some(path);
    }
    let _ = fs::remove_file(path);
    drop(lease);
    cleanup(dir);
    Some(output)
}

pub(crate) fn recover(root: &Path) -> Option<PathBuf> {
    fs::read_dir(root)
        .ok()?
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| finish(&e.path(), false))
        .max()
}
