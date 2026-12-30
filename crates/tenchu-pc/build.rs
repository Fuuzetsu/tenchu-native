use std::{env, fs, path::PathBuf, process::Command};

fn output(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn main() {
    windows_binary();
    // Share gilrs' pinned DirectInput layouts with SDL and its virtual pad tests.
    const DB: &str = "../../vendor/gilrs/SDL_GameControllerDB/gamecontrollerdb.txt";
    println!("cargo:rerun-if-changed={DB}");
    let mappings: String = fs::read_to_string(DB)
        .expect("read SDL_GameControllerDB")
        .split_inclusive('\n')
        .filter(|line| line.trim_end().ends_with(",platform:Windows,"))
        .collect();
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("windows-gamepads.txt"), mappings).unwrap();

    for name in ["TENCHU_BUILD_REVISION", "TARGET", "PROFILE", "RUSTC"] {
        println!("cargo:rerun-if-env-changed={name}");
    }
    for path in [
        "src",
        "web",
        "../tenchu-core/src",
        "../tenchu-assets/src",
        "../tenchu-audio/src",
        "../../Cargo.lock",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }
    if let Some(git) = output("git", &["rev-parse", "--absolute-git-dir"]) {
        let git = PathBuf::from(git);
        for path in [git.join("HEAD"), git.join("index"), git.join("packed-refs")] {
            if path.exists() {
                println!("cargo:rerun-if-changed={}", path.display());
            }
        }
        if let Some(reference) = output("git", &["symbolic-ref", "-q", "HEAD"]) {
            println!("cargo:rerun-if-changed={}", git.join(reference).display());
        }
    }
    let revision = env::var("TENCHU_BUILD_REVISION")
        .ok()
        .or_else(|| {
            let mut revision = output("git", &["rev-parse", "HEAD"])?;
            if output("git", &["status", "--porcelain", "--untracked-files=no"])
                .is_some_and(|s| !s.is_empty())
            {
                revision.push_str("-dirty");
            }
            Some(revision)
        })
        .unwrap_or_else(|| "unknown".into());
    let rustc = output(
        &env::var("RUSTC").unwrap_or_else(|_| "rustc".into()),
        &["--version"],
    )
    .unwrap_or_else(|| "unknown".into());
    for (key, value) in [
        ("TENCHU_BUILD_REVISION", revision),
        ("TENCHU_BUILD_TARGET", env::var("TARGET").unwrap()),
        ("TENCHU_BUILD_PROFILE", env::var("PROFILE").unwrap()),
        ("TENCHU_BUILD_COMPILER", rustc),
    ] {
        println!("cargo:rustc-env={key}={value}");
    }
}

fn windows_binary() {
    println!("cargo:rerun-if-env-changed=TENCHU_ICON_DIR");
    println!("cargo:rerun-if-env-changed=WINDRES");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    // Native window callbacks can load an entire mission before unwinding.
    const STACK_RESERVE: usize = 8 * 1024 * 1024;
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/STACK:{STACK_RESERVE}");
    } else {
        println!("cargo:rustc-link-arg-bins=-Wl,--stack,{STACK_RESERVE}");
    }

    let icons =
        PathBuf::from(env::var_os("TENCHU_ICON_DIR").expect("use the pinned Nix Windows shell"));
    let icon = icons.join("tenchu.ico");
    println!("cargo:rerun-if-changed={}", icon.display());
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let resource = out.join("icon.rc");
    let object = out.join("icon.o");
    fs::write(&resource, format!("1 ICON \"{}\"\n", icon.display())).unwrap();
    let status = Command::new(env::var_os("WINDRES").expect("use the pinned Nix Windows shell"))
        .args(["--input-format=rc", "--output-format=coff", "--input"])
        .arg(&resource)
        .arg("--output")
        .arg(&object)
        .status()
        .expect("run Windows resource compiler");
    assert!(status.success(), "compile Windows application icon");
    println!("cargo:rustc-link-arg-bins={}", object.display());
}
