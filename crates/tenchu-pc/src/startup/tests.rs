use super::*;
use Destination::{Darkness, Gaisen, Kurenai, Taizen, Tenchu2};
use std::{cell::RefCell, fs};

fn select_with<T>(
    explicit: Option<&Path>,
    saved: Option<&Path>,
    open: impl Fn(&Path) -> Result<T>,
    choose: impl FnOnce() -> Result<Option<(PathBuf, T)>>,
) -> Result<Option<(PathBuf, T)>> {
    let selected = resolve(
        explicit,
        false,
        &open,
        || {
            previous_or_choose(
                saved.and_then(registered_path).map(|path| (Gaisen, path)),
                Some(Gaisen),
                |_, path| open(path),
                |_| unreachable!(),
                |_| choose(),
                |_, _| unreachable!(),
            )
        },
        |_| unreachable!(),
    )?;
    if let Some((path, _)) = &selected
        && let Some(file) = saved
    {
        let _ = save_path(file, path);
    }
    Ok(selected)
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
    let paths = [(Darkness, broken.clone()), (Gaisen, working.clone())];
    let opened = previous_or_choose(
        paths.clone(),
        Some(Darkness),
        |_, p| {
            if p == broken {
                Err("Unsupported DEFAULT.XBE".into())
            } else {
                Ok(7)
            }
        },
        |_| panic!("Only one game works"),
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
        Some(Darkness),
        |_, _| Err::<(), _>("Unsupported DEFAULT.XBE".into()),
        |_| panic!("No game works"),
        |request| {
            let DiscRequest::Any(Some(problems)) = request else {
                panic!("Both errors expected")
            };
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
            [
                (Tenchu2, PathBuf::from("missing-disc.iso")),
                (if is_xbox { Darkness } else { Gaisen }, other.clone()),
            ],
            Some(Tenchu2),
            open_registered,
            |_| panic!("Only one game works"),
            |_| panic!("The other disc works"),
            |_, p| assert_eq!(p, other),
        )?
        .unwrap();
        assert_eq!(matches!(recovered.1, Game::Darkness(_)), is_xbox);
    }
    Ok(())
}

#[test]
fn last_game_opens_alone_and_ask_or_first_run_only_offers_playable_games() -> Result<()> {
    let dir = Fixture::new();
    let candidates = Destination::ALL.map(|title| {
        let path = dir.0.join(format!("{title:?}"));
        fs::write(&path, b"placeholder").unwrap();
        (title, path)
    });
    for last in Destination::ALL {
        let game = previous_or_choose(
            candidates.clone(),
            preferred(false, Some(last)),
            |title, _| {
                assert_eq!(title, last, "leave the other discs unopened");
                Ok(title)
            },
            |_| panic!("last game is available"),
            |_| unreachable!(),
            |_, _| unreachable!(),
        )?
        .unwrap();
        assert_eq!(game.1, last);
    }
    for preference in [
        preferred(false, None),
        preferred(true, Some(Darkness)),
        Some(Tenchu2),
    ] {
        for response in [
            None,
            Some(Gaisen),
            Some(Darkness),
            Some(Kurenai),
            Some(Taizen),
        ] {
            let game = previous_or_choose(
                candidates.clone(),
                preference,
                |title, _| {
                    if title == Tenchu2 {
                        Err("resources only".into())
                    } else {
                        Ok(title)
                    }
                },
                |titles| {
                    assert_eq!(titles, [Gaisen, Darkness, Kurenai, Taizen]);
                    Ok(response)
                },
                |_| unreachable!(),
                |_, _| unreachable!(),
            )?;
            assert_eq!(game.map(|(_, title)| title), response);
        }
    }
    Ok(())
}

#[test]
fn a_new_disc_can_be_connected_or_cancelled_with_multiple_other_games() -> Result<()> {
    let dir = Fixture::new();
    let iso = dir.0.join("Kurenai.iso");
    let cue = dir.0.join("Gaisen.cue");
    let xbox = dir.0.join("xbox.iso");
    fs::write(&cue, []).unwrap();
    fs::write(&xbox, []).unwrap();
    for response in [None, Some((iso.clone(), Kurenai))] {
        let actual = previous_or_choose(
            [
                (Gaisen, cue.clone()),
                (Darkness, xbox.clone()),
                (Kurenai, iso.clone()),
            ],
            None,
            |title, _| Ok(title),
            |titles| {
                assert_eq!(titles, [Gaisen, Darkness]);
                Ok(Some(Kurenai))
            },
            |request| {
                assert!(matches!(request, DiscRequest::Connect(Kurenai)));
                Ok(response.clone())
            },
            |_, _| unreachable!(),
        )?;
        assert_eq!(actual, response);
    }
    Ok(())
}

#[test]
fn a_bad_drop_can_be_corrected_without_opening_the_game_chooser() {
    let game = resolve(
        Some(Path::new("damaged.iso")),
        true,
        |_| Err("missing partition".into()),
        || panic!("A drop must bypass saved games"),
        |error| {
            assert_eq!(error, Some("missing partition"));
            Ok(Some(("other.cue".into(), Tenchu2)))
        },
    )
    .unwrap();
    assert_eq!(game, Some(("other.cue".into(), Tenchu2)));
}

