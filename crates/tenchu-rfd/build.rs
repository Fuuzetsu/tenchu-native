use std::{env, fs, path::PathBuf};
fn main() {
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

    use sha2::Digest;
    let mut layout = sha2::Sha256::new();
    for path in ["src/runtime", "src/runtime.rs", "engine"] {
        println!("cargo:rerun-if-changed={path}");
        let path = PathBuf::from(path);
        let mut files = if path.is_dir() {
            fs::read_dir(path)
                .unwrap()
                .map(|entry| entry.unwrap().path())
                .filter(|file| {
                    matches!(
                        file.extension().and_then(|e| e.to_str()),
                        Some("def" | "rs")
                    )
                })
                .collect::<Vec<_>>()
        } else {
            vec![path]
        };
        files.sort();
        for file in files {
            layout.update(fs::read(file).unwrap());
        }
    }
    fs::write(out.join("layout.bin"), layout.finalize()).unwrap();
}
