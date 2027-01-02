use crate::{capture, demo, session, source, visuals, window};
use tenchu_assets::{Result, executable::Executable, game::GameAssets, stage::MissionAssets};

pub(crate) fn dimensions(value: &str) -> Result<[u32; 2]> {
    let (w, h) = value.split_once('x').ok_or("--size needs WIDTHxHEIGHT")?;
    let dimension = |s: &str| {
        s.parse::<u32>()
            .ok()
            .filter(|n| (320..=7680).contains(n))
            .ok_or("Dimensions must be 320–7680 pixels")
    };
    Ok([dimension(w)?, dimension(h)?])
}

fn run() -> Result<()> {
    let mut args: Vec<_> = std::env::args_os().skip(1).collect();
    let dropped = args.first().is_some_and(|arg| disc_argument(arg));
    if args.is_empty() || dropped {
        args.insert(0, "play".into());
    }
    if args[0] == "--version" {
        println!(
            "tenchu-native {} ({})",
            env!("CARGO_PKG_VERSION"),
            option_env!("TENCHU_BUILD_REVISION").unwrap_or("local build")
        );
        return Ok(());
    }
    if matches!(args[0].to_str(), Some("render-kurenai" | "play-kurenai")) {
        return window::kurenai::command(&args);
    }
    if matches!(
        args[0].to_str(),
        Some(
            "export-taizen-artwork"
                | "render-taizen"
                | "play-taizen"
                | "import-taizen"
                | "import-assassins"
        )
    ) {
        return window::taizen::command(&args);
    }
    if args[0] == "import-fatal-shadows" {
        if args.len() != 2 {
            return Err("Usage: tenchu-native import-fatal-shadows GAME.chd|GAME.iso".into());
        }
        crate::kurenai::fatal_shadows::import(args[1].as_ref())?;
        println!("Imported Fatal Shadows (USA) subtitles. Select English subtitles in Kurenai.");
        return Ok(());
    }
    if args[0] == "export-kurenai-artwork" {
        if args.len() != 3 {
            return Err("Usage: tenchu-native export-kurenai-artwork GAME.iso DIRECTORY".into());
        }
        return window::kurenai::export_artwork(
            source::open_disc(args[1].as_ref())?,
            args[2].as_ref(),
        );
    }
    if args[0] == "export-rfd-artwork" {
        if args.len() != 3 {
            return Err("Usage: tenchu-native export-rfd-artwork GAME.iso DIRECTORY".into());
        }
        return visuals::export_rfd(&source::open_disc(args[1].as_ref())?, args[2].as_ref());
    }
    if args[0] == "render-rfd" && args.len() == 3 {
        return window::darkness::render(source::open_disc(args[1].as_ref())?, args[2].as_ref());
    }
    if args[0] == "play-rfd" {
        if !matches!(args.len(), 2 | 3) || args.get(2).is_some_and(|flag| flag != "--quick") {
            return Err("Usage: tenchu-native play-taizen [GAME.iso|GAME.chd] [--language LANGUAGE] [--europe DISC] [--quick | --mission 0..49 [--character ID]]\ntenchu-native render-taizen GAME OUTPUT.png [--language LANGUAGE] [--europe DISC] [--mission 0..49] [--ticks N]\ntenchu-native import-taizen GAME.chd|GAME.iso\ntenchu-native import-assassins GAME.chd|GAME.iso\ntenchu-native play-rfd GAME.iso [--quick]".into());
        }
        let path = std::path::PathBuf::from(&args[1]);
        let disc = source::open_disc(&path)?;
        tenchu_rfd::verify(&disc)?;
        return window::darkness::run(path, disc, args.len() == 3);
    }
    if args[0] == "net-relay" {
        return crate::netplay::relay::command(&args[1..]);
    }
    if matches!(args[0].to_str(), Some("play-t2-jp" | "render-t2-jp")) {
        return crate::tenchu2::native::command(&args);
    }
    if matches!(
        args[0].to_str(),
        Some("inspect-t2" | "play-t2" | "render-t2")
    ) {
        return crate::tenchu2::command(&args);
    }
    if args[0] == "import-t2-moves" && matches!(args.len(), 3 | 4) {
        use tenchu_core::game::sheathing::UnarmedStyle;
        let style = match args.get(3).and_then(|a| a.to_str()) {
            None | Some("tatsumaru") => UnarmedStyle::Tatsumaru,
            Some("wang-xiaohai") => UnarmedStyle::WangXiaohai,
            _ => return Err("Choose tatsumaru or wang-xiaohai".into()),
        };
        let moves = crate::sheathing::imports::from_path(args[1].as_ref(), style)?;
        crate::storage::atomic_write(
            args[2].as_ref(),
            &crate::sheathing::imports::encode(&moves)?,
        )?;
        println!(
            "Exported unarmed moves for personal use. Import the .t2moves file under F1 > Movement."
        );
        return Ok(());
    }
    if args[0] == "check-controllers" && matches!(args.len(), 1 | 2) {
        return crate::controls::check_controllers(args.get(1).and_then(|s| s.to_str()));
    }
    if args[0] == "inspect-report" && args.len() == 2 {
        let report = crate::diagnostics::read(args[1].as_ref())?;
        let summary = serde_json::json!({
            "engine": report["engine"], "build": report["build"], "platform": report["platform"],
            "crash": report["crash"],
            "session": report["session"], "runtime": report["runtime"],
            "controls": {"backend": report["controls"]["controller_backend"],
                "available": report["controls"]["controller_backend_available"],
                "initialization_error": report["controls"]["initialization_error"],
                "devices": report["controls"]["controller_details"],
                "attempts": report["controls"]["history"]["attempts"],
                "backend_messages": report["controls"]["backend_messages"]},
            "renderer": report["renderer"], "debug": report["debug"],
            "story": report["story"], "model_override": report["model_override"],
            "ai": report["game"]["ai"], "activation": report["game"]["activation"],
            "performance": {"average_ms": report["performance"]["frame_average"],
                "p95_ms": report["performance"]["frame_p95"]},
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&summary).map_err(|e| e.to_string())?
        );
        return Ok(());
    }
    if args[0] == "--help" {
        println!(
            "tenchu-native play [DISC] [OPTIONS] [--quick] [--record DIRECTORY]\ntenchu-native play-taizen [GAME.iso|GAME.chd] [--language ja|en|fr|de|es|it] [--europe DISC] [--quick | --mission 0..49 [--character 0..32]] [--artwork PATH]\ntenchu-native render-taizen DISC OUTPUT.png [--mission 0..49] [--language CODE] [--europe DISC] [--ticks N] [--export-artwork DIR] [--artwork PATH]\ntenchu-native import-taizen DISC\ntenchu-native import-assassins DISC\ntenchu-native play-rfd GAME.iso [--quick]\ntenchu-native render-rfd GAME.iso OUTPUT.png\ntenchu-native play-kurenai [GAME.iso] [--quick | --episode 0..17|21..39 [--layout 1..3]] [--coop | --two-pads]\ntenchu-native render-kurenai GAME.iso OUTPUT.png [--episode 0..17|21..39] [--layout 1..3] [--ticks N] [--coop] [--size WIDTHxHEIGHT]\ntenchu-native export-rfd-artwork GAME.iso DIRECTORY\ntenchu-native export-taizen-artwork GAME.iso|GAME.chd DIRECTORY\ntenchu-native export-kurenai-artwork GAME.iso DIRECTORY\ntenchu-native import-fatal-shadows GAME.chd|GAME.iso\ntenchu-native net-relay [--bind HOST:PORT]\ntenchu-native benchmark DISC [--preset NAME] [--output REPORT.json]\ntenchu-native demo DISC [--clips IDS] [--loop] [--clean]\ntenchu-native demo --list\ntenchu-native replay DISC INPUT.txt [OPTIONS] [--capture OUTPUT.png]\ntenchu-native check-retail DISC UPDATES.ram.gz [UPDATE_LIMIT | --scenario]\ntenchu-native prepare-retail DISC UPDATES.ram.gz ARCHIVE.json REPLAY.json [--scenario]\ntenchu-native record-retail DISC REPLAY.json VIDEO.mp4 [START_FRAME [END_FRAME]]\ntenchu-native inspect-report REPORT.json[.gz]\ntenchu-native check-controllers [gilrs|sdl|sdl-xinput|sdl-wgi]\ntenchu-native import-t2-moves TENCHU2.cue OUTPUT.t2moves [tatsumaru|wang-xiaohai]\ntenchu-native inspect-t2 TENCHU2.cue\ntenchu-native play-t2 GAISEN.cue TENCHU2.cue [--map ID | --sequence ID] [--guards sword|spear|archer]\ntenchu-native render-t2 GAISEN.cue TENCHU2.cue OUTPUT.png [OPTIONS]\ntenchu-native verify DISC\ntenchu-native inspect DISC [ASSET]\ntenchu-native audit DISC\ntenchu-native render DISC OUTPUT.png [OPTIONS]\ntenchu-native export-assets DISC DIRECTORY [OPTIONS]\ntenchu-native export-interface DISC DIRECTORY\ntenchu-native preview-materials DISC DIRECTORY TEXTURE_IDS [OPTIONS]\ntenchu-native preview-models DISC DIRECTORY MODEL_IDS [OPTIONS] [--outfit normal|armour|alternate] [--background black|grey]\ntenchu-native preview-sprites DISC DIRECTORY SPRITE_INDICES [OPTIONS]\ntenchu-native prepare-web DISC DIRECTORY [--artwork]\n\nStart without arguments to reuse the last verified disc, or choose one if it is unavailable. You can also drag a Gaisen or Japanese Tenchu 2 CUE, a Return from Darkness Xbox ISO or XISO, a Japanese Kurenai PS2 ISO or a Japanese Shinobi Taizen PSP ISO or CHD onto the executable.\nDISC for play or verify: Shinobi Gaisen SLPS-019.01, Tenchu 2 SLPS-030.40, Return from Darkness Xbox 41560026 , Tenchu Kurenai PS2 SLPS-25384 or Shinobi Taizen PSP ULJS-00018. Each game needs only its own disc. Keep PlayStation .cue files with their referenced .bin files. CUE/BIN folders and ZIP, TAR, TAR.GZ, TAR.XZ, TAR.ZST archives are accepted and unpacked once into a local cache. Raw .bin/.iso and PlayStation .chd images are also accepted. Native play verifies the executable and base artwork hashes.\nOPTIONS: --character rikimaru|ayame --mission 1..10|training --layout 1..3|random --difficulty easy|normal|hard --language english|french|italian|japanese\nplay opens the original menu; F6 opens the quick launcher, or use --quick at launch. F1 opens PC settings. replay reads a recorded session or lines of tick count and hex buttons, and prints a state trace. --record writes a separate input file for each mission attempt.\ninspect lists mission resources; audit validates mission assets and animation for Gaisen or stage tables and ground data for Japanese Tenchu Kurenai (SLPS-25384); render captures the selected mission after 30 ticks. Explicit TENCHU_SETTINGS applies visual settings to render/replay/record-retail captures."
        );
        return Ok(());
    }
    if args[0] == "verify" && args.len() == 2 {
        let disc = source::open_disc(args[1].as_ref())?;
        if tenchu_taizen::Localization::recognizes(&disc) {
            tenchu_taizen::Localization::open(disc)?;
            println!(
                "Verified Time of the Assassins PSP ULES-00277 (Europe) and five language archives."
            );
            return Ok(());
        }
        let message = match crate::startup::identify(disc)? {
            crate::startup::Game::Taizen(_) => {
                "Verified Shinobi Taizen PSP ULJS-00018 (Japan) executable SHA-256, menus and mission archives."
            }
            crate::startup::Game::Kurenai(_) => {
                "Verified Tenchu Kurenai PS2 SLPS-25384 (Japan) executable SHA-256, title artwork, controls and save tables."
            }
            crate::startup::Game::Darkness(_) => {
                "Verified Return from Darkness Xbox 41560026 (USA/Asia): DEFAULT.XBE game tables (SHA-256) and required media paths."
            }
            crate::startup::Game::Tenchu2(_) => {
                "Verified Tenchu 2 SLPS-030.40 (Japan): campaign, title artwork and menu audio."
            }
            crate::startup::Game::Gaisen(_) => {
                "Verified Shinobi Gaisen SLPS-019.01: MAIN.EXE, MENU.EXE, ENDING.EXE and DATA.VOL (SHA-256)."
            }
        };
        println!("{message}");
        return Ok(());
    }
    if args[0] == "record-retail" && (4..=6).contains(&args.len()) {
        let assets = GameAssets::open(source::open_disc(args[1].as_ref())?)?;
        let tape = crate::retail::tape::Tape::open(args[2].as_ref())?;
        let number = |i: usize| {
            args.get(i)
                .map(|s| s.to_string_lossy().parse::<u64>())
                .transpose()
                .map_err(|e| e.to_string())
        };
        return window::retail::record(
            assets,
            args[1].as_ref(),
            tape,
            args[3].as_ref(),
            number(4)?.unwrap_or(0),
            number(5)?,
        );
    }
    if args[0] == "benchmark" {
        if args.len() < 2 || args[1] == "--help" {
            println!(
                "tenchu-native benchmark DISC [--preset NAME | --auto 30|60|120] [--size WIDTHxHEIGHT] [--seconds 2..120] [--output REPORT.json] [--offscreen | --pipelined]\nSelects native scenes for all five games. Taizen and Return from Darkness require an offscreen mode and support current graphics or --preset. Runs fixed scenes through the live renderer, excludes loading and 60 warm-up frames per scene, reports CPU/GPU distributions, and exits. The default uses your current graphics. --auto measures Ultra at --seconds (default 8), screens any needed adjustments for 2 seconds per scene, then validates selected changes at full duration. Keep the window focused; Esc cancels. No preferences or saves are written. --offscreen excludes window presentation and waits for each GPU frame; use it for profiling on a virtual display, not as a prediction of interactive FPS. --pipelined overlaps CPU and GPU work on an offscreen target."
            );
            return Ok(());
        }
        let mut benchmark = window::benchmark::Options {
            exit: true,
            ..Default::default()
        };
        let mut arguments = args[2..].iter();
        while let Some(option) = arguments.next() {
            if option == "--offscreen" || option == "--pipelined" {
                if benchmark.offscreen {
                    return Err("Choose one offscreen benchmark mode".into());
                }
                benchmark.pipelined = option == "--pipelined";
                benchmark.offscreen = true;
                continue;
            }
            let value = arguments
                .next()
                .and_then(|s| s.to_str())
                .ok_or("Benchmark options need a value")?;
            match option.to_str().ok_or("Invalid benchmark option")? {
                "--preset" => {
                    benchmark.preset = Some(
                        crate::settings::presets::NAMES[..crate::settings::presets::CUSTOM as usize]
                            .iter()
                            .position(|name| name.eq_ignore_ascii_case(value))
                            .ok_or("Unknown visual preset name")? as u16,
                    );
                }
                "--seconds" => {
                    benchmark.seconds = value
                        .parse::<u16>()
                        .ok()
                        .filter(|n| (2..=120).contains(n))
                        .ok_or("--seconds needs 2–120 seconds per scene")?
                }
                "--auto" => {
                    benchmark.auto_target = Some(
                        value
                            .parse::<u16>()
                            .ok()
                            .filter(|fps| [30, 60, 120].contains(fps))
                            .ok_or("--auto needs a target of 30, 60 or 120 FPS")?,
                    )
                }
                "--size" => benchmark.size = Some(dimensions(value)?),
                "--output" => benchmark.output = Some(value.into()),
                other => return Err(format!("Unknown benchmark option {other}")),
            }
        }
        if benchmark.auto_target.is_some() && benchmark.preset.is_some() {
            return Err("Choose --auto or --preset, not both".into());
        }
        let disc = source::open_disc(args[1].as_ref())?;
        #[cfg(not(target_os = "android"))]
        if disc.is_xbox() || disc.find("UMD_DATA.BIN").is_ok() {
            if !benchmark.offscreen || benchmark.auto_target.is_some() {
                return Err(
                    "Use --offscreen or --pipelined and current graphics or --preset for this game"
                        .into(),
                );
            }
            return match crate::startup::identify(disc)? {
                crate::startup::Game::Darkness(_) => {
                    window::darkness::benchmark_command(args[1].as_ref(), benchmark)
                }
                crate::startup::Game::Taizen(assets) => {
                    window::taizen::benchmark_command(assets, benchmark)
                }
                _ => Err("Unsupported benchmark disc".into()),
            };
        }
        #[cfg(not(target_os = "android"))]
        if disc.find("SLPS_253.84").is_ok() {
            return window::kurenai::benchmark_command(
                tenchu_kurenai::Assets::open(disc)?,
                benchmark,
            );
        }
        #[cfg(not(target_os = "android"))]
        if tenchu_assets::tenchu2::Edition::detect(&disc)
            == Ok(tenchu_assets::tenchu2::Edition::Japan)
        {
            return crate::tenchu2::native::benchmark::command(disc, benchmark);
        }
        let assets = GameAssets::open(disc)?;
        return window::run(
            assets,
            session::Options::default(),
            args[1].as_ref(),
            None,
            None,
            window::Startup {
                benchmark: Some(benchmark),
                ..Default::default()
            },
        );
    }
    if args[0] == "prepare-retail"
        && (args.len() == 5 || args.len() == 6 && args[5] == "--scenario")
    {
        let assets = GameAssets::open(source::open_disc(args[1].as_ref())?)?;
        return crate::retail::check(
            &assets,
            args[2].as_ref(),
            if args.len() == 6 {
                crate::retail::Coverage::Scenario
            } else {
                crate::retail::Coverage::Complete
            },
            Some((args[3].as_ref(), args[4].as_ref())),
        );
    }
    if args[0] == "check-retail" && (args.len() == 3 || args.len() == 4) {
        let disc = source::open_disc(args[1].as_ref())?;
        let coverage = match args.get(3) {
            None => crate::retail::Coverage::Complete,
            Some(v) if v == "--scenario" => crate::retail::Coverage::Scenario,
            Some(v) => crate::retail::Coverage::Prefix(
                v.to_string_lossy()
                    .parse::<u64>()
                    .map_err(|e| e.to_string())?,
            ),
        };
        if disc.find("TENCHU2/GAME.EXE").is_ok() {
            return crate::retail::tenchu2::check(&disc, args[2].as_ref(), coverage);
        }
        return crate::retail::check(&GameAssets::open(disc)?, args[2].as_ref(), coverage, None);
    }
    if args[0] == "prepare-web" && (args.len() == 3 || args.len() == 4 && args[3] == "--artwork") {
        return crate::web_export::export(args[1].as_ref(), args[2].as_ref(), args.len() == 4);
    }
    if args[0] == "export-interface" && args.len() == 3 {
        let assets = GameAssets::open(source::open_disc(args[1].as_ref())?)?;
        return visuals::export_interface(&assets, args[2].as_ref());
    }
    if args[0] == "demo" {
        if args.get(1).is_some_and(|a| a == "--list") {
            return demo::Player::list(args.iter().any(|a| a == "--studio"));
        }
        if args.len() < 2 || args[1] == "--help" {
            println!(
                "tenchu-native demo DISC [--clips moon,shadows,motion] [--loop | --exit] [--clean] [--mute] [--duration SECONDS] [--catalog FILE | --studio] [--video OUTPUT.mp4] [--sound]\n--video exports 3840x2160 at exactly 60 fps with chapters, then exits. Add --sound for synchronized stereo game audio; otherwise the export is silent.\nUse demo --list to list clips. Space pauses; arrows change clip; Home restarts; Tab opens the clip picker; H toggles captions; V toggles transport; F1 inspects temporary settings; F9 captures a PNG; Esc exits."
            );
            return Ok(());
        }
        let player = demo::Player::parse(&args[2..])?;
        let options = session::Options {
            mission: player.clip().mission,
            character: player.clip().character,
            ..Default::default()
        };
        let assets = GameAssets::open(source::open_disc(args[1].as_ref())?)?;
        return window::run(
            assets,
            options,
            args[1].as_ref(),
            None,
            Some(player),
            window::Startup::default(),
        );
    }
    if args[0] == "preview-materials" && args.len() >= 4 {
        let mut launch = Vec::new();
        let mut ticks = 0;
        for pair in args[4..].chunks(2) {
            if pair[0] == "--ticks" {
                ticks = pair
                    .get(1)
                    .and_then(|s| s.to_str())
                    .and_then(|s| s.parse::<u32>().ok())
                    .filter(|&n| n <= 108_000)
                    .ok_or("--ticks requires 0–108000")?;
            } else {
                launch.extend_from_slice(pair);
            }
        }
        let options = session::Options::parse(&launch)?;
        let assets = GameAssets::open(source::open_disc(args[1].as_ref())?)?;
        let ids = args[3].to_str().ok_or("Texture identities must be UTF-8")?;
        return capture::materials::render(
            &assets,
            args[2].as_ref(),
            &ids.split(',').collect::<Vec<_>>(),
            options,
            ticks,
        );
    }
    if args[0] == "preview-sprites" && args.len() >= 4 {
        let options = session::Options::parse(&args[4..])?;
        let assets = GameAssets::open(source::open_disc(args[1].as_ref())?)?;
        let game = options.load(&assets)?;
        let indices = args[3].to_str().ok_or("Sprite indices must be UTF-8")?;
        return capture::sprites::render(
            &game.mission,
            args[2].as_ref(),
            &indices.split(',').collect::<Vec<_>>(),
        );
    }
    if (args[0] == "export-assets" && args.len() >= 3)
        || (args[0] == "preview-models" && args.len() >= 4)
    {
        let preview = args[0] == "preview-models";
        let start = if preview { 4 } else { 3 };
        let mut launch = Vec::new();
        let mut armour = 0;
        let mut grey_background = false;
        for pair in args[start..].chunks(2) {
            if pair[0] == "--outfit" {
                armour = match pair.get(1).and_then(|s| s.to_str()) {
                    Some("normal") => 0,
                    Some("armour") => 1,
                    Some("alternate") => 255,
                    _ => return Err("--outfit requires normal, armour or alternate".into()),
                };
            } else if preview && pair[0] == "--background" {
                grey_background = match pair.get(1).and_then(|s| s.to_str()) {
                    Some("black") => false,
                    Some("grey") => true,
                    _ => return Err("--background requires black or grey".into()),
                };
            } else {
                launch.extend_from_slice(pair);
            }
        }
        let options = session::Options::parse(&launch)?;
        if armour == 255 && options.character != 1 {
            return Err("The alternate outfit is only available for Ayame".into());
        }
        let assets = GameAssets::open(source::open_disc(args[1].as_ref())?)?;
        let mut inventory = [0; 20];
        inventory[19] = armour;
        let game = options.load_equipped(&assets, 1, inventory)?;
        return if preview {
            let ids = args[3].to_str().ok_or("Model identities must be UTF-8")?;
            capture::models::render(
                &game,
                args[2].as_ref(),
                &ids.split(',').collect::<Vec<_>>(),
                grey_background,
            )
        } else {
            visuals::export(&game.mission, args[2].as_ref())
        };
    }
    if args[0] == "play" && args.get(1).is_some_and(|s| s == "--help") {
        println!(
            "tenchu-native play [DISC] [--game gaisen|tenchu2|rfd|kurenai|taizen] [--quick] [--tenchu2 DISC]... [--record DIRECTORY] [--relay URL --room CODE [--players N] [--name NAME] [--mode MODE]]\nModes: coop, deathmatch, team-deathmatch, ctf, tag, hill, team-hill.\nUse --players to create a room and automatically start when N players join; omit it to join. The in-game lobby can start with fewer players. Start a relay with tenchu-native net-relay.\nDISC can be a CUE, BIN, ISO, PlayStation CHD, disc folder, ZIP or compressed TAR. Select Shinobi Gaisen (SLPS-019.01) or Japanese Tenchu 2 (SLPS-030.40) directly. Tenchu 2 opens its own title and campaign. Use --quick for mission selection. Use --tenchu2 DISC to connect extra resources.\nReturn from Darkness accepts a full Xbox ISO or game-partition XISO (41560026) and --quick. Kurenai needs a Japanese PS2 ISO or DVD CHD (SLPS-25384). Taizen accepts a Japanese PSP ISO or CHD (ULJS-00018) and --europe DISC for Time of the Assassins (ULES-00277).\nUse --game with a DISC to require a specific title. Without a DISC, reuses the last verified disc if available; otherwise opens a file picker. Keep the referenced BIN files with the CUE. Each game requires only its own disc. F1: settings and benchmarks."
        );
        return Ok(());
    }
    if args[0] == "play" {
        let disc = args
            .get(1)
            .filter(|p| !p.to_string_lossy().starts_with("--"));
        let mut launch = Vec::new();
        let mut recordings = None;
        let mut imported_discs = Vec::new();
        let mut expected = None;
        let mut relay = None;
        let mut room = None;
        let mut players = None;
        let mut network_name = None;
        let mut network_mode = tenchu_core::game::arena::Mode::Coop;
        let mut startup = window::Startup::default();
        let mut arguments = args[if disc.is_some() { 2 } else { 1 }..].iter();
        while let Some(key) = arguments.next() {
            if key == "--quick" {
                startup.quick_launcher = true;
                continue;
            }
            let value = arguments.next().ok_or("Launch options require a value")?;
            if key == "--game" {
                expected = Some(
                    crate::startup::Destination::from_key(value.as_encoded_bytes())
                        .ok_or("--game needs gaisen, tenchu2, rfd, kurenai or taizen")?,
                );
            } else if key == "--relay" {
                relay = Some(value.to_string_lossy().into_owned());
            } else if key == "--room" {
                room = Some(value.to_string_lossy().into_owned());
            } else if key == "--name" {
                network_name = Some(value.to_string_lossy().into_owned());
            } else if key == "--mode" {
                network_mode = tenchu_core::game::arena::Mode::parse(&value.to_string_lossy())?;
            } else if key == "--players" {
                players = Some(
                    value
                        .to_string_lossy()
                        .parse::<u16>()
                        .map_err(|e| e.to_string())?,
                );
            } else if key == "--tenchu2" {
                imported_discs.push(std::path::PathBuf::from(value));
            } else if key == "--record" {
                if recordings.is_some() {
                    return Err("Play accepts one --record DIRECTORY".into());
                }
                recordings = Some(std::path::PathBuf::from(value));
            } else {
                launch.extend([key.clone(), value.clone()]);
            }
        }
        if relay.is_some() || room.is_some() || players.is_some() {
            let options = session::Options::parse(&launch)?;
            startup.multiplayer = Some(crate::netplay::Launch {
                name: network_name,
                auto_start: players.is_some(),
                relay: relay.ok_or("Multiplayer needs --relay URL and --room CODE")?,
                room: room.ok_or("Multiplayer needs --relay URL and --room CODE")?,
                create: players.map(|players| crate::netplay::protocol::Configuration {
                    players,
                    options,
                    arena: tenchu_core::game::arena::Settings {
                        mode: network_mode,
                        ..Default::default()
                    },
                    ..Default::default()
                }),
            });
            startup.quick_launcher = true;
        }
        for path in imported_discs {
            crate::tenchu2::menu::connect(&path)?;
        }
        let selected = crate::startup::select(
            disc.map(std::path::Path::new),
            expected,
            dropped,
            |titles, buttons| {
                #[cfg(not(target_os = "android"))]
                {
                    let mut events = startup.take_events()?;
                    let selected = crate::startup::chooser::show(&mut events, titles, buttons)?;
                    startup.events = Some(events);
                    Ok(selected)
                }
                #[cfg(target_os = "android")]
                {
                    let _ = (titles, buttons);
                    Err("Select a game in the Android launcher".into())
                }
            },
        )?;
        let Some((path, assets)) = selected else {
            return Ok(());
        };
        crate::diagnostics::crash::launcher_log(assets.destination().name());
        let options = if matches!(assets, crate::startup::Game::Taizen(_)) {
            session::Options::default()
        } else {
            session::Options::parse(&launch)?
        };
        startup.difficulty = launch
            .chunks(2)
            .any(|p| p[0] == "--difficulty")
            .then_some(options.difficulty);
        return match assets {
            crate::startup::Game::Gaisen(assets) => {
                window::run(*assets, options, &path, recordings, None, startup)
            }
            crate::startup::Game::Tenchu2(disc) => {
                if launch.chunks(2).any(|option| option[0] != "--difficulty")
                    || recordings.is_some()
                    || startup.multiplayer.is_some()
                {
                    return Err("Use play TENCHU2.cue [--quick] [--difficulty easy|normal|hard] for Japanese Tenchu 2".into());
                }
                let events = startup.take_events()?;
                window::desktop::run_tenchu2(
                    path,
                    disc,
                    options.difficulty,
                    startup.quick_launcher,
                    events,
                )
            }
            crate::startup::Game::Taizen(assets) => {
                if recordings.is_some() || startup.multiplayer.is_some() {
                    return Err("Use play-taizen for Shinobi Taizen launch options".into());
                }
                let mut options = window::taizen::Launch::parse(&launch)?;
                options.quick = startup.quick_launcher;
                window::taizen::run_with_loop(&path, assets, options, startup.take_events()?)
            }
            crate::startup::Game::Kurenai(assets) => {
                if !launch.is_empty() || recordings.is_some() || startup.multiplayer.is_some() {
                    return Err("Use play-kurenai GAME.iso [--episode 0..17|21..39] [--layout 1..3] for Japanese Kurenai".into());
                }
                window::kurenai::run_with_loop(
                    &path,
                    *assets,
                    window::kurenai::Launch::menu(startup.quick_launcher),
                    startup.take_events()?,
                )
            }
            crate::startup::Game::Darkness(disc) => {
                if !launch.is_empty() || recordings.is_some() || startup.multiplayer.is_some() {
                    return Err("Use play-rfd GAME.iso [--quick] for Return from Darkness".into());
                }
                window::darkness::run_with_loop(
                    path,
                    disc,
                    startup.quick_launcher,
                    startup.take_events()?,
                )
            }
        };
    }
    if args[0] == "replay" && args.len() >= 3 {
        let mut launch = Vec::new();
        let mut capture = None;
        for pair in args[3..].chunks(2) {
            if pair[0] == "--capture" {
                if pair.len() != 2 || capture.is_some() {
                    return Err("Replay accepts one --capture OUTPUT.png".into());
                }
                capture = Some(std::path::Path::new(&pair[1]));
            } else {
                launch.extend_from_slice(pair);
            }
        }
        let options = session::Options::parse(&launch)?;
        let assets = GameAssets::open(source::open_disc(args[1].as_ref())?)?;
        let game = session::replay(&assets, options, args[2].as_ref(), !launch.is_empty())?;
        if let Some(path) = capture {
            capture::frame(&game, path, &assets)?;
        }
        return Ok(());
    }
    if args[0] == "render" && args.len() >= 3 {
        let game = GameAssets::open(source::open_disc(args[1].as_ref())?)?;
        return capture::render(
            &game,
            args[2].as_ref(),
            session::Options::parse(&args[3..])?,
        );
    }
    if args[0] == "audit" && args.len() == 2 {
        let disc = source::open_disc(args[1].as_ref())?;
        if disc.find("UMD_DATA.BIN").is_ok() {
            return window::taizen::audit(disc);
        }
        if disc.find("SLPS_253.84").is_ok() {
            return crate::kurenai::audit(disc);
        }
        let game = GameAssets::open(disc)?;
        let exe = Executable::new(&game.executable)?;
        let math = tenchu_core::math::Math {
            tables: exe.math_tables()?,
        };
        println!(
            "{} characters, {} command patterns",
            exe.characters()?.len(),
            exe.commands()?.len()
        );
        for id in 0..11 {
            for character in 0..2 {
                let mission = MissionAssets::load(&game, id, character, 1)?;
                for parts in mission.models.values() {
                    tenchu_core::motion::Pose::new(parts)?;
                }
                for clip in mission.clips.iter() {
                    for track in std::iter::once(&clip.root)
                        .chain(&clip.bones)
                        .filter(|t| !t.is_empty())
                    {
                        for frame in 0..=clip.duration {
                            tenchu_core::motion::sample(
                                track,
                                frame,
                                clip.duration,
                                &math.tables.hermite,
                            )?;
                        }
                    }
                }
                println!(
                    "{} {}: {} triangles, {} enemies, {} clips",
                    mission.stage.directory,
                    if character == 0 { "Rikimaru" } else { "Ayame" },
                    mission.triangle_count(),
                    mission.enemies.len(),
                    mission.clips.len()
                );
            }
        }
        return Ok(());
    }
    if args[0] != "inspect" || !(2..=3).contains(&args.len()) {
        return Err("Usage: tenchu-native inspect DISC [ASSET] | audit DISC".into());
    }
    let game = GameAssets::open(source::open_disc(args[1].as_ref())?)?;
    println!(
        "Tenchu: Shinobi Gaisen (SLPS-019.01), {:?}",
        game.disc.format()
    );
    println!(
        "MAIN.EXE verified; {} archived assets",
        game.archive.files.len()
    );
    for stage in game.stages()? {
        println!(
            "{:2}  {:12} {:24} start {:?}",
            stage.order, stage.directory, stage.name, stage.start
        );
    }
    if let Some(name) = args.get(2) {
        let name = name.to_str().ok_or("Invalid asset path")?;
        let bytes = game.asset(name)?;
        println!("{name}: {} bytes", bytes.len());
    }
    Ok(())
}

