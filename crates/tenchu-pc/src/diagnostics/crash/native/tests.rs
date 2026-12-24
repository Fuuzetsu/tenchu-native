use super::*;
use std::process::Command;

// Install the process-wide panic hook only in a dedicated child. This also
// exercises the real OS lock release on a process exit without destructors.
#[test]
fn crash_recovery_across_processes() {
    if let Ok(case) = std::env::var("TENCHU_TEST_RECOVERY") {
        child(&case);
        return;
    }
    let root = std::env::temp_dir().join(format!(
        "tenchu-test-crashes-{}-{}",
        now(),
        std::process::id()
    ));
    for case in [
        "normal",
        "abrupt",
        "panic",
        "worker",
        "error",
        "export-failure",
        "interrupted",
    ] {
        let result = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "diagnostics::crash::native::tests::crash_recovery_across_processes",
            ])
            .env("TENCHU_TEST_RECOVERY", case)
            .env("TENCHU_CRASH_DIR", &root)
            .output()
            .unwrap();
        if case == "normal" {
            assert!(result.status.success(), "{result:?}");
            assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
            continue;
        }
        assert!(!result.status.success(), "{case}");
        let path = journal::recover(&root).unwrap_or_else(|| panic!("{case} {result:?}"));
        assert!(journal::recover(&root).is_none());
        let bytes = fs::read(&path).unwrap();
        assert_eq!(&bytes[..2], &[31, 139]);
        let report = diagnostics::decode(&bytes).unwrap();
        assert_eq!(report["renderer"]["window_pixels"], json!([1280, 720]));
        assert_eq!(report["build"]["version"], env!("CARGO_PKG_VERSION"));
        assert!(!report.to_string().contains("tenchu-test-crashes"));
        let (kind, snapshot) = match case {
            "abrupt" => ("unexpected-exit", "rolling"),
            "error" => ("game-error", "full"),
            "panic" | "worker" => ("panic", "full"),
            _ => ("game-error", "rolling"),
        };
        assert_eq!(report["crash"]["kind"], kind, "{case}");
        assert_eq!(report["snapshot_kind"], snapshot, "{case}");
        if case != "abrupt" {
            assert_eq!(report["crash"]["tick"], 117);
            assert!(
                report["crash"]["backtrace"]
                    .as_str()
                    .is_some_and(|s| !s.is_empty())
            );
        }
        if case == "worker" {
            assert_eq!(report["crash"]["thread"], "mission worker");
        }
        if kind == "panic" {
            assert!(
                report["crash"]["location"]
                    .as_str()
                    .unwrap()
                    .starts_with("tests.rs:")
            );
        }
        if snapshot == "rolling" {
            assert_eq!(report["recent_inputs"], json!([13, 6, 4]));
            assert_eq!(report["settings"]["model_directory"], "<redacted>");
        } else {
            assert_eq!(report["game"]["actors"], json!([1, 2, 3]));
        }
        fs::remove_file(path).unwrap();
    }
    fs::remove_dir(root).unwrap();
}

fn child(case: &str) {
    use crate::{diagnostics::crash, settings::Settings};
    let run = Run::new().unwrap();
    let root = run.dir.parent().unwrap();
    let settings = Settings {
        model_directory: root.join("models").to_string_lossy().into(),
        ..Default::default()
    };
    crash::frame(9, 116, &settings, &root.join("settings.json"), || {
        (
            json!({"engine":"gaisen","renderer":{"window_pixels":[1280,720]}}),
            [13, 6, 4],
        )
    });
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while BUSY.load(Ordering::Acquire) {
        assert!(std::time::Instant::now() < deadline);
        thread::sleep(std::time::Duration::from_millis(1));
    }
    let mut sampled = false;
    crash::frame(9, 117, &settings, &root.join("settings.json"), || {
        sampled = true;
        (Value::Null, ())
    });
    assert!(!sampled);
    assert!(journal::recover(root).is_none());
    if case == "normal" {
        assert!(!run.finish());
        return;
    }
    if case == "abrupt" {
        std::process::exit(42);
    }
    if case == "interrupted" {
        fatal("before interruption");
        fs::write(run.dir.join(".tenchu-908-1.tmp"), b"partial").unwrap();
        fs::write(run.dir.join("full.json.gz"), [31, 139, 8]).unwrap();
        std::process::exit(42);
    }
    let result = run_app(
        &mut (),
        |_| {
            let message = format!("fixture at {}", root.display());
            if case == "panic" {
                panic!("{message}");
            }
            if case == "worker" {
                let handle = thread::Builder::new()
                    .name("mission worker".into())
                    .spawn(move || panic!("{message}"))
                    .unwrap();
                std::panic::resume_unwind(handle.join().unwrap_err());
            }
            Err(message)
        },
        |_| {
            if case == "export-failure" {
                panic!("export failed");
            }
            let mut full = minimum();
            full["game"] = json!({"actors":[1,2,3]});
            diagnostics::encode(full, &[])
        },
    );
    assert!(result.is_err());
    assert!(run.finish());
    std::process::exit(43);
}
