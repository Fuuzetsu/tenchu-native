use super::*;

#[test]
#[ignore = "requires TENCHU_DISC and a resource disc; retargets the resource catalogue onto both T1 heroes and captures previews"]
fn darkness_character_gallery() {
    let path = crate::darkness::path().unwrap();
    let disc = crate::source::open_disc(path.as_ref()).unwrap();
    let missing = path.join("unavailable-model-folder");
    assert!(Pack::bodies(missing.to_str().unwrap()).is_err());
    let bodies = Pack::remembered_bodies(missing.to_str().unwrap());
    assert!(bodies.player_models.len() >= if disc.is_xbox() { 98 } else { 89 });
    if std::env::var_os("TENCHU_KURENAI_DISC").is_some() {
        assert!(bodies.player_models.contains_key("kurenai/0"));
        assert!(bodies.player_models.contains_key("kurenai/5"));
    }
    let assets = tenchu_assets::game::GameAssets::open(
        crate::source::open_disc(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap(),
    )
    .unwrap();
    let output = std::env::var_os("TENCHU_RFD_REVIEW").map(std::path::PathBuf::from);
    if let Some(path) = &output {
        std::fs::create_dir_all(path).unwrap();
    }
    for character in 0..2 {
        let game = crate::session::Options {
            character,
            ..Default::default()
        }
        .load(&assets)
        .unwrap();
        let before = postcard::to_allocvec(&game).unwrap();
        let mut picker = Picker::default();
        let state = State {
            picker: &mut picker,
            library: None,
            bodies: &bodies,
            game: &game,
            original_model: None,
        };
        for id in bodies.player_models.keys() {
            let selection = format!("pack:{id}");
            let expected = match id.split_once('/').unwrap().0 {
                "rfd" => Source::Darkness,
                "woh" => Source::Wrath,
                "kurenai" => Source::Kurenai,
                other => panic!("Unrecognized model source {other}"),
            };
            assert!(Source::of(&selection) == expected);
            let mut preview = Preview::new(&selection, &state).unwrap();
            for (pose, time) in [0.0, 0.5, 1.0].into_iter().enumerate() {
                let mut canvas = crate::frontend::raster::Canvas::with_size([384, 384]);
                canvas.clear();
                let mut count = 0;
                preview.visit(
                    egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(384., 384.)),
                    egui::Pos2::ZERO,
                    time,
                    &game,
                    |_, image, vertices| {
                        count += 1;
                        assert!(
                            vertices
                                .iter()
                                .all(|v| v.position.is_finite() && v.uv.is_finite())
                        );
                        if character == 0 && pose == 0 && output.is_some() {
                            canvas.triangle(vertices, Blend::Opaque, |uv| {
                                let [w, h] = image.size;
                                let x = (uv.x * w as f32).floor() as i32;
                                let y = (uv.y * h as f32).floor() as i32;
                                let at = (y.rem_euclid(h as i32) as usize * w as usize
                                    + x.rem_euclid(w as i32) as usize)
                                    * 4;
                                let pixel = &image.rgba[at..at + 4];
                                if pixel[3] < 128 {
                                    0
                                } else {
                                    u16::from(pixel[0] >> 3)
                                        | u16::from(pixel[1] >> 3) << 5
                                        | u16::from(pixel[2] >> 3) << 10
                                        | 0x8000
                                }
                            });
                        }
                    },
                );
                assert!(count > 0, "{id}");
                if character == 0
                    && pose == 0
                    && let Some(path) = &output
                {
                    let file =
                        std::fs::File::create(path.join(format!("{}.png", id.replace('/', "-"))))
                            .unwrap();
                    let mut encoder = png::Encoder::new(file, 384, 384);
                    encoder.set_color(png::ColorType::Rgba);
                    encoder.set_depth(png::BitDepth::Eight);
                    encoder
                        .write_header()
                        .unwrap()
                        .write_image_data(&canvas.pixels)
                        .unwrap();
                }
            }
        }
        assert_eq!(postcard::to_allocvec(&game).unwrap(), before);
    }
}

