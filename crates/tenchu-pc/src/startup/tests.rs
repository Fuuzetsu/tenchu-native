use super::*;
use std::{cell::RefCell, fs};

fn select_with<T>(
    explicit: Option<&Path>,
    saved: Option<&Path>,
    open: impl Fn(&Path) -> Result<T>,
    choose: impl FnOnce() -> Result<Option<(PathBuf, T)>>,
) -> Result<Option<(PathBuf, T)>> {
    resolve(
        explicit,
        saved.and_then(registered_path),
        open,
        |_| choose(),
        |_, _| unreachable!(),
        |path, _| saved.map_or(Ok(()), |file| save_path(file, path)),
    )
}

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "tenchu-disc-startup-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn remembers_absolute_paths_and_explicit_failure_does_not_fall_back_or_replace_them() {
    let fixture = Fixture::new();
    let saved = fixture.0.join("last-disc.json");
    let relative = Path::new("Cargo.toml");
    let absolute = std::path::absolute(relative).unwrap();
    assert!(relative.is_file());
    select_with(
        Some(relative),
        Some(&saved),
        |_| Ok(()),
        || panic!("Explicit path must skip picker"),
    )
    .unwrap();
    assert_eq!(remembered_path(&saved), Some(absolute.clone()));

    let opened = RefCell::new(Vec::new());
    let result = select_with(
        None,
        Some(&saved),
        |path| {
            opened.borrow_mut().push(path.to_owned());
            Ok(42)
        },
        || panic!("Valid previous disc must skip picker"),
    )
    .unwrap()
    .unwrap();
    assert_eq!(result, (absolute.clone(), 42));
    assert_eq!(opened.borrow().as_slice(), std::slice::from_ref(&absolute));

    let bad = fixture.0.join("unsupported.cue");
    let result = select_with(
        Some(&bad),
        Some(&saved),
        |path| {
            assert_eq!(path, bad);
            Err::<(), _>("Wrong disc".into())
        },
        || panic!("An explicit failure must not open a different disc"),
    );
    assert_eq!(result.unwrap_err(), "Wrong disc");
    assert_eq!(remembered_path(&saved), Some(absolute));

    let replacement = fixture.0.join("忍者 — another disc.cue");
    fs::write(&replacement, b"fixture").unwrap();
    select_with(
        Some(&replacement),
        Some(&saved),
        |_| Ok(()),
        || panic!("Unexpected picker"),
    )
    .unwrap();
    assert_eq!(remembered_path(&saved), Some(replacement));
}

#[test]
fn missing_damaged_or_invalid_cache_recovers_through_picker_without_blocking_play() {
    let fixture = Fixture::new();
    let saved = fixture.0.join("last-disc.json");
    let disc = fixture.0.join("game.cue");
    fs::write(&disc, b"fixture").unwrap();
    let choose = || Ok(Some((disc.clone(), 7)));

    let selected = select_with(None, Some(&saved), |_| panic!("No saved disc"), choose).unwrap();
    assert_eq!(selected, Some((disc.clone(), 7)));
    assert_eq!(remembered_path(&saved), Some(disc.clone()));

    let selected = select_with(
        None,
        Some(&saved),
        |_| Err("Referenced BIN missing or hashes wrong".into()),
        || Ok(None::<(PathBuf, ())>),
    )
    .unwrap();
    assert!(selected.is_none());
    assert_eq!(
        remembered_path(&saved),
        Some(disc.clone()),
        "Cancelling must not overwrite the last selection"
    );

    fs::remove_file(&disc).unwrap();
    assert!(
        select_with(
            None,
            Some(&saved),
            |_| panic!("Missing file must not be opened"),
            || Ok(None::<(PathBuf, ())>)
        )
        .unwrap()
        .is_none()
    );
    fs::write(&saved, b"{broken").unwrap();
    fs::write(&disc, b"fixture").unwrap();
    assert_eq!(
        select_with(
            None,
            Some(&saved),
            |_| panic!("Corrupt cache must be ignored"),
            choose
        )
        .unwrap(),
        Some((disc.clone(), 7))
    );

    // A read-only/unwritable preference must not prevent a verified disc from opening.
    let selected = select_with(
        Some(&disc),
        Some(&fixture.0),
        |_| Ok(9),
        || panic!("Unexpected picker"),
    )
    .unwrap();
    assert_eq!(selected, Some((disc, 9)));
}

#[test]
fn failed_disc_keeps_the_other_title_available_and_reports_both_failures() {
    let fixture = Fixture::new();
    let broken = fixture.0.join("broken.iso");
    let working = fixture.0.join("working.cue");
    fs::write(&broken, b"bad").unwrap();
    fs::write(&working, b"good").unwrap();
    let paths = [broken.clone(), working.clone()];
    let opened = previous_or_choose(
        paths.clone(),
        |p| {
            if p == broken {
                Err("Unsupported DEFAULT.XBE".into())
            } else {
                Ok(7)
            }
        },
        |_| panic!("The other disc works"),
        |reason, file| {
            assert!(reason.contains("DEFAULT.XBE"));
            assert_eq!(file, working);
        },
    )
    .unwrap();
    assert_eq!(opened, Some((working.clone(), 7)));
    fs::remove_file(&working).unwrap();
    let cancelled = previous_or_choose(
        paths,
        |_| Err::<(), _>("Unsupported DEFAULT.XBE".into()),
        |problems| {
            let problems = problems.unwrap();
            assert!(problems.contains("DEFAULT.XBE") && problems.contains("working.cue"));
            Ok(None)
        },
        |_, _| panic!("Neither disc works"),
    )
    .unwrap();
    assert!(cancelled.is_none());
}

#[test]
#[ignore = "requires Gaisen and RFD discs"]
fn connected_discs_recover_the_other_title_and_identify_non_xbox_media() -> Result<()> {
    let gaisen = PathBuf::from(std::env::var_os("TENCHU_DISC").unwrap());
    let xbox = PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
    let msg = tenchu_rfd::verify(&source::open_disc(&gaisen)?).unwrap_err();
    assert!(msg.contains("non-Xbox"));
    for (other, is_xbox) in [(gaisen, false), (xbox, true)] {
        let recovered = previous_or_choose(
            [PathBuf::from("missing-disc.iso"), other.clone()],
            load_game,
            |_| panic!("The other disc works"),
            |_, p| assert_eq!(p, other),
        )?
        .unwrap();
        assert_eq!(matches!(recovered.1, Game::Darkness(_)), is_xbox);
    }
    Ok(())
}
