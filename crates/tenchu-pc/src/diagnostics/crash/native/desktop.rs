use super::*;
use std::process::{Command, Stdio};

const WATCH: &str = "--watch-game-exit";

pub(super) fn launch(dir: &Path) {
    let result = std::env::current_exe().and_then(|exe| {
        let mut command = Command::new(exe);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
        }
        command
            .arg(WATCH)
            .arg(dir.file_name().unwrap())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .spawn()
    });
    if let Err(e) = result {
        eprintln!("Crash recovery deferred to the next launch: {e}");
    }
}

fn notify(path: &Path) {
    let text = format!(
        "Tenchu Native ended unexpectedly.\n\nCrash report saved to\n{}\n\nPlease send this file to the developer with a description of what you were doing. It includes game settings and recent gameplay inputs. Review it before sharing. Nothing has been uploaded.",
        path.display()
    );
    eprintln!("{text}");
    rfd::MessageDialog::new()
        .set_title("Tenchu Native — crash report")
        .set_level(rfd::MessageLevel::Error)
        .set_description(text)
        .show();
}

pub(crate) fn helper() -> bool {
    let mut args = std::env::args_os().skip(1);
    if args.next().is_none_or(|arg| arg != WATCH) {
        return false;
    }
    let Ok(root) = UserFile::CrashReports.path() else {
        return true;
    };
    if let Some(old) = journal::recover(&root) {
        notify(&old);
    }
    if let Some(name) = args.next()
        && Path::new(&name).file_name() == Some(name.as_os_str())
        && let Some(path) = journal::finish(&root.join(name), true)
    {
        notify(&path);
    }
    true
}