#[test]
#[ignore = "requires TENCHU_DISC and a resource disc; renders every imported motion on RFD and host rigs without changing simulation"]
fn darkness_motion_previews() {
    let disc = crate::source::open_disc(crate::darkness::path().unwrap().as_ref()).unwrap();
    let bodies = crate::darkness::models::load(&disc).unwrap();
    let heroes = tenchu_assets::darkness::motions::load(&disc).unwrap();
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let library = Library::load(&assets).unwrap();
    assert_eq!(
        library.extra_movesets.len(),
        if library.style("rfd:rikimaru").is_some() {
            4
        } else {
            3
        }
    );
    let output = std::env::var_os("TENCHU_RFD_REVIEW").map(std::path::PathBuf::from);
    if let Some(path) = &output {
        std::fs::create_dir_all(path).unwrap();
    }
    for character in 0..2 {
        let game = crate::session::Options {
            character,
            ..Default::default()
        }
        .load(&assets)
        .unwrap();
        let before = postcard::to_allocvec(&game).unwrap();
        let mut picker = Picker::default();
        let state = State {
            picker: &mut picker,
            library: Some(&library),
            bodies: &bodies,
            game: &game,
            original_model: None,
        };
        for hero in &heroes {
            let id = format!(
                "{}/{}",
                crate::darkness::Edition::of(&disc).prefix(),
                hero.model
            );
            let style = &library.extra_movesets[hero.index];
            for clip in style.clips.iter() {
                let selection = if character == 0 {
                    format!("pack:{id}")
                } else {
                    String::new()
                };
                let mut preview = Preview::death(&selection, clip, &state).unwrap();
                let ticks = [0, clip.duration / 3, clip.duration * 2 / 3, clip.duration];
                for (pose, tick) in ticks.into_iter().enumerate() {
                    let time = f64::from(tick) / 30.;
                    let mut canvas = crate::frontend::raster::Canvas::with_size([384, 384]);
                    canvas.clear();
                    let mut count = 0;
                    preview.visit(
                        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(384., 384.)),
                        egui::Pos2::ZERO,
                        time,
                        &game,
                        |_, image, vertices| {
                            count += 1;
                            assert!(
                                vertices
                                    .iter()
                                    .all(|v| v.position.is_finite() && v.uv.is_finite())
                            );
                            if output.is_some() {
                                canvas.triangle(vertices, Blend::Opaque, |uv| {
                                    let [w, h] = image.size;
                                    let x = (uv.x * w as f32).floor() as i32;
                                    let y = (uv.y * h as f32).floor() as i32;
                                    let at = (y.rem_euclid(h as i32) as usize * w as usize
                                        + x.rem_euclid(w as i32) as usize)
                                        * 4;
                                    let pixel = &image.rgba[at..at + 4];
                                    if pixel[3] < 128 {
                                        0
                                    } else {
                                        u16::from(pixel[0] >> 3)
                                            | u16::from(pixel[1] >> 3) << 5
                                            | u16::from(pixel[2] >> 3) << 10
                                            | 0x8000
                                    }
                                });
                            }
                        },
                    );
                    assert!(count > 0, "{id}");
                    if let Some(path) = &output {
                        let file = std::fs::File::create(path.join(format!(
                            "body-{character}-hero-{}-clip-{:04x}-pose-{pose}.png",
                            hero.index, clip.id
                        )))
                        .unwrap();
                        let mut encoder = png::Encoder::new(file, 384, 384);
                        encoder.set_color(png::ColorType::Rgba);
                        encoder.set_depth(png::BitDepth::Eight);
                        encoder
                            .write_header()
                            .unwrap()
                            .write_image_data(&canvas.pixels)
                            .unwrap();
                    }
                }
            }
        }
        assert_eq!(postcard::to_allocvec(&game).unwrap(), before);
    }
}
