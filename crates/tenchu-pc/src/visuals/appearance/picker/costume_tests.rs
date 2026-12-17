use super::*;

#[test]
#[ignore = "requires Gaisen, both T2 discs and TENCHU_MODEL_REVIEW; captures the four costume combinations without changing the game"]
fn kagami_costume_gallery_review() {
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let mut library = Library::load(&assets).unwrap();
    for key in ["TENCHU2_DISC", "TENCHU2_EU_DISC"] {
        library
            .load_tenchu2(
                &crate::source::open_disc(std::env::var_os(key).unwrap().as_ref()).unwrap(),
            )
            .unwrap();
    }
    let game = crate::session::Options::default().load(&assets).unwrap();
    let before = postcard::to_allocvec(&game).unwrap();
    let output = std::path::PathBuf::from(std::env::var_os("TENCHU_MODEL_REVIEW").unwrap());
    std::fs::create_dir_all(&output).unwrap();
    let mut picker = Picker::default();
    let bodies = Pack::default();
    for id in ["tenchu2-jp:kagami", "tenchu2:kagami"] {
        let mut previous = None;
        for costume in [[false, false], [true, false], [false, true], [true, true]] {
            let mut settings = Settings::default();
            settings.graphics.models.hide_kagami_cape = costume[0];
            settings.graphics.models.hide_kagami_shoulders = costume[1];
            picker.costume(&settings);
            let state = State {
                picker: &mut picker,
                library: Some(&library),
                bodies: &bodies,
                game: &game,
                original_model: None,
            };
            let mut preview = Preview::new(id, &state).unwrap();
            let mut canvas = crate::frontend::raster::Canvas::with_size([512, 512]);
            canvas.clear();
            preview.visit(
                egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(512., 512.)),
                egui::Pos2::ZERO,
                0.0,
                &game,
                |_, image, vertices| {
                    canvas.triangle(vertices, Blend::Opaque, |uv| {
                        let [w, h] = image.size;
                        let x = (uv.x * w as f32).floor() as i32;
                        let y = (uv.y * h as f32).floor() as i32;
                        let at = (y.rem_euclid(h as i32) as usize * w as usize
                            + x.rem_euclid(w as i32) as usize)
                            * 4;
                        let p = &image.rgba[at..at + 4];
                        if p[3] < 128 {
                            0
                        } else {
                            u16::from(p[0] >> 3)
                                | u16::from(p[1] >> 3) << 5
                                | u16::from(p[2] >> 3) << 10
                                | 0x8000
                        }
                    });
                },
            );
            if let Some(previous) = &previous {
                assert_ne!(previous, &canvas.pixels);
            }
            previous = Some(canvas.pixels.clone());
            let file = std::fs::File::create(output.join(format!(
                "{}-cape{}-pads{}.png",
                id.replace(':', "-"),
                !costume[0],
                !costume[1]
            )))
            .unwrap();
            let mut encoder = png::Encoder::new(file, 512, 512);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            encoder
                .write_header()
                .unwrap()
                .write_image_data(&canvas.pixels)
                .unwrap();
        }
    }
    assert_eq!(postcard::to_allocvec(&game).unwrap(), before);
}