#[test]
fn startup_option_is_shared_and_resets_to_last_played() -> Result<()> {
    use crate::settings::{
        Store,
        menu::{self, Item, Page},
        runtime::Runtime,
    };
    let dir = Fixture::new();
    let store = Store {
        path: dir.0.join("settings.json"),
    };
    fs::write(&store.path, b"{}").unwrap();
    let mut settings = store.load()?;
    assert!(!settings.ask_which_game);
    assert!(Item::StartupGame.change_setting(&mut settings, 1));
    store.write(&settings)?;
    let mut settings = store.load()?;
    for runtime in [Runtime::Gaisen, Runtime::Tenchu2, Runtime::Darkness] {
        let rows = menu::rows_for(
            runtime,
            Page::General,
            &settings,
            &Default::default(),
            false,
        );
        assert!(runtime.unavailable(Item::StartupGame).is_none());
        assert!(
            rows.iter()
                .any(|row| row.item == Item::StartupGame && row.value == "Ask every time")
        );
    }
    assert!(Item::StartupGame.reset_setting(&mut settings));
    assert!(!settings.ask_which_game);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_registered_launch() -> Result<()> {
    let path = PathBuf::from(std::env::var_os("TENCHU_KURENAI_DISC").unwrap());
    let game = open_registered(Kurenai, &path)?;
    assert_eq!(game.destination(), Kurenai);
    assert!(open_registered(Darkness, &path).is_err());
    Ok(())
}

#[test]
#[cfg(not(target_os = "android"))]
fn recomplauncher_profile() -> Result<()> {
    use crate::{
        campaign_saves::{Game as Campaign, state_directory},
        online::updates::{Status, UPDATES},
        settings::Store,
    };

    // Isolate the process-wide environment and exercise the manifest's
    // literal {data} paths without reading or writing a player's profile.
    if storage::launcher_data().as_deref() != Some(Path::new("{data}")) {
        let fixture = Fixture::new();
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "startup::tests::recomplauncher_profile"])
            .current_dir(&fixture.0)
            .env("RECOMPLAUNCHER", "1")
            .env("RECOMPLAUNCHER_DATA", "{data}")
            .env("RECOMPLAUNCHER_MODE", "bigpicture")
            .env("TENCHU_SAVE", "standalone.sav")
            .env("TENCHU_SETTINGS", "standalone.json")
            .status()
            .unwrap();
        assert!(status.success());
        return Ok(());
    }

    let profile: serde_json::Value =
        serde_json::from_str(include_str!("../../../../recomplauncher.json")).unwrap();
    let games = profile["games"].as_array().unwrap();
    let european = games.iter().find(|g| g["id"] == "assassins").unwrap();
    assert_eq!(
        european["inputs"],
        serde_json::json!(["taizen", "assassins"])
    );
    let launch_args = |tile: &serde_json::Value| -> Result<crate::window::taizen::Launch> {
        let args = tile["args"].as_array().unwrap();
        assert_eq!(
            args[..3],
            serde_json::json!(["{input:taizen}", "--game", "taizen"])
                .as_array()
                .unwrap()[..]
        );
        crate::window::taizen::Launch::parse(
            &args[3..]
                .iter()
                .map(|a| a.as_str().unwrap().into())
                .collect::<Vec<_>>(),
        )
    };
    let options = launch_args(european)?;
    assert_eq!(
        options.europe.as_deref(),
        Some(Path::new("{input:assassins}"))
    );
    assert_eq!(games.len(), Destination::ALL.len() + 1);
    for title in Destination::ALL {
        let id = std::str::from_utf8(title.key()).unwrap();
        let game = games.iter().find(|g| g["id"] == id).unwrap();
        let saves = Path::new(game["saves"][0].as_str().unwrap());
        let campaign = match title {
            Taizen => {
                assert_eq!(game["saves"], european["saves"]);
                let options = launch_args(game)?;
                assert_eq!(options.language, Some(tenchu_taizen::Language::Japanese));
                assert!(options.europe.is_none());
                assert!(UserFile::TaizenProgress.path()?.starts_with(saves));
                continue;
            }
            Gaisen => Campaign::Tenchu1,
            Tenchu2 => Campaign::Tenchu2,
            Darkness => Campaign::Darkness,
            Kurenai => Campaign::Kurenai,
        };
        assert!(campaign.path()?.starts_with(saves));
        assert!(state_directory(campaign)?.starts_with(saves));
    }

    let store = Store::new()?;
    let path = profile["config"][0]["file"][0]["path"].as_str().unwrap();
    assert_eq!(store.path, Path::new(path));
    let mut initial = store.load()?;
    assert!(initial.fullscreen);
    initial.fullscreen = false;
    store.write(&initial)?;
    assert_eq!(store.load()?, initial);
    let defaults = serde_json::to_value(initial).unwrap();
    for setting in profile["settings"].as_array().unwrap() {
        for (key, value) in setting["defaults"].as_object().unwrap() {
            let actual = defaults.pointer(&format!("/{key}")).unwrap();
            assert_eq!(actual.to_string(), value.as_str().unwrap(), "{key}");
        }
    }
    UPDATES.start(true);
    assert!(matches!(UPDATES.status(), Status::NotChecked));
    Ok(())
}
