use super::*;
use std::process::{Command, Stdio};

#[cfg(target_os = "linux")]
mod linux;

const WATCH: &str = "--watch-game-exit";
const TITLE: &str = "Tenchu Native — crash report";
const HEADING: &str = "Tenchu Native ended unexpectedly.";
const SHARING: &str = "Please send this file to the developer with a description of what you were doing. It includes game settings and recent gameplay inputs. Review it before sharing. Nothing has been uploaded.";

fn launcher() -> std::io::Result<PathBuf> {
    let exe = std::env::current_exe()?;
    // packaging/tenchu-linux.sh runs the bundled dynamic loader explicitly.
    // In that case /proc/self/exe is the loader. Re-enter via the script so
    // the child gets the same library path as the game.
    #[cfg(target_os = "linux")]
    if exe
        .file_name()
        .is_some_and(|n| n.as_encoded_bytes().starts_with(b"ld-linux-"))
        && let Some(bundle) = exe.parent().and_then(Path::parent)
        && bundle.join("libexec/tenchu-native").is_file()
    {
        return Ok(bundle.join("tenchu-native"));
    }
    Ok(exe)
}

pub(super) fn launch(dir: &Path) {
    let result = launcher().and_then(|exe| {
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

#[derive(Default)]
struct Dialogs {
    #[cfg(target_os = "linux")]
    events: Option<winit::event_loop::EventLoop<()>>,
}

impl Dialogs {
    fn notify(&mut self, path: &Path) {
        let text = format!(
            "{HEADING}\n\nCrash report saved to\n{}\n\n{SHARING}",
            path.display()
        );
        eprintln!("{text}");
        #[cfg(target_os = "linux")]
        self.show(&text, path);
        #[cfg(not(target_os = "linux"))]
        rfd::MessageDialog::new()
            .set_title(TITLE)
            .set_level(rfd::MessageLevel::Error)
            .set_description(text)
            .show();
    }
}

pub(crate) fn helper() -> bool {
    let mut args = std::env::args_os().skip(1);
    if args.next().is_none_or(|arg| arg != WATCH) {
        return false;
    }
    let Ok(root) = UserFile::CrashReports.path() else {
        return true;
    };
    let mut dialogs = Dialogs::default();
    if let Some(old) = journal::recover(&root) {
        dialogs.notify(&old);
    }
    if let Some(name) = args.next()
        && Path::new(&name).file_name() == Some(name.as_os_str())
        && let Some(path) = journal::finish(&root.join(name), true)
    {
        dialogs.notify(&path);
    }
    true
}
