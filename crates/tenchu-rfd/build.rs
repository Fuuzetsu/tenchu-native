use std::{env, fs, path::PathBuf, process::Command};

fn run(command: &mut Command) {
    let status = command
        .status()
        .unwrap_or_else(|e| panic!("{command:?}: {e}"));
    assert!(status.success(), "{command:?} returned {status}");
}

fn main() {
    println!("cargo:rerun-if-changed=engine");
    println!("cargo:rerun-if-changed=native.c");
    println!("cargo:rerun-if-env-changed=TENCHU_RFD_KIT");
    let kit = PathBuf::from(
        env::var_os("TENCHU_RFD_KIT").expect("Build using the pinned ./dev.sh shell"),
    );
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut services = String::new();
    for (index, line) in include_str!("engine/services.def").lines().enumerate() {
        let name = line
            .strip_prefix("SERVICE(")
            .unwrap()
            .strip_suffix(')')
            .unwrap();
        services.push_str(&format!("pub const {name}: u32 = {index};\n"));
    }
    fs::write(out.join("services.rs"), services).unwrap();

    let mut slots = [None; 60];
    for (slot, line) in include_str!("engine/item_actions.def").lines().enumerate() {
        let (id, _) = line
            .strip_prefix("ITEM(")
            .unwrap()
            .split_once(", ")
            .unwrap();
        let id = id.parse::<usize>().unwrap();
        assert!(slots[id].replace(slot).is_none());
    }
    fs::write(out.join("item_actions.rs"), format!("{slots:?}")).unwrap();

    for (file, commands) in [
        ("mission.rs", include_str!("engine/mission.def")),
        ("title.rs", include_str!("engine/title.def")),
        ("console.rs", include_str!("engine/console.def")),
        ("breakage.rs", include_str!("engine/breakage.def")),
        ("scenery.rs", include_str!("engine/scenery.def")),
        ("startup.rs", include_str!("engine/startup.def")),
        ("application.rs", include_str!("engine/application.def")),
    ] {
        let mut actions = String::new();
        for (index, line) in commands.lines().enumerate() {
            let name = line
                .strip_prefix("ACTION(")
                .unwrap()
                .strip_suffix(')')
                .unwrap();
            actions.push_str(&format!("const {name}: u32 = {};\n", index + 1));
        }
        fs::write(out.join(file), actions).unwrap();
    }

    let mut flight = String::new();
    for line in include_str!("engine/flight.def").lines() {
        let (name, value) = line
            .strip_prefix("FLIGHT(")
            .unwrap()
            .strip_suffix(')')
            .unwrap()
            .split_once(", ")
            .unwrap();
        flight.push_str(&format!("const {name}: u32 = {value};\n"));
    }
    fs::write(out.join("flight.rs"), flight).unwrap();

    let mut tags = String::new();
    for line in include_str!("engine/effects.def").lines() {
        let mut fields = line.split_whitespace();
        let name = fields.next().unwrap();
        let address = fields.next().unwrap();
        tags.push_str(&format!("pub const {name}: u32 = {address};\n"));
    }
    fs::write(out.join("effects.rs"), tags).unwrap();

    let mut files: Vec<_> = fs::read_dir("engine")
        .unwrap()
        .map(|f| f.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "cpp"))
        .collect();
    files.sort();
    let mut linker = Command::new(kit.join("bin/wasm-ld"));
    linker.arg(kit.join("game.o"));
    for file in files {
        let obj = out.join(file.file_stem().unwrap()).with_extension("o");
        run(Command::new(kit.join("bin/clang++"))
            .args(fs::read_to_string(kit.join("flags")).unwrap().lines())
            .args(["-Wall", "-Werror", "-Wno-invalid-offsetof", "-I"])
            .arg(kit.join("include"))
            .arg("-c")
            .arg(file)
            .arg("-o")
            .arg(&obj));
        linker.arg(obj);
    }
    let module = out.join("game.wasm");
    run(linker
        .args([
            "--no-entry",
            "--initial-memory=134217728",
            "--max-memory=134217728",
            "-z",
            "stack-size=2097152",
            "--allow-undefined-file=engine/imports.txt",
            "--export=__wasm_call_ctors",
            "--export=boot",
            "--export=pad",
            "--export=tick",
            "--export=inspect",
            "--export=edit",
            "-o",
        ])
        .arg(&module));

    use sha2::Digest;
    fs::write(
        out.join("layout.bin"),
        sha2::Sha256::digest(fs::read(&module).unwrap()),
    )
    .unwrap();
    if env::var("CARGO_CFG_TARGET_ARCH").unwrap() == "wasm32" {
        return;
    }

    let wabt = kit.join("wabt");
    let runtime = wabt.join("share/wabt/wasm2c");
    run(Command::new(wabt.join("bin/wasm2c"))
        .args(["--num-outputs=32", "-n", "rfd", "-o"])
        .arg(out.join("game.c"))
        .arg(module));
    let mut native = cc::Build::new();
    native
        .include(wabt.join("include"))
        .include(&runtime)
        .include(&out)
        .define("WASM_RT_USE_MMAP", "0")
        .define("WASM_RT_MEMCHECK_BOUNDS_CHECK", "1")
        .flag_if_supported("-ffp-contract=off")
        .warnings(false)
        .debug(false)
        .opt_level(if env::var("PROFILE").unwrap() == "release" {
            2
        } else {
            1
        })
        .file(runtime.join("wasm-rt-impl.c"))
        .file(runtime.join("wasm-rt-mem-impl.c"))
        .file(runtime.join("wasm-rt-exceptions-impl.c"))
        .file("native.c");
    for i in 0..32 {
        native.file(out.join(format!("game_{i}.c")));
    }
    native.compile("rfd");
}
