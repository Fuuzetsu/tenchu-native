use std::{
    env,
    fs::{self, File},
    path::PathBuf,
};
use tenchu_assets::{Result, disc::Disc};
use tenchu_console::{
    HEIGHT, WIDTH,
    audio::{Audio, Command},
    campaign::{Campaign, Screen},
    render::Frame,
    storage::{self, Track},
};
use tenchu_core::{
    input::{CIRCLE, CROSS, START},
    progress::save::Save,
};
fn capture(name: &str, frame: &Frame) {
    if let Some(dir) = env::var_os("TENCHU_VITA_FRAMES") {
        let out = File::create(PathBuf::from(dir).join(format!("{name}.png"))).unwrap();
        let mut encoder = png::Encoder::new(out, WIDTH as u32, HEIGHT as u32);
        encoder.set_color(png::ColorType::Rgba);
        let mut writer = encoder.write_header().unwrap();
        let pixels: Vec<_> = frame.pixels.iter().flat_map(|p| p.to_le_bytes()).collect();
        writer.write_image_data(&pixels).unwrap();
    }
}

#[test]
#[ignore = "requires TENCHU_VITA_BIN pointing at the Gaisen data track"]
fn both_heroes_render_all_mission_openings() -> Result<()> {
    let bin = PathBuf::from(env::var_os("TENCHU_VITA_BIN").unwrap());
    let assets = storage::open(&bin)?;
    assets.verify_contents()?;
    let dir = env::temp_dir().join(format!("tenchu-vita-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let stages = assets.stages()?;
    let mut campaign = Campaign::new(assets, Save::default())?;
    let mut audio = Audio::new(Disc::detect(Track::open(&bin)?)?);
    let mut frame = Frame::default();
    let mut heard = false;
    for stage in stages {
        for hero in 0..=1 {
            campaign.save.selection.stage = stage.id as u8;
            campaign.save.selection.character = hero;
            campaign.save.selection.layout = 0;
            campaign.menu(CROSS);
            assert!(campaign.menu(CROSS));
            audio.command(Command::Bank(
                campaign.launch(|save| storage::write_save(&dir, save))?,
            ))?;
            assert_eq!(storage::read_save(&dir)?.selection, campaign.save.selection);
            let mut samples = [[0; 2]; 1600];
            for _ in 0..120 {
                campaign.tick(
                    0,
                    |save| storage::write_save(&dir, save),
                    |command| audio.command(command).unwrap(),
                )?;
                audio.fill(&mut samples)?;
                heard |= samples.iter().any(|s| *s != [0, 0]);
            }
            frame.draw(campaign.game.as_ref().unwrap())?;
            let visible = frame.pixels.iter().filter(|&&p| p & 0xffffff != 0).count();
            eprintln!(
                "{} {} hero {hero}, {visible} pixels",
                stage.order, stage.name
            );
            capture(&format!("mission-{}-{hero}", stage.order), &frame);
            assert!(visible > WIDTH * HEIGHT / 10);
            campaign.menu(START);
            audio.command(Command::Pause(true))?;
            audio.fill(&mut samples)?;
            assert!(samples.iter().all(|s| *s == [0, 0]));
            campaign.menu(CIRCLE);
            assert!(matches!(campaign.screen, Screen::Playing));
            campaign.menu(START);
            campaign.menu(tenchu_core::input::UP);
            campaign.menu(CROSS);
            assert!(matches!(campaign.screen, Screen::Missions));
            audio.command(Command::Stop)?;
        }
    }
    assert!(heard);
    fs::remove_dir_all(dir).unwrap();
    Ok(())
}