pub fn main() {
    #[cfg(not(target_os = "android"))]
    if crate::diagnostics::crash::helper() {
        return;
    }
    let first = std::env::args_os().nth(1);
    let second = std::env::args_os().nth(2);
    let interactive = first.as_ref().is_none_or(|arg| disc_argument(arg))
        || (first.as_ref().is_some_and(|arg| arg == "play") && second.is_none());
    let game = interactive
        || (matches!(
            first.as_deref().and_then(|s| s.to_str()),
            Some("play" | "play-t2" | "play-t2-jp" | "play-rfd" | "demo")
        ) && second.is_some_and(|arg| arg != "--help" && arg != "--list"));
    let guard = game.then(crate::diagnostics::crash::start).flatten();
    let result = run();
    crate::diagnostics::crash::launcher_log(match &result {
        Ok(()) => "Closed normally",
        Err(error) => error,
    });
    let reported = guard.is_some_and(crate::diagnostics::crash::Run::finish);
    if let Err(error) = result {
        eprintln!("{error}");
        if interactive && !reported {
            crate::startup::show_error(&error);
        }
        std::process::exit(1);
    }
}

fn disc_argument(argument: &std::ffi::OsStr) -> bool {
    let path = std::path::Path::new(argument);
    path.is_dir()
        || path.extension().is_some_and(|e| {
            crate::source::DISC_EXTENSIONS
                .iter()
                .any(|s| e.eq_ignore_ascii_case(s))
        })
}
