use super::*;

#[derive(Default)]
pub(crate) struct Launch {
    pub quick: bool,
    pub language: Option<Language>,
    pub europe: Option<PathBuf>,
    pub mission: Option<u8>,
    pub character: Option<u8>,
    ticks: Option<u32>,
    pub artwork: Option<PathBuf>,
    export: Option<PathBuf>,
}
fn language(value: &str) -> Result<Language> {
    let code = value.to_lowercase();
    Language::ALL
        .into_iter()
        .find(|l| {
            let tag = match l {
                Language::Japanese => "ja",
                Language::English => "en",
                Language::German => "de",
                Language::Spanish => "es",
                Language::Italian => "it",
                Language::French => "fr",
            };
            tag == code
                || l.name().to_lowercase() == code
                || format!("{l:?}").to_lowercase() == code
        })
        .ok_or_else(|| "Use Japanese, English, French, German, Spanish or Italian".into())
}
impl Launch {
    pub(super) fn validate_play(&self) -> Result<()> {
        if self.export.is_some() {
            return Err("Use --export-artwork with render-taizen".into());
        }
        if self.ticks.is_some() {
            return Err("--ticks is for render-taizen".into());
        }
        if self.quick && self.mission.is_some() {
            return Err("Choose --quick or --mission".into());
        }
        Ok(())
    }

    pub(crate) fn parse(args: &[OsString]) -> Result<Self> {
        let mut launch = Self::default();
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            if arg == "--quick" {
                launch.quick = true;
                continue;
            }
            let value = args.next().ok_or("Missing Taizen option value")?;
            let number = || value.to_string_lossy().parse::<u8>().ok();
            match arg.to_str() {
                Some("--mission") => {
                    launch.mission = Some(
                        number()
                            .filter(|&v| v < 50)
                            .ok_or("Mission must be 0..49")?,
                    )
                }
                Some("--character") => {
                    launch.character = Some(match value.to_string_lossy().to_lowercase().as_str() {
                        "rin" => 0,
                        "ayame" => 1,
                        "rikimaru" => 2,
                        "tesshu" => 3,
                        "onikage" => 5,
                        _ => number()
                            .filter(|&v| v < 33)
                            .ok_or("Use a character ID from 0 to 32")?,
                    })
                }
                Some("--language") => launch.language = Some(language(&value.to_string_lossy())?),
                Some("--artwork") => launch.artwork = Some(value.into()),
                Some("--export-artwork") => launch.export = Some(value.into()),
                Some("--europe") => launch.europe = Some(value.into()),
                Some("--ticks") => {
                    launch.ticks = Some(
                        value
                            .to_string_lossy()
                            .parse()
                            .map_err(|_| "Invalid tick count")?,
                    )
                }
                _ => return Err(format!("Unknown Taizen option {}", arg.to_string_lossy())),
            }
        }
        if launch.quick && launch.mission.is_some() {
            return Err("Choose --quick or --mission".into());
        }
        if launch.character.is_some() && launch.mission.is_none() {
            return Err("--character needs a mission".into());
        }
        Ok(launch)
    }
}
pub(crate) fn command(args: &[OsString]) -> Result<()> {
    if args[0] == "export-taizen-artwork" {
        if args.len() != 3 {
            return Err(
                "Usage: tenchu-native export-taizen-artwork GAME.iso|GAME.chd DIRECTORY".into(),
            );
        }
        let assets = Assets::open(source::open_disc(args[1].as_ref())?)?;
        let game = Game::new(assets, Language::Japanese)?;
        return crate::visuals::export_artwork("Shinobi Taizen", args[2].as_ref(), |save| {
            game.scene_textures(save)
        });
    }
    let render = args[0] == "render-taizen";
    if args[0] == "import-assassins" || args[0] == "import-taizen" {
        if args.len() != 2 {
            return Err("Select one PSP ISO or CHD".into());
        }
        let path = Path::new(&args[1]);
        if args[0] == "import-assassins" {
            import(path)?;
            println!(
                "Connected Time of the Assassins (Europe). Choose a language under F1 in Shinobi Taizen."
            );
        } else {
            Assets::open(source::open_disc(path)?)?;
            startup::save_path(&UserFile::Taizen.path()?, path)?;
            println!("Connected Tenchu Shinobi Taizen (Japan).");
        }
        return Ok(());
    }
    let explicit = args
        .get(1)
        .filter(|v| !v.to_string_lossy().starts_with("--"));
    if render && (explicit.is_none() || args.len() < 3) {
        return Err("Usage: render-taizen DISC OUTPUT.png [--mission N] [--ticks N]".into());
    }
    let launch = Launch::parse(&args[1 + usize::from(explicit.is_some()) + usize::from(render)..])?;
    let path = match explicit {
        Some(p) => PathBuf::from(p),
        None => match Destination::Taizen.disc()? {
            Some(p) => p,
            None => return Ok(()),
        },
    };
    let mut assets = Assets::open(source::open_disc(&path)?)?;
    if !render {
        return run_with_loop(
            &path,
            assets,
            launch,
            EventLoop::new().map_err(|e| e.to_string())?,
        );
    }
    let language = launch.language.unwrap_or_default();
    if language != Language::Japanese {
        let path = launch
            .europe
            .or_else(startup::assassins_disc)
            .ok_or("Use --europe with the European Time of the Assassins disc")?;
        assets.connect(Localization::open(source::open_disc(&path)?)?);
    }
    let mut game = boot(
        assets,
        language,
        Saves::default(),
        launch.mission,
        launch.character,
        true,
    )?;
    let ticks = launch
        .ticks
        .unwrap_or(if launch.mission.is_some() { 380 } else { 65 });
    for _ in 0..ticks {
        let start = game.briefing_ready() || (game.in_scene() && game.frame().is_multiple_of(12));
        game.tick(Input {
            buttons: if start { 8 } else { 0 },
            ..Default::default()
        })?;
    }
    let path = Path::new(&args[2]);
    let art = artwork::load(launch.artwork.as_deref())?;
    if let Some(root) = launch.export {
        println!(
            "Exported {} original textures",
            artwork::export(&game, &root)?
        );
    }
    write_png(path, &game, &art)?;
    println!(
        "{} · tick {} · {} · {}",
        language.name(),
        game.frame(),
        if game.playing() {
            "mission"
        } else {
            "menu or scene"
        },
        path.display()
    );
    Ok(())
}
pub(super) fn capture(size: [usize; 2], pixels: &[u8]) -> Result<()> {
    let path = crate::capture::screenshot_path("taizen")?;
    encode(
        std::fs::File::create(&path).map_err(|e| e.to_string())?,
        size.map(|x| x as u32),
        pixels,
    )?;
    println!("Saved {}", path.display());
    Ok(())
}
fn write_png(path: &Path, game: &Game, art: &Artwork) -> Result<()> {
    let file = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    encode(file, [WIDTH as u32, HEIGHT as u32], &game.render_with(art))
}
pub(super) fn encode(file: std::fs::File, [w, h]: [u32; 2], pixels: &[u8]) -> Result<()> {
    let mut encoder = png::Encoder::new(file, w, h);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut w = encoder.write_header().map_err(|e| e.to_string())?;
    w.write_image_data(pixels).map_err(|e| e.to_string())?;
    w.finish().map_err(|e| e.to_string())
}

/// Audit the logical sectors so a raw UMD and a lossless CHD compare equally.
pub(crate) fn audit(disc: tenchu_assets::disc::Disc<source::DiscSource>) -> Result<()> {
    use sha2::{Digest, Sha256};
    use tenchu_assets::ReadAt;
    let (edition, expected) = if Localization::recognizes(&disc) {
        (
            "Time of the Assassins ULES-00277",
            "4241f2b0d236f024064e36b520833489b236b466248f1973ca5aed53f5b6a27d",
        )
    } else {
        (
            "Shinobi Taizen ULJS-00018",
            "3536daf7c2baf4225b47798776644c1d1137fbaffcb1e48cf64e5702609a115c",
        )
    };
    let mut bytes = vec![0; 1024 * 1024];
    let mut hash = Sha256::new();
    let mut pos = 0;
    while pos < disc.byte_len() {
        let n = (disc.byte_len() - pos).min(bytes.len() as u64) as usize;
        disc.read_exact_at(pos, &mut bytes[..n])?;
        hash.update(&bytes[..n]);
        pos += n as u64;
    }
    let actual = format!("{:x}", hash.finalize());
    if actual != expected {
        return Err(format!(
            "The disc does not match the verified {edition} image. SHA-256 {actual}"
        ));
    }
    println!("Verified {edition}, {pos} bytes, SHA-256 {actual}");
    Ok(())
}
